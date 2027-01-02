mod links;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use docrab_html::Navigation;
use docrab_markdown::ast::Document;

#[derive(Debug)]
pub enum BuildError {
    IndexAccess { path: PathBuf, source: io::Error },
    IndexNotFile(PathBuf),
    Source { path: PathBuf, source: io::Error },
    MissingPage { path: PathBuf, destination: String },
    Output { path: PathBuf, source: io::Error },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexAccess { path, source } if source.kind() == io::ErrorKind::NotFound => {
                write!(f, "missing entry page '{}'", path.display())
            }
            Self::IndexAccess { path, source } => {
                write!(f, "cannot access '{}': {source}", path.display())
            }
            Self::IndexNotFile(path) => write!(f, "'{}' is not a file", path.display()),
            Self::Source { path, source } => {
                write!(f, "cannot read '{}': {source}", path.display())
            }
            Self::MissingPage { path, destination } => {
                write!(
                    f,
                    "missing page '{destination}' linked from '{}'",
                    path.display()
                )
            }
            Self::Output { path, source } => {
                write!(f, "cannot write '{}': {source}", path.display())
            }
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IndexAccess { source, .. }
            | Self::Source { source, .. }
            | Self::Output { source, .. } => Some(source),
            _ => None,
        }
    }
}

struct Page {
    output: PathBuf,
    document: Document,
}

/// Read the manual and validate page links before staging any output. Publish the entry page last.
pub fn build(from: &Path, out: &Path) -> Result<(), BuildError> {
    let index = from.join("index.md");
    let index_error = |source| BuildError::IndexAccess {
        path: index.clone(),
        source,
    };
    if from.components().as_path().is_symlink() {
        return Err(BuildError::Source {
            path: from.to_owned(),
            source: io::Error::other("source directory is a symbolic link"),
        });
    }
    if !index.symlink_metadata().map_err(index_error)?.is_file() {
        return Err(BuildError::IndexNotFile(index));
    }

    let mut pages = Vec::new();
    collect_pages(from, Path::new(""), &mut pages)?;
    links::rewrite(from, &mut pages)?;
    let mut navigation = Navigation::default();
    for page in &pages {
        navigation.add(&page.output, &page.document);
    }

    let mut staged = Vec::new();
    let mut stage_file = |relative: &Path, bytes: &[u8]| -> Result<(), BuildError> {
        let path = out.join(relative);
        let file = stage(out, &path, bytes).map_err(|source| BuildError::Output {
            path: path.clone(),
            source,
        })?;
        staged.push((path, file));
        Ok(())
    };
    for page in &pages {
        let html = navigation.render(&page.output, &page.document);
        stage_file(&page.output, html.as_bytes())?;
    }
    for (relative, bytes) in docrab_html::ASSETS {
        stage_file(Path::new(relative), bytes)?;
    }
    for (path, file) in staged.into_iter().rev() {
        file.persist(&path).map_err(|error| BuildError::Output {
            path,
            source: error.error,
        })?;
    }
    Ok(())
}

fn collect_pages(from: &Path, relative: &Path, pages: &mut Vec<Page>) -> Result<(), BuildError> {
    let directory = from.join(relative);
    let mut entries = fs::read_dir(&directory)
        .and_then(|entries| entries.collect::<io::Result<Vec<_>>>())
        .map_err(|source| BuildError::Source {
            path: directory,
            source,
        })?;
    entries.sort_by_cached_key(|entry| {
        let name = entry.file_name();
        (name != "index.md", name)
    });

    for entry in entries {
        let path = relative.join(entry.file_name());
        let source_error = |source| BuildError::Source {
            path: entry.path(),
            source,
        };
        // DirEntry::file_type does not follow symbolic links.
        let kind = entry.file_type().map_err(source_error)?;
        if kind.is_dir() {
            collect_pages(from, &path, pages)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "md") {
            let source = fs::read_to_string(entry.path()).map_err(source_error)?;
            pages.push(Page {
                output: path.with_extension("html"),
                document: docrab_markdown::parse(entry.path(), &source),
            });
        }
    }
    Ok(())
}

fn stage(out: &Path, path: &Path, bytes: &[u8]) -> io::Result<tempfile::TempPath> {
    for component in path.ancestors() {
        if component.is_symlink() {
            return Err(io::Error::other(format!(
                "'{}' is a symbolic link",
                component.display()
            )));
        }
        if component == out {
            break;
        }
    }
    if path.is_dir() {
        return Err(io::ErrorKind::IsADirectory.into());
    }
    let dir = path
        .parent()
        .expect("every output file has a parent directory");
    fs::create_dir_all(dir)?;
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        // Use regular file permissions subject to the process umask.
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o666));
    }
    let mut file = builder.prefix(".docrab-").tempfile_in(dir)?;
    file.write_all(bytes)?;
    // Close the handle now so large manuals don't need one open file per page.
    Ok(file.into_temp_path())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_cannot_serve_as_the_entry_page() {
        let root = tempfile::tempdir().unwrap();
        let index = root.path().join("index.md");
        std::fs::create_dir(&index).unwrap();
        let out = root.path().join("site");

        assert!(matches!(
            build(root.path(), &out),
            Err(BuildError::IndexNotFile(path)) if path == index
        ));
        assert!(!out.exists());
    }
}

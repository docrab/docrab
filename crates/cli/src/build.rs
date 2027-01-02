use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

#[derive(Debug)]
pub enum BuildError {
    IndexAccess { path: PathBuf, source: io::Error },
    IndexNotFile(PathBuf),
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
            Self::Output { path, source } => {
                write!(f, "cannot write '{}': {source}", path.display())
            }
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IndexAccess { source, .. } | Self::Output { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Build the entry page, publishing it only after rendering succeeds.
pub fn build(from: &Path, out: &Path) -> Result<(), BuildError> {
    let index = from.join("index.md");
    let index_error = |source| BuildError::IndexAccess {
        path: index.clone(),
        source,
    };
    if !index.metadata().map_err(index_error)?.is_file() {
        return Err(BuildError::IndexNotFile(index));
    }

    let source = fs::read_to_string(&index).map_err(index_error)?;
    let document = docrab_markdown::parse(&index, &source);
    let html = docrab_html::render(&document);

    // Stage every file before replacing any existing content. Publish the page last.
    let files =
        std::iter::once(("index.html", html.as_bytes())).chain(docrab_html::ASSETS.iter().copied());
    let mut staged = Vec::new();
    for (relative, bytes) in files {
        let path = out.join(relative);
        let file = stage(out, &path, bytes).map_err(|source| BuildError::Output {
            path: path.clone(),
            source,
        })?;
        staged.push((path, file));
    }
    for (path, file) in staged.into_iter().rev() {
        file.persist(&path).map_err(|error| BuildError::Output {
            path,
            source: error.error,
        })?;
    }
    Ok(())
}

fn stage(out: &Path, path: &Path, bytes: &[u8]) -> io::Result<tempfile::NamedTempFile> {
    let dir = path
        .parent()
        .expect("every output file has a parent directory");
    for parent in dir.ancestors().take_while(|parent| *parent != out) {
        if parent.is_symlink() {
            return Err(io::Error::other(format!(
                "'{}' is a symbolic link",
                parent.display()
            )));
        }
    }
    if path.is_dir() {
        return Err(io::ErrorKind::IsADirectory.into());
    }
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
    Ok(file)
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

use std::path::{Path, PathBuf};
use std::{fmt, io};

#[derive(Debug)]
pub enum BuildError {
    IndexAccess { path: PathBuf, source: io::Error },
    IndexNotFile(PathBuf),
    RenderingNotImplemented { from: PathBuf, out: PathBuf },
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
            Self::RenderingNotImplemented { from, out } => write!(
                f,
                "HTML rendering is not implemented yet (from '{}' to '{}')",
                from.display(),
                out.display()
            ),
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IndexAccess { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Check the entry page without changing the source or output directory.
pub fn build(from: &Path, out: &Path) -> Result<(), BuildError> {
    let index = from.join("index.md");
    let metadata = index.metadata().map_err(|source| BuildError::IndexAccess {
        path: index.clone(),
        source,
    })?;
    if !metadata.is_file() {
        return Err(BuildError::IndexNotFile(index));
    }

    Err(BuildError::RenderingNotImplemented {
        from: from.to_owned(),
        out: out.to_owned(),
    })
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

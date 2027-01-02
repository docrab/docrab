use std::path::PathBuf;

use clap::{Parser, Subcommand};
use docrab::{BuildError, build};

#[derive(Parser)]
#[command(name = "docrab", version, about = "Documentation evolved.")]
pub struct App {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build a static HTML site from Markdown.
    ///
    /// By default, read docs/ and write site/ relative to the current directory.
    Build {
        /// Directory containing the Markdown manual and its index.md
        #[arg(short, long, default_value = "docs/")]
        from: PathBuf,

        /// Directory for the generated HTML
        #[arg(short, long, default_value = "site/")]
        out: PathBuf,
    },
}

impl App {
    pub fn run(&self) -> Result<(), BuildError> {
        match &self.command {
            Commands::Build { from, out } => build(from, out),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        App::command().debug_assert();
    }

    #[test]
    fn build_uses_default_paths() {
        let app = App::try_parse_from(["docrab", "build"]).unwrap();
        let Commands::Build { from, out } = app.command;
        assert_eq!(from, PathBuf::from("docs"));
        assert_eq!(out, PathBuf::from("site"));
    }

    #[test]
    fn run_returns_the_builder_error_to_the_caller() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.md"), "# Manual").unwrap();
        let output = root.path().join("public");
        let app = App {
            command: Commands::Build {
                from: root.path().to_owned(),
                out: output.clone(),
            },
        };

        assert!(matches!(
            app.run(),
            Err(BuildError::RenderingNotImplemented { from, out })
                if from == root.path() && out == output
        ));
    }
}

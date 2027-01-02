use std::fs;

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use tempfile::tempdir;

#[test]
fn missing_subcommand_shows_help_on_stderr() {
    cargo_bin_cmd!("docrab")
        .assert()
        .code(2)
        .stdout("")
        .stderr(contains("Usage:"))
        .stderr(contains("build"));
}

#[test]
fn help_lists_build() {
    for arg in ["--help", "help"] {
        cargo_bin_cmd!("docrab")
            .arg(arg)
            .assert()
            .success()
            .stdout(contains("Documentation evolved."))
            .stdout(contains("build"))
            .stderr("");
    }
}

#[test]
fn build_help_describes_default_paths() {
    cargo_bin_cmd!("docrab")
        .args(["build", "--help"])
        .assert()
        .success()
        .stdout(contains("docs/"))
        .stdout(contains("site/"))
        .stdout(contains("relative to the current directory"))
        .stderr("");
}

#[test]
fn unknown_subcommand_is_a_usage_error() {
    let root = tempdir().unwrap();
    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("builld")
        .assert()
        .code(2)
        .stdout("")
        .stderr(contains("unrecognized subcommand"))
        .stderr(contains("builld"));

    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn missing_index_preserves_the_previous_site() {
    let root = tempdir().unwrap();
    let docs = root.path().join("docs");
    let site = root.path().join("site");
    fs::create_dir(&docs).unwrap();
    fs::create_dir(&site).unwrap();
    let previous = site.join("index.html");
    fs::write(&previous, "previous build").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("missing entry page 'docs/index.md'"));

    assert_eq!(fs::read_to_string(previous).unwrap(), "previous build");
    assert_eq!(fs::read_dir(site).unwrap().count(), 1);
    assert_eq!(fs::read_dir(docs).unwrap().count(), 0);
}

#[test]
fn valid_index_reports_unimplemented_rendering_without_writing_files() {
    let root = tempdir().unwrap();
    let index = root.path().join("docs/index.md");
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(&index, "# Manual").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("HTML rendering is not implemented"));

    assert_eq!(fs::read_to_string(index).unwrap(), "# Manual");
    assert!(!root.path().join("site").exists());
}

#[test]
fn build_passes_both_custom_paths_to_the_builder() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("manual")).unwrap();
    fs::write(root.path().join("manual/index.md"), "# Manual").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .args(["build", "--from", "manual", "--out", "public"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("HTML rendering is not implemented"))
        .stderr(contains("manual"))
        .stderr(contains("public"));

    assert!(!root.path().join("public").exists());
}

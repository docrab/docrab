use std::fs;
use std::path::Path;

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
fn build_renders_the_single_page_fixture_reproducibly() {
    let source = include_bytes!("fixtures/single-page/docs/index.md");
    let root = tempdir().unwrap();
    let index = root.path().join("docs/index.md");
    let page = root.path().join("site/index.html");
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(&index, source).unwrap();

    let build = || {
        cargo_bin_cmd!("docrab")
            .current_dir(root.path())
            .arg("build")
            .assert()
            .success()
            .stderr("");
        assert_eq!(fs::read(&index).unwrap(), source);
        fs::read(&page).unwrap()
    };

    let first = build();
    assert_eq!(first, build());
    let html = std::str::from_utf8(&first).unwrap();
    for expected in [
        "<meta charset=\"utf-8\">",
        "<title>Wind &amp; ice at t &lt; 0°C</title>",
        "<main>",
        "<h1>Wind &amp; ice at <code>t &lt; 0°C</code></h1>",
        "<p>Record the <em>wind speed</em> with each observation.</p>",
        "<h2>Code sample</h2>",
        "<pre><code>if t &lt; 0 &amp;&amp; wind &gt; 10 {",
        "</code></pre>",
        "</main>",
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
}

#[test]
fn build_passes_both_custom_paths_to_the_builder() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("manual")).unwrap();
    fs::write(root.path().join("manual/index.md"), "## Manual").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .args(["build", "--from", "manual", "--out", "public/pages"])
        .assert()
        .success()
        .stderr("");

    let output = root.path().join("public/pages");
    let html = fs::read_to_string(output.join("index.html")).unwrap();
    assert!(html.contains("<title>index</title>"));
    assert!(html.contains("<h2>Manual</h2>"));
    assert!(html.contains("href=\"assets/theme.css\""));
    assert!(output.join("assets/theme.css").is_file());
    assert!(!root.path().join("site").exists());
}

#[test]
fn build_publishes_the_offline_theme_without_the_gallery() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(root.path().join("docs/index.md"), "# Руководство").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .success();

    let assets = root.path().join("site/assets");
    let theme = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../theme");
    let check = |name: &str| {
        assert_eq!(
            fs::read(assets.join(name)).unwrap(),
            fs::read(theme.join(name)).unwrap(),
            "{name}"
        );
    };
    for name in [
        "theme.css",
        "fonts.css",
        "blocks.js",
        "fonts/inter-OFL.txt",
        "fonts/jetbrains-mono-OFL.txt",
    ] {
        check(name);
    }
    let fonts = fs::read_to_string(assets.join("fonts.css")).unwrap();
    for url in fonts.split("url(\"").skip(1) {
        check(url.split_once('"').unwrap().0);
    }
    for name in ["guide.css", "guide.js", "index.html", "docrab.jpg"] {
        assert!(!assets.join(name).exists());
    }
}

#[test]
fn a_blocked_font_directory_preserves_the_page_and_stylesheet() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(root.path().join("docs/index.md"), "# New page").unwrap();
    let site = root.path().join("site");
    let assets = site.join("assets");
    fs::create_dir_all(&assets).unwrap();
    fs::write(site.join("index.html"), "old page").unwrap();
    fs::write(assets.join("theme.css"), "old theme").unwrap();
    fs::write(assets.join("fonts"), "occupied").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stderr(contains("site/assets/fonts/"));

    assert_eq!(
        fs::read_to_string(site.join("index.html")).unwrap(),
        "old page"
    );
    assert_eq!(
        fs::read_to_string(assets.join("theme.css")).unwrap(),
        "old theme"
    );
    assert_eq!(fs::read_dir(assets).unwrap().count(), 2);
}

#[test]
fn invalid_utf8_preserves_the_previous_site() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(root.path().join("docs/index.md"), [0xff]).unwrap();
    fs::create_dir(root.path().join("site")).unwrap();
    let page = root.path().join("site/index.html");
    fs::write(&page, "previous build").unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("docs/index.md"));

    assert_eq!(fs::read_to_string(page).unwrap(), "previous build");
}

#[test]
fn failed_publication_reports_the_target_and_cleans_up() {
    let root = tempdir().unwrap();
    fs::create_dir(root.path().join("docs")).unwrap();
    fs::write(root.path().join("docs/index.md"), "# Manual").unwrap();
    let site = root.path().join("site");
    fs::create_dir_all(site.join("index.html")).unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("cannot write 'site/index.html'"));

    assert!(site.join("index.html").is_dir());
    assert_eq!(fs::read_dir(site).unwrap().count(), 1);
}

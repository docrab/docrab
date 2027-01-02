use std::fs;
use std::path::Path;

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use tempfile::{TempDir, tempdir};

fn field_notes() -> TempDir {
    let root = tempdir().unwrap();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/field-notes");
    fs::create_dir_all(root.path().join("docs/guides")).unwrap();
    for file in ["docs/index.md", "docs/guides/setup.md"] {
        fs::copy(example.join(file), root.path().join(file)).unwrap();
    }
    root
}

fn assert_field_notes_pages(home: &str, guide: &str) {
    assert!(home.contains("<title>Field notes</title>"));
    assert!(home.contains("<h1>Field notes</h1>"));
    assert!(home.contains(r#"<li><a href="guides/setup.html">Set up a notebook</a></li>"#));
    assert!(home.contains(r#"<p><a href="guides/setup.html">Set up a notebook</a></p>"#));
    assert!(guide.contains("<title>Set up a notebook</title>"));
    assert!(guide.contains("<h1>Set up a notebook</h1>"));
    assert!(guide.contains(r#"<li><a href="../index.html">Field notes</a></li>"#));
    assert!(guide.contains(r#"<p><a href="../index.html">Back to field notes</a></p>"#));
    assert!(
        guide.contains("<thead><tr><th>Date</th><th>Place</th><th>Observation</th></tr></thead>")
    );
    assert!(guide.contains("<td>North beach</td>"));
    assert!(guide.contains("href=\"../assets/theme.css\""));
    for html in [home, guide] {
        assert!(html.contains("<nav "));
        assert!(html.contains("<summary>Guides</summary>"));
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
    }
}

#[test]
fn field_notes_builds_offline_and_recovers_from_a_missing_page() {
    let root = field_notes();
    let dir = root.path();
    let site = dir.join("site");
    let build = || {
        cargo_bin_cmd!("docrab")
            .current_dir(dir)
            .arg("build")
            .assert()
    };
    let pages = || {
        ["index.html", "guides/setup.html"].map(|file| fs::read_to_string(site.join(file)).unwrap())
    };

    build().success().stderr("");
    let original = pages();
    let [home, guide] = &original;
    assert_field_notes_pages(home, guide);
    assert!(site.join("assets/theme.css").is_file());
    assert!(!site.join("guides/assets").exists());

    let setup = dir.join("docs/guides/setup.md");
    let moved = dir.join("docs/guides/moved.md");
    fs::rename(&setup, &moved).unwrap();
    build().code(1).stdout("").stderr(contains(
        "missing page 'guides/setup.md' linked from 'docs/index.md'",
    ));
    assert_eq!(pages(), original);
    assert!(!site.join("guides/moved.html").exists());
    for (path, bytes) in docrab_html::ASSETS {
        assert!(fs::read(site.join(path)).unwrap() == *bytes, "{path}");
    }

    fs::rename(&moved, &setup).unwrap();
    build().success().stderr("");
    assert_eq!(pages(), original);
}

#[test]
fn missing_or_outside_page_stops_the_first_build_before_any_output() {
    let root = field_notes();
    let dir = root.path();
    fs::write(dir.join("outside.md"), "# Outside").unwrap();
    let source = Path::new("docs/").join("guides").join("setup.md");
    for destination in [
        "./missing%20page.md?x=1#notes",
        "../../outside.md",
        "../../chapter:1.md",
    ] {
        let table = format!("| Page |\n| --- |\n| **[Notes]({destination})** |");
        fs::write(dir.join(&source), table).unwrap();
        cargo_bin_cmd!("docrab")
            .current_dir(dir)
            .arg("build")
            .assert()
            .code(1)
            .stdout("")
            .stderr(contains(source.display().to_string()))
            .stderr(contains(destination));
        assert!(!dir.join("site").exists());
    }
}

#[test]
fn only_links_to_published_markdown_pages_are_rewritten() {
    let root = tempdir().unwrap();
    let docs = root.path().join("manual");
    fs::create_dir_all(docs.join("guides/tools")).unwrap();
    fs::write(docs.join("index.md"), "[Notes](guides/setup.md#notes)").unwrap();
    fs::write(docs.join("guides/setup.md"), "# Setup").unwrap();
    fs::write(docs.join("guides/tools/50% #1.md"), "# Tools").unwrap();
    fs::write(
        docs.join("guides/tools/start.md"),
        concat!(
            "# [Start](./start.md)\n\n",
            "**[Setup](.././setup.md?x=1&y=2#notes)**\n\n",
            "| [Home](../../index.md) |\n| --- |\n| [Tools](50%25%20%231.md) |\n\n",
            "[Web](https://example.org/a.md) [Mail](mailto:team@example.md) [Here](#notes)\n",
            "[Root](/index.md) [Other](//example.org/a.md) [File](file.txt)\n\n",
            "![Image](../setup.md) `[Inline](../setup.md)`\n\n",
            "    [Indented](../setup.md)\n\n",
            "```markdown\n[Fenced](../setup.md)\n```",
        ),
    )
    .unwrap();
    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .args(["build", "--from", "manual", "--out", "public"])
        .assert()
        .success();

    let site = root.path().join("public");
    let home = fs::read_to_string(site.join("index.html")).unwrap();
    assert!(home.contains(r#"<a href="guides/setup.html#notes">Notes</a>"#));
    let page = fs::read_to_string(site.join("guides/tools/start.html")).unwrap();
    let article = page.split_once("<article").unwrap().1;
    for expected in [
        r#"<h1><a href="start.html">Start</a></h1>"#,
        r#"<strong><a href="../setup.html?x=1&amp;y=2#notes">Setup</a></strong>"#,
        r#"<th><a href="../../index.html">Home</a></th>"#,
        r#"<td><a href="50%25%20%231.html">Tools</a></td>"#,
        r#"<a href="https://example.org/a.md">Web</a>"#,
        r#"<a href="mailto:team@example.md">Mail</a>"#,
        r##"<a href="#notes">Here</a>"##,
        r#"<a href="/index.md">Root</a>"#,
        r#"<a href="//example.org/a.md">Other</a>"#,
        r#"<a href="file.txt">File</a>"#,
        "![Image](../setup.md) <code>[Inline](../setup.md)</code>",
        "<pre><code>[Indented](../setup.md)\n</code></pre>",
        "<pre><code>[Fenced](../setup.md)\n</code></pre>",
    ] {
        assert!(
            article.contains(expected),
            "missing {expected} in {article}"
        );
    }
}

#[test]
fn repeated_builds_keep_nested_paths_and_unrelated_files() {
    let root = tempdir().unwrap();
    let docs = root.path().join("manual");
    let site = root.path().join("public");
    let sources = [
        ("topics/tools/setup.md", "# Tools"),
        ("archive/setup.md", "# Archive"),
        ("topics/tools/index.md", "# Overview"),
        ("index.md", "# Home"),
        ("topics/tools/intro.md", "# Intro"),
    ];
    for (name, source) in sources {
        let path = docs.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    fs::write(docs.join("topics/ignored.txt"), [0xff]).unwrap();
    fs::write(root.path().join("outside.md"), "# Outside").unwrap();
    fs::create_dir_all(site.join("topics")).unwrap();
    fs::write(site.join("topics/keep.html"), "unrelated").unwrap();

    let build = || {
        cargo_bin_cmd!("docrab")
            .current_dir(root.path())
            .args(["build", "--from", "manual", "--out", "public"])
            .assert()
            .success();
        sources.map(|(name, source)| {
            assert_eq!(fs::read_to_string(docs.join(name)).unwrap(), source);
            fs::read_to_string(site.join(name).with_extension("html")).unwrap()
        })
    };
    let pages = build();
    assert_eq!(pages, build());
    let tools = &pages[0];
    assert!(tools.contains("<title>Tools</title>"));
    assert!(tools.contains("href=\"../../assets/theme.css\""));
    assert!(tools.contains("src=\"../../assets/blocks.js\""));
    assert!(tools.contains("href=\"../../archive/setup.html\">Archive</a>"));
    assert!(tools.contains("href=\"../../index.html\">Home</a>"));
    let menu = tools.split_once("</nav>").unwrap().0;
    let mut links = menu.split("<li><a ").skip(1);
    for label in ["Home", "Archive", "Overview", "Intro", "Tools"] {
        assert!(links.next().unwrap().contains(&format!(">{label}</a>")));
    }
    assert!(links.next().is_none());
    assert!(pages[1].contains("<title>Archive</title>"));
    assert!(pages[1].contains("href=\"../topics/tools/setup.html\">Tools</a>"));
    assert!(!site.join("outside.html").exists());
    assert!(!site.join("topics/ignored.html").exists());
    assert!(!site.join("topics/ignored.txt").exists());
    assert_eq!(
        fs::read_to_string(site.join("topics/keep.html")).unwrap(),
        "unrelated"
    );
}

#[test]
fn unreadable_nested_page_preserves_the_previous_site() {
    let root = tempdir().unwrap();
    fs::create_dir_all(root.path().join("docs/guides")).unwrap();
    fs::write(root.path().join("docs/index.md"), "# New").unwrap();
    fs::write(root.path().join("docs/guides/bad.md"), [0xff]).unwrap();
    fs::create_dir(root.path().join("site")).unwrap();
    let index = root.path().join("site/index.html");
    fs::write(&index, "old").unwrap();
    cargo_bin_cmd!("docrab")
        .current_dir(root.path())
        .arg("build")
        .assert()
        .code(1)
        .stderr(contains(
            Path::new("docs/")
                .join("guides")
                .join("bad.md")
                .display()
                .to_string(),
        ));
    assert_eq!(fs::read_to_string(index).unwrap(), "old");
    assert!(!root.path().join("site/assets").exists());
}

#[cfg(unix)]
fn link_to_outside(root: &Path, link: &str) {
    std::os::unix::fs::symlink(root.join("outside"), root.join(link)).unwrap();
}

#[cfg(windows)]
fn link_to_outside(root: &Path, link: &str) {
    // Directory junctions work without the Windows symlink creation privilege.
    let result = std::process::Command::new("cmd.exe")
        .current_dir(root)
        .args([
            "/d",
            "/c",
            "mklink",
            "/J",
            &link.replace('/', "\\"),
            "outside",
        ])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[cfg(any(unix, windows))]
#[test]
fn linked_sources_are_not_included() {
    let root = tempdir().unwrap();
    let dir = root.path();
    fs::create_dir(dir.join("docs")).unwrap();
    fs::create_dir(dir.join("outside")).unwrap();
    fs::write(dir.join("docs/index.md"), "# Home").unwrap();
    fs::write(dir.join("outside/index.md"), "# Outside").unwrap();
    link_to_outside(dir, "docs/linked");
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("outside/index.md"), dir.join("docs/other.md")).unwrap();

    cargo_bin_cmd!("docrab")
        .current_dir(dir)
        .arg("build")
        .assert()
        .success();
    assert!(!dir.join("site/linked").exists());
    assert!(!dir.join("site/other.html").exists());
    assert!(
        !fs::read_to_string(dir.join("site/index.html"))
            .unwrap()
            .contains("Outside")
    );

    cargo_bin_cmd!("docrab")
        .current_dir(dir)
        .args(["build", "--from", "docs/linked/"])
        .assert()
        .code(1);
}

#[cfg(any(unix, windows))]
#[test]
fn linked_output_directories_cannot_redirect_publication() {
    for link in ["site", "site/guides"] {
        let root = tempdir().unwrap();
        let dir = root.path();
        fs::create_dir_all(dir.join("docs/guides")).unwrap();
        fs::create_dir(dir.join("outside")).unwrap();
        fs::write(dir.join("docs/index.md"), "# Home").unwrap();
        fs::write(dir.join("docs/guides/setup.md"), "# Setup").unwrap();
        if link == "site/guides" {
            fs::create_dir(dir.join("site")).unwrap();
            fs::write(dir.join("site/index.html"), "previous").unwrap();
        }
        link_to_outside(dir, link);
        cargo_bin_cmd!("docrab")
            .current_dir(dir)
            .arg("build")
            .assert()
            .code(1);
        assert_eq!(fs::read_dir(dir.join("outside")).unwrap().count(), 0);
        if link == "site/guides" {
            assert_eq!(
                fs::read_to_string(dir.join("site/index.html")).unwrap(),
                "previous"
            );
        }
    }
}

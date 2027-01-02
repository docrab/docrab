use std::path::Path;

use docrab_html::{Navigation, render, render_at_depth};
use docrab_markdown::ast::{BlockKind, InlineKind};
use docrab_markdown::parse;

#[test]
fn links_escape_destinations_and_use_plain_labels_in_titles() {
    let doc = parse(
        "index.md",
        concat!(
            r#"# [*Wind* & `ice`](<sea "notes".md?x=1&y=2>)"#,
            "\n\n[Read [more](page.md)](other.md) [Unsafe](JaVaScRiPt:alert(1))",
        ),
    );
    let html = render(&doc);
    assert!(html.contains("<title>Wind &amp; ice</title>"));
    assert!(html.contains(concat!(
        r#"<h1><a href="sea &quot;notes&quot;.md?x=1&amp;y=2">"#,
        "<em>Wind</em> &amp; <code>ice</code></a></h1>",
    )));
    assert!(html.contains(r#"<p>[Read <a href="page.md">more</a>](other.md) Unsafe</p>"#));
}

#[test]
fn first_h1_supplies_plain_title_text_and_keeps_body_markup() {
    let doc = parse(
        "guide.md",
        "## Intro\n# *Чай* & **coffee** < `a & b`\n# Another\n\n</main><script> &",
    );
    let html = render(&doc);
    assert_eq!(
        html,
        concat!(
            "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n",
            "<title>Чай &amp; coffee &lt; a &amp; b</title>\n",
            "<link rel=\"stylesheet\" href=\"assets/fonts.css\">\n",
            "<link rel=\"stylesheet\" href=\"assets/theme.css\">\n",
            "<script defer src=\"assets/blocks.js\"></script>\n",
            "</head>\n<body class=\"dc-page\">\n<main>\n<article class=\"dc-prose\">\n",
            "<h2>Intro</h2>\n",
            "<h1><em>Чай</em> &amp; <strong>coffee</strong> &lt; <code>a &amp; b</code></h1>\n",
            "<h1>Another</h1>\n",
            "<p>&lt;/main&gt;&lt;script&gt; &amp;</p>\n",
            "</article>\n</main>\n</body>\n</html>\n",
        )
    );
}

#[test]
fn nested_pages_link_to_the_same_site_assets() {
    let doc = parse("docs/index.md", "# Setup");
    let html = render_at_depth(&doc, 1);
    for url in [
        "../assets/fonts.css",
        "../assets/theme.css",
        "../assets/blocks.js",
    ] {
        assert_eq!(html.matches(url).count(), 1);
    }
}

#[test]
fn navigation_nests_sections_and_escapes_titles_and_url_segments() {
    let home = parse("docs/index.md", "# *Start* & <go>");
    let setup = parse("docs/how-to/a & b/setup.md", "# Set up `tools`");
    let notes = parse("docs/how-to/a & b/50% #1.md", "No heading");
    let mut menu = Navigation::default();
    let index = Path::new("index.html");
    let guide = Path::new("how-to/a & b/setup.html");
    let other = Path::new("how-to/a & b/50% #1.html");
    menu.add(index, &home);
    assert_eq!(menu.render(index, &home), render(&home));
    menu.add(guide, &setup);
    menu.add(other, &notes);

    let root = menu.render(index, &home);
    assert!(root.contains("href=\"index.html\" aria-current=\"page\">Start &amp; &lt;go&gt;</a>"));
    assert!(root.contains(concat!(
        "<li><details open><summary>How to</summary>\n<ul>\n",
        "<li><details open><summary>A &amp; b</summary>\n<ul>\n",
        "<li><a href=\"how-to/a%20%26%20b/setup.html\">Set up tools</a></li>\n",
        "<li><a href=\"how-to/a%20%26%20b/50%25%20%231.html\">50% #1</a></li>",
    )));
    let nested = menu.render(guide, &setup);
    assert!(nested.contains("href=\"../../index.html\">Start &amp; &lt;go&gt;</a>"));
    assert!(nested.contains("href=\"setup.html\" aria-current=\"page\">Set up tools</a>"));
    assert!(nested.contains("href=\"50%25%20%231.html\">50% #1</a>"));
}

#[test]
fn missing_or_empty_h1_uses_the_escaped_file_stem() {
    for source in ["", "#   ", "## Heading", "```\n# Inside code\n```"] {
        let html = render(&parse("docs/A&B.guide.md", source));
        assert!(html.contains("<title>A&amp;B.guide</title>"), "{html}");
    }
}

#[test]
fn text_inserted_after_parsing_stays_literal_in_the_title_and_body() {
    let mut doc = parse("index.md", "# {{ product.name }}");
    let BlockKind::Heading { content, .. } = &mut doc.blocks[0].kind else {
        panic!("expected a heading");
    };
    content[0].kind = InlineKind::Text("*A* & <B>".into());

    let html = render(&doc);
    assert!(html.contains("<title>*A* &amp; &lt;B&gt;</title>"));
    assert!(html.contains("<h1>*A* &amp; &lt;B&gt;</h1>"));
}

#[test]
fn inline_and_block_code_escape_html_and_preserve_markdown() {
    let doc = parse(
        "index.md",
        "`<x> & *y*`\n\n    a < b && b > c\n\n~~~html\n</code>\n~~~",
    );
    let html = render(&doc);
    assert!(html.contains("<p><code>&lt;x&gt; &amp; *y*</code></p>"));
    assert!(html.contains("<pre><code>a &lt; b &amp;&amp; b &gt; c\n</code></pre>"));
    assert!(html.contains("<pre><code>&lt;/code&gt;\n</code></pre>"));
}

#[test]
fn field_notes_table_has_one_header_and_one_observation() {
    let source = include_str!("../../../examples/field-notes/docs/guides/setup.md");
    let html = render(&parse("docs/guides/setup.md", source));
    assert!(
        html.contains(concat!(
            "<div class=\"dc-table-wrap\"><table>\n",
            "<thead><tr><th>Date</th><th>Place</th><th>Observation</th></tr></thead>\n",
            "<tbody>\n",
            "<tr><td>12 May</td><td>North beach</td>",
            "<td>Two parallel rows of tiny footprints led to a burrow.</td></tr>\n",
            "</tbody>\n</table></div>",
        )),
        "{html}"
    );
}

#[test]
fn a_pipe_table_inside_a_fence_stays_literal() {
    let table = "| A | B |\n| --- | --- |\n| *one* | two |\n";
    let html = render(&parse("example.md", &format!("```markdown\n{table}```")));
    assert!(html.contains(&format!("<pre><code>{table}</code></pre>")));
    assert!(!html.contains("<table>"));
}

#[test]
fn table_cells_render_inline_markup_and_escape_html() {
    let source = "**Name** | Value\n--- | ---\n*one* | `<x>` & y\ntwo | a \\| b";
    let html = render(&parse("index.md", source));
    assert!(html.contains("<tr><th><strong>Name</strong></th><th>Value</th></tr>"));
    assert!(html.contains("<tr><td><em>one</em></td><td><code>&lt;x&gt;</code> &amp; y</td></tr>"));
    assert!(html.contains("<tr><td>two</td><td>a | b</td></tr>"));
}

#[test]
fn nested_emphasis_respects_code_escapes_and_word_boundaries() {
    let doc = parse(
        "index.md",
        r"__one _two_ `*three*`__ and ***four***.

a_b_c, \*literal\*, 2 * 3 and *unclosed `tick",
    );
    let html = render(&doc);
    assert!(
        html.contains(concat!(
            "<p><strong>one <em>two</em> <code>*three*</code></strong> ",
            "and <em><strong>four</strong></em>.</p>\n",
            "<p>a_b_c, *literal*, 2 * 3 and *unclosed `tick</p>"
        )),
        "{html}"
    );
}

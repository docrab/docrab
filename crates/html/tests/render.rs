use docrab_html::{render, render_at_depth};
use docrab_markdown::ast::{BlockKind, InlineKind};
use docrab_markdown::parse;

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

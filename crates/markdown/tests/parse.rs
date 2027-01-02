use std::path::Path;

use docrab_markdown::ast::{BlockKind, InlineKind};
use docrab_markdown::parse;

#[test]
fn links_keep_the_original_destination_and_formatted_label_spans() {
    let source = "См. [*Чай* и `]`](guides/чай(1).md#notes).";
    let doc = parse("docs/index.md", source);
    let BlockKind::Paragraph(content) = &doc.blocks[0].kind else {
        panic!("expected a paragraph");
    };
    let link = &content[1];
    let InlineKind::Link { label, destination } = &link.kind else {
        panic!("expected a link");
    };
    assert_eq!(&*link.span.path, Path::new("docs/index.md"));
    assert_eq!(
        &source[link.span.bytes.clone()],
        "[*Чай* и `]`](guides/чай(1).md#notes)"
    );
    assert_eq!(destination, "guides/чай(1).md#notes");
    assert!(matches!(label[0].kind, InlineKind::Emphasis(_)));
    assert_eq!(&source[label[0].span.bytes.clone()], "*Чай*");
    assert_eq!(label[2].kind, InlineKind::Code("]".into()));
}

#[test]
fn images_escaped_brackets_and_incomplete_links_stay_text() {
    for source in [
        "![*Photo*](photo.md)",
        r"\[Example](setup.md)",
        "[Example](setup.md",
        "[Example](unclosed(.md)",
        "[Example] (setup.md)",
    ] {
        let doc = parse("docs/index.md", source);
        let BlockKind::Paragraph(content) = &doc.blocks[0].kind else {
            panic!("expected a paragraph");
        };
        assert!(
            content
                .iter()
                .all(|node| matches!(node.kind, InlineKind::Text(_))),
            "{source}"
        );
    }
}

#[test]
fn nested_nodes_retain_the_original_path_and_byte_ranges() {
    let source = "\u{feff}# Чай & *чайник* ##\r\n\r\nПервая\r\n**вторая _строка_**\r\n";
    let doc = parse("docs/guide.md", source);
    assert_eq!(doc.blocks.len(), 2);

    let heading = &doc.blocks[0];
    assert_eq!(&source[heading.span.bytes.clone()], "# Чай & *чайник* ##");
    let BlockKind::Heading { level: 1, content } = &heading.kind else {
        panic!("expected an H1");
    };
    assert_eq!(&source[content[1].span.bytes.clone()], "*чайник*");

    let BlockKind::Paragraph(content) = &doc.blocks[1].kind else {
        panic!("expected a paragraph");
    };
    assert_eq!(content[0].kind, InlineKind::Text("Первая\n".into()));
    let InlineKind::Strong(inner) = &content[1].kind else {
        panic!("expected strong emphasis");
    };
    assert!(matches!(inner[1].kind, InlineKind::Emphasis(_)));
    assert_eq!(&*inner[1].span.path, Path::new("docs/guide.md"));
    assert_eq!(&source[inner[1].span.bytes.clone()], "_строка_");
}

#[test]
fn table_rows_and_cells_keep_source_ranges_and_stop_before_prose() {
    let table =
        "  | День | Место |\r\n  | --- | ----- |\r\n  | 12 мая | *Берег* |\r\n  | 13 мая ||";
    let source = format!("\u{feff}{table}\r\nNext paragraph");
    let doc = parse("notes.md", &source);
    assert_eq!(doc.blocks.len(), 2);
    assert_eq!(&source[doc.blocks[0].span.bytes.clone()], table);
    let BlockKind::Table { header, rows } = &doc.blocks[0].kind else {
        panic!("expected a table");
    };
    assert_eq!(header.kind.len(), 2);
    assert_eq!(&source[header.kind[0].span.bytes.clone()], "День");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        &source[rows[0].span.bytes.clone()],
        "  | 12 мая | *Берег* |"
    );
    let place = &rows[0].kind[1];
    assert_eq!(&*place.span.path, Path::new("notes.md"));
    assert_eq!(&source[place.kind[0].span.bytes.clone()], "*Берег*");
    assert!(rows[1].kind[1].kind.is_empty());
    assert!(matches!(doc.blocks[1].kind, BlockKind::Paragraph(_)));
}

#[test]
fn pipes_without_a_matching_delimiter_row_stay_in_the_paragraph() {
    for source in [
        "A | B\none | two",
        "| A | B |\n| --- |",
        "| A | B |\n| --- | --x |",
        "A \\| B\n| --- |",
    ] {
        let doc = parse("notes.md", source);
        assert_eq!(doc.blocks.len(), 1, "{source}");
        assert!(
            matches!(doc.blocks[0].kind, BlockKind::Paragraph(_)),
            "{source}"
        );
    }
}

#[test]
fn code_is_literal_in_all_three_forms_from_the_syntax_draft() {
    let source = concat!(
        "`` `{{ product.name }}` *literal* ``\n\n",
        "    {% note %}\n\n    {% endnote %}\n\n",
        "````markdown\n# Example\n```\n{% include \"guide.md\" %}\n````\n",
        "# Actual heading",
    );
    let doc = parse("index.md", source);
    assert_eq!(doc.blocks.len(), 4);
    let BlockKind::Paragraph(content) = &doc.blocks[0].kind else {
        panic!("expected a paragraph");
    };
    assert_eq!(content.len(), 1);
    assert_eq!(
        content[0].kind,
        InlineKind::Code("`{{ product.name }}` *literal*".into())
    );
    assert_eq!(
        doc.blocks[1].kind,
        BlockKind::CodeBlock {
            info: None,
            code: "{% note %}\n\n{% endnote %}\n".into(),
        }
    );
    assert_eq!(
        doc.blocks[2].kind,
        BlockKind::CodeBlock {
            info: Some("markdown".into()),
            code: "# Example\n```\n{% include \"guide.md\" %}\n".into(),
        }
    );
    assert!(matches!(
        doc.blocks[3].kind,
        BlockKind::Heading { level: 1, .. }
    ));
}

#[test]
fn an_unclosed_fence_consumes_the_rest_of_the_topic() {
    let doc = parse(
        "example.md",
        "Intro\n  ~~~rust\r\n    *example*\r\n```\n# text",
    );
    assert_eq!(doc.blocks.len(), 2);
    assert_eq!(
        doc.blocks[1].kind,
        BlockKind::CodeBlock {
            info: Some("rust".into()),
            code: "  *example*\n```\n# text\n".into(),
        }
    );
}

#[test]
fn only_valid_heading_markers_interrupt_a_paragraph() {
    let doc = parse(
        "guide.md",
        "#no space\n####### seven\n###### C# ###\nNext\n\nLast",
    );
    assert_eq!(doc.blocks.len(), 4);
    let BlockKind::Paragraph(content) = &doc.blocks[0].kind else {
        panic!("expected a paragraph");
    };
    assert_eq!(
        content[0].kind,
        InlineKind::Text("#no space\n####### seven".into())
    );
    let BlockKind::Heading { level: 6, content } = &doc.blocks[1].kind else {
        panic!("expected an H6");
    };
    assert_eq!(content[0].kind, InlineKind::Text("C#".into()));
}

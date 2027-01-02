//! Render a prepared document as an offline HTML page.

mod navigation;
mod theme;

pub use navigation::{Navigation, relative_page_url};
pub use theme::ASSETS;

use std::fmt::Write;

use docrab_markdown::ast::{Block, BlockKind, Document, Inline, InlineKind, TableRow};

/// Render a page in the site root with links to the shared [ASSETS].
pub fn render(document: &Document) -> String {
    render_at_depth(document, 0)
}

/// `depth` counts output directories below the site root, regardless of the source path.
pub fn render_at_depth(document: &Document, depth: usize) -> String {
    page(document, depth, None)
}

fn page(document: &Document, depth: usize, menu: Option<(&Navigation, &str)>) -> String {
    let mut html = String::from(concat!(
        "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n",
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>",
    ));
    escape(&mut html, &title(document));
    html.push_str("</title>\n");
    theme::write_head(&mut html, depth);
    html.push_str("</head>\n");
    if let Some((navigation, current)) = menu {
        html.push_str("<body class=\"dc-page dc-manual\">\n");
        html.push_str("<a class=\"dc-skip\" href=\"#content\">Skip to content</a>\n");
        navigation.write(&mut html, current);
        html.push_str("<main id=\"content\">\n");
    } else {
        html.push_str("<body class=\"dc-page\">\n<main>\n");
    }
    html.push_str("<article class=\"dc-prose\">\n");

    blocks(&mut html, &document.blocks);
    html.push_str("</article>\n</main>\n</body>\n</html>\n");
    html
}

fn blocks(html: &mut String, content: &[Block]) {
    for block in content {
        match &block.kind {
            BlockKind::Heading { level, content } => {
                write!(html, "<h{level}>").unwrap();
                inlines(html, content);
                writeln!(html, "</h{level}>").unwrap();
            }
            BlockKind::Paragraph(content) => {
                html.push_str("<p>");
                inlines(html, content);
                html.push_str("</p>\n");
            }
            BlockKind::Table { header, rows } => {
                html.push_str("<div class=\"dc-table-wrap\"><table>\n<thead>");
                table_row(html, header, "th");
                html.push_str("</thead>\n<tbody>\n");
                for row in rows {
                    table_row(html, row, "td");
                    html.push('\n');
                }
                html.push_str("</tbody>\n</table></div>\n");
            }
            BlockKind::CodeBlock { code, .. } => {
                html.push_str("<pre><code>");
                escape(html, code);
                html.push_str("</code></pre>\n");
            }
        }
    }
}

fn table_row(html: &mut String, row: &TableRow, tag: &str) {
    html.push_str("<tr>");
    for cell in &row.kind {
        write!(html, "<{tag}>").unwrap();
        inlines(html, &cell.kind);
        write!(html, "</{tag}>").unwrap();
    }
    html.push_str("</tr>");
}

fn title(document: &Document) -> String {
    let mut title = String::new();
    for block in &document.blocks {
        if let BlockKind::Heading { level: 1, content } = &block.kind {
            title_text(&mut title, content);
            break;
        }
    }
    if title.trim().is_empty() {
        document
            .path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    } else {
        title
    }
}

fn title_text(title: &mut String, content: &[Inline]) {
    for node in content {
        match &node.kind {
            InlineKind::Text(text) | InlineKind::Code(text) => title.push_str(text),
            InlineKind::Emphasis(children)
            | InlineKind::Strong(children)
            | InlineKind::Link {
                label: children, ..
            } => {
                title_text(title, children);
            }
        }
    }
}

fn inlines(html: &mut String, content: &[Inline]) {
    for node in content {
        match &node.kind {
            InlineKind::Text(text) => escape(html, text),
            InlineKind::Code(code) => {
                html.push_str("<code>");
                escape(html, code);
                html.push_str("</code>");
            }
            InlineKind::Emphasis(children) => {
                html.push_str("<em>");
                inlines(html, children);
                html.push_str("</em>");
            }
            InlineKind::Strong(children) => {
                html.push_str("<strong>");
                inlines(html, children);
                html.push_str("</strong>");
            }
            InlineKind::Link { label, destination } => {
                if safe_href(destination) {
                    html.push_str("<a href=\"");
                    escape_html(html, destination, true);
                    html.push_str("\">");
                    inlines(html, label);
                    html.push_str("</a>");
                } else {
                    inlines(html, label);
                }
            }
        }
    }
}

fn safe_href(destination: &str) -> bool {
    let first = destination.split(['/', '?', '#']).next().unwrap();
    let Some((scheme, _)) = first.split_once(':') else {
        return true;
    };
    matches!(
        scheme.to_ascii_lowercase().as_str(),
        "http" | "https" | "mailto" | "ftp" | "tel"
    )
}

fn escape(html: &mut String, text: &str) {
    escape_html(html, text, false);
}

fn escape_html(html: &mut String, text: &str, attribute: bool) {
    for c in text.chars() {
        match c {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' if attribute => html.push_str("&quot;"),
            _ => html.push(c),
        }
    }
}

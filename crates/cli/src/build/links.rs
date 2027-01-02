use std::collections::HashMap;
use std::path::{Path, PathBuf};

use docrab_markdown::ast::{BlockKind, Inline, InlineKind};
use percent_encoding::percent_decode_str;

use super::Page;

pub(super) fn rewrite(root: &Path, pages: &mut [Page]) {
    let outputs = pages
        .iter()
        .map(|page| {
            let source = page.document.path.strip_prefix(root).unwrap();
            (source.to_owned(), page.output.clone())
        })
        .collect();

    for page in pages {
        let links = Links {
            root,
            outputs: &outputs,
            current: &page.output,
        };
        for block in &mut page.document.blocks {
            match &mut block.kind {
                BlockKind::Heading { content, .. } | BlockKind::Paragraph(content) => {
                    links.inlines(content);
                }
                BlockKind::Table { header, rows } => {
                    for row in std::iter::once(header).chain(rows) {
                        for cell in &mut row.kind {
                            links.inlines(&mut cell.kind);
                        }
                    }
                }
                BlockKind::CodeBlock { .. } => {}
            }
        }
    }
}

struct Links<'a> {
    root: &'a Path,
    outputs: &'a HashMap<PathBuf, PathBuf>,
    current: &'a Path,
}

impl Links<'_> {
    fn inlines(&self, content: &mut [Inline]) {
        for node in content {
            match &mut node.kind {
                InlineKind::Link { destination, .. } => {
                    if let Some(url) = self.resolve(&node.span.path, destination) {
                        *destination = url;
                    }
                }
                InlineKind::Emphasis(children) | InlineKind::Strong(children) => {
                    self.inlines(children);
                }
                InlineKind::Text(_) | InlineKind::Code(_) => {}
            }
        }
    }

    fn resolve(&self, source: &Path, destination: &str) -> Option<String> {
        let (path, suffix) =
            destination.split_at(destination.find(['?', '#']).unwrap_or(destination.len()));
        if !path.ends_with(".md") || path.starts_with('/') || path.contains(':') {
            return None;
        }

        // Resolve URL segments from the original source without consulting the filesystem.
        let mut target = source.strip_prefix(self.root).ok()?.parent()?.to_owned();
        for part in path.split('/') {
            let decoded = percent_decode_str(part).decode_utf8().ok()?;
            match decoded.as_ref() {
                "" | "." => {}
                ".." => {
                    if !target.pop() {
                        return None;
                    }
                }
                name if name.contains(['/', '\\', ':']) => return None,
                name => target.push(name),
            }
        }
        let output = self.outputs.get(&target)?;
        let mut url = docrab_html::relative_page_url(self.current, output);
        url.push_str(suffix);
        Some(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_output_directories_can_differ() {
        let outputs = HashMap::from([("topics/start.md".into(), "guide/intro.html".into())]);
        let links = Links {
            root: Path::new("docs"),
            outputs: &outputs,
            current: Path::new("guide/tools/setup.html"),
        };
        let source = Path::new("docs/topics/deep/note.md");
        assert_eq!(
            links.resolve(source, "../start.md#notes").as_deref(),
            Some("../intro.html#notes")
        );
        assert_eq!(links.resolve(source, "start.md"), None);
        assert_eq!(links.resolve(source, "../../../topics/start.md"), None);
    }
}

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use docrab_markdown::ast::{BlockKind, Inline, InlineKind};
use percent_encoding::percent_decode_str;

use super::{BuildError, Page};

pub(super) fn rewrite(root: &Path, pages: &mut [Page]) -> Result<(), BuildError> {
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
                    links.inlines(content)?;
                }
                BlockKind::Table { header, rows } => {
                    for row in std::iter::once(header).chain(rows) {
                        for cell in &mut row.kind {
                            links.inlines(&mut cell.kind)?;
                        }
                    }
                }
                BlockKind::CodeBlock { .. } => {}
            }
        }
    }
    Ok(())
}

struct Links<'a> {
    root: &'a Path,
    outputs: &'a HashMap<PathBuf, PathBuf>,
    current: &'a Path,
}

impl Links<'_> {
    fn inlines(&self, content: &mut [Inline]) -> Result<(), BuildError> {
        for node in content {
            match &mut node.kind {
                InlineKind::Link { destination, .. } => {
                    self.rewrite_link(&node.span.path, destination)?;
                }
                InlineKind::Emphasis(children) | InlineKind::Strong(children) => {
                    self.inlines(children)?;
                }
                InlineKind::Text(_) | InlineKind::Code(_) => {}
            }
        }
        Ok(())
    }

    fn rewrite_link(&self, source: &Path, destination: &mut String) -> Result<(), BuildError> {
        let (path, suffix) =
            destination.split_at(destination.find(['?', '#']).unwrap_or(destination.len()));
        let first_segment = path.split('/').next().unwrap_or_default();
        if !path.ends_with(".md") || first_segment.is_empty() || first_segment.contains(':') {
            return Ok(());
        }

        let output = self
            .output_for(source, path)
            .ok_or_else(|| BuildError::MissingPage {
                path: source.to_owned(),
                destination: destination.clone(),
            })?;
        let mut url = docrab_html::relative_page_url(self.current, output);
        url.push_str(suffix);
        *destination = url;
        Ok(())
    }

    fn output_for(&self, source: &Path, path: &str) -> Option<&Path> {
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
        self.outputs.get(&target).map(PathBuf::as_path)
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
        let mut destination = "../start.md#notes".to_owned();
        links.rewrite_link(source, &mut destination).unwrap();
        assert_eq!(destination, "../intro.html#notes");
        assert_eq!(links.output_for(source, "start.md"), None);
        assert_eq!(links.output_for(source, "../../../topics/start.md"), None);
    }
}

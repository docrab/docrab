use std::ops::Range;

use crate::Parser;
use crate::ast::{Block, BlockKind};

struct Line<'a> {
    start: usize,
    text: &'a str,
}

impl Line<'_> {
    fn end(&self) -> usize {
        self.start + self.text.len()
    }

    fn kind(&self) -> LineKind<'_> {
        if self.text.trim().is_empty() {
            return LineKind::Blank;
        }
        let text = self.text.trim_start_matches(' ');
        let indent = self.text.len() - text.len();
        if indent >= 4 {
            return LineKind::Indented(&self.text[4..]);
        }
        if let Some(code) = text.strip_prefix('\t') {
            return LineKind::Indented(code);
        }

        let rest = text.trim_start_matches('#');
        let level = text.len() - rest.len();
        if (1..=6).contains(&level) && (rest.is_empty() || rest.starts_with([' ', '\t'])) {
            // A closing sequence of hashes needs a space before it.
            let trimmed = rest.trim_end();
            let without_hashes = trimmed.trim_end_matches('#');
            let content = if without_hashes.ends_with([' ', '\t']) {
                without_hashes
            } else {
                trimmed
            };
            let start = self.end() - rest.trim_start().len();
            return LineKind::Heading {
                level: level as u8,
                content: start..start + content.trim().len(),
            };
        }

        let marker = text.as_bytes()[0] as char;
        if matches!(marker, '`' | '~') {
            let rest = text.trim_start_matches(marker);
            let width = text.len() - rest.len();
            if width >= 3 && (marker != '`' || !rest.contains('`')) {
                return LineKind::Fence(Fence {
                    marker,
                    width,
                    indent,
                    info: rest.trim(),
                });
            }
        }
        LineKind::Text
    }
}

enum LineKind<'a> {
    Blank,
    Heading { level: u8, content: Range<usize> },
    Fence(Fence<'a>),
    Indented(&'a str),
    Text,
}

struct Fence<'a> {
    marker: char,
    width: usize,
    indent: usize,
    info: &'a str,
}

impl Fence<'_> {
    fn closes(&self, line: &str) -> bool {
        let text = line.trim_start_matches(' ');
        let rest = text.trim_start_matches(self.marker);
        line.len() - text.len() <= 3
            && text.len() - rest.len() >= self.width
            && rest.trim().is_empty()
    }

    fn content<'a>(&self, line: &'a str) -> &'a str {
        let spaces = line.len() - line.trim_start_matches(' ').len();
        &line[spaces.min(self.indent)..]
    }
}

impl Parser<'_> {
    pub(super) fn blocks(&self) -> Vec<Block> {
        // Keep offsets in the original source even with a BOM or CRLF line endings.
        let source = self.source.strip_prefix('\u{feff}').unwrap_or(self.source);
        let mut offset = self.source.len() - source.len();
        let mut lines = source
            .split_inclusive('\n')
            .map(|raw| {
                let start = offset;
                offset += raw.len();
                Line {
                    start,
                    text: raw.trim_end_matches(['\r', '\n']),
                }
            })
            .peekable();

        let mut blocks = Vec::new();
        while let Some(line) = lines.next() {
            let mut range = line.start..line.end();
            let kind = match line.kind() {
                LineKind::Blank => continue,
                LineKind::Heading { level, content } => BlockKind::Heading {
                    level,
                    content: self.inlines(content),
                },
                LineKind::Text => {
                    // Indentation alone cannot interrupt an existing paragraph.
                    while let Some(next) = lines.next_if(|next| {
                        matches!(next.kind(), LineKind::Text | LineKind::Indented(_))
                    }) {
                        range.end = next.end();
                    }
                    BlockKind::Paragraph(self.inlines(range.clone()))
                }
                LineKind::Fence(fence) => {
                    let mut code = String::new();
                    for next in lines.by_ref() {
                        range.end = next.end();
                        if fence.closes(next.text) {
                            break;
                        }
                        code.push_str(fence.content(next.text));
                        code.push('\n');
                    }
                    let info = (!fence.info.is_empty()).then(|| fence.info.to_owned());
                    BlockKind::CodeBlock { info, code }
                }
                LineKind::Indented(first) => {
                    let mut code = first.to_owned();
                    code.push('\n');
                    let mut blanks = 0;
                    while let Some(next) = lines.peek() {
                        match next.kind() {
                            LineKind::Blank => blanks += 1,
                            LineKind::Indented(text) => {
                                code.extend(std::iter::repeat_n('\n', blanks));
                                blanks = 0;
                                code.push_str(text);
                                code.push('\n');
                                range.end = next.end();
                            }
                            _ => break,
                        }
                        lines.next();
                    }
                    BlockKind::CodeBlock { info: None, code }
                }
            };
            blocks.push(self.node(range, kind));
        }
        blocks
    }
}

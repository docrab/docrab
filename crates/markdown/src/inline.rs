use std::ops::Range;

use crate::Parser;
use crate::ast::{Inline, InlineKind};

impl Parser<'_> {
    pub(super) fn inlines(&self, range: Range<usize>) -> Vec<Inline> {
        let mut nodes = Vec::new();
        // Openers are literal text nodes until a matching closer is found.
        let mut openers = Vec::new();
        let mut pos = range.start;
        while pos < range.end {
            let rest = &self.source[pos..range.end];
            let Some(offset) = rest.find(['`', '*', '_', '\\']) else {
                nodes.push(self.text(pos..range.end));
                break;
            };
            if offset > 0 {
                nodes.push(self.text(pos..pos + offset));
                pos += offset;
            }
            let rest = &self.source[pos..range.end];
            let marker = rest.as_bytes()[0] as char;
            if marker == '\\' {
                if rest.as_bytes().get(1).is_some_and(u8::is_ascii_punctuation) {
                    nodes.push(self.node(pos..pos + 2, InlineKind::Text(rest[1..2].to_owned())));
                    pos += 2;
                } else {
                    nodes.push(self.text(pos..pos + 1));
                    pos += 1;
                }
                continue;
            }

            let end = range.end - rest.trim_start_matches(marker).len();
            if marker == '`' {
                if let Some(code) = code_span(&self.source[end..range.end], end - pos) {
                    let close = end + code.len() + (end - pos);
                    nodes.push(self.node(pos..close, InlineKind::Code(normalize_code(code))));
                    pos = close;
                } else {
                    nodes.push(self.text(pos..end));
                    pos = end;
                }
                continue;
            }

            let before = self.source[range.start..pos].chars().next_back();
            let after = self.source[end..range.end].chars().next();
            let can_open = flanking(after, before);
            let can_close = flanking(before, after);
            let mut run = pos..end;
            if can_close && (marker == '*' || !can_open || punctuation(after)) {
                self.close_emphasis(&mut nodes, &mut openers, &mut run);
            }
            if !run.is_empty() {
                // Bound nesting even for pathological runs of emphasis markers.
                if can_open
                    && (marker == '*' || !can_close || punctuation(before))
                    && openers.len() < 64
                    && run.len() <= 3
                {
                    openers.push(nodes.len());
                }
                nodes.push(self.text(run));
            }
            pos = end;
        }
        nodes
    }

    fn text(&self, range: Range<usize>) -> Inline {
        let text = self.source[range.clone()].replace("\r\n", "\n");
        self.node(range, InlineKind::Text(text))
    }

    fn close_emphasis(
        &self,
        nodes: &mut Vec<Inline>,
        openers: &mut Vec<usize>,
        run: &mut Range<usize>,
    ) {
        let marker = self.source.as_bytes()[run.start];
        while run.start < run.end {
            let Some(position) = openers
                .iter()
                .rposition(|&i| self.source.as_bytes()[nodes[i].span.bytes.start] == marker)
            else {
                break;
            };
            let index = openers[position];
            let opening = nodes[index].span.bytes.clone();
            let width = opening.len().min(run.len()).min(2);
            let start = opening.end - width;
            let children = nodes.split_off(index + 1);
            // Unpaired delimiters inside the match remain literal children.
            openers.truncate(position);
            if start == opening.start {
                nodes.pop();
            } else {
                nodes[index] = self.text(opening.start..start);
                openers.push(index);
            }
            let kind = if width == 2 {
                InlineKind::Strong(children)
            } else {
                InlineKind::Emphasis(children)
            };
            run.start += width;
            nodes.push(self.node(start..run.start, kind));
        }
    }
}

fn punctuation(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_punctuation())
}

fn flanking(inside: Option<char>, outside: Option<char>) -> bool {
    !inside.is_none_or(char::is_whitespace)
        && (!punctuation(inside) || outside.is_none_or(char::is_whitespace) || punctuation(outside))
}

/// Only a run of exactly the opening width can end a code span.
fn code_span(mut rest: &str, width: usize) -> Option<&str> {
    let source = rest;
    while let Some(offset) = rest.find('`') {
        let ticks = &rest[offset..];
        rest = ticks.trim_start_matches('`');
        if ticks.len() - rest.len() == width {
            return Some(&source[..source.len() - ticks.len()]);
        }
    }
    None
}

fn normalize_code(code: &str) -> String {
    let code = code.replace("\r\n", "\n").replace('\n', " ");
    if code.starts_with(' ') && code.ends_with(' ') && !code.trim_matches(' ').is_empty() {
        code[1..code.len() - 1].to_owned()
    } else {
        code
    }
}

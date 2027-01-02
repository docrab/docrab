use std::ops::Range;

use crate::Parser;
use crate::ast::{Inline, InlineKind};

// Bound nesting even for pathological runs of delimiters.
const MAX_OPENERS: usize = 64;

impl Parser<'_> {
    pub(super) fn inlines(&self, range: Range<usize>) -> Vec<Inline> {
        let mut nodes = Vec::new();
        // Openers are literal text nodes until a matching closer is found.
        let mut openers = Vec::new();
        let mut pos = range.start;
        while pos < range.end {
            let rest = &self.source[pos..range.end];
            let Some(offset) = rest.find(['`', '*', '_', '\\', '[', ']', '!']) else {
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

            if matches!(marker, '[' | '!') {
                let image = rest.starts_with("![");
                if (marker == '[' || image) && openers.len() < MAX_OPENERS {
                    openers.push(nodes.len());
                }
                let end = pos + if image { 2 } else { 1 };
                nodes.push(self.text(pos..end));
                pos = end;
                continue;
            }
            if marker == ']' {
                if let Some(end) = self.close_link(&mut nodes, &mut openers, pos..range.end) {
                    pos = end;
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
                if can_open
                    && (marker == '*' || !can_close || punctuation(before))
                    && openers.len() < MAX_OPENERS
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

    fn close_link(
        &self,
        nodes: &mut Vec<Inline>,
        openers: &mut Vec<usize>,
        rest: Range<usize>,
    ) -> Option<usize> {
        let marker = |i: usize| self.source.as_bytes()[nodes[i].span.bytes.start];
        let position = openers
            .iter()
            .rposition(|&i| matches!(marker(i), b'[' | b'!'))?;
        let index = openers.remove(position);
        let (destination, width) = link_destination(&self.source[rest.clone()])?;
        let start = nodes[index].span.bytes.start;
        let end = rest.start + width;
        openers.truncate(position);
        let link = if marker(index) == b'!' {
            // Images stay literal until the builder supports image assets.
            self.text(start..end)
        } else {
            // An inline link cannot contain another link.
            openers.retain(|&i| marker(i) != b'[');
            let label = nodes.split_off(index + 1);
            self.node(
                start..end,
                InlineKind::Link {
                    label,
                    destination: destination.to_owned(),
                },
            )
        };
        nodes.truncate(index);
        nodes.push(link);
        Some(end)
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

/// Read a destination after the label, including balanced parentheses in URLs.
fn link_destination(rest: &str) -> Option<(&str, usize)> {
    let tail = rest.strip_prefix("](")?.trim_start_matches([' ', '\t']);
    let (destination, after) = if let Some(angle) = tail.strip_prefix('<') {
        let (url, after) = angle.split_once('>')?;
        if url.contains(['<', '\r', '\n']) {
            return None;
        }
        (url, after)
    } else {
        let mut depth = 0;
        let end = tail.find(|c: char| match c {
            '(' => {
                depth += 1;
                false
            }
            ')' if depth > 0 => {
                depth -= 1;
                false
            }
            ')' => true,
            _ => c.is_ascii_whitespace(),
        })?;
        if depth != 0 {
            return None;
        }
        tail.split_at(end)
    };
    let remaining = after.trim_start_matches([' ', '\t']).strip_prefix(')')?;
    Some((destination, rest.len() - remaining.len()))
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

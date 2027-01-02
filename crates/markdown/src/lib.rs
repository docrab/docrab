//! Parse a Markdown topic without reading files or resolving references.

pub mod ast;
mod block;
mod inline;

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use ast::{Document, Node, Span};

/// The path identifies the original topic in diagnostics and reused content.
pub fn parse(path: impl AsRef<Path>, source: &str) -> Document {
    let parser = Parser {
        path: Arc::from(path.as_ref()),
        source,
    };
    Document {
        blocks: parser.blocks(),
        path: parser.path,
    }
}

struct Parser<'a> {
    path: Arc<Path>,
    source: &'a str,
}

impl Parser<'_> {
    fn node<T>(&self, bytes: Range<usize>, kind: T) -> Node<T> {
        Node {
            span: Span {
                path: self.path.clone(),
                bytes,
            },
            kind,
        }
    }
}

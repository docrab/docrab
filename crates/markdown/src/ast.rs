//! Owned nodes can be transformed or inserted into another topic before rendering.

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub path: Arc<Path>,
    pub blocks: Vec<Block>,
}

/// Half-open UTF-8 byte range in the original file, including Markdown delimiters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub path: Arc<Path>,
    pub bytes: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node<T> {
    pub span: Span,
    pub kind: T,
}

pub type Block = Node<BlockKind>;
pub type Inline = Node<InlineKind>;
pub type TableRow = Node<Vec<TableCell>>;
pub type TableCell = Node<Vec<Inline>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Heading {
        level: u8,
        content: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    Table {
        header: TableRow,
        rows: Vec<TableRow>,
    },
    CodeBlock {
        info: Option<String>,
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineKind {
    Text(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Code(String),
    Link {
        label: Vec<Inline>,
        destination: String,
    },
}

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::path::Path;

use docrab_markdown::ast::Document;

use crate::{escape, page, title};

/// Pages retain their input order within each section. Subdirectories follow by name.
#[derive(Default)]
pub struct Navigation {
    pages: Vec<Link>,
    sections: BTreeMap<OsString, Navigation>,
}

struct Link {
    url: String,
    title: String,
}

impl Navigation {
    /// Add a page using its output path relative to the site root.
    pub fn add(&mut self, output: &Path, document: &Document) {
        let mut section = self;
        if let Some(directory) = output.parent() {
            for name in directory {
                section = section.sections.entry(name.to_owned()).or_default();
            }
        }
        section.pages.push(Link {
            url: page_url(output),
            title: title(document),
        });
    }

    /// Render a page registered with [Self::add]. Single-page manuals need no menu.
    pub fn render(&self, output: &Path, document: &Document) -> String {
        let current = page_url(output);
        let depth = current.matches('/').count();
        let menu =
            (self.pages.len() > 1 || !self.sections.is_empty()).then_some((self, current.as_str()));
        page(document, depth, menu)
    }

    pub(super) fn write(&self, html: &mut String, current: &str) {
        html.push_str("<nav class=\"dc-nav\" aria-label=\"Contents\">\n");
        html.push_str("<details open><summary>Contents</summary>\n");
        self.write_list(html, current);
        html.push_str("</details>\n</nav>\n");
    }

    fn write_list(&self, html: &mut String, current: &str) {
        html.push_str("<ul>\n");
        for link in &self.pages {
            html.push_str("<li><a href=\"");
            relative_url(html, current, &link.url);
            html.push('"');
            if link.url == current {
                html.push_str(" aria-current=\"page\"");
            }
            html.push('>');
            escape(html, &link.title);
            html.push_str("</a></li>\n");
        }
        for (name, section) in &self.sections {
            html.push_str("<li><details open><summary>");
            escape(html, &section_title(name));
            html.push_str("</summary>\n");
            section.write_list(html, current);
            html.push_str("</details></li>\n");
        }
        html.push_str("</ul>\n");
    }
}

fn section_title(name: &OsStr) -> String {
    let name = name.to_string_lossy();
    let label = name.replace(['-', '_'], " ");
    let mut chars = label.trim().chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => name.into_owned(),
    }
}

// Encode file names as URL segments so even '#' and '%' are literal on disk.
fn page_url(path: &Path) -> String {
    let mut url = String::new();
    for part in path {
        if !url.is_empty() {
            url.push('/');
        }
        for &byte in part.as_encoded_bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                url.push(byte as char);
            } else {
                write!(url, "%{byte:02X}").unwrap();
            }
        }
    }
    url
}

/// Link two output files by their paths relative to the site root.
pub fn relative_page_url(from: &Path, to: &Path) -> String {
    let mut url = String::new();
    relative_url(&mut url, &page_url(from), &page_url(to));
    url
}

fn relative_url(html: &mut String, mut from: &str, mut to: &str) {
    while let (Some((a, rest_from)), Some((b, rest_to))) =
        (from.split_once('/'), to.split_once('/'))
        && a == b
    {
        from = rest_from;
        to = rest_to;
    }
    for _ in from.matches('/') {
        html.push_str("../");
    }
    html.push_str(to);
}

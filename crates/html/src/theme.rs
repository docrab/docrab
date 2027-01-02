//! The manual uses the theme's runtime files. The component gallery stays in theme/.

use std::fmt::Write;

macro_rules! asset {
    ($name:literal) => {
        (
            concat!("assets/", $name),
            include_bytes!(concat!("../../../theme/", $name)),
        )
    };
}

/// Site-relative paths and contents to publish once for the whole manual.
pub const ASSETS: &[(&str, &[u8])] = &[
    asset!("fonts.css"),
    asset!("theme.css"),
    asset!("blocks.js"),
    asset!("fonts/inter-latin-wght-normal.woff2"),
    asset!("fonts/inter-cyrillic-wght-normal.woff2"),
    asset!("fonts/inter-OFL.txt"),
    asset!("fonts/jetbrains-mono-latin-wght-normal.woff2"),
    asset!("fonts/jetbrains-mono-cyrillic-wght-normal.woff2"),
    asset!("fonts/jetbrains-mono-OFL.txt"),
];

pub(super) fn write_head(html: &mut String, depth: usize) {
    let root = "../".repeat(depth);
    for css in ["fonts.css", "theme.css"] {
        writeln!(html, r#"<link rel="stylesheet" href="{root}assets/{css}">"#).unwrap();
    }
    writeln!(
        html,
        r#"<script defer src="{root}assets/blocks.js"></script>"#
    )
    .unwrap();
}

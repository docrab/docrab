# Docrab theme starter

Open [index.html](index.html) directly. Preview and Markdown switch between hand-authored HTML and its proposed Docrab source. The guide illustrates all 13 planned declarations. The Rust renderer uses the same theme for the Markdown it currently supports. No build, server, CDN or package manager is required to view the guide.

## What to ship with a manual

| File | Role |
| --- | --- |
| [theme.css](theme.css) | Base typography, design tokens and block styles. Works with local system fonts. |
| [blocks.js](blocks.js) | Optional keyboard tabs, links into hidden panels and printing support. |
| [fonts.css](fonts.css) and [fonts](fonts/) | Optional local Inter and JetBrains Mono fonts. Keep both OFL licenses. The provided subsets cover Latin and Cyrillic. |
| [guide.css](guide.css), [guide.js](guide.js), [index.html](index.html) and the avatar | The example gallery and its controls. Leave them out of a generated manual. |

Use `<body class="dc-page">` around a site and `<article class="dc-prose">` around its Markdown body. Load the optional fonts first, followed by the theme and then project overrides. Load `blocks.js` once with `defer`. Set `data-theme="dark"` on the HTML root for the dark palette. The gallery demonstrates a switch. Plain pages default to light.

## Output contract

| Declarations | HTML emitted by the renderer |
| --- | --- |
| `note`, `tip`, `warning`, `danger` | An `aside.dc-callout` with `data-kind` matching the declaration. Keep the localized kind visible even when the author supplied a title. The icon is decorative. |
| `tabs`, `tab` | A `div.dc-tabs` with a localized `data-label`. Give each direct `section.dc-panel` child a stable ID and a visible heading with `data-tab-title`. |
| `details` | Native `details.dc-details` with a `summary` and `div.dc-details__body`. |
| `requirement`, `constraint`, `acceptance` | A `section.dc-requirement` with a single stable fragment ID, a linked key in the heading, a statement and a description list containing constraints and ordered checks. |
| `include`, `snippet`, `when` | Expand and select content before rendering. Style the resulting nodes. Keep source locations in document metadata. |

A warning can use the following markup.

```html
<aside class="dc-callout" data-kind="warning" aria-label="Warning">
  <div class="dc-callout__title">Warning</div>
  <p>Update incoming links before moving a page.</p>
</aside>
```

With scripting disabled, all tab panels are visible with their headings. When enhanced, the tab bar supports Left, Right, Home and End. The disclosure still uses native HTML. Deep links should reveal a hidden panel. Keep IDs unique and independent of translations and theme choice.

## Customize a book

Change semantic tokens in a separate stylesheet. The final layer wins for ordinary declarations. Check both palettes and keep the high-contrast accent for small text.

```css
@layer dc.user {
  :root {
    --dc-radius: 6px;
    --dc-measure: 46rem;
    --dc-ember: #b24913;
    --dc-link: #873508;
  }
  :root[data-theme="dark"] {
    --dc-ember: #ff955d;
    --dc-link: #ffb789;
  }
}
```

## Integrate with Rust

The [HTML crate](../crates/html/src/theme.rs) embeds the runtime files with `include_bytes!`. The [builder](../crates/cli/src/build.rs) publishes them once under `assets/` in the output directory. Add any new runtime files to `ASSETS` and keep font URLs relative to `fonts.css`.

The renderer computes asset URLs from the depth of the output page. For example, `site/guides/setup.html` references `../assets/theme.css`.

Multi-page manuals use `body.dc-page.dc-manual` with a `nav.dc-nav` before the main content. The menu groups pages by folder using native `details` elements. The current link has `aria-current="page"`. The menu sits above the content on narrow screens and stays out of printouts.

## Check a theme change

Open the gallery in light and dark modes. Check a narrow screen, long titles, keyboard navigation, the `#req-001` link and a page opened without JavaScript. Run `cargo run --locked -- build` from the repository root and open `site/index.html` to check the published styles after changes.

## References

[CSS layers](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@layer), [Rust include_str!](https://doc.rust-lang.org/std/macro.include_str.html), [Askama](https://docs.rs/askama/latest/askama/), [WAI-ARIA tabs](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/).

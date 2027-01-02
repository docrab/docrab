# Docrab

**Documentation evolved.**

Docrab is an open-source documentation generator in early development. The aim is to turn Markdown files into a static HTML site with clear navigation, working links, and no server-side runtime.

## Download Docrab

Open [Releases](https://github.com/docrab/docrab/releases) and look under **Assets** for the Windows or Linux x86_64 build, or the macOS build for Apple silicon or Intel. [Install the CLI](docs/guides/index.md#install-docrab) to build your first manual without a Rust toolchain.

## Quickstart

Build the Docrab CLI from source and try the two-page [Field notes](examples/field-notes/docs/index.md) manual. You'll need Git and [stable Rust with Cargo](https://rustup.rs/). Cargo may need internet access to download dependencies on the first build.

```sh
git clone https://github.com/docrab/docrab.git
cd docrab
cargo build --locked --bin docrab
cd examples/field-notes
../../target/debug/docrab build
```

In Windows PowerShell, use `..\..\target\debug\docrab.exe build` for the last command.

Docrab reads `docs/` and writes `site/` in `examples/field-notes/`. You can now read the manual offline without a web server.

1. Open `site/index.html` directly in your browser.
2. On **Field notes**, follow **Set up a notebook** in the text. The table has three columns headed **Date**, **Place** and **Observation**.
3. Follow **Back to field notes** below the table to return to the first page.

Git ignores both the compiled files in `target/` and the generated manual in `examples/field-notes/site/`.

## Motivation

A broken link should stop the build and leave the last working site intact. When that rule appears in a specification, a troubleshooting guide, and a prompt for an AI agent, all three can drift apart.

We’re building Docrab around docs as code. Write the rule once in readable Markdown, keep it in Git alongside the code, and review both in the same pull request.

Our goal is to generate two kinds of HTML documentation from those same files.
- Project documentation explains why the builder checks links before writing any files and how contributors can test that guarantee.
- Product documentation shows writers how to find the broken link, fix it, and rebuild safely.
For an AI coding agent fixing link validation, we want Docrab to extract just the relevant requirement, its dependencies, and its acceptance criteria from the same sources. The agent would get plain text with references to the original files.

## Documents

- [Our Roadmap](ROADMAP.md)
- [Syntax](/SYNTAX.md)
- [Specification](SPECIFICATIONS.md)
- [STDLIB](STANDARD_LIBRARY.md)

## Build a manual

To build [Docrab's own manual](docs/index.md), run the following command from the repository root. The [GitHub Pages workflow](CONTRIBUTING.md#publish-the-manual-to-github-pages) uses the same command.

```sh
cargo run --locked -- build
```

Open `site/index.html` in a browser. Under **Guides**, choose [Organize a manual](docs/guides/navigation.md). Edit a Markdown file and run the command again to rebuild. To use different directories, run `cargo run --locked -- build --from manual --out public`.

Copy the entire `site/` directory to share the styled manual. Docrab bundles the [default theme](theme/README.md) in the executable and writes its styles, script, local fonts and font licenses to `site/assets/`. The page works offline and remains readable with JavaScript disabled.

Start with `docs/index.md`. Docrab builds every regular `.md` file under `docs/` and keeps its relative path under `site/` with the extension changed to `.html`. It skips symbolic links. Rebuilding replaces generated pages and assets and leaves other files in place.

Manuals with multiple pages have a contents menu. Each folder becomes a collapsible section with its own `index.md` first, then other pages in filename order, then subsections. The first H1 supplies the page title and menu label. Without one, Docrab uses the file stem.

The builder supports headings marked with `#` through `######`, paragraphs, inline links, emphasis, strong emphasis, inline code, fenced and indented code blocks, and pipe tables. Docrab declarations are planned for later work.

Write inline links relative to the Markdown file that contains them. For example, `[Notes](guides/setup.md#notes)` in `docs/index.md` links to `guides/setup.html#notes` when Docrab builds both pages. Docrab keeps the fragment without checking for a matching heading. Web URLs, `mailto:` links and fragment-only links keep their destinations. Image syntax stays literal.

Every relative `.md` link must point to a page in the manual. If the page is missing or the path goes outside the source directory, Docrab stops before writing any files. The previous site stays intact.

For a table like the one in [Set up a notebook](examples/field-notes/docs/guides/setup.md), put a row of `---` markers below the column headers. Use the same number of cells in each row. Write `\|` for a literal pipe in a cell.

## First milestone

The [quickstart](#quickstart) builds these pages under `examples/field-notes/`.

```text
docs/                      site/
├── index.md               ├── index.html
└── guides/                └── guides/
    └── setup.md               └── setup.html
```

The two links point to `guides/setup.html` and `../index.html`. The [CLI test](crates/cli/tests/site.rs) renames `setup.md` in a temporary copy. The build fails, reports `docs/index.md` and the original destination `guides/setup.md`, and leaves the previous site intact. Restoring the page and rebuilding produces identical HTML.

## Longer-term goals

- Reuse the same content across several pages.
- Make the published site searchable.
- Keep documentation for different releases available side by side.
- Support custom themes and extensions.

## Help shape Docrab

Try the [two-page example](examples/field-notes/docs/index.md) and follow its links in both directions. What should the builder tell you if a page moves?

- [Share a use case](https://github.com/docrab/docrab/issues/new?template=01-use-case.yml) with a Markdown snippet and the HTML you expect.
- [Choose an issue form](https://github.com/docrab/docrab/issues/new/choose) to report a bug or suggest a documentation fix.
- [Read the contribution guide](CONTRIBUTING.md) to start your first pull request.

## License

[MIT](LICENSE)

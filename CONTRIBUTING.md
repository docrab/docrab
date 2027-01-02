# Contributing to Docrab

Help us decide how Docrab should turn Markdown into HTML. A few lines from a manual you maintain can reveal a problem we haven't considered.

We're working toward our [first milestone](README.md#first-milestone). Writers, readers and Rust developers can all help. You can try the example below in a browser without installing anything.

## Try a two-page manual

1. Open [Field notes](examples/field-notes/docs/index.md). Follow **Set up a notebook**, then **Back to field notes**.
2. Imagine publishing the same two pages as HTML. The first link should become `guides/setup.html`. The return link should become `../index.html`.
3. Pick one thing that could go wrong. For example, what if someone renames `setup.md` and forgets to update the link?

[Share a use case](https://github.com/docrab/docrab/issues/new?template=01-use-case.yml) with the source path, a short Markdown snippet and the result you'd want. Fictional filenames work well. Remove private content before posting.

## Questions and ideas

Use the **Discussions** tab for questions and early ideas when it's available. You can also [open a question](https://github.com/docrab/docrab/issues/new?labels=question). For a specific change, [search existing issues](https://github.com/docrab/docrab/issues) first. If you find a match, add your example there.

| What you found | Where to start |
| --- | --- |
| A workflow or feature you'd like to see | [Describe a use case](https://github.com/docrab/docrab/issues/new?template=01-use-case.yml) |
| Confusing instructions, a broken example or an accessibility barrier in the docs | [Improve the documentation](https://github.com/docrab/docrab/issues/new?template=02-documentation.yml) |
| A reproducible problem with existing behavior | [Report a bug](https://github.com/docrab/docrab/issues/new?template=03-bug.yml) |
| A possible security vulnerability | [Read the private reporting instructions](SECURITY.md) |

## Extend the Markdown syntax

The [builder](crates/cli/src/build.rs) collects the Markdown files and calls `docrab_markdown::parse` for each one. It [resolves inline links](crates/cli/src/build/links.rs) against the page map and builds a shared [contents menu](crates/html/src/navigation.rs). It renders the pages with `Navigation::render` and stages the whole site before publishing it.

- Add block and inline forms to the [document tree](crates/markdown/src/ast.rs) and their respective [block](crates/markdown/src/block.rs) or [inline](crates/markdown/src/inline.rs) parsers. Each node carries its original file path and UTF-8 byte range. Code nodes hold literal text.
- The [proposed declarations](STANDARD_LIBRARY.md) will need validation and resolution between parsing and rendering. Keep the declaration catalog separate from the tree. Preserve source spans when moving content and insert resolved values as text.
- The [HTML renderer](crates/html/src/lib.rs) receives the prepared tree. Test the tree and the HTML separately. The [single-page fixture](crates/cli/tests/fixtures/single-page/docs/index.md) exercises the whole build.

## Run the Rust checks

[GitHub Actions](.github/workflows/ci.yml) checks every pull request and push to `main`. To run the same checks locally, install [rustup](https://rustup.rs/) and select stable Rust from the repository root.

```sh
rustup toolchain install stable --profile minimal --component rustfmt,clippy
rustup override set stable
```

Run these commands from the same directory before opening a pull request.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- build
```

If formatting fails, run `cargo fmt --all` and review the changes. Clippy treats warnings as errors.

## Publish the manual to GitHub Pages

Run `cargo run --locked -- build` from the repository root to preview changes to `docs/`. Open `site/index.html` and follow a link to a nested page to check the navigation and styling. Git ignores the generated `site/` directory.

[CI](.github/workflows/ci.yml) publishes the contents of `site/` only when a commit lands on `main` in `docrab/docrab` and all checks pass. Pull requests and re-runs of existing checks never deploy the site.

1. Before the first deployment, open [Settings → Pages](https://github.com/docrab/docrab/settings/pages). Under **Build and deployment**, set **Source** to **GitHub Actions**. The workflow is already in the repository.
2. Merge the changes into `main` and follow the new run under [Actions → CI](https://github.com/docrab/docrab/actions/workflows/ci.yml). If deployment fails, fix the problem and push a new commit to `main`.
3. Open the URL shown by **Publish the manual to GitHub Pages**. The default address is <https://docrab.github.io/docrab/>.

## Publish CLI binaries

Publish a release or pre-release on [GitHub Releases](https://github.com/docrab/docrab/releases/new) using a tag that points to the commit you want to ship. The [release workflow](.github/workflows/release.yml) starts on publication. Saving a draft or pushing a tag alone leaves it idle. The repository must allow adding assets after publication.

Follow [Release binaries](https://github.com/docrab/docrab/actions/workflows/release.yml) in Actions. Each build runs the CLI on the Field notes example. Once all four builds pass, the workflow attaches the [platform archives](docs/guides/index.md#install-docrab) and `SHA256SUMS` to the release. Re-running the workflow replaces assets with matching names.

## Send a pull request

Small wording and link fixes can go straight to a pull request. For changes to the site structure, generated URLs or public behavior, describe an example first so others can weigh in.

1. Fork the repository and create a branch from `main`. For a small fix you can use GitHub's file editor.
2. Keep the change focused. If you propose a new link rule, show the original Markdown and expected HTML link together.
3. Preview the changed pages. Follow any edited links in both directions. For a local checkout, stage your files and run `git diff --cached --check` to catch whitespace errors.
4. Open a pull request against `docrab/docrab:main`. Explain what you checked, what you couldn't check and which issue it relates to, if any.

If you're reviewing someone else's work, explain how a change affects a reader and suggest a concrete improvement.

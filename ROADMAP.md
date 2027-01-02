# Docrab roadmap

**Documentation evolved.**

We are building Docrab in Rust. Our first goal is to let a writer turn a small Markdown manual into a folder of HTML files that readers can open offline.

This release sequence is a proposal. We will revisit it as people try Docrab on real manuals.

## v0.1.0 · Build a two-page manual

The first acceptance test is [Field notes](examples/field-notes/docs/index.md). The proposed command is `docrab build` from `examples/field-notes/`. It reads `docs/` and writes `site/` without a configuration file.

| Source | Output | Link in the generated page |
| --- | --- | --- |
| [docs/index.md](examples/field-notes/docs/index.md) | `site/index.html` | `guides/setup.html` |
| [docs/guides/setup.md](examples/field-notes/docs/guides/setup.md) | `site/guides/setup.html` | `../index.html` |

### Release checklist

- [ ] A contributor can build the Rust CLI from a clean checkout using the documented steps.
- [ ] A reader can open `site/index.html` locally, follow **Set up a notebook**, and return via **Back to field notes** without a web server.
- [ ] Both pages have meaningful titles and headings. The notebook example renders as a table with three column headers.
- [ ] Relative Markdown links resolve from the page that contains them. External URLs, fragment-only links and code samples stay intact.
- [ ] In a temporary copy, rename `docs/guides/setup.md` and rebuild. The command exits with a nonzero status, reports `docs/index.md` and `guides/setup.md`, and leaves the previous output intact.
- [ ] Restore the missing page and rebuild successfully. Repeating the build on unchanged input produces identical HTML and leaves the sources untouched.
- [ ] CI checks formatting, Clippy and tests, including the successful build and the missing-page case.

The contents menu follows the source folders. Authors will also be able to link between pages in Markdown. Custom ordering, live preview, search and content reuse can wait until the basic build is reliable.

## After the first release

| Proposed release | What authors and readers can do | How we will check it |
| --- | --- | --- |
| v0.2.0 · Authoring | Preview edits locally, order pages in a sidebar and use local images. | Edit a nested page and see it update. Publish the same manual under a URL prefix and verify the navigation, images and heading links. |
| v0.3.0 · Content reuse | Maintain a shared procedure once and include it in several topics. | Change one snippet and rebuild two pages. A cyclic include reports the chain of source files. |
| v0.4.0 · Search | Find a topic from the published site without running a search service. | Search for a phrase that appears only in a nested page and open the matching section. |
| v0.5.0 · Versions | Publish two releases of one manual side by side. | Switch versions on a shared topic. If a topic is missing, offer a clear route to that version’s index. |

### A migration trial

Starting with v0.2.0, keep a small, shareable document generation example alongside the features it exercises. Try moving its topic tree, links and one reused procedure into Docrab. Record what works unchanged, what needs a manual edit and what is still unsupported. Use those results to decide which import features to build.

Custom themes and extensions need examples of what authors want to change before we commit to a public API.

## What makes v1.0.0 ready?

- A new contributor can follow the published guide to build, preview and publish a manual from a clean checkout.
- At least one manual outside this repository has exercised the workflow. Its author can follow the migration guide and identify unsupported features before switching.
- The CLI, configuration format and output paths have documented compatibility guarantees. An upgrade test covers an existing project.
- A reader can use the default navigation and search with a keyboard, including moving focus to a result.

## Help shape the next release

[Choose an open issue](https://github.com/docrab/docrab/issues) or [read the contribution guide](CONTRIBUTING.md). If a workflow is missing, [share a use case](https://github.com/docrab/docrab/issues/new?template=01-use-case.yml) with a small file tree, a Markdown example and the result you expect.

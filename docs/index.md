# Docrab 0.1.0

Docrab turns a folder of Markdown files into a static HTML manual. Readers can open it in a browser and follow links between pages offline.

## Build a manual

If you're starting from scratch, [build your first manual](guides/index.md). You'll install the CLI from source and create two pages that link to each other.

If you already have Docrab and a `docs/index.md` file, run this command from the folder that contains `docs/`.

```sh
docrab build
```

Open `site/index.html` in a browser. Edit the Markdown and run the same command again to update the site. If a relative link points to a missing Markdown page, Docrab tells you where to fix it and keeps the previous site intact.

## Work on your manual

| Task | Where to start |
| --- | --- |
| Add sections and change page titles | [Organize a manual](guides/navigation.md) |
| Write headings, code samples and tables | [Markdown syntax](reference/markdown.md) |
| Link to another page or an external site | [Links](reference/links.md) |
| Choose source and output folders | [Command line](reference/cli.md) |
| Diagnose an error or recover a build | [Troubleshooting](guides/troubleshooting.md) |
| Send a working copy to readers | [Share a manual offline](guides/publish.md) |

## Build this documentation

To build the manual you're reading, run this command from the root of the Docrab repository.

```sh
cargo run --locked -- build
```

This page comes from `docs/index.md`. The **Guides** and **Reference** sections in the contents menu mirror the folders `docs/guides/` and `docs/reference/`.

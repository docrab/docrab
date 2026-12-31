# Docrab

**Documentation evolved.**

Docrab is an open-source documentation generator in early development. The aim is to turn Markdown files into a static HTML site with clear navigation, working links, and no server-side runtime.

## First milestone

The first milestone is a small manual you can build locally and publish as static files. Here's the proposed workflow.

```text
docs/                      site/
├── index.md               ├── index.html
└── guides/                └── guides/
    └── setup.md               └── setup.html
```

A link to `guides/setup.md` in the source should become a link to `guides/setup.html` in the published site. If the target is missing, the build should report the source file and the broken link.

## Longer-term goals

- Reuse the same content across several pages.
- Make the published site searchable.
- Keep documentation for different releases available side by side.
- Support custom themes and extensions.

## Help shape Docrab

[Open an issue](https://github.com/docrab/docrab/issues/new) with a small example of how you organize your documentation and what you want the published site to look like. A few Markdown files and a sketch of the expected output are enough.

## License

[MIT](LICENSE)

# Docrab

**Documentation evolved.**

Docrab is an open-source documentation generator in early development. The aim is to turn Markdown files into a static HTML site with clear navigation, working links, and no server-side runtime.

[Our Roadmap](ROADMAP.md)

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

Try the [two-page example](examples/field-notes/docs/index.md) and follow its links in both directions. What should the builder tell you if a page moves?

- [Share a use case](https://github.com/docrab/docrab/issues/new?template=01-use-case.yml) with a Markdown snippet and the HTML you expect.
- [Choose an issue form](https://github.com/docrab/docrab/issues/new/choose) to report a bug or suggest a documentation fix.
- [Read the contribution guide](CONTRIBUTING.md) to start your first pull request.

## License

[MIT](LICENSE)

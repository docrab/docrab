# Organize a manual

Use folders to group related pages. A manual with only `docs/index.md` opens without a menu. As soon as you add a second page and rebuild, Docrab adds a collapsible **Contents** menu to every page and marks the current page.

## Turn folders into sections

Start with the [team handbook](index.md). Add an introduction to the guides and a page about release checks.

```text
docs/
├── index.md
└── guides/
    ├── index.md
    ├── review.md
    └── release-checks/
        └── preview.md
```

The `guides` folder becomes **Guides**. Inside it, `release-checks` becomes **Release checks**. Docrab replaces hyphens and underscores with spaces and capitalizes the first letter.

Only the source root needs an `index.md`. A folder such as `release-checks/` can group pages without having an introduction of its own.

## Choose page titles

The first level-one heading supplies the browser tab title and the page label in **Contents**. Formatting stays in the heading, while the menu and tab use plain text. If that heading is missing or empty, Docrab uses the filename without `.md`.

| Source file | First heading | Menu label |
| --- | --- | --- |
| `docs/index.md` | `# Team handbook` | Team handbook |
| `docs/guides/index.md` | `# How to contribute` | How to contribute |
| `docs/guides/review.md` | `# Review a change` | Review a change |
| `docs/guides/release-checks/preview.md` | No heading | preview |

## Set the reading order

Within each folder, `index.md` comes first. Other pages follow in filename order, then subfolders in name order. Changing a heading changes the label without moving the page.

Renaming `guides/review.md` to `guides/check.md` changes the published path to `guides/check.html`. If you rename or move a page, check [links to and from that page](../reference/links.md) and rebuild.

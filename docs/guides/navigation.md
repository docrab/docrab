# Organize a manual

Start with [`docs/index.md`](../index.md). Its first level-one heading gives the home page its title in both the menu and the browser tab.

## Add a section

Create `docs/guides/setup.md` and give it a heading such as `# Set up a notebook`. Run `docrab build` again. Open **Guides** in the contents menu and choose **Set up a notebook**.

| Markdown source | Published page |
| --- | --- |
| `docs/index.md` | `site/index.html` |
| `docs/guides/setup.md` | `site/guides/setup.html` |
| `docs/guides/tools/setup.md` | `site/guides/tools/setup.html` |

## Arrange the pages

Each folder adds a section to the menu. To put an introduction first in **Guides**, save it as `docs/guides/index.md`. The remaining pages appear in filename order, followed by subsections.

Give pages with the same filename distinct headings so readers can tell them apart. If a page has no level-one heading, the menu uses its filename without `.md`.

## Link to another page

Write the path from the folder containing the current Markdown file. For example, this guide uses `[Back to the home page](../index.md)` to link to `docs/index.md`. The published link points to `../index.html`.

[Back to the home page](../index.md)

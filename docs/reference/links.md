# Links

Write links to the Markdown source files. The links work when you browse the sources on GitHub, and Docrab rewrites them to point to HTML when you build the manual.

## Link to a page

Use `[label](path)`. Start the path in the folder of the page that contains the link. Use forward slashes on every platform.

| In this source file | Write this Markdown | Published destination |
| --- | --- | --- |
| `docs/index.md` | `[Review](guides/review.md)` | `guides/review.html` |
| `docs/guides/review.md` | `[Home](../index.md)` | `../index.html` |
| `docs/guides/review.md` | `[Guides](index.md)` | `index.html` |

The last two links reach different pages. `../index.md` goes up to the home page. `index.md` stays in the current folder and requires a page there.

Docrab checks relative `.md` links in paragraphs, headings and table cells, including links inside emphasis. It stops the build if the target is missing or the path escapes the source folder. See [how to fix a missing page](../guides/troubleshooting.md).

## Spaces, queries and fragments

For a file named `review notes.md`, write `[Notes](review%20notes.md)`. The published URL is `review%20notes.html`. Use `%23` for a literal `#` in a filename and `%25` for a literal percent sign.

Docrab keeps the query string and fragment. For example, `review.md?view=full#checks` becomes `review.html?view=full#checks`. Only the page path is checked. Version 0.1.0 does not generate IDs for headings, so a heading named **Checks** alone won't make the browser jump to `#checks`.

## Other destinations

A web URL, a fragment such as `#content`, a path starting with `/` or a link to a file such as `report.pdf` keeps its destination. Docrab does not check these targets or copy linked files. Use relative Markdown paths for pages that must open offline.

The renderer supports `http`, `https`, `mailto`, `tel` and `ftp` URLs. For other URL schemes it shows the label as text.

To show a link as an example, put it in [inline code or a code block](markdown.md). Docrab leaves it literal and skips the link check.

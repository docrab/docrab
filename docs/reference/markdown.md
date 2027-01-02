# Markdown syntax

Docrab 0.1.0 supports headings, paragraphs, inline formatting, links, code and pipe tables. Save pages as UTF-8 files with a lowercase `.md` extension.

## Headings and paragraphs

Use one to six `#` characters followed by a space. The first level-one heading gives the page its [title in the contents menu](../guides/navigation.md). Separate paragraphs with a blank line.

```markdown
# Review a change

Open the preview in a browser.

## Check the links

Follow the link to the guide and return to the home page.
```

## Format text

| Markdown | Result |
| --- | --- |
| `*draft*` or `_draft_` | *draft* |
| `**Ready**` or `__Ready__` | **Ready** |
| `` `docrab build` `` | `docrab build` |
| `[Links](links.md)` | [Links](links.md) |
| `\*literal\*` | \*literal\* |

Text inside backticks stays literal. For example, `[Home](../index.md)` displays the Markdown, while [Home](../index.md) opens the home page.

## Show a code sample

Put at least three backticks or tildes on a line before the sample. Close it with the same character repeated at least as many times. A language name on the opening line is optional. Docrab displays the code without syntax highlighting.

~~~markdown
```sh
docrab build --from manual --out public
```
~~~

You can also leave a blank line and indent each line of code by four spaces or one tab. Close a fenced block before continuing the page, or the remaining text will appear as code.

## Make a table

Leave a blank line before the table. Follow the header with a row of at least three hyphens per column. Keep the same number of cells in every row. Use `\|` for a literal pipe inside a cell.

```markdown
| Check | Expected result |
| --- | --- |
| Open the home page | The title is **Team handbook**. |
| Read the label | It says Draft \| Ready. |
```

Docrab renders the first row as column headers and applies inline formatting inside the cells.

| Check | Expected result |
| --- | --- |
| Open the home page | The title is **Team handbook**. |
| Read the label | It says Draft \| Ready. |

## Other Markdown forms

List markers, blockquote markers and HTML tags appear as text. Image syntax such as `![Preview](preview.png)` stays literal, and the build does not copy the image. Use [links](links.md) to connect pages in the manual.

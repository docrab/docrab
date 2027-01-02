# Troubleshooting

Run the [build command](../reference/cli.md) from a terminal so you can read the error message. A successful build writes the site and exits with status `0`.

## A linked page is missing

Suppose you rename `docs/guides/review.md` to `docs/guides/check.md` in the [team handbook](index.md). The next build stops with this message.

```text
error: missing page 'guides/review.md' linked from 'docs/index.md'
```

The first path is the destination as written. The second identifies the file to edit. Open `docs/index.md` and change the link to match the new name.

```markdown
[Review a change](guides/check.md)
```

If the rename was accidental, restore `review.md` instead. Run `docrab build` again and follow the link from the home page.

Docrab checks [relative Markdown links](../reference/links.md) before writing any output. A failed link check leaves an existing site intact. On the first build it creates no site. A path that leads outside the source folder produces the same diagnostic.

## The command fails before I can open a page

| Message | What to check |
| --- | --- |
| `missing entry page` | Check your working folder. The source folder must contain `index.md` directly. Use `--from manual` if the entry page is `manual/index.md`. |
| `is not a file` | Make sure the entry page is a regular file. A directory or symbolic link named `index.md` cannot serve as the home page. |
| `cannot access` or `cannot read` | Check read permissions and save the named Markdown file as UTF-8. Use a real directory as the source root. |
| `cannot write` | Check write permissions and look for a directory where a file should be, or a symbolic link in the output path. Try a fresh folder with `--out preview`. |

## The site opens but looks wrong

**A page is missing from Contents.** Check that the source is a regular file with a lowercase `.md` extension inside the source folder. Docrab skips symbolic links. A one-page manual has no menu.

**The page has no styling.** Copy the full [output folder](publish.md), including `assets/`. A page in `guides/` looks for the theme one level up.

**A table appears as text.** Leave a blank line before it and check the [table syntax](../reference/markdown.md). Each column needs a delimiter of at least three hyphens.

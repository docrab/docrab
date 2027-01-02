# Command line

Use `docrab build` to generate a complete static site. The command needs no configuration file.

```text
docrab build [OPTIONS]
```

## Options

| Option | Default | Purpose |
| --- | --- | --- |
| `-f`, `--from <FROM>` | `docs/` | Read pages from this folder, starting with `index.md`. |
| `-o`, `--out <OUT>` | `site/` | Write HTML and theme files to this folder. |
| `-h`, `--help` | | Show help for the build command. |

Both paths are relative to the directory where you run the command unless you give an absolute path. You can set either option independently.

```sh
docrab build --from manual --out public
```

This reads `manual/index.md` and writes `public/index.html`. The short form is `docrab build -f manual -o public`.

## Input and output

The source folder must contain a regular file named `index.md`. Docrab reads every regular UTF-8 file with the extension `.md` in that folder and its subfolders, including pages that have no incoming links. It skips symbolic links inside the source tree.

Each page keeps its relative path with the extension changed to `.html`. Docrab creates missing output directories and writes the bundled theme to `assets/`. Other source files, including images and downloads, stay in the source folder.

Run the command again after editing. Docrab replaces the generated pages and theme files and leaves other files in place. Use a [fresh output folder](../guides/publish.md) when you need a copy containing only the current pages.

## Help and version

```sh
docrab --version
docrab --help
docrab build --help
```

## Exit status

| Code | Meaning |
| --- | --- |
| `0` | The build succeeded, or the CLI displayed help or version information on request. |
| `1` | The build failed. Check the [diagnostic](../guides/troubleshooting.md) on standard error. |
| `2` | The command line was invalid. Check the subcommand, option names and required values. |

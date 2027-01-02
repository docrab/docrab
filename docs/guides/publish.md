# Share a manual offline

Give readers the entire output folder. They only need a browser to read the manual, open sections in **Contents** and move between pages. These features also work with JavaScript turned off.

## Build a copy for distribution

After moving or deleting pages, build into a fresh output folder. Rebuilding in place updates current pages but leaves old HTML files on disk. A reader with a bookmark could still open a page you removed.

For the [team handbook](index.md), choose a new folder name and run this command from `handbook/`.

```sh
docrab build --out handbook-preview
```

Docrab creates the output folder. A two-page handbook has this layout.

```text
handbook-preview/
├── index.html
├── guides/
│   └── review.html
└── assets/
    ├── theme.css
    ├── fonts.css
    ├── blocks.js
    └── fonts/
```

The `assets/` folder holds the shared theme. Keep the local font files and both license files in `assets/fonts/`. Docrab supplies these files with the CLI.

## Check the copy

Open `handbook-preview/index.html` directly in a browser. Follow the review link, check that the nested page has the same styling, then use its return link. Try this with the network disconnected. Links to external websites still need a connection.

## Send the manual

Zip the entire `handbook-preview/` folder. Ask the reader to extract it before opening `index.html`. The folder can move or change names as long as the files inside keep their relative paths.

To publish on a static web host, upload the same folder contents together. If the pages open without styling, check the [troubleshooting guide](troubleshooting.md).

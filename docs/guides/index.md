# Build your first manual

Create a team handbook with a home page and a review guide. You'll be able to open both pages directly from disk and follow the links in either direction.

## Install Docrab

Choose your archive under **Assets** on the [Releases page](https://github.com/docrab/docrab/releases).

| System | Archive |
| --- | --- |
| Windows (x86_64) | `docrab-windows-x86_64.zip` |
| Linux (x86_64) | `docrab-linux-x86_64.tar.gz` |
| macOS (Apple silicon) | `docrab-macos-arm64.tar.gz` |
| macOS (Intel) | `docrab-macos-x86_64.tar.gz` |

Extract the archive and put `docrab` (`docrab.exe` on Windows) in a directory on your `PATH`. Run `docrab --version` to check the installation, then continue with **Write the home page** below.

### Install Docrab from source

You'll need Git and [stable Rust with Cargo](https://rustup.rs/). If you already have the Docrab repository, start with the install command at its root.

```sh
git clone https://github.com/docrab/docrab.git
cd docrab
cargo install --locked --path crates/cli
docrab --version
```

Cargo builds the executable from your checkout. The version covered here prints `docrab 0.1.0`. If your shell can't find `docrab`, add the directory Cargo printed during installation to your `PATH`.

## Write the home page

Create a new folder called `handbook` outside the Docrab repository. Inside it, create a `docs` folder. Save the following text as `docs/index.md` in UTF-8.

```markdown
# Team handbook

Before you approve a change, check the published pages.

[Review a change](guides/review.md)
```

## Add the review guide

Create `docs/guides/` and save this page as `docs/guides/review.md`. The two dots in the return link take the reader up one folder.

```markdown
# Review a change

Open the preview and follow each link you changed.

[Back to the handbook](../index.md)
```

## Build and read

Open a terminal in `handbook/` and run the build.

```sh
docrab build
```

A successful build finishes quietly. Open `site/index.html` in your browser. Follow **Review a change** to `site/guides/review.html`, then **Back to the handbook** to return home.

Try changing the first heading in `review.md` to `# Review a draft`. Rebuild and refresh the browser. The page title under **Guides** changes to **Review a draft**. The link on the home page still says **Review a change** because you wrote that label yourself.

Learn how to [organize a manual](navigation.md) or [share it offline](publish.md).

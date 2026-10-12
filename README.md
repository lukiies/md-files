# md-files

**English** · [Polski](README.pl.md) · Changes: [English](CHANGELOG.md) · [Polski](CHANGELOG.pl.md)

One project for everything Markdown: a fast cross-platform reader, an HTML
converter, and a Word (docx) converter. Written in Rust.

The reader is the successor of an MDView fork: it carries over its features
(rich rendering, link navigation, live reload, large documents, many image
formats) but runs on Windows, Linux, and macOS instead of being tied to
WebView2 and Total Commander.

## Install

### Windows: the installer (recommended)

1. Open the [latest release](https://github.com/lukiies/md-files/releases/latest).
2. Under **Assets**, download `md-files-<version>-setup.exe`.
3. Run it. It installs for your user only (no administrator rights) to
   `%LOCALAPPDATA%\Programs\md-files`, in English or Polish following
   Windows, and offers four options, all ticked:
   - add `mdread`, `md2html` and `md2docx` to the PATH,
   - Explorer right-click entries for `.md` files (Open in mdread, Convert to
     HTML, Convert to Word),
   - open `.md` files with mdread by default,
   - a Start menu shortcut.
4. Done: double-click any `.md` file. To remove md-files, use **Settings →
   Apps** (it uninstalls the files, the Explorer entries and the PATH entry).

The installer is not digitally signed yet, so the first time Windows
SmartScreen shows "Windows protected your PC": choose **More info → Run
anyway**. mdread uses the Microsoft Edge WebView2 runtime, which Windows 10
and 11 already have.

The same release has `md-files-<version>-windows-x64.zip`: the three
programs to use without installing (unpack anywhere and run `mdread.exe`).

`md2docx` (and "Convert to Word" in Explorer) needs pandoc:
`winget install --id JohnMacFarlane.Pandoc`. Saving to Word from mdread does
not.

### Windows from source (developers, needs Rust)

```powershell
powershell -ExecutionPolicy Bypass -File install\install-windows.ps1
```

Builds, installs to `%LOCALAPPDATA%\Programs\md-files`, adds it to the user
PATH, registers mdread for `.md`/`.markdown`, and adds the Explorer
right-click entries. Uninstall with `-Uninstall`.

### Linux

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev   # Debian/Ubuntu
sh install/install-unix.sh
```

Builds from source, installs to `~/.local/bin` and adds an Open With desktop
entry. `md2docx` needs pandoc (`sudo apt install pandoc`).

### macOS

```bash
sh install/install-unix.sh    # builds, installs to /usr/local/bin (may ask for sudo)
```

`md2docx` needs pandoc (`brew install pandoc`).

## The tools

| Tool | What it does |
|------|--------------|
| `mdread` | GUI Markdown reader. Navigate between .md files by clicking links, with native Back/Forward history. Live reload, remembered window layout and zoom, dark mode, mermaid diagrams, syntax highlighting, local images of any size and count. Shows ITA-MD conditional directives as framed, labelled conditions and previews a source compiled for one configuration. Saves the document on screen as Markdown, self-contained HTML or Word, and publishes it to your web server (Export), from a tray in the corner of the page. |
| `md2html` | Markdown to HTML. Plain page (CDN assets) or fully self-contained offline file (`--embed`: bundles and images inlined). `--strip-notes` previews the deliverable (working notes removed); `--itamd-profile` compiles ITA-MD directives. |
| `md2docx` | Markdown to Word. Front-end for pandoc with sane defaults (`--reference-doc`, `--toc`, resource path handling). Treats the .md as editable source: working notes are stripped from the .docx deliverable (`--keep-notes` to disable, `--final` to enforce a clean build); `--itamd-profile` compiles ITA-MD directives. |

All three tools speak the language of your system: Polish on a Polish
system, English everywhere else. Set `MDFILES_LANG=en` (or `pl`) to choose
the language yourself. This README names the English labels, with the Polish
ones in parentheses.

## Using mdread

### Saving the document on screen

A single faint icon floats in the top-right corner of the page; under the
mouse it unfolds into the full, opaque row of buttons. It takes no space
from the document (it sits below the ITA-MD toolbar when a source has one).
Each save button, or its shortcut, opens a "Save as" dialog in the
document's folder:

| Button | Key | Saves |
|--------|-----|-------|
| MD | Ctrl+S | a copy of the Markdown source, byte for byte |
| HTML | Ctrl+H | a self-contained light page (bundles and images inlined, renders offline) |
| DOCX | Ctrl+W | a Word document, built inside mdread by the `md2star-rs` library — no pandoc needed |

HTML and Word get the deliverable, as the converters do: working notes
stripped; ITA-MD directives compiled for the fact set of an active
profile preview (Preview for profile…, Polish: Podgląd dla profilu…),
otherwise stripped with every branch kept and a warning. In Word, mermaid
diagrams are pictures drawn by mdread's own mermaid.js on a transparent
background, in colours that read on a white and on a black page, so they
follow Word's light or dark mode when the document is opened, and the
styles are those of a blank document of current Word: body and headings in
the theme fonts (Aptos / Aptos Display), Normal 11 pt, Heading 1 20 pt,
Heading 2 16 pt, Heading 3 14 pt, Title 28 pt, code in Consolas. A notice in
the bottom-right corner reports each save (or why it failed). The source
file is never overwritten by a save.

### Publishing to a web server (Export)

Settings (Polish: Ustaw.) asks for two things, remembered in mdread's config file
for every document you open:

* **the target**, the way `scp` names it: an ssh alias and a folder, e.g.
  `www:/var/www/files/`;
* **the public address** of that folder, e.g. `files.example.com`
  (`https://` is added).

With both set, an Export (Eksport) button appears. It asks for the file name
(`<document>.html` suggested), builds the same self-contained page as
Ctrl+H, and uploads it over SFTP — the protocol today's `scp` uses — with a
client built into mdread (no `scp`/`ssh` program is run). A file of the same
name already on the server is replaced only after you confirm. Afterwards
the full address is shown with Copy (Kopiuj) and Open (Otwórz) buttons,
and it is already on the clipboard.

The connection follows your `~/.ssh` exactly as `ssh` would: the alias's
`HostName`, `Port`, `User` and `IdentityFile` from `~/.ssh/config` (default
keys `id_ed25519`, `id_ecdsa`, `id_rsa`), and the server's key must already
be in `~/.ssh/known_hosts` — an unknown or changed key is refused, never
accepted silently. Keys protected by a passphrase and ssh agents are not
supported yet.

### Keys

| Key | Action |
|-----|--------|
| ESC | Close an open dialog, otherwise the window |
| Ctrl+O | Open file |
| Ctrl+S / Ctrl+H / Ctrl+W | Save as Markdown / HTML / Word |
| Ctrl+scroll, Ctrl+`+`/`-` | Zoom (persisted across sessions) |
| Ctrl+0 | Reset zoom |
| Mouse Back/Forward | History across linked .md files |

Window position, size, and maximized state are remembered on close and
restored on the next start, alongside the zoom level.

## Command line

```bash
# Reader
mdread README.md
mdread --dark notes.md

# HTML
md2html README.md -o README.html          # page using CDN assets
md2html --embed --dark notes.md -o n.html # single self-contained offline file
cat notes.md | md2html --body             # body fragment to stdout

# Word
md2docx report.md
md2docx report.md -o "Final Report.docx" --reference-doc styles.docx --toc

# ITA-MD: a source with conditional directives, compiled for one configuration
mdread --itamd-profile facts-premium.json catalogue.md
md2docx catalogue.md --itamd-profile facts-premium.json -o "Catalogue Premium.docx" --final
```

## Source vs deliverable: working notes

The suite treats a Markdown file like source code and the converted document
as the compiled deliverable. Working notes live in the source, clearly
visible in any viewer, and never reach the converted output:

```markdown
> 🟢 **[DRAFTED]** this chapter is complete
> 🟠 **[EXPANSION NOTE]** add the Q3 numbers here later
> 📝 **[WORKING NOTE]** any other working discussion
> 🖼️ **[FIGURE NOTE]** figure provenance / rebuild instructions
> 📋 **[SOURCE NOTE]** build & status key info
```

Any blockquote whose first line opens with an emoji is a note — the whole
blockquote (continuation lines included) is stripped by `md2docx` (default),
by `md2html --strip-notes` and by mdread's HTML/Word saves. mdread shows
notes, as a viewer should. HTML comments `<!-- … -->` are stripped too. Leave
a blank line after a note so the following prose is not absorbed into the
blockquote. A quotation that opens with a letter or a quotation mark
(`> „Cytat…”`, `> Łukasz …`) is an ordinary blockquote and stays; notes and
comments shown inside code blocks or code spans are never touched.

Extras that come with the convention:

* `> 🧭 **[TABLE OF CONTENTS]**` — a marker note: stripped, but `md2docx`
  generates a table of contents in its place.
* `TBC` is the only sanctioned placeholder. It passes into interim builds;
  `md2docx --final` refuses to convert while any `TBC` remains outside notes.

## ITA-MD: conditional directives

One canonical source, a deliverable per configuration. ITA-MD 1.2 marks in
which configuration a block, a table row, or a fragment of a sentence
applies; a compiler evaluates the directives against the facts of one
configuration (a JSON fact set) and produces the deliverable:

```markdown
> 🔀 ⟦IF plan >= Standard · stub: number⟧

6. **Priority support.** Requests are answered within one business day.
> 🔀 ⟦END⟧

Delivery ⟦IF express⟧within 24 hours⟦ELSE⟧within five business days⟦END⟧.
```

Directives can be written in English (`IF`, `ELSE IF`, `ELSE`, `END`, `ROW`,
`TABLE`) or in Polish (`JEŻELI`, `ALBO JEŻELI`, `W PRZECIWNYM RAZIE`,
`KONIEC`, `WIERSZ`, `TABELA`); both compile to the same result, also mixed in
one document. Nothing about a particular kind of document is built in: an
optional settings file `itamd.json` next to the source defines the ordered
levels (`plan`: `Basic` < `Standard` < `Premium` above), the text that
replaces a removed numbered item (stub) and the known constants; a fact
vocabulary (`itamd-vocabulary.json`) describes the facts. Blocks can carry
anchors (`{#id}`) and link to each other (`[see](#id)`).

A block directive line is a working note with the 🔀 emoji, so every tool
that knows the notes convention keeps it out of documents. In the suite:

* `mdread` and `md2html` show a source annotated: conditions as framed
  regions and chips, every branch visible, a switch to show or hide them,
  and a list of problems with their `IMD-nnn` codes. mdread's profile
  preview (Preview for profile…, Polish: Podgląd dla profilu…), or
  `mdread --itamd-profile facts.json`, shows the compiled text for one fact
  set.
* `md2html --itamd-profile facts.json` and `md2docx --itamd-profile
  facts.json` compile; any ITA-MD error stops the conversion.
* Without a profile, `md2docx` and `md2html --strip-notes` strip the
  directives with every branch kept and warn that the file is a source, not a
  deliverable; `md2docx --final` refuses such a source.

The handbook is the single source of knowledge about the standard: grammar,
semantics, the error catalogue, authoring rules, the settings and vocabulary
files, migration, and a worked example —
[docs/ITA-MD/handbook-ITA-MD.md](docs/ITA-MD/handbook-ITA-MD.md) (English) and
[docs/ITA-MD/podrecznik-ITA-MD.md](docs/ITA-MD/podrecznik-ITA-MD.md) (Polish).
The example files are in [docs/ITA-MD/examples/](docs/ITA-MD/examples/). The
standard is versioned on its own (ITA-MD MAJOR.MINOR,
[docs/ITA-MD/CHANGELOG.md](docs/ITA-MD/CHANGELOG.md)).

## How it works

### The shared engine

All three tools share one engine (`md-core`): GitHub Flavored Markdown,
footnotes, task lists, ` ```mermaid ` diagram blocks, highlight.js code
coloring, and on-disk image resolution with the serve-root widening logic of
the MDView fork (images outside the document folder still render, however
large).

### mdread architecture (why it is fast and has no size limits)

Every page is served on demand through a custom `mdfiles://` protocol.
A page URL encodes the absolute path of the Markdown file it renders, so:

- nothing is pushed to the WebView as a string — the 2 MB `NavigateToString`
  limit that plagued large documents in MDView cannot exist here,
- a link to another .md file is a plain navigation: the WebView's own history
  drives mouse Back/Forward across files and folders,
- live reload is `location.reload()` — the handler re-reads the file from
  disk (only timestamps are polled, the file is never held open),
- images stream from disk with correct MIME types
  (png/jpg/gif/svg/webp/bmp/ico/avif/apng/tiff).

WebView backends: WebView2 (Windows), WebKitGTK (Linux), WKWebView (macOS).
The mermaid and highlight.js bundles are embedded in the binary — no internet
access needed.

## Building from source

```bash
cargo build --release          # all three tools
cargo test --workspace         # engine tests, CLI tests, handbook examples
```

The ITA-MD handbooks' examples are tests: every tagged example in
`docs/ITA-MD/handbook-ITA-MD.md` and `docs/ITA-MD/podrecznik-ITA-MD.md` is
checked against `md-core`.

Requires Rust 1.89+ (edition 2021 workspace; the built-in SFTP client,
`russh`, needs 1.89). CI builds and tests all three platforms; for every
`v*` tag it also builds the Windows installer, installs it on a clean
machine, runs the installed mdread, uninstalls it, and attaches the
installer and the zip to the release (`.github/workflows/build.yml`,
`install/md-files.iss`, `install/test-installer.ps1`).

## Project layout

```
crates/md-core/    shared Markdown -> HTML engine (library), working notes,
                   ITA-MD checker / annotator / compiler (md_core::itamd),
                   export: deliverable, standalone HTML, Word (feature docx)
crates/mdread/     GUI reader (wry + tao), built-in SFTP publishing
crates/md2html/    HTML converter CLI
crates/md2docx/    docx converter CLI (pandoc front-end)
docs/ITA-MD/       ITA-MD handbooks (English, Polish), standard changelog,
                   example files
assets/web/        embedded mermaid.js / highlight.js bundles
install/           Windows installer (Inno Setup) and install scripts
```

## Roadmap

- Heading anchors (`file.md#section` scrolls to the heading)
- Terminal (ANSI) output mode like MDView's
- In-page search (Ctrl+F)
- File tree sidebar for folder browsing

## License

MPL-2.0 (inherited from MDView, whose renderer this project ports).
Bundled: [mermaid](https://github.com/mermaid-js/mermaid) (MIT),
[highlight.js](https://github.com/highlightjs/highlight.js) (BSD-3-Clause).

mdread also builds on these libraries (compiled into the binary):
[md2star-rs](https://github.com/warith-harchaoui/md2star-rs) (Apache-2.0, Word export),
[russh](https://github.com/warp-tech/russh) and
[russh-sftp](https://github.com/AspectUnk/russh-sftp) (Apache-2.0, the built-in SFTP client),
[ssh2-config](https://github.com/veeso/ssh2-config) (MIT, reading `~/.ssh/config`),
[arboard](https://github.com/1Password/arboard) (MIT OR Apache-2.0, clipboard),
plus [wry](https://github.com/tauri-apps/wry) (Apache-2.0 OR MIT),
[tao](https://github.com/tauri-apps/tao) (Apache-2.0) and
[rfd](https://github.com/PolyMeilex/rfd) (MIT). Their licence texts are in each project's
repository.

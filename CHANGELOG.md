# Changelog

**English** · [Polski](CHANGELOG.pl.md)

All notable changes to md-files are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.7.0] - 2026-12-15

Your language, your documents. The tools speak Polish on a Polish system and
English everywhere else; ITA-MD 1.2 directives can be written in English or
Polish and take every document-specific value from a settings file; Word
diagrams follow Word's light and dark mode.

### Added
- **All tools** — the user interface follows the system language: Polish on
  a Polish system, English otherwise; `MDFILES_LANG=en|pl` overrides it
  (`md_core::i18n`).
- **ITA-MD 1.2** — English directives equivalent to the Polish ones: `IF`,
  `ELSE IF`, `ELSE`, `END`, `ROW`, `TABLE`, `stub: number|title|none`,
  `columns: level`; both languages compile to the same result, also mixed in
  one document.
- **ITA-MD 1.2** — the settings file `itamd.json` (English or Polish keys):
  the ordered levels and the fact that holds them, the stub wordings and the
  known constants. Without it, stubs default to "Not applicable." /
  "Nie dotyczy." in the directive's language. New codes IMD-308 (TABLE
  without levels) and IMD-507 (invalid settings file).
- **ITA-MD 1.1** — anchors `{#id}` at the start of a block and internal links
  `[text](#id)`: the HTML gets `id` attributes, a link to a missing anchor is
  printed as text, Word gets the text without anchors. A stub carries no
  anchor. New code IMD-801 (duplicate anchor; mutually exclusive branches of
  one block may share an anchor). `md_core::itamd::plain` gives the text
  without anchors and ITA-MD links (`#id`, `https://…`) for comparing
  content.
- **Tests** — ITA-MD 1.0 regression: a 1.0 document gives in every
  configuration exactly the page of md2html 0.6.0.
- **docs/ITA-MD** — the full handbook in English (`handbook-ITA-MD.md`) next
  to the Polish one, with a neutral worked example (`docs/ITA-MD/examples/`:
  a service catalogue with plans Basic, Standard and Premium). The examples of
  both handbooks are tests.

### Changed
- **mdread** — mermaid diagrams in Word exports have a transparent
  background and colours readable on a white and on a black page, so they
  follow Word's light or dark mode when the document is opened.
- **ITA-MD** — nothing specific to one kind of document is built into the
  tools any more: levels, stub wordings and constants come from
  `itamd.json`; an identifier starting with an uppercase letter is a
  constant, one starting with a lowercase letter is a fact. The vocabulary
  file accepts English keys and the name `itamd-vocabulary.json`.
- **Documentation** — README, changelog and handbook in English first, with
  Polish versions alongside.
- **mdread** — on Windows the smoke-test modes (`MDREAD_SMOKE…`) run on a
  separate desktop that is never shown, with their own WebView2 data folder,
  so a test run never takes the focus from the program you are working in
  (a hidden window was not enough: the WebView moved the focus when it
  started).

### Removed
- Examples, test data and the comparison test that came from a private
  project; replaced by generated, neutral examples that exercise the same
  features.

## [0.6.0] - 2026-12-15

Share what you read. mdread publishes the document on screen to your web
server and hands you the address; Word exports keep their diagrams and look
like a document written in Word.

### Added
- **mdread** — Export (Eksport): publish the document as a self-contained
  HTML page to a web server. Settings (Ustaw.) stores the target
  (`<ssh alias>:/folder/`, as for `scp`) and the folder's public address in
  mdread's config file, so they apply to every document; the Export button
  appears only when both are set. It asks for the file name, asks before
  replacing a file already on the server, and shows the full address with
  Copy (Kopiuj) and Open (Otwórz) — the address is already on the
  clipboard.
- **mdread** — a built-in SFTP client (`russh`, `russh-sftp`; the protocol
  `scp` uses today), so no `scp`/`ssh` program is needed: the alias is read
  from `~/.ssh/config` (`ssh2-config`), the login uses the alias's key, and
  the server's key must already be in `~/.ssh/known_hosts` — an unknown or
  changed key is refused.
- **mdread** — mermaid diagrams in Word exports are pictures drawn by
  mdread's own mermaid.js (light theme), not source text.
- **md-core** — `export::mermaid_blocks` / `replace_mermaid_blocks`,
  `export::word_reference_docx` (the Word template), `base64_decode`.
- **Windows installer** — `md-files-<version>-setup.exe` (Inno Setup, per
  user, no administrator rights, Polish or English) and a portable zip are
  attached to every release. Options: PATH, Explorer right-click entries,
  mdread as the default for `.md`, Start menu shortcut; uninstall from
  Settings → Apps. CI builds the installer, installs it on a clean machine,
  runs the installed mdread, uninstalls it and checks that nothing is left
  (`install/md-files.iss`, `install/test-installer.ps1`).
- **CI** — a release tag that differs from the `Cargo.toml` version fails the
  build.
- **mdread** — `MDREAD_SMOKE_PUBLISH=<name>`: an end-to-end test mode for
  Export; `MDREAD_CONFIG` and `MDREAD_SSH_DIR` point mdread at a test's own
  config file and ssh folder (tests never touch the user's files or a real
  server).
- **Documentation** — README and changelog in English and Polish
  (`README.pl.md`, `CHANGELOG.pl.md`); installing from the release files
  comes first in the README.

### Changed
- **mdread** — the tray is folded into one faint icon (20 % visible) that
  unfolds under the mouse into the full, opaque row of buttons.
- **mdread** — Word exports use the styles of a blank document of current
  Word: theme fonts (Aptos / Aptos Display), Normal 11 pt, Heading 1 20 pt,
  Heading 2 16 pt, Heading 3 14 pt, Title 28 pt, code in Consolas (was
  Montserrat 9 pt and Courier New).
- **mdread** — Escape closes an open dialog first, the window only when none
  is open.
- Rust 1.89 or newer is required (the SFTP client needs it).

## [0.5.0] - 2026-12-15

Save what you read. mdread saves the document on screen as Markdown, a
self-contained HTML page or a Word document, from a tray that floats in the
corner of the page or with one shortcut each — without giving up any of the
window to the application. Word documents are built inside mdread; pandoc is
not needed for them.

### Added
- **mdread** — a save tray in the top-right corner of the page: three
  buttons (MD, HTML, DOCX), semi-transparent while you read and fully
  visible under the mouse; it takes no space from the document and moves
  below the ITA-MD toolbar when a source has one. Shortcuts: **Ctrl+S**
  Markdown, **Ctrl+H** HTML, **Ctrl+W** Word. Each opens "Save as" in the
  document's folder with the document's name suggested; a notice in the
  corner reports the result or the reason for a failure. Markdown is a byte
  copy of the source; HTML and Word get the deliverable (working notes
  stripped, ITA-MD compiled for the active profile preview's fact set,
  otherwise stripped with every branch kept and a warning). The conversion
  runs in the background, so a large document never freezes the window, and
  the source file is never overwritten by a save.
- **md-core** — `export` module, shared by the tools: `deliverable` (the
  source → deliverable step), `inline_local_images`, `standalone_html`, and,
  with the `docx` feature, `docx_bytes`: Word documents built in-process by
  the `md2star-rs` library (no network, no pandoc), with two tables that
  follow each other kept apart (Word would merge them). `itamd::
  compile_with_facts_file` is the one compile step of every tool.
- **mdread** — `MDREAD_SMOKE_EXPORT=<dir>`: an end-to-end test mode in which
  the page presses the three shortcuts and clicks the three buttons; it exits
  0 only when all six files are written and valid.

### Changed
- **mdread** — the smoke-test modes no longer show a window or take the
  focus.
- **md2html** — image inlining (`--embed`) and ITA-MD compilation come from
  `md-core` (same output).
- Rust 1.88 or newer is required (the Word export library needs it).

## [0.4.0] - 2026-10-12

ITA-MD 1.0: conditional directives in Markdown sources. One canonical source
says in which configuration a block, a table row, or a fragment of a
sentence applies; the suite shows such sources, strips them with a warning,
or compiles them for one configuration. The standard is described by its
own handbook and versioned separately from the tools.

### Added
- **docs/ITA-MD** — *Podręcznik standardu ITA-MD* (Polish handbook, version
  1.0): the source → deliverable model, conformance levels (author, viewer,
  compiler), lexical rules and full grammar, every directive with correct and
  incorrect examples, nesting, GFM tables, expressions, the fact vocabulary
  file `itamd-slownik.json` and fact sets, compilation semantics with the
  exact stub wordings, the pass order, fail-closed behaviour, the error
  catalogue IMD-001…IMD-701, authoring rules, reading sources in mdread,
  migration from the provisional HTML-comment markers, a worked example, and
  a glossary. The standard has its own changelog
  (`docs/ITA-MD/CHANGELOG.md`, ITA-MD MAJOR.MINOR). The handbook's examples
  are executable tests.
- **md-core** — `itamd` module: code-aware lexer and checker with the full
  error catalogue (`check`), the viewer's rendering (`annotate`: framed
  branches, humanised condition chips, stub badges, row and table chips, a
  diagnostics panel, a show/hide toolbar; light and dark palettes, no
  external assets), `strip_directives`, the compiler (`compile`, with
  `project` and `cleanup` for generators that add their own steps),
  vocabulary and fact-set loading, and a small strict JSON reader. The
  compiler output was checked byte for byte against an existing reference
  implementation.
- **mdread** — sources with directives are shown annotated with a
  show/hide switch for the conditions (Warunki: pokaż / ukryj, remembered in
  the config file) and a profile preview button (Podgląd dla profilu…) that compiles the source for a chosen fact
  set (stubs dimmed; `--itamd-profile FACTS` opens the preview directly).
  The smoke mode reports how many ITA-MD chips and dimmed stubs the page
  rendered.
- **md2html** — sources are rendered annotated by default (the same view as
  mdread); `--itamd-profile FACTS` compiles.
- **md2docx** — `--itamd-profile FACTS` compiles before converting.

### Changed
- **md2docx** and **md2html --strip-notes** strip ITA-MD directives (every
  branch kept) and warn that the file holds ITA-MD directives and is a
  source, not a deliverable; `md2docx --final` refuses a source that
  still holds directives.

### Fixed
- **md-core** — working notes are recognised by an emoji first character
  instead of "any character above U+00FF": quotations that open with a
  Polish letter or a quotation mark (`> „Cytat…”`, `> Łukasz …`) are no
  longer stripped from deliverables.
- **md-core** — note, comment, and directive stripping never touches code
  blocks or code spans, so documents that show notes or directives as
  examples keep them; blank-line collapsing no longer alters code blocks.

## [0.3.1] - 2026-08-12

### Fixed
- **md2docx** — user input is validated before pandoc is looked for:
  `--reference-doc` existence and the `--final` TBC guard now report their
  own errors on machines without pandoc instead of being masked by the
  "pandoc not found" install instructions. The stripped-notes temp file is
  also cleaned up when pandoc turns out to be missing.

## [0.3.0] - 2026-08-12

The reader remembers its window.

### Added
- **mdread** — window layout persistence: position, size, and maximized state
  are saved to the config file (`md-files/mdread.conf` under the user config
  directory, next to the zoom level) when the window closes and on every zoom
  change, then restored on the next start. Geometry is tracked only while the
  window is not maximized, so maximizing never overwrites the normal layout.
  Implausible values — Windows' minimized parking position, sub-200 px sizes,
  corrupted config lines — are rejected and fall back to the 1000×800 default,
  so a damaged config can never open the window broken or off-screen.

## [0.2.0] - 2026-08-10

The source/deliverable release: the `.md` file is the editable source, the
converted output is the compiled deliverable, and working notes never cross
that line.

### Added
- **md-core** — `strip_source_notes`: removes source-only annotations —
  emoji-blockquote notes (`> 🟢 **[DRAFTED]** …`, `> 🟠 **[EXPANSION
  NOTE]** …`, `> 📝 **[WORKING NOTE]** …`, `> 🖼️ **[FIGURE NOTE]** …`,
  `> 📋 **[SOURCE NOTE]** …`, continuation lines included), HTML comments
  (multi-line too), and legacy bare `[DRAFTED…]`/`[EXPANSION NOTE…]` lines.
  `[TABLE OF CONTENTS]`/`[TABLE OF FIGURES]`/`[LIST OF TABLES]` marker notes
  are stripped but reported to the caller. `count_tbc` counts word-bounded
  `TBC` placeholders (the convention's only sanctioned placeholder).
- **md2docx** — strips working notes before conversion by default;
  `--keep-notes` converts the source verbatim; `--final` refuses to convert
  while any `TBC` placeholder remains; a `> 🧭 **[TABLE OF CONTENTS]**`
  marker note turns into a pandoc table of contents.
- **md2html** — `--strip-notes` previews the deliverable (same stripping as
  md2docx); `--save` writes the `.html` next to the input file (built for the
  Explorer context menu).
- **mdread** — `MDREAD_SMOKE=1` smoke mode: exits 0 once the first page
  reports DOMContentLoaded through IPC (proves the protocol handler served
  the page and the WebView rendered it), 3 on timeout.
- **install-windows.ps1** — Explorer right-click entries for `.md`/
  `.markdown`: Open in mdread, Convert to HTML, Convert to Word; mdread now
  also claims the per-user extension default progid and gets a file icon.
- Integration test suites for all three binaries (`md2html` end-to-end CLI
  tests, `md2docx` CLI tests with pandoc-dependent cases skipped when pandoc
  is absent, `mdread` Windows render smoke test) and unit tests for mdread's
  URL/zoom helpers.
- `demo/` folder with manual-test documents.

### Fixed
- **mdread** on Windows: wry maps custom protocols to
  `https://mdfiles.localhost` only when the https scheme is explicitly
  enabled; without it every page failed with `ERR_CONNECTION_REFUSED`.
  The smoke test now guards this pipeline.

### Changed
- **md2docx** treats the `.md` as editable source: working notes are now
  stripped from the `.docx` by default (previous verbatim behavior is behind
  `--keep-notes`).

## [0.1.0] - 2026-08-05

Initial release: the MDView fork's renderer generalized into a cross-platform
tool suite.

### Added
- **md-core** — shared markdown-to-HTML engine ported from the MDView fork:
  GFM (tables, footnotes, strikethrough, task lists), mermaid diagram blocks,
  highlight.js code coloring, local-image resolution with serve-root widening
  (images outside the document folder render from disk, different-drive images
  inline as `data:` URIs), and a new `.md`-link rewrite hook for viewers.
  UTF-8 BOM at the start of a document no longer breaks the first heading.
- **mdread** — cross-platform GUI reader (wry + tao: WebView2 on Windows,
  WebKitGTK on Linux, WKWebView on macOS). Pages are served on demand through
  a custom `mdfiles` protocol, so there is no document size limit and links
  between .md files navigate with native Back/Forward history. Live reload
  (metadata polling, file never held open, scroll position preserved), zoom
  persisted to a config file, system dark-mode detection with `--dark`/
  `--light` override, embedded offline mermaid/highlight bundles, ESC to
  close, Ctrl+O open dialog.
- **md2html** — standalone converter (successor of MDView's `--html`/`--body`
  modes): CDN-asset pages by default, `--embed` for a fully self-contained
  offline file with bundles and local images inlined, `--dark`, `--title`,
  stdin input.
- **md2docx** — pandoc front-end for Word output with `--reference-doc`,
  `--toc`, automatic resource path, and pandoc discovery (PATH, the Windows
  per-user installer location, common Unix prefixes).
- Install scripts for Windows (`install\install-windows.ps1`: per-user bin,
  PATH, Open With registration) and Linux/macOS (`install/install-unix.sh`:
  `~/.local/bin` or `/usr/local/bin`, Linux desktop entry).
- GitHub Actions workflow building and testing on Windows, Linux, and macOS.

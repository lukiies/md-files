//! md-core: the shared markdown-to-HTML engine of the md-files tool suite.
//!
//! Ported from the MDView fork's renderer and generalized so the same engine
//! drives the `md2html` CLI converter and the cross-platform `mdread` viewer:
//!
//! * GitHub Flavored Markdown (tables, footnotes, strikethrough, task lists)
//! * ```mermaid fences become `<pre class="mermaid">` diagram containers
//! * fenced code blocks keep their `language-…` class for highlight.js
//! * local image references are resolved on disk and rewritten to a
//!   configurable document base URL (virtual host), widened to the deepest
//!   common ancestor folder when images live outside the document's folder;
//!   images with no common ancestor (another drive) are inlined as `data:` URIs
//! * local `.md` link destinations can be rewritten through a caller-supplied
//!   hook so a viewer can route them through its own navigation scheme
//! * pages are assembled by [`wrap_html`] with light/dark styling and the
//!   mermaid/highlight libraries pulled from a CDN, embedded inline, or served
//!   from a caller-controlled base URL — libraries are only included when the
//!   document actually needs them.
//! * the source/deliverable convention: working notes are stripped from
//!   deliverables ([`strip_source_notes`]), and ITA-MD conditional
//!   directives are checked, annotated for viewers, or stripped ([`itamd`]).

use std::path::{Component, Path, PathBuf};

use pulldown_cmark::{html, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

pub mod export;
pub mod i18n;
pub mod itamd;
pub mod json;
mod source;

/// The bundled JS/CSS assets, embedded at compile time so every tool in the
/// suite can work fully offline.
pub mod assets {
    pub const MERMAID_JS: &str =
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/web/mermaid.min.js"));
    pub const HIGHLIGHT_JS: &str =
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/web/highlight.min.js"));
    pub const HLJS_CSS_LIGHT: &str =
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/web/hljs-github.css"));
    pub const HLJS_CSS_DARK: &str =
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/web/hljs-github-dark.css"));
}

/// Where a generated page loads mermaid.js / highlight.js from.
#[derive(Clone)]
pub enum AssetMode {
    /// Public CDNs — for HTML meant to be opened in a normal browser online.
    Cdn,
    /// The bundles are inlined into the page itself — a single self-contained
    /// file that renders offline (adds a few MB when diagrams/code are present).
    Embedded,
    /// Served from a caller-controlled base URL (no trailing slash), e.g. a
    /// WebView virtual host like `https://mdfiles.assets`.
    BaseUrl(String),
}

/// Everything [`render`] needs to know about the document's surroundings.
#[derive(Default)]
pub struct RenderOptions<'a> {
    /// Folder the document's relative paths resolve against. `None` leaves
    /// image and link destinations untouched (plain conversion for a browser).
    pub base_dir: Option<&'a Path>,
    /// Base URL (no trailing slash) local images are served from, e.g.
    /// `https://mdfiles.doc`. Only used when `base_dir` is `Some`.
    pub doc_url_base: Option<&'a str>,
    /// When set, a local link to an existing `.md`/`.markdown` file is passed
    /// to this hook (absolute path + optional `#fragment`) and replaced with
    /// the returned URL. Lets a viewer route markdown links through its own
    /// navigation scheme while external links stay untouched.
    #[allow(clippy::type_complexity)]
    pub md_link_rewrite: Option<&'a dyn Fn(&Path, Option<&str>) -> String>,
}

/// A rendered document body plus the folder its file references live under.
pub struct Rendered {
    /// The HTML fragment (no `<html>` wrapper — see [`wrap_html`]).
    pub body: String,
    /// The folder the document virtual host must serve so every rewritten
    /// image URL resolves: the document's folder, widened to the deepest
    /// common ancestor of all referenced same-drive images. `None` when
    /// rendering without a `base_dir`.
    pub serve_root: Option<PathBuf>,
}

/// The pulldown-cmark options every conversion in the suite uses.
pub(crate) fn md_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options
}

/// Render markdown to an HTML fragment. Convenience wrapper over [`render`]
/// for callers that only need the body.
pub fn markdown_to_html(markdown: &str, base_dir: Option<&Path>) -> String {
    let doc_base = base_dir.map(|_| "https://mdfiles.doc");
    render(
        markdown,
        &RenderOptions { base_dir, doc_url_base: doc_base, md_link_rewrite: None },
    )
    .body
}

/// Render markdown to an HTML fragment according to `opts` (see
/// [`RenderOptions`] and [`Rendered`]).
pub fn render(markdown: &str, opts: &RenderOptions) -> Rendered {
    // Windows editors often save markdown with a UTF-8 BOM, which would
    // otherwise glue itself to the first heading marker and break parsing.
    let markdown = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let serve_root = opts.base_dir.map(|dir| serve_root_for(markdown, dir));

    let mut parsed: Vec<(Event, std::ops::Range<usize>)> =
        Parser::new_ext(markdown, md_options()).into_offset_iter().collect();

    // ITA-MD anchors: `{#id} ` at the start of a unit is removed and the
    // unit's element gets `id="id"`; in an ITA-MD source (anchors or
    // directives) an internal link to an id the document does not have is
    // printed as its words only. Other documents keep every link: their
    // `#section` links (a table of contents) target heading ids the viewer
    // does not generate.
    let sites = itamd::anchor_sites(&parsed);
    let itamd_source = !sites.is_empty() || itamd::contains_directives(markdown);
    let mut known = itamd::html_ids(&parsed);
    known.extend(sites.iter().map(|s| s.id.clone()));
    // Table rows get their id after rendering: (row start event, id).
    let mut row_ids: Vec<(usize, String)> = Vec::new();
    for site in &sites {
        if let Event::Text(text) = &parsed[site.text].0 {
            let kept = format!("{}{}", &text[..site.range.start], &text[site.range.end..]);
            parsed[site.text].0 = Event::Text(kept.into());
        }
        let id = escape_html(&site.id);
        let replacement = match &mut parsed[site.element].0 {
            Event::Start(Tag::Heading { id: heading_id, .. }) => {
                *heading_id = Some(site.id.clone().into());
                None
            }
            Event::Start(Tag::Paragraph) => Some(Event::Html(format!("<p id=\"{id}\">").into())),
            Event::Start(Tag::Item) => Some(Event::Html(format!("<li id=\"{id}\">").into())),
            _ => {
                row_ids.push((site.element, site.id.clone()));
                None
            }
        };
        if let Some(element) = replacement {
            parsed[site.element].0 = element;
        }
    }
    let row_marker = |id: &str| format!("<!--md-core-anchor:{}-->", escape_html(id));

    // Transform the event stream: ```mermaid fences become
    // `<pre class="mermaid">…</pre>` (for mermaid.js to render), while every
    // other fenced block is left untouched so pulldown emits
    // `<pre><code class="language-…">`, which highlight.js picks up. Image
    // destinations are rewritten so relative paths resolve to disk, and local
    // `.md` link destinations go through the caller's rewrite hook.
    let mut events: Vec<Event> = Vec::new();
    let mut in_mermaid = false;
    let mut mermaid_src = String::new();
    // A dropped internal link (its target is missing): its end goes too.
    let mut dropped_link = false;

    for (index, (event, _)) in parsed.into_iter().enumerate() {
        if let Some((_, id)) = row_ids.iter().find(|(at, _)| *at == index) {
            events.push(Event::Html(row_marker(id).into()));
        }
        match event {
            Event::Start(Tag::Link { ref dest_url, .. })
                if itamd_source
                    && dest_url.len() > 1
                    && dest_url.starts_with('#')
                    && !known.contains(&percent_decode(&dest_url[1..])) =>
            {
                dropped_link = true;
            }
            Event::End(TagEnd::Link) if dropped_link => dropped_link = false,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(ref info))) if is_mermaid(info) => {
                in_mermaid = true;
                mermaid_src.clear();
            }
            Event::Text(ref text) if in_mermaid => {
                mermaid_src.push_str(text);
            }
            Event::End(TagEnd::CodeBlock) if in_mermaid => {
                in_mermaid = false;
                // The source is HTML-escaped so the browser stores it as text
                // content verbatim (including literal `<br/>` in labels),
                // which is exactly what mermaid expects to parse.
                let block =
                    format!("<pre class=\"mermaid\">{}</pre>\n", escape_html(&mermaid_src));
                events.push(Event::Html(block.into()));
            }
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
                let dest_url = match (opts.base_dir, serve_root.as_deref(), opts.doc_url_base) {
                    (Some(dir), Some(root), Some(base)) => {
                        rewrite_image_dest(&dest_url, dir, root, base).into()
                    }
                    _ => dest_url,
                };
                events.push(Event::Start(Tag::Image { link_type, dest_url, title, id }));
            }
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
                let dest_url = match (opts.base_dir, opts.md_link_rewrite) {
                    (Some(dir), Some(hook)) => rewrite_md_link(&dest_url, dir, hook).into(),
                    _ => dest_url,
                };
                events.push(Event::Start(Tag::Link { link_type, dest_url, title, id }));
            }
            other => events.push(other),
        }
    }

    let mut body = String::new();
    html::push_html(&mut body, events.into_iter());
    for (_, id) in &row_ids {
        let marker = row_marker(id);
        let id = escape_html(id);
        body = body
            .replacen(&format!("{marker}<thead><tr>"), &format!("<thead><tr id=\"{id}\">"), 1)
            .replacen(&format!("{marker}<tr>"), &format!("<tr id=\"{id}\">"), 1);
    }
    Rendered { body, serve_root }
}

/// The directory a document's relative paths resolve against: the (absolute,
/// lexically normalized) parent folder of `file_path`. Returns `None` if the
/// path has no parent or the working directory cannot be read.
pub fn doc_base_dir(file_path: &Path) -> Option<PathBuf> {
    let abs = if file_path.is_absolute() {
        file_path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(file_path)
    };
    Some(normalize_path(abs.parent()?))
}

/// Compute the serve root for a document's content: starts at `base_dir` and
/// widens to the shared ancestor whenever an image resolves to an existing
/// file outside the current root. Images on a different drive (no shared
/// ancestor) never widen the root — they are inlined instead.
pub fn serve_root_for(markdown: &str, base_dir: &Path) -> PathBuf {
    let markdown = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let base = normalize_path(base_dir);
    let mut root = base.clone();

    for event in Parser::new_ext(markdown, md_options()) {
        if let Event::Start(Tag::Image { dest_url, .. }) = event {
            let dest = dest_url.as_ref();
            if dest.is_empty() || dest.starts_with('#') || dest.starts_with("//") || has_uri_scheme(dest) {
                continue;
            }
            let decoded = percent_decode(dest);
            let rel = Path::new(&decoded);
            let joined = if rel.is_absolute() { rel.to_path_buf() } else { base.join(rel) };
            let abs = normalize_path(&joined);
            if abs.is_file() && abs.strip_prefix(&root).is_err() {
                if let Some(shared) = shared_prefix(&root, &abs) {
                    root = shared;
                }
            }
        }
    }
    root
}

/// The longest common component prefix of two absolute paths, or `None` when
/// they share nothing usable as a folder (on Windows: different drives / UNC
/// shares; on Unix the filesystem root is always shared).
fn shared_prefix(a: &Path, b: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for (x, y) in a.components().zip(b.components()) {
        if x != y {
            break;
        }
        out.push(x.as_os_str());
    }
    let mut comps = out.components();
    match comps.next() {
        // Windows: need at least `<drive>\` to back a virtual-host mapping.
        Some(Component::Prefix(_)) => match comps.next() {
            Some(Component::RootDir) => Some(out),
            _ => None,
        },
        // Unix: `/` itself is a valid (if wide) serve root.
        Some(Component::RootDir) => Some(out),
        _ => None,
    }
}

/// Rewrite a markdown image destination so a WebView document can display it:
///
/// * External or already-absolute-scheme URLs (`http:`, `https:`, `data:`,
///   protocol-relative `//…`) and fragment-only refs are returned unchanged.
/// * A local path that resolves to an existing file under `serve_root` becomes
///   `<doc_url_base>/<rel>` served from disk by the document virtual host —
///   the HTML stays small no matter how large the images are.
/// * A local path outside `serve_root` (an image on another drive) is inlined
///   as a `data:` URI so it still shows.
/// * Anything that cannot be resolved to an existing file is returned
///   unchanged.
fn rewrite_image_dest(dest: &str, base_dir: &Path, serve_root: &Path, doc_url_base: &str) -> String {
    if dest.is_empty() || dest.starts_with('#') || dest.starts_with("//") || has_uri_scheme(dest) {
        return dest.to_string();
    }

    // Percent-decode so an encoded path (e.g. `figures/my%20image.png`) maps
    // to the real filename on disk.
    let decoded = percent_decode(dest);
    let rel = Path::new(&decoded);
    let joined = if rel.is_absolute() { rel.to_path_buf() } else { base_dir.join(rel) };
    let abs = normalize_path(&joined);

    if !abs.is_file() {
        return dest.to_string();
    }

    // Under the serve root: serve via the doc virtual host.
    if let Ok(relative) = abs.strip_prefix(serve_root) {
        let mut url = doc_url_base.to_string();
        for comp in relative.components() {
            if let Component::Normal(seg) = comp {
                url.push('/');
                url.push_str(&percent_encode(&seg.to_string_lossy()));
            }
        }
        return url;
    }

    // No shared ancestor with the document (another drive): inline the bytes
    // as a data URI.
    match std::fs::read(&abs) {
        Ok(bytes) => format!("data:{};base64,{}", mime_for(&abs), base64_encode(&bytes)),
        Err(_) => dest.to_string(),
    }
}

/// Rewrite a local `.md`/`.markdown` link destination through the caller's
/// hook. External URLs, fragments, and links to files that do not exist (or
/// are not markdown) are returned unchanged.
fn rewrite_md_link(
    dest: &str,
    base_dir: &Path,
    hook: &dyn Fn(&Path, Option<&str>) -> String,
) -> String {
    if dest.is_empty() || dest.starts_with('#') || dest.starts_with("//") || has_uri_scheme(dest) {
        return dest.to_string();
    }
    let (path_part, fragment) = match dest.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (dest, None),
    };
    let decoded = percent_decode(path_part);
    let ext_ok = {
        let lower = decoded.to_ascii_lowercase();
        lower.ends_with(".md") || lower.ends_with(".markdown")
    };
    if !ext_ok {
        return dest.to_string();
    }
    let rel = Path::new(&decoded);
    let joined = if rel.is_absolute() { rel.to_path_buf() } else { base_dir.join(rel) };
    let abs = normalize_path(&joined);
    if !abs.is_file() {
        return dest.to_string();
    }
    hook(&abs, fragment)
}

/// True if `s` begins with a URI scheme (`scheme:`), where scheme is at least
/// two characters. The two-char minimum keeps Windows drive-letter paths like
/// `C:\images\x.png` from being mistaken for a `c:` URL scheme.
pub fn has_uri_scheme(s: &str) -> bool {
    match s.find(':') {
        Some(idx) => {
            let scheme = &s[..idx];
            scheme.len() >= 2
                && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .take(idx)
                    .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
        }
        None => false,
    }
}

/// Lexically normalize a path (resolve `.`/`..`, no filesystem access).
pub fn normalize_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::Normal(seg) => out.push(seg),
        }
    }
    out
}

/// Percent-encode a single URL path segment (unreserved chars pass through).
pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Percent-decode a string (invalid escapes are left literal).
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Guess a MIME type from a file extension (falls back to a generic binary
/// type, which browsers still sniff for common formats). Covers the image
/// formats the viewer displays plus the text assets it serves.
pub fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") | Some("jfif") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        Some("avif") => "image/avif",
        Some("apng") => "image/apng",
        Some("tif") | Some("tiff") => "image/tiff",
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("txt") | Some("md") | Some("markdown") => "text/plain; charset=utf-8",
        Some("pdf") => "application/pdf",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Standard base64 encoding (for `data:` URIs).
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// Standard base64 decoding (padding optional, no whitespace); `None` for
/// anything that is not base64.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let text = text.trim_end_matches('=').as_bytes();
    if text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= value(c)? << (18 - 6 * i);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Some(out)
}

/// True if a fenced code-block info string selects the mermaid language
/// (first whitespace-separated token, case-insensitive).
pub(crate) fn is_mermaid(info: &str) -> bool {
    info.split_whitespace()
        .next()
        .map(|tok| tok.eq_ignore_ascii_case("mermaid"))
        .unwrap_or(false)
}

/// Minimal HTML-text escaping for embedding raw source as element content.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Options for assembling a complete HTML page around a rendered body.
pub struct PageOptions<'a> {
    /// Dark or light styling (colors, hljs theme, mermaid theme).
    pub dark_mode: bool,
    /// The page `<title>`; usually the document filename.
    pub title: &'a str,
    /// Where mermaid.js / highlight.js come from.
    pub assets: AssetMode,
    /// Extra JavaScript appended at the end of `<body>` (viewer glue: link
    /// interception, scroll persistence, keyboard shortcuts). Empty for plain
    /// CLI output.
    pub extra_js: &'a str,
    /// Start with ITA-MD decorations hidden (the "Warunki: ukryj" state of
    /// an annotated page; see [`itamd::annotate`]).
    pub itamd_hidden: bool,
}

impl<'a> Default for PageOptions<'a> {
    fn default() -> Self {
        Self { dark_mode: false, title: "Markdown", assets: AssetMode::Cdn, extra_js: "", itamd_hidden: false }
    }
}

/// Wrap a rendered body in a complete standalone HTML document.
pub fn wrap_html(content: &str, opts: &PageOptions) -> String {
    let dark_mode = opts.dark_mode;
    let bg_color = if dark_mode { "#1e1e1e" } else { "#ffffff" };
    let text_color = if dark_mode { "#d4d4d4" } else { "#24292e" };
    let code_bg = if dark_mode { "#2d2d2d" } else { "#f6f8fa" };
    let link_color = if dark_mode { "#58a6ff" } else { "#0366d6" };
    let border_color = if dark_mode { "#444" } else { "#e1e4e8" };

    // Only pull in the heavy libraries when the document actually needs them.
    let needs_hljs = content.contains("<pre><code");
    let needs_mermaid = content.contains("class=\"mermaid\"");

    // highlight.js color theme, matched to the page's light/dark mode.
    let hljs_theme_css = if needs_hljs {
        if dark_mode { assets::HLJS_CSS_DARK } else { assets::HLJS_CSS_LIGHT }
    } else {
        ""
    };

    // Library <script> tags + a single initializer (runs once the DOM is
    // ready). Embedded mode inlines the bundles for a self-contained page.
    let mermaid_theme = if dark_mode { "dark" } else { "default" };
    let mut feature_scripts = String::new();
    match &opts.assets {
        AssetMode::Embedded => {
            if needs_hljs {
                feature_scripts.push_str("<script>");
                feature_scripts.push_str(assets::HIGHLIGHT_JS);
                feature_scripts.push_str("</script>\n");
            }
            if needs_mermaid {
                feature_scripts.push_str("<script>");
                feature_scripts.push_str(assets::MERMAID_JS);
                feature_scripts.push_str("</script>\n");
            }
        }
        AssetMode::Cdn => {
            if needs_hljs {
                feature_scripts.push_str("<script src=\"https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js\"></script>\n");
            }
            if needs_mermaid {
                feature_scripts.push_str("<script src=\"https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.min.js\"></script>\n");
            }
        }
        AssetMode::BaseUrl(base) => {
            if needs_hljs {
                feature_scripts
                    .push_str(&format!("<script src=\"{base}/highlight.min.js\"></script>\n"));
            }
            if needs_mermaid {
                feature_scripts
                    .push_str(&format!("<script src=\"{base}/mermaid.min.js\"></script>\n"));
            }
        }
    }
    if needs_hljs || needs_mermaid {
        feature_scripts.push_str(&format!(
            r#"<script>
(function() {{
    function run() {{
        try {{ if (window.hljs) {{ hljs.configure({{ignoreUnescapedHTML: true}}); hljs.highlightAll(); }} }} catch (e) {{}}
        try {{
            if (window.mermaid) {{
                mermaid.initialize({{ startOnLoad: false, securityLevel: 'loose', theme: '{mermaid_theme}' }});
                mermaid.run({{ querySelector: '.mermaid' }});
            }}
        }} catch (e) {{}}
    }}
    if (document.readyState !== 'loading') run();
    else document.addEventListener('DOMContentLoaded', run);
}})();
</script>
"#
        ));
    }

    // ITA-MD decorations (frames, chips, the show/hide toolbar) only when the
    // body is an annotated source.
    let (itamd_css, itamd_js) = if content.contains("class=\"imd-") {
        (itamd::page_css(dark_mode, border_color), format!("<script>{}</script>\n", itamd::PAGE_JS))
    } else {
        (String::new(), String::new())
    };
    let html_class = if opts.itamd_hidden { " class=\"imd-ukryj\"" } else { "" };

    let title = escape_html(opts.title);
    let extra_js = opts.extra_js;

    format!(
        r#"<!DOCTYPE html>
<html{html_class}>
<head>
<meta charset="UTF-8">
<title>{title}</title>
<style>
body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
    font-size: 14px;
    line-height: 1.6;
    padding: 20px;
    max-width: 900px;
    margin: 0 auto;
    background-color: {bg_color};
    color: {text_color};
}}
a {{ color: {link_color}; text-decoration: none; cursor: pointer; }}
a:hover {{ text-decoration: underline; }}
code {{
    background-color: {code_bg};
    padding: 0.2em 0.4em;
    border-radius: 3px;
    font-family: "Cascadia Code", "Fira Code", Consolas, monospace;
    font-size: 85%;
}}
pre {{
    background-color: transparent;
    padding: 0;
    overflow: auto;
    border-radius: 6px;
}}
pre code {{
    display: block;
    padding: 16px;
    background-color: {code_bg};
    border-radius: 6px;
    overflow-x: auto;
    font-size: 90%;
}}
.mermaid {{
    background-color: transparent;
    text-align: center;
    line-height: normal;
    margin: 1em 0;
}}
.mermaid svg {{ max-width: 100%; height: auto; }}
blockquote {{
    border-left: 4px solid {border_color};
    margin: 0;
    padding-left: 16px;
    color: {text_color};
    opacity: 0.8;
}}
table {{
    border-collapse: collapse;
    width: 100%;
}}
th, td {{
    border: 1px solid {border_color};
    padding: 8px 12px;
    text-align: left;
}}
th {{
    background-color: {code_bg};
}}
img {{
    max-width: 100%;
}}
h1, h2 {{
    border-bottom: 1px solid {border_color};
    padding-bottom: 0.3em;
}}
hr {{
    border: none;
    border-top: 1px solid {border_color};
}}
input[type="checkbox"] {{
    margin-right: 0.5em;
}}
{hljs_theme_css}
{itamd_css}
</style>
</head>
<body>
{content}
{feature_scripts}
{itamd_js}
{extra_js}
</body>
</html>"#
    )
}

/// What [`strip_source_notes`] removed and what it found along the way.
pub struct StrippedSource {
    /// The document with every source-only annotation removed.
    pub text: String,
    /// A `[TABLE OF CONTENTS]` marker note was present (the deliverable
    /// should carry a table of contents at that point).
    pub wants_toc: bool,
    /// A `[TABLE OF FIGURES]` marker note was present.
    pub wants_figures_list: bool,
    /// A `[LIST OF TABLES]` marker note was present.
    pub wants_tables_list: bool,
    /// ITA-MD directives removed (all branches kept). Non-zero means the
    /// result is a source's text, not a compiled deliverable.
    pub itamd_directives: usize,
}

/// Strip source-only annotations from a markdown document.
///
/// Implements the source/deliverable convention: the `.md` file is the
/// editable SOURCE and may carry visible working notes; the converted output
/// is the DELIVERABLE and must not contain them. Removed:
///
/// * ITA-MD directives ([`itamd::strip_directives`]): block and table
///   directive lines with the blank line after each, inline and row
///   directives — every branch's text is kept;
/// * emoji-blockquote notes — a blockquote whose first line starts with an
///   emoji ([`is_emoji`]): `> 🟢 **[DRAFTED]** …`, `> 🟠 **[EXPANSION
///   NOTE]** …`, `> 📝 **[WORKING NOTE]** …`, `> 🖼️ **[FIGURE NOTE]** …`,
///   `> 📋 **[SOURCE NOTE]** …`, `> 🔀 …`, and any future
///   `> <emoji> **[LABEL]**` marker. The whole blockquote goes, continuation
///   lines included. Ordinary blockquotes are kept — including quotations
///   that open with a Polish letter (`> Łukasz …`) or a quotation mark
///   (`> „Cytat…”`).
/// * HTML comments `<!-- … -->`, including multi-line ones.
/// * legacy bare `[DRAFTED…]` / `[EXPANSION NOTE…]` lines.
///
/// Nothing inside code blocks or code spans is touched: a document that
/// shows a note or a directive as an example keeps the example.
///
/// Marker notes `[TABLE OF CONTENTS]` / `[TABLE OF FIGURES]` /
/// `[LIST OF TABLES]` are stripped like any other note but reported through
/// the returned flags so a converter can act on them (e.g. pass `--toc` to
/// pandoc). Runs of blank lines left behind by the removals are collapsed to
/// one blank line (outside code).
pub fn strip_source_notes(markdown: &str) -> StrippedSource {
    let markdown = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let (no_directives, itamd_directives) = itamd::strip_counted(markdown);
    let no_comments = strip_html_comments(&no_directives);
    let layout = source::Layout::of(&no_comments);

    // Kept lines, each with "is it inside code".
    let mut kept: Vec<(&str, bool)> = Vec::new();
    let mut in_note = false;
    let mut wants_toc = false;
    let mut wants_figures_list = false;
    let mut wants_tables_list = false;

    for line in source::lines(&no_comments) {
        let stripped = line.text.trim();
        let lead = line.text.len() - line.text.trim_start().len();
        if layout.is_block_excluded(line.start + lead) {
            in_note = false;
            kept.push((line.text, true));
            continue;
        }
        if in_note {
            if stripped.starts_with('>') {
                continue; // still inside the note blockquote
            }
            in_note = false;
        }
        if is_note_open(stripped) {
            in_note = true;
            if stripped.contains("[TABLE OF CONTENTS]") {
                wants_toc = true;
            } else if stripped.contains("[TABLE OF FIGURES]") {
                wants_figures_list = true;
            } else if stripped.contains("[LIST OF TABLES]") {
                wants_tables_list = true;
            }
            continue;
        }
        if stripped.starts_with("[DRAFTED") || stripped.starts_with("[EXPANSION NOTE") {
            continue;
        }
        kept.push((line.text, false));
    }

    // Collapse runs of empty lines outside code to a single blank line.
    let mut out_lines: Vec<&str> = Vec::with_capacity(kept.len());
    let mut prev_empty = false;
    for (text, in_code) in kept {
        let empty = text.is_empty() && !in_code;
        if empty && prev_empty {
            continue;
        }
        prev_empty = empty;
        out_lines.push(text);
    }
    let text = out_lines.join("\n");
    StrippedSource { text, wants_toc, wants_figures_list, wants_tables_list, itamd_directives }
}

/// True if `c` is an emoji: the marker character that opens a working note
/// (`> 🟢 …`, `> 📝 …`, `> ⚠️ …`, `> 🔀 …`). Letters of any alphabet,
/// quotation marks, dashes and other punctuation are not emoji, so a
/// quotation such as `> „Cytat…”` or `> Łukasz …` stays an ordinary
/// blockquote.
pub fn is_emoji(c: char) -> bool {
    matches!(
        c as u32,
        // Pictographs, emoticons, transport and map symbols, geometric
        // shapes extended (🟢 🟠), supplemental symbols and pictographs (🧭)
        // and the other emoji blocks of the supplementary plane (🔀 U+1F500).
        0x1F000..=0x1FAFF
            // Miscellaneous symbols (⚠ ⚖ ☑) and dingbats (✅ ✏ ❗).
            | 0x2600..=0x27BF
            // Miscellaneous technical (⌛ ⏰ ⏳), symbols and arrows (⭐ ⬛ ⭕).
            | 0x2300..=0x23FF
            | 0x2B00..=0x2BFF
            // Single emoji of other blocks: ‼ ⁉ ℹ Ⓜ ▪ ▫ ▶ ◀ ◻–◾ 〰 〽 ㊗ ㊙.
            | 0x203C
            | 0x2049
            | 0x2139
            | 0x24C2
            | 0x25AA
            | 0x25AB
            | 0x25B6
            | 0x25C0
            | 0x25FB..=0x25FE
            | 0x3030
            | 0x303D
            | 0x3297
            | 0x3299
    )
}

/// True if a trimmed line opens a source-note blockquote: `>` followed
/// (after optional spaces) by an emoji marker like 🟢/🟠/📝/🖼️/📋/🧭, or the
/// 🔀 of an ITA-MD block directive.
fn is_note_open(stripped: &str) -> bool {
    stripped
        .strip_prefix('>')
        .map(|rest| {
            let first = rest.trim_start().chars().next();
            first == Some(itamd::DIRECTIVE_EMOJI) || matches!(first, Some(c) if is_emoji(c))
        })
        .unwrap_or(false)
}

/// Remove `<!-- … -->` comments (multi-line included) outside code; a
/// newline directly after a comment goes with it so no stray blank line is
/// left behind.
fn strip_html_comments(text: &str) -> String {
    let layout = source::Layout::of(text);
    let mut out = String::with_capacity(text.len());
    let mut copied = 0; // text[..copied] is already handled
    let mut from = 0;
    while let Some(rel) = text[from..].find("<!--") {
        let start = from + rel;
        if layout.is_code(start) {
            from = start + 4;
            continue;
        }
        out.push_str(&text[copied..start]);
        match text[start..].find("-->") {
            Some(end_rel) => {
                let mut after = start + end_rel + 3;
                if text[after..].starts_with("\r\n") {
                    after += 2;
                } else if text[after..].starts_with('\n') {
                    after += 1;
                }
                copied = after;
                from = after;
            }
            None => {
                // Unterminated comment: drop to end of input.
                copied = text.len();
                break;
            }
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// Count word-bounded `TBC` placeholders (the convention's only allowed
/// placeholder: it may remain in an interim deliverable, never in a final
/// one). Word-bounded so identifiers like `TBCX` do not count.
pub fn count_tbc(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0;
    let mut from = 0;
    while let Some(idx) = text[from..].find("TBC") {
        let at = from + idx;
        let before_ok = at == 0
            || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        let after = at + 3;
        let after_ok = after >= bytes.len()
            || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
        if before_ok && after_ok {
            count += 1;
        }
        from = at + 3;
    }
    count
}

/// Strip markdown down to readable plain text.
pub fn markdown_to_plain_text(markdown: &str) -> String {
    let markdown = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let options = Options::empty();
    let parser = Parser::new_ext(markdown, options);

    let mut output = String::new();

    for event in parser {
        match event {
            Event::Text(text) => output.push_str(&text),
            Event::Code(code) => {
                output.push('`');
                output.push_str(&code);
                output.push('`');
            }
            Event::SoftBreak | Event::HardBreak => output.push('\n'),
            Event::Start(Tag::Paragraph) => {}
            Event::End(TagEnd::Paragraph) => output.push_str("\n\n"),
            Event::Start(Tag::Heading { .. }) => {}
            Event::End(TagEnd::Heading(_)) => output.push_str("\n\n"),
            Event::Start(Tag::CodeBlock(_)) => output.push_str("\n```\n"),
            Event::End(TagEnd::CodeBlock) => output.push_str("```\n\n"),
            Event::Start(Tag::List(_)) => {}
            Event::End(TagEnd::List(_)) => output.push('\n'),
            Event::Start(Tag::Item) => output.push_str("  - "),
            Event::End(TagEnd::Item) => output.push('\n'),
            Event::Start(Tag::BlockQuote(_)) => output.push_str("> "),
            Event::End(TagEnd::BlockQuote(_)) => output.push('\n'),
            _ => {}
        }
    }

    output.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_markdown() {
        let md = "# Hello\n\nThis is **bold** and *italic*.";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
    }

    #[test]
    fn test_code_block() {
        let md = "```rust\nfn main() {}\n```";
        let html = markdown_to_html(md, None);
        // Passed through to pulldown so highlight.js can colorise it.
        assert!(html.contains("<pre><code class=\"language-rust\">"));
        assert!(html.contains("fn main()"));
    }

    #[test]
    fn test_mermaid_block_becomes_diagram() {
        let md = "```mermaid\nflowchart TD\n  A[\"Start\"] --> B\n```";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<pre class=\"mermaid\">"));
        assert!(!html.contains("language-mermaid"));
        assert!(html.contains("flowchart TD"));
        assert!(html.contains("&quot;Start&quot;"));
    }

    #[test]
    fn test_mermaid_escapes_html_in_labels() {
        let md = "```mermaid\nflowchart TD\n  Q1{\"Czy?<br/>tak\"}\n```";
        let html = markdown_to_html(md, None);
        assert!(html.contains("&lt;br/&gt;"));
    }

    #[test]
    fn test_wrap_includes_libraries_when_needed() {
        let body = markdown_to_html(
            "```mermaid\nflowchart TD\nA-->B\n```\n\n```rust\nlet x = 1;\n```",
            None,
        );
        let page = wrap_html(&body, &PageOptions { dark_mode: true, ..Default::default() });
        assert!(page.contains("mermaid.min.js"));
        assert!(page.contains("highlight.min.js"));
        assert!(page.contains("mermaid.run"));
    }

    #[test]
    fn test_wrap_omits_libraries_when_unneeded() {
        let body = markdown_to_html("# Just a heading\n\nSome text.", None);
        let page = wrap_html(&body, &PageOptions::default());
        assert!(!page.contains("mermaid.min.js"));
        assert!(!page.contains("highlight.min.js"));
    }

    #[test]
    fn test_wrap_embedded_inlines_bundles() {
        let body = markdown_to_html("```rust\nlet x = 1;\n```", None);
        let page = wrap_html(
            &body,
            &PageOptions { assets: AssetMode::Embedded, ..Default::default() },
        );
        // No external script URLs; the bundle text itself is present.
        assert!(!page.contains("<script src="));
        assert!(page.contains("hljs"));
    }

    #[test]
    fn test_images_untouched_without_base_dir() {
        let html = markdown_to_html("![Fig](figures/figure-2-1.png)", None);
        assert!(html.contains("src=\"figures/figure-2-1.png\""));
    }

    #[test]
    fn test_relative_image_uses_doc_virtual_host() {
        // Write a real file so the on-disk existence check passes.
        let dir = std::env::temp_dir().join("mdfiles_img_test_relative");
        let figures = dir.join("figures");
        std::fs::create_dir_all(&figures).unwrap();
        std::fs::write(figures.join("figure-2-1.png"), b"\x89PNG\r\n\x1a\n").unwrap();

        let html = markdown_to_html("![Fig 2.1](figures/figure-2-1.png)", Some(&dir));
        assert!(
            html.contains("src=\"https://mdfiles.doc/figures/figure-2-1.png\""),
            "got: {html}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_missing_image_left_unchanged() {
        let dir = std::env::temp_dir().join("mdfiles_img_test_missing");
        std::fs::create_dir_all(&dir).unwrap();
        let html = markdown_to_html("![x](figures/nope.png)", Some(&dir));
        assert!(html.contains("src=\"figures/nope.png\""), "got: {html}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_external_image_url_preserved() {
        let dir = std::env::temp_dir();
        let html = markdown_to_html("![x](https://example.com/a.png)", Some(&dir));
        assert!(html.contains("src=\"https://example.com/a.png\""));
        let data = markdown_to_html("![x](data:image/png;base64,AAAA)", Some(&dir));
        assert!(data.contains("src=\"data:image/png;base64,AAAA\""));
    }

    #[test]
    fn test_percent_encoded_relative_image_resolves() {
        let dir = std::env::temp_dir().join("mdfiles_img_test_encoded");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("my image.png"), b"\x89PNG\r\n\x1a\n").unwrap();
        let html = markdown_to_html("![x](my%20image.png)", Some(&dir));
        assert!(
            html.contains("src=\"https://mdfiles.doc/my%20image.png\""),
            "got: {html}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_md_link_rewrite_hook() {
        let dir = std::env::temp_dir().join("mdfiles_link_test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("other.md"), "# other").unwrap();

        let hook = |abs: &Path, frag: Option<&str>| {
            let mut url = format!("app://page/{}", percent_encode(&abs.to_string_lossy()));
            if let Some(f) = frag {
                url.push('#');
                url.push_str(f);
            }
            url
        };
        let rendered = render(
            "[go](other.md#top) and [ext](https://example.com/x.md)",
            &RenderOptions {
                base_dir: Some(&dir),
                doc_url_base: Some("https://mdfiles.doc"),
                md_link_rewrite: Some(&hook),
            },
        );
        assert!(rendered.body.contains("app://page/"), "got: {}", rendered.body);
        assert!(rendered.body.contains("#top"), "got: {}", rendered.body);
        // External .md URL untouched.
        assert!(rendered.body.contains("https://example.com/x.md"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_utf8_bom_does_not_break_first_heading() {
        let md = "\u{feff}# Title\n\ntext";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<h1>Title</h1>"), "got: {html}");
    }

    #[test]
    fn test_has_uri_scheme_vs_drive_letter() {
        assert!(has_uri_scheme("https://x"));
        assert!(has_uri_scheme("data:image/png;base64,AA"));
        assert!(!has_uri_scheme("C:\\images\\x.png")); // Windows drive, not a scheme
        assert!(!has_uri_scheme("figures/x.png"));
    }

    #[test]
    fn test_strip_notes_removes_emoji_blockquote_with_continuation() {
        let md = "# Title\n\n> 🟢 **[DRAFTED]** section done\n> more of the note\n\nReal prose.\n";
        let s = strip_source_notes(md);
        assert!(!s.text.contains("DRAFTED"), "got: {}", s.text);
        assert!(!s.text.contains("more of the note"));
        assert!(s.text.contains("# Title"));
        assert!(s.text.contains("Real prose."));
    }

    #[test]
    fn test_strip_notes_keeps_ordinary_blockquotes() {
        let md = "> A normal quotation someone wrote.\n\ntext\n";
        let s = strip_source_notes(md);
        assert!(s.text.contains("A normal quotation"), "got: {}", s.text);
    }

    #[test]
    fn test_strip_notes_all_marker_kinds() {
        let md = "> 🟠 **[EXPANSION NOTE]** add later\n\n> 📝 **[WORKING NOTE]** hmm\n\n> 🖼️ **[FIGURE NOTE]** rebuild via script\n\n> 📋 **[SOURCE NOTE]** build info\n\nkept\n";
        let s = strip_source_notes(md);
        for gone in ["EXPANSION", "WORKING", "FIGURE", "SOURCE NOTE"] {
            assert!(!s.text.contains(gone), "{gone} survived: {}", s.text);
        }
        assert!(s.text.contains("kept"));
    }

    #[test]
    fn test_strip_notes_removes_html_comments_multiline() {
        let md = "before\n<!-- one line -->\nmiddle\n<!-- spans\nlines -->\nafter\n";
        let s = strip_source_notes(md);
        assert!(!s.text.contains("one line"));
        assert!(!s.text.contains("spans"));
        assert!(s.text.contains("before") && s.text.contains("middle") && s.text.contains("after"));
    }

    #[test]
    fn test_strip_notes_removes_legacy_bracket_lines() {
        let md = "text\n[DRAFTED]\n[DRAFTED - intro]\n[EXPANSION NOTE: todo]\nmore\n";
        let s = strip_source_notes(md);
        assert!(!s.text.contains("DRAFTED") && !s.text.contains("EXPANSION"));
        assert!(s.text.contains("text") && s.text.contains("more"));
    }

    #[test]
    fn test_strip_notes_reports_toc_and_list_markers() {
        let md = "> 🧭 **[TABLE OF CONTENTS]** auto\n\n> 🗂️ **[TABLE OF FIGURES]** auto\n\n> 📑 **[LIST OF TABLES]** auto\n\nbody\n";
        let s = strip_source_notes(md);
        assert!(s.wants_toc && s.wants_figures_list && s.wants_tables_list);
        assert!(!s.text.contains("TABLE OF"));
        assert!(s.text.contains("body"));
    }

    #[test]
    fn test_strip_notes_collapses_blank_runs() {
        let md = "a\n\n> 📝 **[WORKING NOTE]** x\n\n\nb\n";
        let s = strip_source_notes(md);
        assert!(!s.text.contains("\n\n\n"), "got: {:?}", s.text);
    }

    #[test]
    fn test_strip_notes_keeps_polish_quotations() {
        // Before the emoji-range rule any first character above U+00FF made
        // a note, so these quotations were silently dropped.
        for quote in [
            "> „Cytat z orzeczenia” — SN",
            "> Łukasz Robak napisał:",
            "> Żaden zapis nie wiąże.",
            "> Ść… ź",
            "> “English quote”",
            "> — myślnik na początku",
            "> …wielokropek",
            "> Ωmega i Кириллица",
            "> → strzałka",
        ] {
            let md = format!("{quote}\n> druga linia\n\ntekst\n");
            let s = strip_source_notes(&md);
            assert!(s.text.contains(quote), "{quote:?} was stripped: {:?}", s.text);
            assert!(s.text.contains("druga linia"));
        }
    }

    #[test]
    fn test_is_emoji_ranges() {
        for c in ['🟢', '🟠', '📝', '🖼', '📋', '🧭', '🗂', '📑', '🔀', '⚠', '⚖', '✅', '❗', '⭐', '⏳', 'ℹ', '☑'] {
            assert!(is_emoji(c), "{c} should be an emoji");
        }
        for c in ['„', '“', '”', 'Ł', 'ż', 'Ś', '—', '–', '…', '→', 'Ω', 'К', '中', '«', 'A', '1', '⟦', '·', '§'] {
            assert!(!is_emoji(c), "{c} should not be an emoji");
        }
    }

    #[test]
    fn test_strip_notes_emoji_with_variation_selector_and_directive_note() {
        let md = "> ⚠️ **[RISK NOTE]** check\n\n> 🔀 not a directive at all\n\nkept\n";
        let s = strip_source_notes(md);
        assert!(!s.text.contains("RISK") && !s.text.contains("not a directive"), "got: {}", s.text);
        assert!(s.text.contains("kept"));
    }

    #[test]
    fn test_strip_notes_never_touches_code() {
        let md = "Przykład:\n\n```markdown\n> 📝 **[WORKING NOTE]** w przykładzie\n<!-- komentarz w przykładzie -->\n> 🔀 ⟦JEŻELI plan >= Standard⟧\n\n\n\nkoniec przykładu\n```\n\nInline `<!-- x -->` i `> 📝` zostają.\n\n<!-- prawdziwy komentarz -->\n> 📝 **[WORKING NOTE]** prawdziwa notatka\n\nkoniec\n";
        let s = strip_source_notes(md);
        assert!(s.text.contains("> 📝 **[WORKING NOTE]** w przykładzie"), "got: {}", s.text);
        assert!(s.text.contains("<!-- komentarz w przykładzie -->"));
        assert!(s.text.contains("> 🔀 ⟦JEŻELI plan >= Standard⟧\n\n\n\nkoniec przykładu"), "blank lines in code kept: {}", s.text);
        assert!(s.text.contains("`<!-- x -->`"));
        assert!(!s.text.contains("prawdziwy komentarz"));
        assert!(!s.text.contains("prawdziwa notatka"));
        assert_eq!(s.itamd_directives, 0);
    }

    #[test]
    fn test_strip_notes_removes_itamd_directives() {
        // A directive line leaves together with ONE blank line after it, so a
        // blank line meant to stay after a block is written as a second one.
        let md = "Before.\n\n> 🔀 ⟦JEŻELI plan >= Standard⟧\n\n6. Item ⟦IF express⟧with express⟦END⟧.\n> 🔀 ⟦KONIEC⟧\n\n\nAfter.\n";
        let s = strip_source_notes(md);
        assert_eq!(s.text, "Before.\n\n6. Item with express.\n\nAfter.");
        assert_eq!(s.itamd_directives, 4);
    }

    #[test]
    fn test_wrap_includes_itamd_assets_only_for_annotated_bodies() {
        let a = itamd::annotate("> 🔀 ⟦IF express⟧\n\n6. x\n> 🔀 ⟦KONIEC⟧\n", &itamd::AnnotateOptions::default());
        let body = markdown_to_html(&a.markdown, None);
        let page = wrap_html(&body, &PageOptions { itamd_hidden: true, ..Default::default() });
        assert!(page.contains("<html class=\"imd-ukryj\">"));
        assert!(page.contains(".imd-gal") && page.contains("itamd-ukryj"));
        let plain = wrap_html(&markdown_to_html("# x", None), &PageOptions::default());
        assert!(!plain.contains(".imd-gal") && plain.contains("<html>"));
    }

    #[test]
    fn test_anchors_become_element_ids() {
        let md = "## {#intro} Intro\n\n{#para} A paragraph.\n\n1. {#first} First item.\n2. Second item.\n\n- {#loose} Loose item.\n\n  More.\n\n| {#head} Option | Fee |\n|---|---|\n| {#express} Express | 5 |\n| Pickup | 0 |\n";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<h2 id=\"intro\">Intro</h2>"), "{html}");
        assert!(html.contains("<p id=\"para\">A paragraph.</p>"), "{html}");
        assert!(html.contains("<li id=\"first\">First item.</li>"), "{html}");
        assert!(html.contains("<li id=\"loose\">\n<p>Loose item.</p>"), "{html}");
        assert!(html.contains("<thead><tr id=\"head\"><th>Option</th>"), "{html}");
        assert!(html.contains("<tr id=\"express\"><td>Express</td>"), "{html}");
        assert!(!html.contains("{#") && !html.contains("md-core-anchor"), "{html}");
        // Not at the start of a unit, or in code: plain text.
        let other = markdown_to_html("Text {#mid} here and `{#code} x`.\n\n```\n{#block} y\n```\n", None);
        assert!(other.contains("Text {#mid} here") && other.contains("{#code} x") && other.contains("{#block} y"), "{other}");
    }

    #[test]
    fn test_internal_links_to_missing_anchors_are_plain_text() {
        let md = "1. {#express} Express.\n\nSee [express](#express), [nowhere](#missing), [top](#), [raw](#raw-id) and [site](https://example.com/#missing).\n\n<div id=\"raw-id\"></div>\n";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<a href=\"#express\">express</a>"), "{html}");
        assert!(html.contains(", nowhere, "), "{html}");
        assert!(html.contains("<a href=\"#\">top</a>"), "{html}");
        assert!(html.contains("<a href=\"#raw-id\">raw</a>"), "{html}");
        assert!(html.contains("<a href=\"https://example.com/#missing\">site</a>"), "{html}");
    }

    #[test]
    fn test_ordinary_documents_keep_their_section_links() {
        // No ITA-MD anchor or directive: a table of contents stays clickable.
        let md = "- [Install](#install)\n- [Usage](#usage)\n\n## Install\n\nText.\n";
        let html = markdown_to_html(md, None);
        assert!(html.contains("<a href=\"#install\">Install</a>"), "{html}");
        assert!(html.contains("<a href=\"#usage\">Usage</a>"), "{html}");
        // A directive makes it an ITA-MD source: the missing target is text.
        let source = "> 🔀 ⟦IF express⟧\n\nSee [usage](#usage).\n> 🔀 ⟦END⟧\n";
        let html = markdown_to_html(source, None);
        assert!(!html.contains("href=\"#usage\""), "{html}");
    }

    #[test]
    fn test_count_tbc_word_bounded() {
        assert_eq!(count_tbc("TBC"), 1);
        assert_eq!(count_tbc("x TBC y TBC (details)"), 2);
        assert_eq!(count_tbc("TBCX and XTBC and TBC_"), 0);
        assert_eq!(count_tbc("clean"), 0);
    }

    #[test]
    fn test_base64_encode_matches_known_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        for sample in [&b""[..], b"f", b"fo", b"foo", b"foob", b"\x00\xff\x80binary"] {
            assert_eq!(base64_decode(&base64_encode(sample)).as_deref(), Some(sample));
        }
        assert_eq!(base64_decode("Zm8").as_deref(), Some(&b"fo"[..]), "padding optional");
        assert_eq!(base64_decode("Zm9v!"), None);
        assert_eq!(base64_decode("Z"), None);
    }
}

//! Exported files: the source → deliverable step and the standalone HTML and
//! Word (DOCX) files a viewer saves.
//!
//! One place for what every "save as" produces, so the reader and the
//! converters cannot drift apart:
//!
//! * [`deliverable`] — the source-to-deliverable step: ITA-MD directives
//!   compiled for a fact set (fail closed) or stripped with every branch
//!   kept, then the working notes stripped ([`crate::strip_source_notes`]);
//! * [`inline_local_images`] — local `<img src>` paths become `data:` URIs;
//! * [`standalone_html`] — a self-contained light page that renders offline;
//! * [`mermaid_blocks`] / [`replace_mermaid_blocks`] — find the diagrams of a
//!   deliverable and swap them for pictures drawn by the caller;
//! * [`docx_bytes`] (feature `docx`) — a Word document built in-process by
//!   the `md2star-rs` library, no pandoc needed, styled like a blank document
//!   of the current Word ([`word_reference_docx`]).

use std::ops::Range;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};

use crate::itamd::{self, Diagnostic};
use crate::{md_options, render, strip_source_notes, wrap_html, AssetMode, PageOptions, RenderOptions};

/// A document ready to leave the source folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deliverable {
    /// The deliverable's Markdown: notes stripped, directives compiled or
    /// stripped.
    pub text: String,
    /// The text was compiled for a fact set (its stubs may be dimmed).
    pub compiled: bool,
    /// ITA-MD directives stripped without compiling (every branch kept):
    /// the result is still a source, not a copy for one configuration.
    pub uncompiled_directives: usize,
    /// The source asked for a table of contents (`[TABLE OF CONTENTS]`).
    pub wants_toc: bool,
    /// The ITA-MD settings of the source's folder (their stub wordings are
    /// the ones a compiled text holds); `None` without a usable settings
    /// file.
    pub settings: Option<itamd::Settings>,
    /// The source is an ITA-MD source ([`itamd::is_source`]): in Word its
    /// anchors go and its internal links become their words.
    pub itamd_source: bool,
}

/// The source → deliverable step. With `facts` the ITA-MD directives are
/// compiled for that fact set (the vocabulary and the settings are found
/// from `doc_dir`); any ITA-MD error stops the step. Without it the
/// directives are stripped with every branch kept and counted in
/// [`Deliverable::uncompiled_directives`].
pub fn deliverable(source: &str, doc_dir: &Path, facts: Option<&Path>) -> Result<Deliverable, Vec<Diagnostic>> {
    let compiled = match facts {
        Some(facts_path) => Some(itamd::compile_with_facts_file(source, Some(doc_dir), facts_path)?.text),
        None => None,
    };
    let stripped = strip_source_notes(compiled.as_deref().unwrap_or(source));
    Ok(Deliverable {
        text: stripped.text,
        compiled: compiled.is_some(),
        uncompiled_directives: if compiled.is_some() { 0 } else { stripped.itamd_directives },
        wants_toc: stripped.wants_toc,
        settings: itamd::settings_for(doc_dir).0,
        itamd_source: itamd::is_source(source),
    })
}

/// Replace `src="<local path>"` attributes with `data:` URIs for every local
/// image that exists on disk relative to `base_dir`. External URLs, anchors
/// and already-inlined images are left untouched; a missing file keeps its
/// path.
pub fn inline_local_images(body: &str, base_dir: &Path) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(idx) = rest.find("src=\"") {
        let (before, after) = rest.split_at(idx + 5);
        out.push_str(before);
        let Some(end) = after.find('"') else {
            out.push_str(after);
            return out;
        };
        let url = &after[..end];
        rest = &after[end..];
        if url.is_empty() || url.starts_with('#') || url.starts_with("//") || crate::has_uri_scheme(url) {
            out.push_str(url);
            continue;
        }
        let decoded = crate::percent_decode(url);
        let rel = Path::new(&decoded);
        let abs = if rel.is_absolute() { rel.to_path_buf() } else { base_dir.join(rel) };
        let abs = crate::normalize_path(&abs);
        match std::fs::read(&abs) {
            Ok(bytes) => {
                out.push_str(&format!("data:{};base64,{}", crate::mime_for(&abs), crate::base64_encode(&bytes)));
            }
            Err(_) => out.push_str(url),
        }
    }
    out.push_str(rest);
    out
}

/// A self-contained, light HTML page of a deliverable: the mermaid and
/// highlight.js bundles inlined and local images as `data:` URIs, so the
/// single file renders offline wherever it is opened.
pub fn standalone_html(doc: &Deliverable, base_dir: Option<&Path>, title: &str) -> String {
    let mut body = render(&doc.text, &RenderOptions::default()).body;
    if doc.compiled {
        body = itamd::dim_stubs(&body, doc.settings.as_ref());
    }
    if let Some(dir) = base_dir {
        body = inline_local_images(&body, dir);
    }
    wrap_html(
        &body,
        &PageOptions { dark_mode: false, title, assets: AssetMode::Embedded, extra_js: "", itamd_hidden: false },
    )
}

/// A ```` ```mermaid ```` diagram of a document: where its fenced block is
/// and the diagram's source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MermaidBlock {
    /// Byte range of the whole fenced block in the Markdown.
    pub range: Range<usize>,
    /// The diagram's source text.
    pub code: String,
}

/// Every mermaid diagram of `markdown`, in document order (code inside
/// other code blocks is not a diagram).
pub fn mermaid_blocks(markdown: &str) -> Vec<MermaidBlock> {
    let mut blocks = Vec::new();
    let mut current: Option<MermaidBlock> = None;
    for (event, range) in Parser::new_ext(markdown, md_options()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if crate::is_mermaid(&info) => {
                current = Some(MermaidBlock { range, code: String::new() });
            }
            Event::Text(text) => {
                if let Some(block) = current.as_mut() {
                    block.code.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(block) = current.take() {
                    blocks.push(block);
                }
            }
            _ => {}
        }
    }
    blocks
}

/// A diagram drawn as a picture file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramImage {
    /// The picture on disk (PNG).
    pub path: PathBuf,
    /// The width the picture is shown at, in CSS pixels (its natural size;
    /// a converter still caps it to the page width).
    pub width_px: u32,
}

/// `markdown` with the mermaid diagrams swapped for their pictures:
/// `images[i]` replaces the i-th diagram of [`mermaid_blocks`]; `None` (or a
/// missing entry) keeps that diagram's source.
pub fn replace_mermaid_blocks(markdown: &str, images: &[Option<DiagramImage>]) -> String {
    let blocks = mermaid_blocks(markdown);
    let mut out = String::with_capacity(markdown.len());
    let mut last = 0;
    for (block, image) in blocks.iter().zip(images.iter()) {
        let Some(image) = image else { continue };
        out.push_str(&markdown[last..block.range.start]);
        let path = image.path.to_string_lossy().replace('\\', "/");
        // No alt text: a converter would print it under the picture as a
        // caption, which the source never had.
        out.push_str(&format!("![](<{path}>){{width={}px}}\n", image.width_px));
        last = block.range.end;
    }
    out.push_str(&markdown[last..]);
    out
}

/// A non-fatal remark of the DOCX converter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    /// A short stable identifier, e.g. `mermaid-not-rendered`.
    pub code: String,
    /// The converter's explanation (English).
    pub message: String,
}

/// A Word document of a deliverable, built in-process (no pandoc). Relative
/// images resolve against `base_dir`; nothing is fetched from the network.
/// Returns the file's bytes and the converter's non-fatal remarks (e.g. a
/// mermaid diagram kept as its source text).
#[cfg(feature = "docx")]
pub fn docx_bytes(doc: &Deliverable, base_dir: Option<&Path>) -> Result<(Vec<u8>, Vec<Remark>), String> {
    use md2star_rs::ast::Block;

    // Word has no ITA-MD anchors: in an ITA-MD source they go, and internal
    // links become their words (external links stay links). Other documents
    // keep their `#section` links.
    let text = if doc.itamd_source {
        itamd::without_anchors_and_internal_links(&doc.text)
    } else {
        doc.text.clone()
    };
    let mut parsed = md2star_rs::reader::read(&text);
    separate_adjacent_tables(&mut parsed.blocks);
    let mut options = md2star_rs::Options::default();
    options.base_dir = base_dir.map(Path::to_path_buf);
    options.offline = true;
    options.toc = doc.wants_toc;
    options.reference_doc = Some(word_reference_docx()?.to_vec());
    let rendered =
        md2star_rs::render(&parsed, md2star_rs::Format::Docx, &options).map_err(|e| e.to_string())?;
    let remarks = parsed
        .warnings
        .iter()
        .chain(&rendered.warnings)
        .map(|w| Remark { code: w.code.to_string(), message: w.message.clone() })
        .collect();
    return Ok((rendered.bytes, remarks));

    /// Word merges two tables that touch into one: keep an empty paragraph
    /// between tables that follow each other, at every nesting level.
    fn separate_adjacent_tables(blocks: &mut Vec<Block>) {
        let mut i = 1;
        while i < blocks.len() {
            if matches!(blocks[i - 1], Block::Table { .. }) && matches!(blocks[i], Block::Table { .. }) {
                blocks.insert(i, Block::Paragraph(Vec::new()));
                i += 1;
            }
            i += 1;
        }
        for block in blocks.iter_mut() {
            match block {
                Block::BlockQuote(inner) | Block::Notes(inner) => separate_adjacent_tables(inner),
                Block::Div { content, .. } => separate_adjacent_tables(content),
                Block::List { items, .. } => {
                    items.iter_mut().for_each(|item| separate_adjacent_tables(&mut item.content))
                }
                _ => {}
            }
        }
    }
}

/// The Word template every exported document is built on: md2star-rs's own
/// template with its styles brought to what a blank document of the current
/// Word uses — body and heading fonts taken from the document theme (Aptos /
/// Aptos Display), Normal 11 pt, Heading 1 20 pt, Heading 2 16 pt, Heading 3
/// 14 pt, Title 28 pt — and code in Consolas 10 pt. Built once.
#[cfg(feature = "docx")]
pub fn word_reference_docx() -> Result<&'static [u8], String> {
    static TEMPLATE: std::sync::OnceLock<Result<Vec<u8>, String>> = std::sync::OnceLock::new();
    TEMPLATE.get_or_init(build_word_reference).as_deref().map_err(Clone::clone)
}

#[cfg(feature = "docx")]
fn build_word_reference() -> Result<Vec<u8>, String> {
    use std::io::{Cursor, Read, Write};
    let err = |e: &dyn std::fmt::Display| crate::t!("Szablon Worda: {e}", "Word template: {e}");
    let mut source = zip::ZipArchive::new(Cursor::new(md2star_rs::templates::DEFAULT_DOCX)).map_err(|e| err(&e))?;
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for i in 0..source.len() {
        let mut part = source.by_index(i).map_err(|e| err(&e))?;
        let name = part.name().to_string();
        if part.is_dir() {
            out.add_directory(name, options).map_err(|e| err(&e))?;
            continue;
        }
        let mut data = Vec::new();
        part.read_to_end(&mut data).map_err(|e| err(&e))?;
        if name == "word/styles.xml" {
            data = word_styles(&String::from_utf8_lossy(&data)).into_bytes();
        }
        out.start_file(name, options).map_err(|e| err(&e))?;
        out.write_all(&data).map_err(|e| err(&e))?;
    }
    Ok(out.finish().map_err(|e| err(&e))?.into_inner())
}

/// The template's `styles.xml` with Word's standard fonts and sizes (see
/// [`word_reference_docx`]). Every `<w:style>` is rewritten on its own.
#[cfg(any(feature = "docx", test))]
fn word_styles(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(start) = rest.find("<w:style ") {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail.find("</w:style>").map_or(tail.len(), |e| e + "</w:style>".len());
        out.push_str(&word_style(&tail[..end]));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(any(feature = "docx", test))]
fn word_style(style: &str) -> String {
    let id = style
        .split_once("w:styleId=\"")
        .and_then(|(_, r)| r.split_once('"'))
        .map_or("", |(id, _)| id);
    let mut s = style.to_string();
    // Heading faces (Medium / SemiBold cuts) follow the theme's heading
    // font, the plain face its body font; Courier New becomes Consolas.
    for (face, theme) in [("Montserrat Medium", "major"), ("Montserrat SemiBold", "major"), ("Montserrat", "minor")] {
        s = s
            .replace(&format!("w:ascii=\"{face}\""), &format!("w:asciiTheme=\"{theme}HAnsi\""))
            .replace(&format!("w:hAnsi=\"{face}\""), &format!("w:hAnsiTheme=\"{theme}HAnsi\""));
    }
    s = s.replace("\"Courier New\"", "\"Consolas\"");
    let size = match id {
        "Normal" => Some(22),
        "Heading1" | "Heading1Char" => Some(40),
        "Title" | "TitleChar" => Some(56),
        "SourceCode" => Some(20),
        _ if s.contains("\"Consolas\"") => Some(20),
        _ => None,
    };
    match size {
        Some(half_points) => set_size(&s, half_points),
        None => s,
    }
}

/// Set a style's font size (in half-points), adding it when the style has
/// none.
#[cfg(any(feature = "docx", test))]
fn set_size(style: &str, half_points: u32) -> String {
    let set = |s: &str, tag: &str| -> Option<String> {
        let open = format!("<{tag} w:val=\"");
        let at = s.find(&open)? + open.len();
        let end = at + s[at..].find('"')?;
        Some(format!("{}{half_points}{}", &s[..at], &s[end..]))
    };
    let mut s = style.to_string();
    match set(&s, "w:sz") {
        Some(changed) => s = changed,
        None => {
            let sz = format!("<w:sz w:val=\"{half_points}\"/>");
            s = match s.find("</w:rPr>") {
                Some(at) => format!("{}{sz}{}", &s[..at], &s[at..]),
                None => s.replacen("</w:style>", &format!("<w:rPr>{sz}</w:rPr></w:style>"), 1),
            };
        }
    }
    if let Some(changed) = set(&s, "w:szCs") {
        s = changed;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("md_core_export_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_deliverable_strips_notes_and_counts_uncompiled_directives() {
        let dir = temp_dir("deliv");
        let src = "# T\n\n> 📝 **[WORKING NOTE]** remove me\n\n> 🧭 **[TABLE OF CONTENTS]** auto\n\n> 🔀 ⟦IF express⟧\n\nOnly with express.\n> 🔀 ⟦END⟧\n\nBody.\n";
        let d = deliverable(src, &dir, None).unwrap();
        assert!(!d.text.contains("WORKING NOTE") && !d.text.contains("IF"), "{}", d.text);
        assert!(d.text.contains("Only with express.") && d.text.contains("Body."));
        assert_eq!(d.uncompiled_directives, 2);
        assert!(d.wants_toc && !d.compiled && d.settings.is_none());
        assert!(d.itamd_source);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_only_itamd_sources_lose_internal_links_in_word() {
        let dir = temp_dir("itamd_source");
        let plain_doc = deliverable("# Guide\n\nSee [install](#install).\n\n## Install\n", &dir, None).unwrap();
        assert!(!plain_doc.itamd_source);
        let anchored = deliverable("## {#install} Install\n\nSee [install](#install).\n", &dir, None).unwrap();
        assert!(anchored.itamd_source);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_deliverable_compiles_for_a_fact_set_and_fails_closed() {
        let dir = temp_dir("compile");
        let src = "> 🔀 ⟦JEŻELI express⟧\n\n6. **Express.** Next day.\n> 🔀 ⟦KONIEC⟧\n";
        std::fs::write(dir.join("f.json"), r#"{"express": false}"#).unwrap();
        let d = deliverable(src, &dir, Some(&dir.join("f.json"))).unwrap();
        assert!(d.compiled && d.uncompiled_directives == 0);
        assert!(d.text.contains("6. Nie dotyczy."), "{}", d.text);
        // A fact set that cannot be read stops the step (fail closed).
        let err = deliverable(src, &dir, Some(&dir.join("missing.json"))).unwrap_err();
        assert!(err.iter().any(|e| e.code == "IMD-506"));
        // The settings next to the source give the stub wording, and the
        // HTML export dims exactly that wording.
        std::fs::write(dir.join(itamd::SETTINGS_FILE), r#"{"stubs": {"block": "Not offered."}}"#).unwrap();
        let d = deliverable(src, &dir, Some(&dir.join("f.json"))).unwrap();
        assert!(d.text.contains("6. Not offered."), "{}", d.text);
        let html = standalone_html(&d, None, "x.md");
        assert!(html.contains("<li><span class=\"imd-nd\">Not offered.</span></li>"), "{html}");
        // A broken settings file stops the step too.
        std::fs::write(dir.join(itamd::SETTINGS_FILE), "{").unwrap();
        let err = deliverable(src, &dir, Some(&dir.join("f.json"))).unwrap_err();
        assert!(err.iter().any(|e| e.code == "IMD-507"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_standalone_html_turns_anchors_into_ids() {
        let dir = temp_dir("anchors_html");
        let d = deliverable("## {#intro} Intro\n\nSee [the intro](#intro) and [gone](#gone).\n", &dir, None).unwrap();
        let html = standalone_html(&d, None, "x.md");
        assert!(html.contains("<h2 id=\"intro\">Intro</h2>"), "{html}");
        assert!(html.contains("<a href=\"#intro\">the intro</a> and gone."), "{html}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "docx")]
    #[test]
    fn test_docx_bytes_drops_anchors_and_internal_links() {
        let dir = temp_dir("anchors_docx");
        let src = "## {#intro} Intro\n\n1. {#express} Express.\n\nSee [the intro](#intro) and [the site](https://example.com).\n";
        let d = deliverable(src, &dir, None).unwrap();
        let (bytes, _) = docx_bytes(&d, Some(&dir)).unwrap();
        let xml = docx_part(&bytes, "word/document.xml");
        assert!(!xml.contains("{#"), "anchors are removed");
        assert!(xml.contains("the intro") && xml.contains("the site"));
        assert_eq!(xml.matches("<w:hyperlink").count(), 1, "only the external link stays a link: {xml}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_inline_local_images_embeds_existing_files_only() {
        let dir = temp_dir("inline");
        std::fs::write(dir.join("a b.png"), [0x89, b'P', b'N', b'G']).unwrap();
        let body = r#"<img src="a%20b.png"><img src="missing.png"><img src="https://x/y.png"><img src="data:image/png;base64,AA">"#;
        let out = inline_local_images(body, &dir);
        assert!(out.contains("src=\"data:image/png;base64,iVBORw==\""), "{out}");
        assert!(out.contains("src=\"missing.png\""));
        assert!(out.contains("src=\"https://x/y.png\""));
        assert!(out.contains("src=\"data:image/png;base64,AA\""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_standalone_html_is_self_contained_and_light() {
        let dir = temp_dir("html");
        std::fs::write(dir.join("p.png"), [1, 2, 3]).unwrap();
        let d = deliverable("# Tytuł\n\n![x](p.png)\n\n```rust\nfn a() {}\n```\n", &dir, None).unwrap();
        let html = standalone_html(&d, Some(&dir), "doc.md");
        assert!(html.starts_with("<!DOCTYPE html>"), "{}", &html[..40]);
        assert!(html.contains("<title>doc.md</title>"));
        assert!(html.contains("data:image/png;base64,AQID"));
        assert!(html.contains("#ffffff"), "light page");
        // highlight.js is inlined, nothing is loaded from a CDN.
        assert!(!html.contains("cdn.jsdelivr") && !html.contains("<script src="), "no external scripts");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One part of a .docx (a zip) as text.
    #[cfg(feature = "docx")]
    fn docx_part(bytes: &[u8], name: &str) -> String {
        use std::io::Read;
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a .docx is a zip");
        let mut part = archive.by_name(name).expect("part present");
        let mut text = String::new();
        part.read_to_string(&mut text).unwrap();
        text
    }

    #[cfg(feature = "docx")]
    #[test]
    fn test_docx_bytes_keeps_structure_and_separates_tables() {
        let dir = temp_dir("docx");
        // A real PNG (1x1) so the picture is embedded, not reported missing.
        let png: [u8; 67] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00,
            0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00,
            0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01,
            0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        std::fs::write(dir.join("p.png"), png).unwrap();
        let src = "# Tytuł\n\n## Rozdział\n\nTekst z przypisem.[^1]\n\n![obraz](p.png)\n\n\
                   | A | B |\n|---|---|\n| 1 | 2 |\n\n| C |\n|---|\n| 3 |\n\n- jeden\n- dwa\n\n[^1]: Przypis.\n";
        let d = deliverable(src, &dir, None).unwrap();
        let (bytes, remarks) = docx_bytes(&d, Some(&dir)).unwrap();
        assert!(remarks.is_empty(), "{remarks:?}");
        let xml = docx_part(&bytes, "word/document.xml");
        assert!(xml.contains("Rozdział") && xml.contains("jeden") && xml.contains("dwa"));
        assert!(xml.contains("Heading2"), "the second-level heading keeps its Word style");
        assert_eq!(xml.matches("<w:footnoteReference").count(), 1);
        assert_eq!(xml.matches("<w:drawing>").count(), 1, "the local image is embedded");
        // The two tables stay two tables: Word would merge touching ones.
        assert_eq!(xml.matches("<w:tbl>").count(), 2);
        assert_eq!(xml.matches("</w:tbl><w:tbl>").count(), 0);
        assert!(docx_part(&bytes, "word/footnotes.xml").contains("Przypis."));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_mermaid_blocks_are_found_and_replaced() {
        let md = "# A\n\n```mermaid\ngraph TD; A-->B\n```\n\n```rust\nlet x = 1;\n```\n\n> ```mermaid\n> graph LR; C-->D\n> ```\n\nEnd.\n";
        let blocks = mermaid_blocks(md);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].code, "graph TD; A-->B\n");
        assert!(blocks[1].code.contains("C-->D"));
        let img = |p: &str| Some(DiagramImage { path: PathBuf::from(p), width_px: 320 });
        // The second diagram has no picture: it keeps its source.
        let out = replace_mermaid_blocks(md, &[img("C:\\tmp\\d 1.png"), None]);
        assert!(out.contains("![](<C:/tmp/d 1.png>){width=320px}\n"), "{out}");
        assert!(!out.contains("A-->B") && out.contains("C-->D") && out.contains("let x = 1;") && out.contains("End."));
    }

    #[test]
    fn test_word_styles_use_word_defaults() {
        let xml = concat!(
            "<w:styles><w:docDefaults/>",
            r#"<w:style w:type="paragraph" w:styleId="Normal"><w:rPr><w:rFonts w:ascii="Montserrat" w:hAnsi="Montserrat"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>"#,
            r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:rPr><w:rFonts w:ascii="Montserrat Medium" w:hAnsi="Montserrat Medium"/><w:sz w:val="36"/></w:rPr></w:style>"#,
            r#"<w:style w:type="paragraph" w:styleId="SourceCode"><w:rPr><w:rFonts w:ascii="Courier New" w:hAnsi="Courier New"/></w:rPr></w:style>"#,
            r#"<w:style w:type="paragraph" w:styleId="Compact"><w:pPr/></w:style>"#,
            "</w:styles>"
        );
        let out = word_styles(xml);
        assert!(!out.contains("Montserrat") && !out.contains("Courier"), "{out}");
        assert!(out.contains(r#"w:styleId="Normal"><w:rPr><w:rFonts w:asciiTheme="minorHAnsi" w:hAnsiTheme="minorHAnsi"/><w:sz w:val="22"/><w:szCs w:val="22"/>"#), "{out}");
        assert!(out.contains(r#"<w:rFonts w:asciiTheme="majorHAnsi" w:hAnsiTheme="majorHAnsi"/><w:sz w:val="40"/>"#), "{out}");
        assert!(out.contains(r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/><w:sz w:val="20"/></w:rPr>"#), "{out}");
        assert!(out.contains(r#"w:styleId="Compact"><w:pPr/></w:style>"#), "untouched styles stay as they were");
    }

    #[cfg(feature = "docx")]
    #[test]
    fn test_exported_docx_has_word_fonts_and_diagram_pictures() {
        let dir = temp_dir("fonts");
        let png: [u8; 67] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00,
            0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00,
            0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01,
            0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        let diagram = dir.join("diagram 1.png");
        std::fs::write(&diagram, png).unwrap();
        let mut d = deliverable("# T\n\nText.\n\n```mermaid\ngraph TD; A-->B\n```\n", &dir, None).unwrap();
        d.text = replace_mermaid_blocks(&d.text, &[Some(DiagramImage { path: diagram, width_px: 400 })]);
        let (bytes, remarks) = docx_bytes(&d, Some(&dir)).unwrap();
        assert!(remarks.is_empty(), "the diagram is a picture, not code: {remarks:?}");
        let xml = docx_part(&bytes, "word/document.xml");
        assert_eq!(xml.matches("<w:drawing>").count(), 1);
        assert!(!xml.contains("ImageCaption"), "no caption under the diagram");
        let styles = docx_part(&bytes, "word/styles.xml");
        assert!(!styles.contains("Montserrat") && !styles.contains("Courier New"));
        let normal = &styles[styles.find(r#"w:styleId="Normal""#).unwrap()..];
        let normal = &normal[..normal.find("</w:style>").unwrap()];
        assert!(normal.contains("minorHAnsi") && normal.contains(r#"<w:sz w:val="22"/>"#), "{normal}");
        assert!(docx_part(&bytes, "word/theme/theme1.xml").contains(r#"<a:latin typeface="Aptos""#));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "docx")]
    #[test]
    fn test_docx_bytes_honours_the_toc_marker() {
        let dir = temp_dir("toc");
        let d = deliverable("> 🧭 **[TABLE OF CONTENTS]** auto\n\n# A\n\n## B\n", &dir, None).unwrap();
        assert!(d.wants_toc);
        let (bytes, _) = docx_bytes(&d, Some(&dir)).unwrap();
        assert!(docx_part(&bytes, "word/document.xml").contains("TOC \\o"), "a Word TOC field");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

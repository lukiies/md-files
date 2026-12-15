//! ITA-MD 1.1 anchors and internal links.
//!
//! A unit (a heading, a list item, a paragraph, a table row) carries an
//! anchor `{#id}` at the start of its text, after the block's markers (and
//! after a row directive in a table row's first cell), followed by exactly
//! one space; `id` is `[a-z][a-z0-9]*(-[a-z0-9]+)*`. Other text refers to it
//! with an internal link `[words](#id)`.
//!
//! The compiler leaves anchors and links as they are. The HTML renderer
//! removes `{#id} ` and gives the element `id="id"`; a link to an anchor the
//! document does not have is printed as its words only. A Word export
//! removes anchors and prints internal links as their words. [`plain`] is the
//! text without either (for comparing texts).

use std::collections::BTreeSet;
use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

/// True if `id` is a valid anchor name: `[a-z][a-z0-9]*(-[a-z0-9]+)*`.
pub fn is_anchor_id(id: &str) -> bool {
    let b = id.as_bytes();
    if !b.first().is_some_and(u8::is_ascii_lowercase) || b.last() == Some(&b'-') {
        return false;
    }
    let mut prev_dash = false;
    for &c in b {
        match c {
            b'a'..=b'z' | b'0'..=b'9' => prev_dash = false,
            b'-' if !prev_dash => prev_dash = true,
            _ => return false,
        }
    }
    true
}

/// The anchor at the start of a unit's text: `(byte range of "{#id} " in
/// text, id)`. A row directive (`⟦…⟧`) may stand before it.
pub fn anchor_at(text: &str) -> Option<(Range<usize>, &str)> {
    let start = match text.strip_prefix('⟦') {
        Some(rest) => text.len() - rest.len() + rest.find('⟧')? + '⟧'.len_utf8(),
        None => 0,
    };
    let rest = text[start..].strip_prefix("{#")?;
    let close = rest.find('}')?;
    let id = &rest[..close];
    let after = &rest[close + 1..];
    // Exactly one space after the brace.
    if !is_anchor_id(id) || !after.starts_with(' ') || after[1..].starts_with(' ') {
        return None;
    }
    Some((start..start + 2 + close + 2, id))
}

/// One anchor of a parsed document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Site {
    /// Index of the event that opens the unit (heading, paragraph, item,
    /// table head or row).
    pub element: usize,
    /// Index of the text event that holds the anchor.
    pub text: usize,
    /// Byte range of `{#id} ` within that text event.
    pub range: Range<usize>,
    pub id: String,
}

/// Every anchor of `events` (one parsed document), in document order.
pub(crate) fn sites<T>(events: &[(Event, T)]) -> Vec<Site> {
    let mut out = Vec::new();
    let mut skip: Option<usize> = None;
    for (i, (event, _)) in events.iter().enumerate() {
        if skip == Some(i) {
            continue;
        }
        let first_text = match event {
            Event::Start(Tag::Heading { .. } | Tag::Paragraph) => i + 1,
            Event::Start(Tag::Item) => match events.get(i + 1) {
                // A loose item: its first paragraph belongs to the item.
                Some((Event::Start(Tag::Paragraph), _)) => {
                    skip = Some(i + 1);
                    i + 2
                }
                _ => i + 1,
            },
            Event::Start(Tag::TableHead | Tag::TableRow) => match events.get(i + 1) {
                Some((Event::Start(Tag::TableCell), _)) => i + 2,
                _ => continue,
            },
            _ => continue,
        };
        if let Some((Event::Text(text), _)) = events.get(first_text) {
            if let Some((range, id)) = anchor_at(text) {
                out.push(Site { element: i, text: first_text, range, id: id.to_string() });
            }
        }
    }
    out
}

/// The `id`/`name` attributes of the raw HTML in `events` (targets a link
/// may point to besides the anchors).
pub(crate) fn html_ids<T>(events: &[(Event, T)]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (event, _) in events {
        let (Event::Html(html) | Event::InlineHtml(html)) = event else { continue };
        for attr in [" id=\"", " name=\""] {
            for (at, _) in html.match_indices(attr) {
                let rest = &html[at + attr.len()..];
                if let Some(end) = rest.find('"') {
                    out.insert(rest[..end].to_string());
                }
            }
        }
    }
    out
}

/// Every anchor of a Markdown source with its 1-based line (code blocks and
/// code spans excluded), in document order.
pub(crate) fn anchors_with_lines(markdown: &str) -> Vec<(String, usize)> {
    let events: Vec<(Event, Range<usize>)> = Parser::new_ext(markdown, crate::md_options()).into_offset_iter().collect();
    sites(&events)
        .into_iter()
        .map(|s| {
            let at = events[s.text].1.start;
            (s.id, markdown[..at.min(markdown.len())].matches('\n').count() + 1)
        })
        .collect()
}

/// `markdown` for print (a Word document): anchors removed, internal links
/// (`[words](#id)`) replaced by their words; external links stay.
pub fn without_anchors_and_internal_links(markdown: &str) -> String {
    let events: Vec<(Event, Range<usize>)> = Parser::new_ext(markdown, crate::md_options()).into_offset_iter().collect();
    // Byte ranges of the source to drop.
    let mut cuts: Vec<Range<usize>> = Vec::new();
    for s in sites(&events) {
        let text_start = events[s.text].1.start;
        let at = text_start + s.range.start;
        let end = text_start + s.range.end;
        if markdown.get(at..end).is_some_and(|t| t.starts_with("{#")) {
            cuts.push(at..end);
        }
    }
    let mut i = 0;
    while i < events.len() {
        if let (Event::Start(Tag::Link { dest_url, .. }), whole) = &events[i] {
            if dest_url.starts_with('#') {
                let close = (i + 1..events.len()).find(|&k| matches!(events[k].0, Event::End(TagEnd::Link)));
                if let Some(close) = close {
                    let inner = events[i + 1..close].iter().map(|(_, r)| r.clone());
                    let (lo, hi) = inner.fold((usize::MAX, 0), |(lo, hi), r| (lo.min(r.start), hi.max(r.end)));
                    if lo == usize::MAX {
                        cuts.push(whole.clone());
                    } else {
                        cuts.push(whole.start..lo);
                        cuts.push(hi..whole.end);
                    }
                    i = close;
                }
            }
        }
        i += 1;
    }
    cuts.sort_by_key(|r| r.start);
    let mut out = String::with_capacity(markdown.len());
    let mut pos = 0;
    for c in cuts {
        if c.start < pos {
            continue;
        }
        out.push_str(&markdown[pos..c.start]);
        pos = c.end;
    }
    out.push_str(&markdown[pos..]);
    out
}

/// `text` with every anchor `{#id} ` (the anchor and the one space after
/// it) removed, wherever it stands: `\{#id\} ` with `id` as in
/// [`is_anchor_id`]. A stub (a unit its directive removed) is no link target,
/// so the compiler builds stubs from this text.
pub fn strip_anchors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("{#") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let len = tail[2..]
            .find('}')
            .filter(|&close| is_anchor_id(&tail[2..2 + close]) && tail[2 + close + 1..].starts_with(' '))
            .map(|close| 2 + close + 2);
        match len {
            Some(len) => rest = &tail[len..],
            None => {
                out.push_str("{#");
                rest = &tail[2..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The plain text of `text` for comparing texts (`Plain()` of ITA-MD 1.1):
/// every anchor `{#id} ` removed, then every ITA-MD link replaced by its
/// words. An ITA-MD link is `[words](#id)` or `[words](https://…)`; its
/// words hold no brackets (`**` allowed). Any other link stays as written.
/// The same patterns as the reference implementation of the standard, so
/// both give the same text byte for byte.
pub fn plain(text: &str) -> String {
    let text = strip_anchors(text);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find('[') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        match itamd_link_at(tail) {
            Some((words, len)) => {
                out.push_str(words);
                rest = &tail[len..];
            }
            None => {
                out.push('[');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// An ITA-MD link `[words](#id)` or `[words](https://…)` at the start of
/// `text`: its words and the length of the whole link. Mirrors the pattern
/// `\[((?:[^\[\]]|\*\*)+?)\]\(((?:#[a-z][a-z0-9-]*)|(?:https://[^\s()]+(?:\([^\s()]*\))?[^\s()]*))\)`.
fn itamd_link_at(text: &str) -> Option<(&str, usize)> {
    let body = text.strip_prefix('[')?;
    let close = body.find(['[', ']'])?;
    if close == 0 || !body[close..].starts_with(']') {
        return None;
    }
    let words = &body[..close];
    let target = body[close + 1..].strip_prefix('(')?;
    let target_len = internal_target_len(target).or_else(|| external_target_len(target))?;
    // "[" + words + "](" + target + ")"
    Some((words, 1 + close + 2 + target_len + 1))
}

/// `#[a-z][a-z0-9-]*` followed by `)`: the length of the target.
fn internal_target_len(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    if b.first() != Some(&b'#') || !b.get(1).is_some_and(u8::is_ascii_lowercase) {
        return None;
    }
    let len = 2 + b[2..].iter().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || **c == b'-').count();
    (b.get(len) == Some(&b')')).then_some(len)
}

/// `https://[^\s()]+(?:\([^\s()]*\))?[^\s()]*` followed by `)`: the length
/// of the target.
fn external_target_len(t: &str) -> Option<usize> {
    let plain_run = |s: &str| s.find(|c: char| c.is_whitespace() || c == '(' || c == ')').unwrap_or(s.len());
    let rest = t.strip_prefix("https://")?;
    let first = plain_run(rest);
    if first == 0 {
        return None;
    }
    let mut len = "https://".len() + first;
    // The optional `( … )` group, then a further run.
    if let Some(group) = t[len..].strip_prefix('(') {
        let inner = plain_run(group);
        if group[inner..].starts_with(')') {
            let after = len + 1 + inner + 1;
            let run = plain_run(&t[after..]);
            if t[after + run..].starts_with(')') {
                return Some(after + run);
            }
        }
        return None;
    }
    len += plain_run(&t[len..]);
    t[len..].starts_with(')').then_some(len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anchor_ids() {
        for ok in ["a", "express-delivery", "s2", "a1-b2-c3"] {
            assert!(is_anchor_id(ok), "{ok}");
        }
        for bad in ["", "A", "1a", "a--b", "a-", "-a", "a_b", "ą"] {
            assert!(!is_anchor_id(bad), "{bad}");
        }
    }

    #[test]
    fn test_anchor_at_the_start_of_a_unit() {
        assert_eq!(anchor_at("{#express} Express delivery."), Some((0..11, "express")));
        assert_eq!(anchor_at("⟦ROW express⟧{#row-a} text"), Some((17..26, "row-a")));
        assert_eq!(anchor_at("{#express}text"), None);
        assert_eq!(anchor_at("{#express}  two spaces"), None);
        assert_eq!(anchor_at("{#Express} x"), None);
        assert_eq!(anchor_at("text {#express} x"), None);
    }

    #[test]
    fn test_anchors_are_found_in_every_kind_of_unit() {
        let md = "## {#intro} Intro\n\n{#para} A paragraph.\n\n1. {#item-one} First.\n2. Second.\n\n- {#loose} Loose.\n\n  More.\n\n| {#head} H | x |\n|---|---|\n| {#row} a | b |\n| ⟦ROW express⟧{#row-two} c | d |\n\n```\n{#code} not an anchor\n```\n\nText {#middle} not at the start.\n";
        let found: Vec<(String, usize)> = anchors_with_lines(md);
        let ids: Vec<&str> = found.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["intro", "para", "item-one", "loose", "head", "row", "row-two"]);
        assert_eq!(found[2].1, 5);
        assert_eq!(found[6].1, 15);
    }

    #[test]
    fn test_print_text_drops_anchors_and_internal_links_only() {
        let md = "## {#intro} Intro\n\nSee [the intro](#intro), [**bold**](#x) and [the site](https://example.com).\n\n`{#code} [x](#y)`\n";
        assert_eq!(
            without_anchors_and_internal_links(md),
            "## Intro\n\nSee the intro, **bold** and [the site](https://example.com).\n\n`{#code} [x](#y)`\n"
        );
    }

    #[test]
    fn test_plain() {
        assert_eq!(plain("{#express} Express, see [delivery](#delivery) or [site](https://x.y)."), "Express, see delivery or site.");
        assert_eq!(plain("![pic](a.png) and [x] alone and {#bad}x"), "![pic](a.png) and [x] alone and {#bad}x");
        assert_eq!(plain("a {#mid} b"), "a b");
        // Only `#id` and `https://` links are ITA-MD links; others stay.
        assert_eq!(plain("[file](docs/a.md), [up](#Up), [web](http://x.y)"), "[file](docs/a.md), [up](#Up), [web](http://x.y)");
        assert_eq!(plain("[**the** rule](#s-2) and [law](https://x.y/a(1)b)."), "**the** rule and law.");
        // Words hold no brackets; a target holds no spaces.
        assert_eq!(plain("[nested [x]](#y) [two](https://x.y/a b)"), "[nested [x]](#y) [two](https://x.y/a b)");
        assert_eq!(plain("[a](https://x.y/a(1) [b](#b)"), "[a](https://x.y/a(1) b");
    }

    #[test]
    fn test_strip_anchors_anywhere() {
        assert_eq!(strip_anchors("## {#intro} Intro {#x} y"), "## Intro y");
        assert_eq!(strip_anchors("{#Bad} x {#a}y {#"), "{#Bad} x {#a}y {#");
        assert_eq!(strip_anchors("| ⟦ROW a⟧{#row-a} cell |"), "| ⟦ROW a⟧cell |");
    }
}

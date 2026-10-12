//! The handbooks' examples are tests. Every fenced code block whose info
//! string carries an `itamd…` tag is checked against this implementation,
//! so the handbooks (the single source of knowledge about the standard) and
//! the code cannot drift apart. There are two handbooks with the same
//! content: `docs/ITA-MD/handbook-ITA-MD.md` (English, read with English
//! messages) and `docs/ITA-MD/podrecznik-ITA-MD.md` (Polish, read with
//! Polish messages); a handbook file that does not exist is skipped.
//!
//! Tags and attributes, English (Polish):
//!
//! * `markdown itamd id=X expect=ok|IMD-nnn[,…] [vocabulary=V] [settings=S]
//!   [file=P]` (`oczekuj=`, `slownik=`, `ustawienia=`, `plik=`) — a source;
//!   `check_with` must report exactly those codes (`ok`: nothing);
//! * `markdown itamd-stripped source=X` (`itamd-bez-dyrektyw zrodlo=X`) —
//!   `strip_directives(X)`;
//! * `markdown itamd-output source=X facts=F [vocabulary=V] [settings=S]`
//!   (`itamd-egzemplarz zrodlo= fakty=`) — `compile`;
//! * `text itamd-compile-error source=X facts=F …` (`itamd-kompilacja`) —
//!   compilation fails with the codes that open the block's lines, each
//!   line printed exactly as the diagnostic prints;
//! * `json itamd-vocabulary id=V [expect=…] [file=P]` (`itamd-slownik`) — a
//!   vocabulary;
//! * `json itamd-settings id=S [expect=…] [file=P]` (`itamd-ustawienia`) —
//!   a settings file;
//! * `json itamd-facts id=F [expect=…] [file=P]` (`itamd-fakty`) — a fact
//!   set;
//! * `text itamd-expression expect=ok|IMD-401` (`itamd-wyrazenie`) — one
//!   expression per line.
//!
//! `file=P` ties an example to a file under `docs/ITA-MD/`: both must be
//! identical.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};

use super::*;
use crate::i18n::{with_lang, Lang};

fn docs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ITA-MD")
}

/// One handbook: its file and language.
struct Handbook {
    file: &'static str,
    lang: Lang,
}

const HANDBOOKS: [Handbook; 2] = [
    Handbook { file: "handbook-ITA-MD.md", lang: Lang::En },
    Handbook { file: "podrecznik-ITA-MD.md", lang: Lang::Pl },
];

/// The handbooks that exist, with their text (LF line endings: a Windows
/// checkout may have CRLF, and the examples are compared byte for byte with
/// LF compiler output).
fn handbooks() -> Vec<(&'static Handbook, String)> {
    HANDBOOKS
        .iter()
        .filter_map(|h| std::fs::read_to_string(docs_dir().join(h.file)).ok().map(|t| (h, t.replace("\r\n", "\n"))))
        .collect()
}

/// The example tags: (English, Polish) for each kind.
const TAGS: [(&str, &str); 8] = [
    ("itamd", "itamd"),
    ("itamd-stripped", "itamd-bez-dyrektyw"),
    ("itamd-output", "itamd-egzemplarz"),
    ("itamd-compile-error", "itamd-kompilacja"),
    ("itamd-vocabulary", "itamd-slownik"),
    ("itamd-settings", "itamd-ustawienia"),
    ("itamd-facts", "itamd-fakty"),
    ("itamd-expression", "itamd-wyrazenie"),
];

/// The attributes: (English, Polish).
const ATTRS: [(&str, &str); 6] = [
    ("expect", "oczekuj"),
    ("source", "zrodlo"),
    ("facts", "fakty"),
    ("vocabulary", "slownik"),
    ("file", "plik"),
    ("settings", "ustawienia"),
];

struct Block {
    lang: String,
    /// The tag in its English spelling.
    tag: String,
    /// The attributes under their English names.
    attrs: BTreeMap<String, String>,
    text: String,
    line: usize,
    handbook: &'static str,
}

impl Block {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.get(key).map(String::as_str)
    }

    fn need(&self, key: &str) -> &str {
        self.attr(key).unwrap_or_else(|| panic!("{}: `{}` needs `{key}=`", self.place(), self.tag))
    }

    /// Expected codes: `None` for "ok", the set of codes otherwise.
    fn expected(&self) -> BTreeSet<String> {
        match self.attr("expect") {
            None | Some("ok") => BTreeSet::new(),
            Some(list) => list.split(',').map(str::to_string).collect(),
        }
    }

    fn place(&self) -> String {
        format!(
            "{} line {} ({} {})",
            self.handbook,
            self.line,
            self.tag,
            self.attr("id").or(self.attr("source")).unwrap_or("")
        )
    }
}

/// The tagged examples of one handbook text, tags and attributes in their
/// English spelling. A tag or attribute of the other language is an error
/// (one handbook, one language).
fn blocks(handbook: &Handbook, text: &str) -> Vec<Block> {
    let pick = |pair: &(&'static str, &'static str)| -> &'static str { if handbook.lang == Lang::En { pair.0 } else { pair.1 } };
    let mut out = Vec::new();
    let mut current: Option<Block> = None;
    for (event, range) in Parser::new_ext(text, crate::md_options()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let mut words = info.split_whitespace();
                let lang = words.next().unwrap_or("").to_string();
                let written = words.next().unwrap_or("").to_string();
                let line = text[..range.start].matches('\n').count() + 1;
                let tag = match TAGS.iter().find(|p| pick(p) == written) {
                    Some(p) => p.0.to_string(),
                    None => written,
                };
                let attrs = words
                    .filter_map(|w| w.split_once('='))
                    .map(|(k, v)| {
                        let key = ATTRS.iter().find(|p| pick(p) == k).map_or(k, |p| p.0);
                        (key.to_string(), v.to_string())
                    })
                    .collect();
                current = Some(Block { lang, tag, attrs, text: String::new(), line, handbook: handbook.file });
            }
            Event::Text(t) => {
                if let Some(b) = current.as_mut() {
                    b.text.push_str(&t);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(b) = current.take() {
                    if b.tag.starts_with("itamd") {
                        out.push(b);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn codes(diags: &[Diagnostic]) -> BTreeSet<String> {
    diags.iter().map(|d| d.code.to_string()).collect()
}

/// Named sources, vocabularies, settings and fact sets of a handbook.
struct Registry {
    sources: BTreeMap<String, String>,
    vocabularies: BTreeMap<String, Vocabulary>,
    settings: BTreeMap<String, Settings>,
    facts: BTreeMap<String, Facts>,
}

fn registry(all: &[Block]) -> Registry {
    let mut r = Registry { sources: BTreeMap::new(), vocabularies: BTreeMap::new(), settings: BTreeMap::new(), facts: BTreeMap::new() };
    for b in all {
        let Some(id) = b.attr("id") else { continue };
        let fresh = match b.tag.as_str() {
            "itamd" => r.sources.insert(id.to_string(), b.text.clone()).is_none(),
            "itamd-vocabulary" => match Vocabulary::parse(&b.text) {
                Ok(v) => r.vocabularies.insert(id.to_string(), v).is_none(),
                Err(_) => true,
            },
            "itamd-settings" => match Settings::parse(&b.text) {
                Ok(s) => r.settings.insert(id.to_string(), s).is_none(),
                Err(_) => true,
            },
            "itamd-facts" => match parse_facts(&b.text) {
                Ok(f) => r.facts.insert(id.to_string(), f).is_none(),
                Err(_) => true,
            },
            _ => true,
        };
        assert!(fresh, "{}: duplicate id `{id}`", b.place());
    }
    r
}

/// Every failing example of one handbook.
fn failures_of(handbook: &Handbook, text: &str) -> Vec<String> {
    let all = blocks(handbook, text);
    let mut failures = Vec::new();
    if all.len() <= 80 {
        failures.push(format!("{}: found only {} tagged examples", handbook.file, all.len()));
    }
    let reg = registry(&all);
    let vocab_of = |b: &Block| {
        b.attr("vocabulary").map(|v| reg.vocabularies.get(v).unwrap_or_else(|| panic!("{}: no vocabulary `{v}`", b.place())))
    };
    let settings_of =
        |b: &Block| b.attr("settings").map(|s| reg.settings.get(s).unwrap_or_else(|| panic!("{}: no settings `{s}`", b.place())));
    // The word that opens a printed diagnostic's line number.
    let line_word = match handbook.lang {
        Lang::Pl => "linia ",
        Lang::En => "line ",
    };
    for b in &all {
        if let Some(file) = b.attr("file") {
            let on_disk = std::fs::read_to_string(docs_dir().join(file)).unwrap_or_else(|e| panic!("{}: {file}: {e}", b.place()));
            if on_disk.replace("\r\n", "\n") != b.text {
                failures.push(format!("{}: differs from {file}", b.place()));
            }
        }
        match b.tag.as_str() {
            "itamd" => {
                assert_eq!(b.lang, "markdown", "{}", b.place());
                let got = check_with(&b.text, vocab_of(b), settings_of(b));
                if codes(&got) != b.expected() {
                    failures.push(format!("{}: expected {:?}, got {:#?}", b.place(), b.expected(), got));
                }
            }
            "itamd-stripped" => {
                let src = &reg.sources[b.need("source")];
                let got = strip_directives(src);
                if got != b.text {
                    failures.push(format!("{}: stripped text differs:\n--- got\n{got}--- handbook\n{}", b.place(), b.text));
                }
            }
            "itamd-output" | "itamd-compile-error" => {
                let src = &reg.sources[b.need("source")];
                let facts = reg.facts.get(b.need("facts")).unwrap_or_else(|| panic!("{}: no fact set", b.place()));
                let result = compile(src, facts, &CompileOptions { vocabulary: vocab_of(b), settings: settings_of(b) });
                match (b.tag.as_str(), result) {
                    ("itamd-output", Ok(c)) if c.text == b.text => {}
                    ("itamd-output", Ok(c)) => failures.push(format!(
                        "{}: compiled text differs:\n--- got\n{}--- handbook\n{}",
                        b.place(),
                        c.text,
                        b.text
                    )),
                    ("itamd-output", Err(e)) => failures.push(format!("{}: compilation failed: {e:#?}", b.place())),
                    (_, Ok(c)) => failures.push(format!("{}: expected a failure, compiled:\n{}", b.place(), c.text)),
                    (_, Err(e)) => {
                        let listed: BTreeSet<String> = b
                            .text
                            .lines()
                            .filter_map(|l| {
                                let l = l.split_once(": ").filter(|(p, _)| p.starts_with(line_word)).map(|(_, r)| r).unwrap_or(l);
                                l.split_whitespace().next().map(str::to_string)
                            })
                            .collect();
                        if codes(&e) != listed {
                            failures.push(format!("{}: expected {listed:?}, got {e:#?}", b.place()));
                        }
                        for line in b.text.lines() {
                            if !e.iter().any(|d| d.to_string() == line) {
                                failures.push(format!("{}: no diagnostic prints as {line:?}; got {e:#?}", b.place()));
                            }
                        }
                    }
                }
            }
            "itamd-vocabulary" => {
                let got = Vocabulary::parse(&b.text).err().map(|e| codes(&e)).unwrap_or_default();
                if got != b.expected() {
                    failures.push(format!("{}: expected {:?}, got {got:?}", b.place(), b.expected()));
                }
            }
            "itamd-settings" => {
                let got = Settings::parse(&b.text).err().map(|e| codes(&e)).unwrap_or_default();
                if got != b.expected() {
                    failures.push(format!("{}: expected {:?}, got {got:?}", b.place(), b.expected()));
                }
            }
            "itamd-facts" => {
                let got = parse_facts(&b.text).err().map(|e| codes(&e)).unwrap_or_default();
                if got != b.expected() {
                    failures.push(format!("{}: expected {:?}, got {got:?}", b.place(), b.expected()));
                }
            }
            "itamd-expression" => {
                let ok = b.expected().is_empty();
                for line in b.text.lines().filter(|l| !l.trim().is_empty()) {
                    match (parse_expression(line), ok) {
                        (Ok(e), true) if e.canonical() == line => {}
                        (Ok(e), true) => failures.push(format!("{}: `{line}` is not canonical (`{}`)", b.place(), e.canonical())),
                        (Err(err), true) => failures.push(format!("{}: `{line}` should parse: {err}", b.place())),
                        (Ok(_), false) => failures.push(format!("{}: `{line}` should not parse", b.place())),
                        (Err(_), false) => {}
                    }
                }
            }
            other => failures.push(format!("{} line {}: unknown example tag `{other}`", handbook.file, b.line)),
        }
    }
    failures
}

#[test]
fn handbook_examples_hold() {
    let mut failures = Vec::new();
    for (h, text) in handbooks() {
        failures.extend(with_lang(h.lang, || failures_of(h, &text)));
    }
    assert!(failures.is_empty(), "{} handbook example(s) fail:\n{}", failures.len(), failures.join("\n\n"));
}

#[test]
fn handbook_covers_the_error_catalogue() {
    for (h, text) in handbooks() {
        let mut covered: BTreeSet<String> = BTreeSet::new();
        for b in blocks(h, &text) {
            covered.extend(b.expected());
            if b.tag == "itamd-compile-error" {
                covered.extend(b.text.lines().filter_map(|l| l.split("IMD-").nth(1).map(|r| format!("IMD-{}", &r[..3]))));
            }
            if b.tag == "itamd-expression" && !b.expected().is_empty() {
                covered.insert("IMD-401".into());
            }
        }
        // IMD-603 is the compiler's self-check: no correct compiler produces it.
        let missing: Vec<&str> =
            CATALOGUE.iter().map(|e| e.code).filter(|c| *c != "IMD-603" && !covered.contains(*c)).collect();
        assert!(missing.is_empty(), "{}: codes without a handbook example: {missing:?}", h.file);
    }
}

#[test]
fn handbook_catalogue_table_matches_the_code() {
    for (h, text) in handbooks() {
        for entry in CATALOGUE {
            let row = format!("| {} | {} | {} |", entry.code, entry.severity.label_in(h.lang), entry.title_in(h.lang));
            assert!(text.contains(&row), "{}: the error table lacks `{row}`", h.file);
        }
        let rows = text.lines().filter(|l| l.starts_with("| IMD-")).count();
        assert_eq!(rows, CATALOGUE.len(), "{}: the error table has extra or missing rows", h.file);
    }
}

#[test]
fn handbook_itself_has_no_directives_outside_code() {
    for (h, text) in handbooks() {
        let diags = check(&text, None);
        // A handbook may show anchors as examples outside code only once each;
        // directives never stand outside code.
        assert!(diags.is_empty(), "{}: {diags:#?}", h.file);
        assert_eq!(count_directives(&text), 0, "{}", h.file);
    }
}

#[test]
fn handbook_and_changelog_declare_this_version() {
    for (h, text) in handbooks() {
        let row = match h.lang {
            Lang::Pl => format!("| **Wersja standardu** | {STANDARD} |"),
            Lang::En => format!("| **Standard version** | {STANDARD} |"),
        };
        assert!(text.contains(&row), "{}: no metadata row `{row}`", h.file);
    }
    for changelog in ["CHANGELOG.md", "CHANGELOG.pl.md"] {
        let text = std::fs::read_to_string(docs_dir().join(changelog)).unwrap_or_else(|e| panic!("{changelog}: {e}"));
        assert!(text.contains(&format!("## [{MAJOR}.{MINOR}]")), "{changelog} has no entry for {MAJOR}.{MINOR}");
    }
}

#[test]
fn handbook_images_exist() {
    for (h, text) in handbooks() {
        for folder in ["](images/", "](obrazy/"] {
            for (i, _) in text.match_indices(folder) {
                let rest = &text[i + 2..];
                let path = &rest[..rest.find(')').unwrap()];
                assert!(docs_dir().join(path).is_file(), "{}: missing image {path}", h.file);
            }
        }
    }
}

#[test]
fn handbook_tags_parse_in_both_languages() {
    let en = Handbook { file: "en.md", lang: Lang::En };
    let pl = Handbook { file: "pl.md", lang: Lang::Pl };
    let en_text = "```markdown itamd id=a expect=ok settings=s\nx\n```\n\n```json itamd-settings id=s\n{}\n```\n";
    let pl_text = "```markdown itamd id=a oczekuj=ok ustawienia=s\nx\n```\n\n```json itamd-ustawienia id=s\n{}\n```\n";
    for (h, text) in [(&en, en_text), (&pl, pl_text)] {
        let b = blocks(h, text);
        assert_eq!(b.len(), 2);
        assert_eq!((b[0].tag.as_str(), b[0].attr("settings"), b[0].attr("expect")), ("itamd", Some("s"), Some("ok")));
        assert_eq!(b[1].tag, "itamd-settings");
        let reg = registry(&b);
        assert!(reg.settings.contains_key("s") && reg.sources.contains_key("a"));
    }
}

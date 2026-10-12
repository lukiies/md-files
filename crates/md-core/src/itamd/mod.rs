//! ITA-MD 1.2: conditional directives in Markdown sources.
//!
//! A source says in which configuration a block, a table row, or a fragment
//! of a sentence applies; a compiler evaluates the directives against the
//! facts of one configuration and produces the deliverable. The handbooks
//! (`docs/ITA-MD/handbook-ITA-MD.md`, Polish `podrecznik-ITA-MD.md`) are the
//! normative description; this module implements it for the suite:
//!
//! * [`check`] / [`check_with`] — every diagnostic of the error catalogue
//!   for a source;
//! * [`annotate`] — the viewer's rendering (all branches visible, decorated);
//! * [`strip_directives`] — directives removed, every branch kept (what a
//!   converter that does not compile delivers, with a warning);
//! * [`parse_expression`], [`Vocabulary`], [`Settings`], [`parse_facts`] —
//!   the expression language, fact vocabularies, the project's settings
//!   (stub wordings, levels, constants), and fact sets;
//! * [`plain`] — a text without anchors and links, for comparing texts.
//!
//! Every keyword and option has a Polish and an English spelling; both mean
//! the same, also in one document. Directives never apply inside code
//! blocks, code spans, or HTML comments.
//!
//! ```text
//! directive = "⟦" keyword [ " " expression ] { " · " option } "⟧"
//! keyword   = "JEŻELI" | "ALBO JEŻELI" | "W PRZECIWNYM RAZIE" | "KONIEC" | "WIERSZ" | "TABELA"
//!           | "IF" | "ELSE IF" | "ELSE" | "END" | "ROW" | "TABLE"
//! option    = ( "zaślepka" | "stub" ) ": " ( "numer" | "tytuł" | "brak" | "number" | "title" | "none" )
//!           | ( "kolumny" | "columns" ) ": " ( "poziom" | "level" )
//! ```

mod analyze;
mod anchor;
mod annotate;
mod compile;
mod diag;
mod expr;
mod lex;
mod settings;
mod strip;
mod vocab;

pub use analyze::Stats;
pub use anchor::{is_anchor_id, plain, without_anchors_and_internal_links};
pub(crate) use anchor::{html_ids, sites as anchor_sites};
pub use annotate::{annotate, diagnostics_panel, dim_stubs, page_css, preview_toolbar, AnnotateOptions, Annotated, PAGE_JS};
pub use compile::{cleanup, compile, project, CompileOptions, Compiled};
pub use diag::{CatalogueEntry, Diagnostic, Severity, CATALOGUE};
pub use expr::{is_constant, parse as parse_expression, CmpOp, EvalError, Expr, ExprError, Facts, Value};
pub use lex::{Keyword, Stub, DIRECTIVE_EMOJI};
pub use settings::{default_stub_block, default_stub_cell, settings_for, Settings, SETTINGS_FILE};
pub use strip::strip_directives;
pub(crate) use strip::strip_counted;
pub use vocab::{parse_facts, FactDef, FactType, Vocabulary, VOCABULARY_FILE, VOCABULARY_FILES};

use crate::t;

/// The standard version this implementation conforms to.
pub const STANDARD: &str = "ITA-MD 1.2";
/// Major version of the standard (a change needs migration of sources).
pub const MAJOR: u32 = 1;
/// Minor version of the standard (backward-compatible additions).
pub const MINOR: u32 = 2;

/// What a converter that does not compile says about a source with
/// directives (its output keeps every branch), in the user-interface
/// language.
pub fn warning_uncompiled() -> &'static str {
    crate::i18n::pick(
        "plik zawiera dyrektywy ITA-MD — to źródło, nie egzemplarz; użyj kompilatora",
        "the file holds ITA-MD directives — it is a source, not a deliverable; use the compiler",
    )
}

/// The vocabulary that applies to documents in `dir` (see
/// [`Vocabulary::discover`]): `(None, [])` when there is none, `(None,
/// diagnostics)` when the file exists but cannot be used.
pub fn vocabulary_for(dir: &std::path::Path) -> (Option<Vocabulary>, Vec<Diagnostic>) {
    match Vocabulary::discover(dir) {
        None => (None, Vec::new()),
        Some(path) => match Vocabulary::load(&path) {
            Ok(v) => (Some(v), Vec::new()),
            Err(diags) => (None, diags),
        },
    }
}

/// Read a fact set from a JSON file (see [`parse_facts`]).
pub fn load_facts(path: &std::path::Path) -> Result<Facts, Vec<Diagnostic>> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        let shown = path.display();
        vec![Diagnostic::new("IMD-506", 0, t!("nie można odczytać {shown}: {e}", "cannot read {shown}: {e}"))]
    })?;
    parse_facts(&text).map_err(|diags| {
        diags
            .into_iter()
            .map(|mut d| {
                d.message = format!("{}: {}", path.display(), d.message);
                d
            })
            .collect()
    })
}

/// Compile `source` for the fact set in the JSON file `facts_path`, with the
/// vocabulary and the settings that apply to documents in `doc_dir` (none
/// for a document without a folder, e.g. read from stdin). Fail closed: an
/// unusable vocabulary or settings file, an unreadable fact set or any
/// compile error stops it. The one compile step every tool of the suite
/// uses.
pub fn compile_with_facts_file(
    source: &str,
    doc_dir: Option<&std::path::Path>,
    facts_path: &std::path::Path,
) -> Result<Compiled, Vec<Diagnostic>> {
    let (vocabulary, mut problems) = doc_dir.map(vocabulary_for).unwrap_or_default();
    let (settings, settings_problems) = doc_dir.map(settings_for).unwrap_or_default();
    problems.extend(settings_problems);
    if !problems.is_empty() {
        return Err(problems);
    }
    let facts = load_facts(facts_path)?;
    compile(source, &facts, &CompileOptions { vocabulary: vocabulary.as_ref(), settings: settings.as_ref() })
}

/// Sort diagnostics by line, then code (stable within equal keys).
pub(crate) fn sort(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| (a.line, a.code).cmp(&(b.line, b.code)));
}

/// Check a source without settings (see [`check_with`]).
pub fn check(source: &str, vocabulary: Option<&Vocabulary>) -> Vec<Diagnostic> {
    check_with(source, vocabulary, None)
}

/// Check a source: every lexical, structural, and expression problem, with
/// fact names checked against `vocabulary` and levels and constants taken
/// from `settings` when given. Sorted by line.
pub fn check_with(source: &str, vocabulary: Option<&Vocabulary>, settings: Option<&Settings>) -> Vec<Diagnostic> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let scan = lex::scan(source);
    let analysis = analyze::analyze(&scan, vocabulary, settings);
    let mut out = scan.diagnostics;
    out.extend(analysis.diagnostics);
    sort(&mut out);
    out
}

/// How many directives a source holds (block and table lines, inline and
/// row directives; code and comments excluded).
pub fn count_directives(source: &str) -> usize {
    strip::strip_counted(source).1
}

/// True if a source holds at least one directive.
pub fn contains_directives(source: &str) -> bool {
    count_directives(source) > 0
}

/// True if `markdown` is an ITA-MD source: it holds a directive or a unit
/// anchor `{#id}`. Only such a document treats an internal link to an
/// anchor it does not have as plain text (on screen and in Word); any other
/// document keeps its `#section` links (e.g. a table of contents).
pub fn is_source(markdown: &str) -> bool {
    contains_directives(markdown) || !anchor::anchors_with_lines(markdown).is_empty()
}

#[cfg(test)]
mod handbook;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{with_lang, Lang};

    #[test]
    fn test_check_sorts_by_line() {
        let d = check("a ⟦KONIEC⟧\n> 🔀 ⟦IF x⟧\n", None);
        let got: Vec<(usize, &str)> = d.iter().map(|d| (d.line, d.code)).collect();
        assert_eq!(got, [(1, "IMD-202"), (2, "IMD-101")]);
    }

    #[test]
    fn test_check_with_settings() {
        let src = "a ⟦IF plan >= Standard⟧b⟦END⟧\n";
        assert_eq!(check(src, None).iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-403"]);
        let s = Settings::parse(r#"{"levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#).unwrap();
        assert!(check_with(src, None, Some(&s)).is_empty());
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("mdfiles_itamd_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        root
    }

    #[test]
    fn test_vocabulary_for_and_load_facts() {
        let root = temp("vocabulary_for");
        assert!(matches!(vocabulary_for(&root.join("sub")), (None, d) if d.is_empty()));
        std::fs::write(root.join(VOCABULARY_FILE), "{ broken").unwrap();
        let (v, d) = vocabulary_for(&root.join("sub"));
        assert!(v.is_none() && d[0].code == "IMD-501");
        std::fs::write(root.join(VOCABULARY_FILE), r#"{"standard": "ITA-MD 1.0", "fakty": {"express": {"typ": "logiczny"}}}"#).unwrap();
        assert!(vocabulary_for(&root.join("sub")).0.is_some());
        std::fs::write(root.join("f.json"), r#"{"express": true}"#).unwrap();
        assert_eq!(load_facts(&root.join("f.json")).unwrap()["express"], Value::Bool(true));
        let missing = load_facts(&root.join("nope.json")).unwrap_err();
        assert_eq!(missing[0].code, "IMD-506");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn test_compile_with_facts_file_discovers_vocabulary_and_settings() {
        let root = temp("compile_file");
        let doc = root.join("sub");
        let src = "> 🔀 ⟦TABLE · columns: level⟧\n\n| Feature | Basic | Premium |\n|---|---|---|\n| Support | email | phone |\n\n> 🔀 ⟦IF express⟧\n\n1. Express.\n> 🔀 ⟦END⟧\n";
        std::fs::write(root.join("facts.json"), r#"{"plan": "Premium", "express": false}"#).unwrap();
        // No settings: the level table cannot be compiled.
        let err = compile_with_facts_file(src, Some(&doc), &root.join("facts.json")).unwrap_err();
        assert_eq!(err[0].code, "IMD-308");
        std::fs::write(
            root.join(SETTINGS_FILE),
            r#"{"standard": "ITA-MD 1.2", "stubs": {"block": "Not offered."}, "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("itamd-vocabulary.json"),
            r#"{"standard": "ITA-MD 1.2", "facts": {"plan": {"type": "level"}, "express": {"type": "boolean"}}}"#,
        )
        .unwrap();
        let c = compile_with_facts_file(src, Some(&doc), &root.join("facts.json")).unwrap();
        assert_eq!(c.text, "| Feature | Premium |\n| --- | --- |\n| Support | phone |\n\n1. Not offered.\n");
        // A broken settings file fails closed.
        std::fs::write(root.join(SETTINGS_FILE), "[]").unwrap();
        let err = compile_with_facts_file(src, Some(&doc), &root.join("facts.json")).unwrap_err();
        assert_eq!(err[0].code, "IMD-507");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn test_count_and_contains() {
        assert_eq!(count_directives("a⟦JEŻELI x⟧b⟦END⟧\n\n> 🔀 ⟦KONIEC⟧\n"), 3);
        assert!(!contains_directives("`⟦KONIEC⟧` and > 🔀 in text\n"));
        assert!(contains_directives("| ⟦ROW a⟧x |\n"));
    }

    #[test]
    fn test_versions_and_warning() {
        assert_eq!((STANDARD, MAJOR, MINOR), ("ITA-MD 1.2", 1, 2));
        with_lang(Lang::Pl, || assert_eq!(warning_uncompiled(), "plik zawiera dyrektywy ITA-MD — to źródło, nie egzemplarz; użyj kompilatora"));
        with_lang(Lang::En, || assert!(warning_uncompiled().starts_with("the file holds ITA-MD directives")));
    }
}

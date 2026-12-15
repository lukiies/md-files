//! Integration tests for the md2html CLI: run the real binary end to end and
//! check the HTML it produces.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use md_core::i18n::Lang;

/// md2html with its messages in English (tests compare them).
fn md2html() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_md2html"));
    command.env("MDFILES_LANG", "en");
    command
}

/// md2html with its messages in Polish (the ITA-MD annotations of these
/// sources are compared in Polish).
fn md2html_pl() -> Command {
    let mut command = md2html();
    command.env("MDFILES_LANG", "pl");
    command
}

/// A per-test scratch folder (removed on drop, best-effort).
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("md2html_test_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
    fn write(&self, name: &str, content: &[u8]) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, content).unwrap();
        p
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stdout_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn help_prints_usage_and_succeeds() {
    let out = md2html().arg("--help").output().unwrap();
    assert!(out.status.success());
    assert!(stdout_str(&out).contains("Usage:"));
}

#[test]
fn help_and_messages_follow_the_language() {
    let help = md2html_pl().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = stdout_str(&help);
    assert!(text.contains("Użycie:") && text.contains("Pokaż tę pomoc"), "{text}");
    assert!(!text.contains("Usage:"), "{text}");
    let unknown = md2html_pl().arg("--nope").output().unwrap();
    assert!(!unknown.status.success());
    let err = stderr_str(&unknown);
    assert!(err.contains("nieznana opcja: --nope") && err.contains("Pomoc: 'md2html --help'."), "{err}");
    let missing = md2html_pl().arg("--out").output().unwrap();
    assert!(stderr_str(&missing).contains("brak wartości dla --out"));
}

#[test]
fn converts_file_to_full_page() {
    let dir = Scratch::new("full_page");
    let md = dir.write("doc.md", b"# Title\n\nSome **bold** text.\n");
    let out = md2html().arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<h1>Title</h1>"));
    assert!(html.contains("<strong>bold</strong>"));
    // Default title is the input filename.
    assert!(html.contains("<title>doc.md</title>"));
}

#[test]
fn body_flag_outputs_fragment_only() {
    let dir = Scratch::new("body_only");
    let md = dir.write("doc.md", b"# Title\n");
    let out = md2html().arg("--body").arg(&md).output().unwrap();
    assert!(out.status.success());
    let html = stdout_str(&out);
    assert!(html.contains("<h1>Title</h1>"));
    assert!(!html.contains("<!DOCTYPE html>"));
}

#[test]
fn reads_stdin_when_no_file_given() {
    let mut child = md2html()
        .arg("--body")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"*emphasis*\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(stdout_str(&out).contains("<em>emphasis</em>"));
}

#[test]
fn out_flag_writes_file() {
    let dir = Scratch::new("out_flag");
    let md = dir.write("doc.md", b"# Out\n");
    let target = dir.path().join("doc.html");
    let out = md2html().arg(&md).arg("-o").arg(&target).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = std::fs::read_to_string(&target).unwrap();
    assert!(html.contains("<h1>Out</h1>"));
}

#[test]
fn dark_and_title_flags_change_page() {
    let dir = Scratch::new("dark_title");
    let md = dir.write("doc.md", b"text\n");
    let out = md2html()
        .arg("--dark")
        .arg("--title")
        .arg("My Page")
        .arg(&md)
        .output()
        .unwrap();
    assert!(out.status.success());
    let html = stdout_str(&out);
    assert!(html.contains("<title>My Page</title>"));
    assert!(html.contains("#1e1e1e")); // dark background
}

#[test]
fn code_block_uses_cdn_by_default_and_inline_when_embedded() {
    let dir = Scratch::new("assets_mode");
    let md = dir.write("doc.md", b"```rust\nfn main() {}\n```\n");

    let cdn = md2html().arg(&md).output().unwrap();
    assert!(cdn.status.success());
    let cdn_html = stdout_str(&cdn);
    assert!(cdn_html.contains("<script src=\"https://cdnjs.cloudflare.com"));

    let embedded = md2html().arg("--embed").arg(&md).output().unwrap();
    assert!(embedded.status.success());
    let embedded_html = stdout_str(&embedded);
    assert!(!embedded_html.contains("<script src="));
    assert!(embedded_html.contains("hljs"));
}

#[test]
fn mermaid_fence_becomes_diagram_container() {
    let dir = Scratch::new("mermaid");
    let md = dir.write("doc.md", b"```mermaid\nflowchart TD\nA-->B\n```\n");
    let out = md2html().arg(&md).output().unwrap();
    assert!(out.status.success());
    let html = stdout_str(&out);
    assert!(html.contains("<pre class=\"mermaid\">"));
    assert!(html.contains("mermaid"));
}

#[test]
fn embed_inlines_local_images_as_data_uris() {
    let dir = Scratch::new("embed_img");
    // A minimal valid PNG header is enough — only the bytes are inlined.
    dir.write("pic.png", b"\x89PNG\r\n\x1a\n0000");
    let md = dir.write("doc.md", b"![p](pic.png)\n");
    let out = md2html().arg("--embed").arg(&md).output().unwrap();
    assert!(out.status.success());
    let html = stdout_str(&out);
    assert!(
        html.contains("src=\"data:image/png;base64,"),
        "image was not inlined: {html}"
    );
}

#[test]
fn without_embed_image_paths_stay_as_authored() {
    let dir = Scratch::new("plain_img");
    dir.write("pic.png", b"\x89PNG\r\n\x1a\n0000");
    let md = dir.write("doc.md", b"![p](pic.png)\n");
    let out = md2html().arg(&md).output().unwrap();
    assert!(out.status.success());
    assert!(stdout_str(&out).contains("src=\"pic.png\""));
}

#[test]
fn external_image_survives_embed_untouched() {
    let dir = Scratch::new("embed_ext_img");
    let md = dir.write("doc.md", b"![x](https://example.com/a.png)\n");
    let out = md2html().arg("--embed").arg(&md).output().unwrap();
    assert!(out.status.success());
    assert!(stdout_str(&out).contains("src=\"https://example.com/a.png\""));
}

#[test]
fn save_writes_html_next_to_input() {
    let dir = Scratch::new("save_flag");
    let md = dir.write("doc.md", b"# Saved\n");
    let out = md2html().arg("--save").arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = std::fs::read_to_string(dir.path().join("doc.html")).unwrap();
    assert!(html.contains("<h1>Saved</h1>"));
}

#[test]
fn save_without_file_input_fails() {
    let out = md2html().arg("--save").output().unwrap();
    assert!(!out.status.success());
    assert!(stderr_str(&out).contains("--save needs a FILE input"));
}

#[test]
fn explicit_out_wins_over_save() {
    let dir = Scratch::new("save_vs_out");
    let md = dir.write("doc.md", b"# X\n");
    let target = dir.path().join("custom.html");
    let out = md2html().arg("--save").arg(&md).arg("-o").arg(&target).output().unwrap();
    assert!(out.status.success());
    assert!(target.is_file());
    assert!(!dir.path().join("doc.html").exists());
}

#[test]
fn notes_kept_by_default_stripped_on_request() {
    let dir = Scratch::new("strip_notes");
    let md = dir.write(
        "doc.md",
        "# T\n\n> \u{1f7e2} **[DRAFTED]** working note\n\nProse.\n<!-- hidden -->\n".as_bytes(),
    );

    // Default: a viewer-style conversion shows the note.
    let plain = md2html().arg("--body").arg(&md).output().unwrap();
    assert!(plain.status.success());
    assert!(stdout_str(&plain).contains("DRAFTED"));

    // --strip-notes: deliverable preview, note and comment gone.
    let stripped = md2html().arg("--body").arg("--strip-notes").arg(&md).output().unwrap();
    assert!(stripped.status.success());
    let html = stdout_str(&stripped);
    assert!(!html.contains("DRAFTED"), "got: {html}");
    assert!(!html.contains("hidden"));
    assert!(html.contains("Prose."));
}

#[test]
fn unknown_option_fails_with_message() {
    let out = md2html().arg("--nope").output().unwrap();
    assert!(!out.status.success());
    assert!(stderr_str(&out).contains("unknown option"));
}

#[test]
fn missing_input_file_fails() {
    let out = md2html().arg("definitely_missing_file.md").output().unwrap();
    assert!(!out.status.success());
    assert!(stderr_str(&out).contains("cannot read"));
}

#[test]
fn missing_option_values_fail() {
    for flag in ["--out", "--title", "--itamd-profile"] {
        let out = md2html().arg(flag).output().unwrap();
        assert!(!out.status.success(), "{flag} with no value should fail");
        assert!(stderr_str(&out).contains("missing value"));
    }
}

// ---- ITA-MD conditional directives -----------------------------------------

/// A small synthetic source with a block (numbered, default stub), an
/// inline group, and a row directive with a stub.
const ITAMD_SOURCE: &str = "# Katalog\n\n\
> \u{1f500} \u{27e6}JEŻELI express\u{27e7}\n\n\
6. **Dostawa ekspresowa.** W ciągu doby.\n\
> \u{1f500} \u{27e6}KONIEC\u{27e7}\n\n\n\
Koszt określa \u{27e6}JEŻELI express\u{27e7}cennik ekspresowy\u{27e6}W PRZECIWNYM RAZIE\u{27e7}cennik zwykły\u{27e6}KONIEC\u{27e7}.\n\n\
| Poz. | Usługa | Opłata |\n|---|---|---|\n\
| \u{27e6}WIERSZ gift · zaślepka: numer\u{27e7}**A5.2** | Pakowanie na prezent | +5% |\n";

/// The warning about a source with directives, in `lang` (the engine's
/// own text).
fn warning(lang: Lang) -> &'static str {
    md_core::i18n::with_lang(lang, md_core::itamd::warning_uncompiled)
}

#[test]
fn itamd_source_is_shown_annotated_by_default() {
    let dir = Scratch::new("itamd_annotated");
    let md = dir.write("katalog.md", ITAMD_SOURCE.as_bytes());
    let out = md2html_pl().arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    // Toolbar, frames, chips, the show/hide script and styles.
    for needle in ["id=\"imd-pasek\"", "class=\"imd-blok\"", "imd-k-jezeli", "imd-k-wiersz", "itamd-ukryj", ".imd-gal"] {
        assert!(html.contains(needle), "missing {needle}: {html}");
    }
    // Every branch stays visible, the raw directive lines are gone.
    assert!(html.contains("cennik ekspresowy") && html.contains("cennik zwykły"));
    assert!(html.contains("Dostawa ekspresowa"));
    assert!(!html.contains("<blockquote>"), "directive lines must not render as quotes: {html}");
    // A viewer never warns: the source is shown as a source.
    assert!(!stderr_str(&out).contains(warning(Lang::Pl)));
}

#[test]
fn itamd_strip_notes_keeps_every_branch_and_warns() {
    let dir = Scratch::new("itamd_strip");
    let md = dir.write("katalog.md", ITAMD_SOURCE.as_bytes());
    let out = md2html_pl().arg("--body").arg("--strip-notes").arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    assert!(stderr_str(&out).contains(&format!("md2html: {}", warning(Lang::Pl))), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    assert!(!html.contains('\u{27e6}') && !html.contains('\u{1f500}'), "directive left: {html}");
    assert!(html.contains("cennik ekspresowycennik zwykły"), "both inline branches kept: {html}");
    assert!(html.contains("Dostawa ekspresowa") && html.contains("Pakowanie na prezent"));
    // The same warning in English.
    let en = md2html().arg("--body").arg("--strip-notes").arg(&md).output().unwrap();
    assert!(stderr_str(&en).contains(&format!("md2html: {}", warning(Lang::En))), "stderr: {}", stderr_str(&en));
}

#[test]
fn itamd_profile_compiles_and_dims_stubs() {
    let dir = Scratch::new("itamd_profile");
    let md = dir.write("katalog.md", ITAMD_SOURCE.as_bytes());
    let facts = dir.write("zwykla.json", br#"{"express": false, "gift": false}"#);
    let out = md2html_pl().arg("--body").arg("--itamd-profile").arg(&facts).arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    assert!(!stderr_str(&out).contains(warning(Lang::Pl)), "a compiled text is not a source");
    let html = stdout_str(&out);
    assert!(html.contains("Koszt określa cennik zwykły."), "{html}");
    assert!(!html.contains("cennik ekspresowy"), "{html}");
    assert!(!html.contains("Dostawa ekspresowa") && !html.contains("Pakowanie"), "{html}");
    // The block keeps its number and the row its position, both as dimmed
    // stubs (the stubs' wording is the engine's default).
    assert_eq!(html.matches("<span class=\"imd-nd\">").count(), 2, "{html}");
    assert!(html.contains("<span class=\"imd-nd\">Nie dotyczy"), "{html}");
    assert!(html.contains("<span class=\"imd-nd\">nie dotyczy"), "{html}");
}

/// Regression of ITA-MD 1.0: a 1.0 source (Polish keywords, boolean and
/// enum facts, no levels, no stubs, no anchors or links) gives, in every
/// configuration, exactly the page md2html 0.6.0 gave. The expected pages in
/// `tests/itamd-1.0/` were written by md2html 0.6.0.
#[test]
fn itamd_1_0_documents_compile_as_in_0_6_0() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("itamd-1.0");
    let read = |name: &str| std::fs::read_to_string(fixtures.join(name)).unwrap().replace("\r\n", "\n");
    let dir = Scratch::new("itamd_1_0");
    // Line endings as the source was written, whatever the checkout did.
    let md = dir.write("sklep.md", read("sklep.md").as_bytes());
    for i in 1..=3 {
        let facts = dir.write(&format!("konfiguracja-{i}.json"), read(&format!("konfiguracja-{i}.json")).as_bytes());
        let out = md2html_pl().arg("--body").arg("--itamd-profile").arg(&facts).arg(&md).output().unwrap();
        assert!(out.status.success(), "configuration {i}: {}", stderr_str(&out));
        let expected = read(&format!("konfiguracja-{i}.html"));
        assert_eq!(stdout_str(&out).replace("\r\n", "\n"), expected, "configuration {i}");
    }
}

/// Levels (an order of plans) and stub wordings come from the project's
/// `itamd.json`; without it an order comparison is an error.
#[test]
fn itamd_settings_file_sets_levels_and_stubs() {
    let source = "# Plany\n\n> \u{1f500} \u{27e6}IF plan >= Standard\u{27e7}\n\n\
                  1. **Phone support.** Business hours.\n> \u{1f500} \u{27e6}END\u{27e7}\n";
    let dir = Scratch::new("itamd_settings");
    dir.write(
        "itamd.json",
        br#"{"standard": "ITA-MD 1.2", "stubs": {"block": "Not in your plan.", "cell": "not in your plan"},
            "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#,
    );
    let md = dir.write("plans.md", source.as_bytes());
    let basic = dir.write("basic.json", br#"{"plan": "Basic"}"#);
    let premium = dir.write("premium.json", br#"{"plan": "Premium"}"#);
    let out = md2html().arg("--body").arg("--itamd-profile").arg(&basic).arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    assert!(html.contains("<span class=\"imd-nd\">Not in your plan.</span>") && !html.contains("Phone support"), "{html}");
    let out = md2html().arg("--body").arg("--itamd-profile").arg(&premium).arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    assert!(stdout_str(&out).contains("Phone support"));

    // The same source without the settings file: the levels are unknown.
    let bare = Scratch::new("itamd_no_settings");
    let md = bare.write("plans.md", source.as_bytes());
    let basic = bare.write("basic.json", br#"{"plan": "Basic"}"#);
    let out = md2html().arg("--body").arg("--itamd-profile").arg(&basic).arg(&md).output().unwrap();
    assert!(!out.status.success());
    assert!(stderr_str(&out).contains("IMD-403"), "stderr: {}", stderr_str(&out));
}

#[test]
fn itamd_profile_fails_closed() {
    let dir = Scratch::new("itamd_fail");
    let md = dir.write("katalog.md", ITAMD_SOURCE.as_bytes());
    let facts = dir.write("bez-express.json", br#"{"gift": true}"#);
    let target = dir.path().join("out.html");
    let out = md2html().arg("--itamd-profile").arg(&facts).arg(&md).arg("-o").arg(&target).output().unwrap();
    assert!(!out.status.success());
    let err = stderr_str(&out);
    assert!(err.contains("IMD-503"), "stderr: {err}");
    assert!(!target.exists(), "nothing may be written when compilation fails");

    let missing = md2html().arg("--itamd-profile").arg(dir.path().join("nope.json")).arg(&md).output().unwrap();
    assert!(!missing.status.success());
    assert!(stderr_str(&missing).contains("IMD-506"));
}

#[test]
fn itamd_vocabulary_is_found_from_the_input_folder() {
    let dir = Scratch::new("itamd_vocab");
    std::fs::create_dir_all(dir.path().join("szablony")).unwrap();
    dir.write(
        "itamd-slownik.json",
        r#"{"standard": "ITA-MD 1.0", "nazwa": "test", "fakty": {
            "express": {"typ": "logiczny", "etykieta": "dostawa ekspresowa"},
            "gift": {"typ": "logiczny", "etykieta": "pakowanie na prezent"}}}"#
            .as_bytes(),
    );
    let md = dir.write("szablony/katalog.md", ITAMD_SOURCE.as_bytes());
    let out = md2html_pl().arg("--body").arg(&md).output().unwrap();
    assert!(out.status.success(), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    assert!(html.contains("<b>JEŻELI</b> dostawa ekspresowa"), "{html}");
    assert!(html.contains("<b>WIERSZ</b> pakowanie na prezent"), "{html}");
    assert!(html.contains("słownik: test"), "{html}");
}

#[test]
fn itamd_errors_are_listed_on_the_page() {
    let dir = Scratch::new("itamd_errors");
    let md = dir.write("zly.md", "> \u{1f500} \u{27e6}JEŻELI express\u{27e7}\n\n6. Treść bez końca bloku.\n".as_bytes());
    let out = md2html().arg("--body").arg(&md).output().unwrap();
    assert!(out.status.success());
    assert!(stderr_str(&out).contains("1 error(s)"), "stderr: {}", stderr_str(&out));
    let html = stdout_str(&out);
    assert!(html.contains("id=\"imd-diag\"") && html.contains("IMD-101"), "{html}");
    let pl = md2html_pl().arg("--body").arg(&md).output().unwrap();
    assert!(stderr_str(&pl).contains("błędy w źródle: 1"), "stderr: {}", stderr_str(&pl));
}

#[test]
fn polish_quotations_survive_strip_notes() {
    let dir = Scratch::new("polish_quote");
    let md = dir.write("cytat.md", "> „Cytat z orzeczenia” — SN\n\n> Łukasz napisał: tak.\n\nTekst.\n".as_bytes());
    let out = md2html().arg("--body").arg("--strip-notes").arg(&md).output().unwrap();
    assert!(out.status.success());
    let html = stdout_str(&out);
    assert!(html.contains("„Cytat z orzeczenia”"), "{html}");
    assert!(html.contains("Łukasz napisał"), "{html}");
}

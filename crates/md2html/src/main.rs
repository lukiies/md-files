//! md2html: convert a markdown file (or stdin) to HTML.
//!
//! The standalone successor of MDView's `--html` / `--body` output modes,
//! sharing the same engine (md-core). Cross-platform, no GUI dependencies.

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use md_core::i18n::pick;
use md_core::{itamd, render, t, wrap_html, AssetMode, PageOptions, RenderOptions};

const USAGE_EN: &str = "\
md2html - convert Markdown to HTML (GFM, mermaid diagrams, syntax highlighting)

Usage:
  md2html [OPTIONS] [FILE]

Arguments:
  [FILE]           Markdown file to convert (reads from stdin if not provided)

Options:
  -o, --out FILE   Write output to FILE instead of stdout
  --save           Write output next to the input file (input name with
                   .html extension); requires a FILE input
  --body           Output the HTML body fragment only (no <html> wrapper)
  --embed          Self-contained page: inline mermaid/highlight bundles so the
                   file renders fully offline (default uses public CDNs)
  --dark           Dark color scheme (default: light)
  --title TEXT     Page <title> (default: the input filename)
  --strip-notes    Remove source-only working notes before converting
                   (emoji-blockquote notes like \"> \u{1f7e2} **[DRAFTED]** ...\",
                   HTML comments, ITA-MD directives with every branch kept)
                   - preview the document as a deliverable
  --itamd-profile FACTS
                   Compile the ITA-MD conditional directives for the
                   configuration in FACTS (a JSON object of facts, or a
                   generator manifest with a \"facts\" member); stubs are
                   dimmed. Any ITA-MD error stops the conversion.
  -h, --help       Show this help

A source with ITA-MD directives (docs/ITA-MD) is shown annotated:
conditions as framed regions and chips, with a show/hide switch. The fact
vocabulary (itamd-slownik.json) is looked up from the input's folder upwards.

Examples:
  md2html README.md -o README.html
  md2html --embed --dark notes.md -o notes.html
  cat notes.md | md2html --body

Messages follow the system language (Polish or English); set MDFILES_LANG=pl
or MDFILES_LANG=en to choose.
";

const USAGE_PL: &str = "\
md2html - zamiana Markdown na HTML (GFM, diagramy mermaid, kolorowanie składni)

Użycie:
  md2html [OPCJE] [PLIK]

Argumenty:
  [PLIK]           Plik Markdown do zamiany (bez niego czytane jest stdin)

Opcje:
  -o, --out PLIK   Zapisz wynik do PLIKU zamiast na stdout
  --save           Zapisz wynik obok pliku wejściowego (ta sama nazwa
                   z rozszerzeniem .html); wymaga PLIKU wejściowego
  --body           Wypisz tylko fragment body (bez otoczki <html>)
  --embed          Samodzielna strona: biblioteki mermaid/highlight wbudowane,
                   plik działa w pełni offline (domyślnie z publicznych CDN)
  --dark           Ciemny schemat kolorów (domyślnie: jasny)
  --title TEKST    <title> strony (domyślnie: nazwa pliku wejściowego)
  --strip-notes    Usuń notatki robocze widoczne tylko w źródle
                   (notatki-cytaty z emoji, np. \"> \u{1f7e2} **[DRAFTED]** ...\",
                   komentarze HTML, dyrektywy ITA-MD z zachowaniem wszystkich
                   gałęzi) - podgląd dokumentu jako egzemplarza
  --itamd-profile FAKTY
                   Skompiluj dyrektywy warunkowe ITA-MD dla konfiguracji
                   z pliku FAKTY (obiekt JSON z faktami albo manifest
                   generatora z polem \"facts\"); zaślepki są przygaszone.
                   Każdy błąd ITA-MD przerywa zamianę.
  -h, --help       Pokaż tę pomoc

Źródło z dyrektywami ITA-MD (docs/ITA-MD) jest pokazywane z adnotacjami:
warunki jako ramki i etykiety, z przełącznikiem pokaż/ukryj. Słownik faktów
(itamd-slownik.json) jest szukany od folderu pliku wejściowego w górę.

Przykłady:
  md2html README.md -o README.html
  md2html --embed --dark notatki.md -o notatki.html
  cat notatki.md | md2html --body

Komunikaty są w języku systemu (polski albo angielski); MDFILES_LANG=pl
albo MDFILES_LANG=en wybiera język.
";

fn main() -> ExitCode {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut body_only = false;
    let mut embed = false;
    let mut dark = false;
    let mut strip_notes = false;
    let mut save_next_to_input = false;
    let mut title: Option<String> = None;
    let mut itamd_profile: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", pick(USAGE_PL, USAGE_EN));
                return ExitCode::SUCCESS;
            }
            "-o" | "--out" => match args.next() {
                Some(v) => output = Some(PathBuf::from(v)),
                None => return fail(&missing_value("--out")),
            },
            "--body" => body_only = true,
            "--embed" => embed = true,
            "--dark" => dark = true,
            "--strip-notes" => strip_notes = true,
            "--save" => save_next_to_input = true,
            "--title" => match args.next() {
                Some(v) => title = Some(v),
                None => return fail(&missing_value("--title")),
            },
            "--itamd-profile" => match args.next() {
                Some(v) => itamd_profile = Some(PathBuf::from(v)),
                None => return fail(&missing_value("--itamd-profile")),
            },
            _ if arg.starts_with('-') => {
                return fail(&t!("nieznana opcja: {arg}", "unknown option: {arg}"));
            }
            _ => {
                if input.is_some() {
                    return fail(pick("podano więcej niż jeden plik wejściowy", "more than one input file given"));
                }
                input = Some(PathBuf::from(arg));
            }
        }
    }

    // --save: derive the output path from the input file (context-menu use).
    if save_next_to_input {
        match (&input, &output) {
            (None, _) => return fail(pick("--save wymaga PLIKU wejściowego (nie stdin)", "--save needs a FILE input (not stdin)")),
            (Some(path), None) => output = Some(path.with_extension("html")),
            (Some(_), Some(_)) => {} // explicit -o wins
        }
    }

    // Read the source: file argument or stdin.
    let (markdown, base_dir, default_title) = match &input {
        Some(path) => {
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(e) => return fail(&t!("nie można odczytać {}: {e}", "cannot read {}: {e}", path.display())),
            };
            let title = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Markdown".to_string());
            (text, md_core::doc_base_dir(path), title)
        }
        None => {
            let mut text = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut text) {
                return fail(&t!("nie można odczytać stdin: {e}", "cannot read stdin: {e}"));
            }
            (text, None, "Markdown".to_string())
        }
    };

    // ITA-MD: the project's fact vocabulary, found from the input's folder.
    let (vocabulary, mut vocabulary_problems) = match &base_dir {
        Some(dir) => itamd::vocabulary_for(dir),
        None => (None, Vec::new()),
    };
    // ITA-MD settings (stub wordings, levels), found the same way.
    let (settings, settings_problems) = match &base_dir {
        Some(dir) => itamd::settings_for(dir),
        None => (None, Vec::new()),
    };
    vocabulary_problems.extend(settings_problems);

    // --itamd-profile: compile the conditional directives for one
    // configuration (fail closed: any ITA-MD error stops the conversion).
    let markdown = match &itamd_profile {
        Some(facts_path) => match itamd::compile_with_facts_file(&markdown, base_dir.as_deref(), facts_path) {
            Ok(compiled) => compiled.text,
            Err(problems) => return fail_itamd(&problems),
        },
        None => markdown,
    };

    // --strip-notes: preview the deliverable — drop the source-only working
    // notes exactly the way md2docx does. Without it a source is shown as a
    // source: ITA-MD directives annotated, every branch visible.
    let markdown = if strip_notes {
        let stripped = md_core::strip_source_notes(&markdown);
        if stripped.itamd_directives > 0 {
            eprintln!("md2html: {}", itamd::warning_uncompiled());
        }
        stripped.text
    } else if itamd_profile.is_none() {
        let annotated = itamd::annotate(
            &markdown,
            &itamd::AnnotateOptions {
                vocabulary: vocabulary.as_ref(),
                settings: settings.as_ref(),
                extra: vocabulary_problems,
                ..Default::default()
            },
        );
        let errors = annotated.diagnostics.iter().filter(|d| d.is_error()).count();
        if errors > 0 {
            eprintln!(
                "{}",
                t!(
                    "md2html: ITA-MD: błędy w źródle: {errors} (lista na początku strony)",
                    "md2html: ITA-MD: {errors} error(s) in the source (listed at the top of the page)"
                )
            );
        }
        annotated.markdown
    } else {
        markdown
    };

    // Image paths are left as authored (they resolve relative to the output's
    // location in a normal browser) — matching MDView's --html behavior.
    let mut body = render(&markdown, &RenderOptions::default()).body;
    if itamd_profile.is_some() {
        body = itamd::dim_stubs(&body, settings.as_ref());
    }

    // --embed: inline every local image as a data: URI so the page is fully
    // self-contained (openable from anywhere, no files needed next to it).
    if embed {
        if let Some(dir) = &base_dir {
            body = md_core::export::inline_local_images(&body, dir);
        }
    }

    let html = if body_only {
        body
    } else {
        wrap_html(
            &body,
            &PageOptions {
                dark_mode: dark,
                title: title.as_deref().unwrap_or(&default_title),
                assets: if embed { AssetMode::Embedded } else { AssetMode::Cdn },
                extra_js: "",
                itamd_hidden: false,
            },
        )
    };

    match &output {
        Some(path) => {
            if let Err(e) = std::fs::write(path, &html) {
                return fail(&t!("nie można zapisać {}: {e}", "cannot write {}: {e}", path.display()));
            }
            eprintln!("{}", t!("zapisano {} ({} bajtów)", "wrote {} ({} bytes)", path.display(), html.len()));
        }
        None => print!("{html}"),
    }
    ExitCode::SUCCESS
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("md2html: {msg}");
    eprintln!("{}", pick("Pomoc: 'md2html --help'.", "Try 'md2html --help'."));
    ExitCode::FAILURE
}

/// Report ITA-MD problems (vocabulary, fact set, compilation) and fail.
fn fail_itamd(problems: &[itamd::Diagnostic]) -> ExitCode {
    for p in problems {
        eprintln!("md2html: ITA-MD: {p}");
    }
    eprintln!(
        "{}",
        pick(
            "md2html: ITA-MD: nic nie zapisano (kompilator przerywa przy błędzie)",
            "md2html: ITA-MD: nothing written (the compiler fails closed)"
        )
    );
    ExitCode::FAILURE
}

/// "missing value for <flag>" in the interface language.
fn missing_value(flag: &str) -> String {
    t!("brak wartości dla {flag}", "missing value for {flag}")
}

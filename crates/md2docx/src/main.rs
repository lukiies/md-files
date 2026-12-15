//! md2docx: convert a markdown file to a Word document.
//!
//! A cross-platform front-end for pandoc — the same conversion pipeline used
//! for the MSc report builds — with sane defaults: the input's folder is the
//! resource path (so relative images resolve), and pandoc is located even
//! when it is installed but not on PATH (the default Windows per-user
//! installer location, plus common Unix prefixes).

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use md_core::i18n::pick;
use md_core::{itamd, t};

const USAGE_EN: &str = "\
md2docx - convert Markdown to a Word document (via pandoc)

The .md file is treated as the editable SOURCE and the .docx as the compiled
deliverable: visible working notes (any blockquote opening with an emoji
marker, e.g. \"> \u{1f7e2} **[DRAFTED]** ...\"), HTML comments and legacy
[DRAFTED]/[EXPANSION NOTE] lines are stripped before conversion, so they
never reach the document. A \"> \u{1f9ed} **[TABLE OF CONTENTS]**\" marker
note turns into a pandoc table of contents at conversion time.

ITA-MD conditional directives (docs/ITA-MD) are stripped too, with every
branch kept and a warning: such a file is a source, not a deliverable. Use
--itamd-profile to compile it for one configuration instead. Anchors
({#id}) are removed and internal links ([words](#id)) become their words.

Usage:
  md2docx [OPTIONS] FILE

Arguments:
  FILE                  Markdown file to convert

Options:
  -o, --out FILE        Output .docx path (default: input name with .docx)
  --reference-doc FILE  Style the output like this reference .docx (pandoc
                        --reference-doc: fonts, heading styles, margins)
  --toc                 Insert a table of contents
  --keep-notes          Convert the source verbatim - do not strip notes,
                        HTML comments or placeholders markers
  --final               Deliverable must be clean: refuse to convert while
                        any TBC placeholder remains in the source, or while
                        it still holds uncompiled ITA-MD directives
  --itamd-profile FACTS Compile the ITA-MD directives for the configuration
                        in FACTS (a JSON object of facts, or a generator
                        manifest with a \"facts\" member) before converting;
                        any ITA-MD error stops the conversion
  --pandoc PATH         Use this pandoc executable
  -h, --help            Show this help

Examples:
  md2docx report.md
  md2docx report.md -o \"Final Report.docx\" --reference-doc styles.docx
  md2docx \"report (editable source).md\" -o \"report (final).docx\" --final

Messages follow the system language (Polish or English); set MDFILES_LANG=pl
or MDFILES_LANG=en to choose.
";

const USAGE_PL: &str = "\
md2docx - zamiana Markdown na dokument Word (przez pandoc)

Plik .md jest edytowalnym ŹRÓDŁEM, a .docx skompilowanym egzemplarzem:
widoczne notatki robocze (każdy cytat zaczynający się znacznikiem emoji,
np. \"> \u{1f7e2} **[DRAFTED]** ...\"), komentarze HTML i dawne wiersze
[DRAFTED]/[EXPANSION NOTE] są usuwane przed zamianą, więc nigdy nie trafiają
do dokumentu. Notatka \"> \u{1f9ed} **[TABLE OF CONTENTS]**\" zamienia się
w spis treści pandoc.

Dyrektywy warunkowe ITA-MD (docs/ITA-MD) też są usuwane, z zachowaniem
wszystkich gałęzi i z ostrzeżeniem: taki plik jest źródłem, nie egzemplarzem.
Użyj --itamd-profile, aby skompilować go dla jednej konfiguracji. Kotwice
({#id}) są usuwane, a odnośniki wewnętrzne ([słowa](#id)) stają się słowami.

Użycie:
  md2docx [OPCJE] PLIK

Argumenty:
  PLIK                  Plik Markdown do zamiany

Opcje:
  -o, --out PLIK        Ścieżka wyniku .docx (domyślnie: nazwa wejścia z .docx)
  --reference-doc PLIK  Styl jak w tym wzorcowym .docx (pandoc
                        --reference-doc: czcionki, style nagłówków, marginesy)
  --toc                 Wstaw spis treści
  --keep-notes          Zamień źródło dosłownie - bez usuwania notatek,
                        komentarzy HTML i znaczników
  --final               Egzemplarz musi być czysty: odmowa zamiany, dopóki
                        w źródle jest znacznik TBC albo nieskompilowane
                        dyrektywy ITA-MD
  --itamd-profile FAKTY Skompiluj dyrektywy ITA-MD dla konfiguracji z pliku
                        FAKTY (obiekt JSON z faktami albo manifest generatora
                        z polem \"facts\") przed zamianą; każdy błąd ITA-MD
                        przerywa zamianę
  --pandoc ŚCIEŻKA      Użyj tego programu pandoc
  -h, --help            Pokaż tę pomoc

Przykłady:
  md2docx raport.md
  md2docx raport.md -o \"Raport końcowy.docx\" --reference-doc style.docx
  md2docx \"raport (źródło).md\" -o \"raport (wersja końcowa).docx\" --final

Komunikaty są w języku systemu (polski albo angielski); MDFILES_LANG=pl
albo MDFILES_LANG=en wybiera język.
";

fn main() -> ExitCode {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut reference_doc: Option<PathBuf> = None;
    let mut toc = false;
    let mut keep_notes = false;
    let mut final_stage = false;
    let mut pandoc_override: Option<PathBuf> = None;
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
            "--reference-doc" => match args.next() {
                Some(v) => reference_doc = Some(PathBuf::from(v)),
                None => return fail(&missing_value("--reference-doc")),
            },
            "--toc" => toc = true,
            "--keep-notes" => keep_notes = true,
            "--final" => final_stage = true,
            "--pandoc" => match args.next() {
                Some(v) => pandoc_override = Some(PathBuf::from(v)),
                None => return fail(&missing_value("--pandoc")),
            },
            "--itamd-profile" => match args.next() {
                Some(v) => itamd_profile = Some(PathBuf::from(v)),
                None => return fail(&missing_value("--itamd-profile")),
            },
            _ if arg.starts_with('-') => return fail(&t!("nieznana opcja: {arg}", "unknown option: {arg}")),
            _ => {
                if input.is_some() {
                    return fail(pick("podano więcej niż jeden plik wejściowy", "more than one input file given"));
                }
                input = Some(PathBuf::from(arg));
            }
        }
    }

    let Some(input) = input else {
        return fail(pick("nie podano pliku wejściowego", "no input file given"));
    };
    if !input.is_file() {
        return fail(&t!("nie znaleziono pliku wejściowego: {}", "input not found: {}", input.display()));
    }

    let output = output.unwrap_or_else(|| input.with_extension("docx"));

    // All user input is validated before pandoc is even looked for, so a
    // machine without pandoc still reports what is actually wrong with the
    // invocation instead of masking it behind the install instructions.
    if let Some(reference) = &reference_doc {
        if !reference.is_file() {
            return fail(&t!("nie znaleziono wzorcowego dokumentu: {}", "reference doc not found: {}", reference.display()));
        }
    }

    // Relative images in the document resolve against the input's folder.
    let resource_dir = input
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    let text = match std::fs::read_to_string(&input) {
        Ok(t) => t,
        Err(e) => return fail(&t!("nie można odczytać {}: {e}", "cannot read {}: {e}", input.display())),
    };

    // --itamd-profile: compile the ITA-MD directives for one configuration
    // (fail closed). Without it, directives stay a source's text: they are
    // stripped with every branch kept, and the user is told so.
    let compiled = match &itamd_profile {
        Some(facts_path) => {
            let doc_dir = md_core::doc_base_dir(&input).unwrap_or_else(|| resource_dir.clone());
            match itamd::compile_with_facts_file(&text, Some(&doc_dir), facts_path) {
                Ok(c) => Some(c.text),
                Err(problems) => return fail_itamd(&problems),
            }
        }
        None => None,
    };
    let uncompiled_directives = if compiled.is_none() { itamd::count_directives(&text) } else { 0 };
    if uncompiled_directives > 0 {
        eprintln!("md2docx: {}", itamd::warning_uncompiled());
        if final_stage {
            eprintln!(
                "{}",
                t!(
                    "md2docx: ODMOWA zamiany jako wersji końcowej: źródło zawiera dyrektywy ITA-MD \
                     ({uncompiled_directives}); skompiluj je przez --itamd-profile FAKTY.",
                    "md2docx: REFUSING to convert as final: the source holds {uncompiled_directives} \
                     ITA-MD directive(s); compile it with --itamd-profile FACTS."
                )
            );
            return ExitCode::FAILURE;
        }
    }

    // Decided on the source: anchors or directives make it an ITA-MD source.
    let itamd_source = itamd::is_source(&text);

    // Source -> deliverable: strip working notes unless asked not to.
    let deliverable = if keep_notes {
        let verbatim = compiled.unwrap_or(text);
        if final_stage {
            if let Some(code) = refuse_final(&verbatim) {
                return code;
            }
        }
        verbatim
    } else {
        let stripped = md_core::strip_source_notes(compiled.as_deref().unwrap_or(&text));
        if final_stage {
            if let Some(code) = refuse_final(&stripped.text) {
                return code;
            }
        }
        if stripped.wants_toc {
            toc = true;
        }
        if stripped.wants_figures_list || stripped.wants_tables_list {
            eprintln!(
                "{}",
                pick(
                    "md2docx: uwaga - znaczniki [TABLE OF FIGURES]/[LIST OF TABLES] \
                     zostały usunięte; samoaktualizujące się pola Worda wymagają \
                     obróbki pliku docx, której pandoc nie wykona.",
                    "md2docx: note - [TABLE OF FIGURES]/[LIST OF TABLES] markers were \
                     stripped; auto-updatable Word fields need a docx post-processing \
                     step, which pandoc cannot produce."
                )
            );
        }
        stripped.text
    };

    // Word has no ITA-MD anchors: in an ITA-MD source they go, and internal
    // links become their words (external links stay links) - the same as
    // the built-in Word export. Other documents keep their `#section` links.
    // The text goes through a temp file; --resource-path keeps relative
    // images resolving against the real input's folder.
    let for_word = if itamd_source {
        itamd::without_anchors_and_internal_links(&deliverable)
    } else {
        deliverable
    };
    let temp_input = match write_temp(&for_word) {
        Ok(temp) => temp,
        Err(code) => return code,
    };

    let Some(pandoc) = pandoc_override.or_else(find_pandoc) else {
        let _ = std::fs::remove_file(&temp_input);
        eprintln!("{}", pick("md2docx: nie znaleziono programu pandoc.", "md2docx: pandoc not found."));
        eprintln!();
        eprintln!("{}", pick("Zainstaluj go i spróbuj ponownie:", "Install it and retry:"));
        eprintln!("  Windows: winget install --id JohnMacFarlane.Pandoc");
        eprintln!("  macOS:   brew install pandoc");
        eprintln!(
            "{}",
            pick(
                "  Linux:   sudo apt install pandoc   (albo pakiet Twojej dystrybucji)",
                "  Linux:   sudo apt install pandoc   (or your distro's package)"
            )
        );
        eprintln!();
        eprintln!(
            "{}",
            pick(
                "Albo wskaż istniejącą instalację przez --pandoc <ścieżka>.",
                "Or point at an existing install with --pandoc <path>."
            )
        );
        return ExitCode::FAILURE;
    };

    let mut cmd = Command::new(&pandoc);
    cmd.arg(&temp_input)
        .arg("-o")
        .arg(&output)
        .args(["--from", "markdown", "--to", "docx"])
        .arg("--resource-path")
        .arg(&resource_dir);
    if toc {
        cmd.arg("--toc");
    }
    if let Some(reference) = &reference_doc {
        cmd.arg("--reference-doc").arg(reference);
    }

    let result = cmd.status();
    let _ = std::fs::remove_file(&temp_input);

    match result {
        Ok(status) if status.success() => {
            println!("{}", t!("zapisano {}", "wrote {}", output.display()));
            ExitCode::SUCCESS
        }
        Ok(status) => {
            eprintln!("{}", t!("md2docx: pandoc nie powiódł się (kod wyjścia {:?})", "md2docx: pandoc failed (exit code {:?})", status.code()));
            ExitCode::FAILURE
        }
        Err(e) => fail(&t!("nie można uruchomić pandoc ({}): {e}", "cannot run pandoc ({}): {e}", pandoc.display())),
    }
}

/// Write the text pandoc converts to a temp file (the real input's folder
/// stays the resource path).
fn write_temp(text: &str) -> Result<PathBuf, ExitCode> {
    let temp = std::env::temp_dir().join(format!("md2docx-{}.md", std::process::id()));
    match std::fs::write(&temp, text) {
        Ok(()) => Ok(temp),
        Err(e) => Err(fail(&t!("nie można zapisać pliku tymczasowego {}: {e}", "cannot write temp file {}: {e}", temp.display()))),
    }
}

/// Report ITA-MD problems (vocabulary, fact set, compilation) and fail.
fn fail_itamd(problems: &[itamd::Diagnostic]) -> ExitCode {
    for p in problems {
        eprintln!("md2docx: ITA-MD: {p}");
    }
    eprintln!(
        "{}",
        pick(
            "md2docx: ITA-MD: nic nie zapisano (kompilator przerywa przy błędzie)",
            "md2docx: ITA-MD: nothing written (the compiler fails closed)"
        )
    );
    ExitCode::FAILURE
}

/// The --final guard: a deliverable marked final must contain no TBC
/// placeholders. Returns the failure exit code if any remain.
fn refuse_final(text: &str) -> Option<ExitCode> {
    let tbc = md_core::count_tbc(text);
    if tbc > 0 {
        eprintln!(
            "{}",
            t!(
                "md2docx: ODMOWA zamiany jako wersji końcowej: w źródle zostały \
                 znaczniki TBC ({tbc}).",
                "md2docx: REFUSING to convert as final: {tbc} TBC placeholder(s) \
                 remain in the source."
            )
        );
        return Some(ExitCode::FAILURE);
    }
    None
}

/// Locate pandoc: PATH first, then the locations the installers use.
fn find_pandoc() -> Option<PathBuf> {
    // PATH lookup by just running it.
    if Command::new("pandoc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
    {
        return Some(PathBuf::from("pandoc"));
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(Path::new(&local).join("Pandoc").join("pandoc.exe"));
        }
        if let Ok(program_files) = std::env::var("ProgramFiles") {
            candidates.push(Path::new(&program_files).join("Pandoc").join("pandoc.exe"));
        }
    }
    #[cfg(not(windows))]
    {
        for p in ["/usr/local/bin/pandoc", "/opt/homebrew/bin/pandoc", "/usr/bin/pandoc"] {
            candidates.push(PathBuf::from(p));
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("md2docx: {msg}");
    eprintln!("{}", pick("Pomoc: 'md2docx --help'.", "Try 'md2docx --help'."));
    ExitCode::FAILURE
}

/// "missing value for <flag>" in the interface language.
fn missing_value(flag: &str) -> String {
    t!("brak wartości dla {flag}", "missing value for {flag}")
}

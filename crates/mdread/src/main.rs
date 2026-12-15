//! mdread: a fast, cross-platform Markdown reader.
//!
//! The cross-platform successor of the MDView fork's GUI viewer, built on
//! wry + tao (WebView2 on Windows, WebKitGTK on Linux, WKWebView on macOS).
//!
//! Architecture: every page the WebView shows is served on demand through a
//! custom `mdfiles` protocol. A page URL encodes the absolute path of the
//! markdown file it renders, so
//!
//! * there is no HTML size limit (nothing is pushed as a string — the MDView
//!   2 MB `NavigateToString` problem cannot exist here),
//! * links between markdown files are plain navigations — the WebView's own
//!   history drives Back/Forward across files and folders,
//! * live reload is just `location.reload()` — the handler re-reads the file,
//! * images are served straight from disk with correct MIME types, however
//!   many and however large they are.
//!
//! Sources with ITA-MD conditional directives are shown annotated (every
//! branch visible, conditions as frames and chips, a "Warunki: pokaż /
//! ukryj" switch that is remembered), and "Podgląd dla profilu…" compiles
//! them for one configuration's fact set.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Window, WindowBuilder};
use wry::http::{header::CONTENT_TYPE, Request, Response};
use wry::WebViewBuilder;
#[cfg(windows)]
use wry::WebViewBuilderExtWindows;

#[cfg(windows)]
mod hidden_desktop;

use md_core::i18n::pick;
use md_core::itamd;
use md_core::{percent_decode, percent_encode, t};

mod publish;
mod texts;

/// ITA-MD view state shared by the event loop and the protocol handler.
struct ItamdView {
    /// "Warunki: ukryj": directive decorations hidden (persisted).
    hidden: AtomicBool,
    /// The fact set of an active "Podgląd dla profilu…" (session only).
    profile: Mutex<Option<PathBuf>>,
}

/// Requests dispatched from the IPC/protocol threads to the event loop.
#[derive(Debug)]
enum UserEvent {
    /// A page finished loading: apply the persisted zoom factor. Carries
    /// what the page reported about its ITA-MD content (for smoke tests).
    PageLoaded(String),
    /// "Warunki: pokaż / ukryj" switched in the page toolbar.
    ItamdHidden(bool),
    /// "Podgląd dla profilu…": choose a fact set, show the compiled text.
    ItamdChooseProfile,
    /// Leave the compiled preview, back to the annotated source.
    ItamdSource,
    /// The document on screen changed on disk: reload it.
    ReloadDocument,
    /// Show the file-open dialog and navigate to the chosen file.
    OpenDialog,
    /// Open a non-markdown / external URL with the system handler.
    OpenExternal(String),
    /// Update the window title to the served document's filename.
    SetTitle(String),
    /// Save the document on screen as `kind` (tray button or shortcut).
    Save(ExportKind, SaveVia),
    /// A save finished in the background: the message for the page.
    Saved(Result<String, String>),
    /// Export smoke test: what the page reports about the save tray.
    SmokeTray(String),
    /// A Word export needs the page to draw these mermaid diagrams.
    RenderDiagrams(u64, Vec<String>),
    /// The page asks for the export settings.
    SettingsGet,
    /// "Ustawienia" saved: target and public address as typed.
    SettingsSave(String, String),
    /// "Eksport" clicked: ask for the file name.
    PublishAsk,
    /// Publish under this name (true: replace a file already there).
    Publish(String, bool),
    /// A publish finished in the background.
    PublishDone(Result<PublishOutcome, String>),
    /// "Kopiuj" next to a published address.
    CopyText(String),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Close,
}

/// What a publish did.
#[derive(Debug)]
enum PublishOutcome {
    /// Uploaded; the public address.
    Written(String),
    /// A file of that name is already there: ask before replacing it.
    AlreadyThere(String),
}

/// A message from the page about one diagram of a Word export.
#[derive(Debug, PartialEq)]
enum DiagramMessage {
    /// Diagram `index` drawn: PNG bytes and its width in CSS pixels.
    Picture(usize, Vec<u8>, u32),
    /// Diagram `index` could not be drawn.
    Failed(usize, String),
    /// Every diagram of the job was handled.
    Done,
}

/// Word exports waiting for their diagrams, by job number.
type DiagramJobs = Arc<Mutex<HashMap<u64, mpsc::Sender<DiagramMessage>>>>;

/// `diagram:<job>:<index>:<width>:data:image/png;base64,…`,
/// `diagram-failed:<job>:<index>:<reason>`, `diagrams-done:<job>`.
fn parse_diagram_ipc(msg: &str) -> Option<(u64, DiagramMessage)> {
    if let Some(rest) = msg.strip_prefix("diagrams-done:") {
        return Some((rest.parse().ok()?, DiagramMessage::Done));
    }
    if let Some(rest) = msg.strip_prefix("diagram-failed:") {
        let mut parts = rest.splitn(3, ':');
        let job = parts.next()?.parse().ok()?;
        let index = parts.next()?.parse().ok()?;
        return Some((job, DiagramMessage::Failed(index, parts.next().unwrap_or("").to_string())));
    }
    let rest = msg.strip_prefix("diagram:")?;
    let mut parts = rest.splitn(4, ':');
    let job = parts.next()?.parse().ok()?;
    let index = parts.next()?.parse().ok()?;
    let width = parts.next()?.parse().ok()?;
    let png = md_core::base64_decode(parts.next()?.strip_prefix("data:image/png;base64,")?)?;
    Some((job, DiagramMessage::Picture(index, png, width)))
}

/// The formats the save tray offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportKind {
    Md,
    Html,
    Docx,
}

impl ExportKind {
    fn from_ipc(name: &str) -> Option<Self> {
        match name {
            "md" => Some(Self::Md),
            "html" => Some(Self::Html),
            "docx" => Some(Self::Docx),
            _ => None,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Md => "md",
            Self::Html => "html",
            Self::Docx => "docx",
        }
    }

    /// The file-type name in the save dialog.
    fn filter_name(self) -> &'static str {
        match self {
            Self::Md => "Markdown",
            Self::Html => pick("Strona HTML", "HTML page"),
            Self::Docx => pick("Dokument Word", "Word document"),
        }
    }
}

/// How a save was asked for: a keyboard shortcut or a tray button. Only the
/// export smoke test tells them apart (one file per path).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SaveVia {
    Key,
    Button,
}

/// The URL prefix the custom protocol is reachable under. wry maps custom
/// protocols differently per platform.
fn proto_base() -> &'static str {
    if cfg!(any(windows, target_os = "android")) {
        "https://mdfiles.localhost"
    } else {
        "mdfiles://localhost"
    }
}

/// The viewer URL that renders a given markdown file (+ optional fragment).
fn page_url(path: &Path, fragment: Option<&str>) -> String {
    let mut url = format!(
        "{}/page?p={}",
        proto_base(),
        percent_encode(&path.to_string_lossy())
    );
    if let Some(frag) = fragment {
        url.push('#');
        url.push_str(frag);
    }
    url
}

const USAGE_EN: &str = "\
mdread - fast cross-platform Markdown reader

Usage:
  mdread [OPTIONS] [FILE]

Arguments:
  [FILE]      Markdown file to open (a file dialog is shown if omitted)

Options:
  --dark                 Force dark mode
  --light                Force light mode (default: follow the system setting)
  --itamd-profile FACTS  Start in the compiled preview of ITA-MD directives for
                         the configuration in FACTS (JSON fact set)
  -h, --help             Show this help

ITA-MD sources (conditional directives, docs/ITA-MD) are shown annotated: the
toolbar switches the decorations on and off (remembered) and offers a preview
for a profile, which compiles the source for one fact set.

Save the document on screen (also the tray in the top-right corner, fully
visible under the mouse):
  Ctrl+S              save as Markdown (a copy of the source)
  Ctrl+H              save as HTML (self-contained, renders offline)
  Ctrl+W              save as Word (.docx, built in-process, no pandoc)
HTML and Word get the deliverable: working notes stripped, ITA-MD compiled
for the fact set of the active preview for a profile (else stripped, all
branches kept, with a warning). Diagrams in Word are pictures with a
transparent background, readable on a light and on a dark page.

Keys:
  ESC                 close
  Ctrl+O              open file
  Ctrl+scroll / +/-   zoom (persisted)
  Ctrl+0              reset zoom
  Mouse Back/Forward  navigate history across linked .md files

Window position, size, maximized state, and zoom persist across sessions.
The interface speaks the system language (Polish or English); set
MDFILES_LANG=pl or MDFILES_LANG=en to choose.
";

const USAGE_PL: &str = "\
mdread - szybki, wieloplatformowy czytnik Markdown

Użycie:
  mdread [OPCJE] [PLIK]

Argumenty:
  [PLIK]      Plik Markdown do otwarcia (bez niego pojawia się okno wyboru)

Opcje:
  --dark                 Wymuś tryb ciemny
  --light                Wymuś tryb jasny (domyślnie: jak w ustawieniach systemu)
  --itamd-profile FAKTY  Zacznij od podglądu dyrektyw ITA-MD skompilowanych dla
                         konfiguracji z pliku FAKTY (zestaw faktów JSON)
  -h, --help             Pokaż tę pomoc

Źródła ITA-MD (dyrektywy warunkowe, docs/ITA-MD) są pokazywane z adnotacjami:
pasek narzędzi włącza i wyłącza oznaczenia (ustawienie jest zapamiętywane)
i oferuje \"Podgląd dla profilu...\", który kompiluje źródło dla jednego
zestawu faktów.

Zapis oglądanego dokumentu (także zasobnik w prawym górnym rogu, w pełni
widoczny pod myszą):
  Ctrl+S              zapisz jako Markdown (kopia źródła)
  Ctrl+H              zapisz jako HTML (samodzielna strona, działa offline)
  Ctrl+W              zapisz jako Word (.docx, budowany w programie, bez pandoc)
HTML i Word dostają egzemplarz: notatki robocze usunięte, ITA-MD skompilowane
dla zestawu faktów aktywnego \"Podglądu dla profilu...\" (w innym razie
dyrektywy usunięte z zachowaniem wszystkich gałęzi i z ostrzeżeniem).
Diagramy w Wordzie to obrazy z przezroczystym tłem, czytelne na jasnej
i na ciemnej stronie.

Klawisze:
  ESC                 zamknij
  Ctrl+O              otwórz plik
  Ctrl+kółko / +/-    powiększenie (zapamiętywane)
  Ctrl+0              przywróć powiększenie
  Mysz Wstecz/Dalej   historia między połączonymi plikami .md

Położenie, rozmiar i maksymalizacja okna oraz powiększenie są zapamiętywane.
Interfejs mówi językiem systemu (polski albo angielski); MDFILES_LANG=pl
albo MDFILES_LANG=en wybiera język.
";

fn main() {
    let mut file_arg: Option<PathBuf> = None;
    let mut force_dark: Option<bool> = None;
    let mut profile_arg: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", pick(USAGE_PL, USAGE_EN));
                return;
            }
            "--dark" => force_dark = Some(true),
            "--light" => force_dark = Some(false),
            "--itamd-profile" => match args.next() {
                Some(v) => profile_arg = Some(PathBuf::from(v)),
                None => {
                    eprintln!(
                        "{}",
                        t!(
                            "mdread: brak wartości dla --itamd-profile\nPomoc: 'mdread --help'.",
                            "mdread: missing value for --itamd-profile\nTry 'mdread --help'."
                        )
                    );
                    std::process::exit(2);
                }
            },
            _ if arg.starts_with('-') => {
                eprintln!(
                    "{}",
                    t!("mdread: nieznana opcja: {arg}\nPomoc: 'mdread --help'.", "mdread: unknown option: {arg}\nTry 'mdread --help'.")
                );
                std::process::exit(2);
            }
            _ => file_arg = Some(PathBuf::from(arg)),
        }
    }

    let dark_mode = force_dark.unwrap_or_else(|| {
        matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
    });

    // MDREAD_SMOKE=1: exit 0 as soon as the first page reports DOMContentLoaded
    // through IPC (proof the protocol handler served it and the WebView
    // rendered), or 3 on timeout. Lets tests and scripts verify the full
    // window → protocol → render pipeline; the window is never shown. With
    // MDREAD_SMOKE_FIND=<text> the report also says whether <text> is on
    // the page (found=1 or found=0).
    //
    // MDREAD_SMOKE_EXPORT=<dir>: after the page loads, press Ctrl+S / Ctrl+H /
    // Ctrl+W and click the three tray buttons through the page itself; every
    // save goes to <dir> without a dialog. Exit 0 when all six files are
    // written and valid, 4 on a failed save, 3 on timeout.
    //
    // MDREAD_SMOKE_DIAGRAMS=<dir>: after the page loads, draw every mermaid
    // diagram of the document the way a Word export does and write them to
    // <dir> as diagram-<n>.png. Exit 0 when all are drawn, 4 when one is
    // not, 3 on timeout.
    let smoke_export: Option<PathBuf> = std::env::var_os("MDREAD_SMOKE_EXPORT").map(PathBuf::from);
    let smoke_diagrams: Option<PathBuf> = std::env::var_os("MDREAD_SMOKE_DIAGRAMS").map(PathBuf::from);
    let smoke_test = std::env::var_os("MDREAD_SMOKE").is_some()
        || smoke_export.is_some()
        || smoke_diagrams.is_some()
        || std::env::var_os("MDREAD_SMOKE_PUBLISH").is_some();
    // A smoke run never touches the user's desktop: the work happens in a
    // copy on a hidden desktop of its own (hidden_desktop.rs).
    #[cfg(windows)]
    if smoke_test {
        if let Some(code) = hidden_desktop::run_smoke_on_hidden_desktop() {
            std::process::exit(code);
        }
    }
    if smoke_test {
        // 60 s: the first start of WebView2 on a fresh machine (a CI runner,
        // a new install folder) can take well over 20 s.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            eprintln!("mdread: smoke test timed out (60 s) waiting for the page and the test steps");
            std::process::exit(3);
        });
    }

    // Resolve the file to open: CLI argument or file dialog.
    let initial = match file_arg {
        Some(p) => match std::fs::canonicalize(&p) {
            Ok(abs) => abs,
            Err(e) => {
                eprintln!("{}", t!("mdread: nie można otworzyć {}: {e}", "mdread: cannot open {}: {e}", p.display()));
                std::process::exit(1);
            }
        },
        None => match pick_markdown_file() {
            Some(p) => p,
            None => return, // dialog cancelled
        },
    };

    // A fact set given on the command line resolves against the working
    // directory now; a missing file shows up as an error in the preview.
    let profile_arg = profile_arg.map(|p| std::fs::canonicalize(&p).unwrap_or(p));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let config = load_config();
    let itamd_view = Arc::new(ItamdView {
        hidden: AtomicBool::new(config.itamd_hidden),
        profile: Mutex::new(profile_arg),
    });
    // Where "Eksport" publishes (remembered in the config file).
    let publish_settings = Arc::new(Mutex::new(config.publish.clone()));
    // Diagrams being drawn by the page for a Word export, by job.
    let diagram_jobs: DiagramJobs = Arc::new(Mutex::new(HashMap::new()));
    // MDREAD_SMOKE_PUBLISH=<name>: the page publishes the document twice
    // under <name> through the export button (the second time answering
    // "replace"), then mdread exits 0 (4 on a failure, 3 on timeout).
    let smoke_publish: Option<String> = std::env::var("MDREAD_SMOKE_PUBLISH").ok();

    let title = format!(
        "{} - mdread",
        initial.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    );
    let mut window_builder = WindowBuilder::new().with_title(&title);
    window_builder = match config.window {
        Some((x, y, w, h)) => window_builder
            .with_position(PhysicalPosition::new(x, y))
            .with_inner_size(PhysicalSize::new(w, h)),
        None => window_builder.with_inner_size(LogicalSize::new(1000.0, 800.0)),
    };
    if config.maximized {
        window_builder = window_builder.with_maximized(true);
    }
    if smoke_test {
        // Tests never show a window on the user's screen or take the focus.
        window_builder = window_builder.with_visible(false).with_focused(false);
    }
    let window = window_builder
        .build(&event_loop)
        .expect("failed to create window");

    // The document currently on screen, shared with the protocol handler
    // (which updates it on every page render) and the live-reload watcher.
    let current_doc: Arc<Mutex<PathBuf>> = Arc::new(Mutex::new(initial.clone()));

    // ---- custom protocol: pages, document files, bundled assets ------------
    let handler_doc = current_doc.clone();
    let handler_proxy = proxy.clone();
    let handler_view = itamd_view.clone();
    let protocol = move |_id: wry::WebViewId, request: Request<Vec<u8>>| -> Response<Cow<'static, [u8]>> {
        #[cfg(debug_assertions)]
        eprintln!("[mdread] protocol request: {}", request.uri());
        serve(&request, dark_mode, &handler_doc, &handler_proxy, &handler_view)
    };

    // ---- IPC: keyboard/zoom/link glue from the injected script -------------
    let ipc_proxy = proxy.clone();
    let ipc_jobs = diagram_jobs.clone();
    let ipc = move |request: Request<String>| {
        // Diagram pictures go straight to the export waiting for them.
        if let Some((job, message)) = parse_diagram_ipc(request.body()) {
            if let Some(waiting) = ipc_jobs.lock().unwrap().get(&job) {
                let _ = waiting.send(message);
            }
            return;
        }
        if let Some(event) = parse_ipc(request.body()) {
            let _ = ipc_proxy.send_event(event);
        }
    };

    #[cfg(debug_assertions)]
    eprintln!("[mdread] initial={} url={}", initial.display(), page_url(&initial, None));

    let init_script = glue_script(dark_mode);

    let builder = WebViewBuilder::new()
        .with_url(page_url(&initial, None))
        .with_custom_protocol("mdfiles".to_string(), protocol)
        .with_initialization_script(&init_script)
        // A smoke run's WebView never asks for the keyboard focus.
        .with_focused(!smoke_test)
        .with_ipc_handler(ipc);

    // On Windows, wry maps custom protocols to `<http|https>://mdfiles.localhost`
    // and intercepts only that prefix — and it defaults to http. Every URL this
    // viewer builds uses https (see proto_base), so the two MUST stay in sync:
    // without this call the interception filter never matches and every page
    // fails with ERR_CONNECTION_REFUSED.
    #[cfg(windows)]
    let builder = builder.with_https_scheme(true);

    #[cfg(any(windows, target_os = "macos"))]
    let webview = builder.build(&window).expect("failed to create webview");
    #[cfg(not(any(windows, target_os = "macos")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("no default vbox");
        builder.build_gtk(vbox).expect("failed to create webview")
    };

    // ---- live reload: poll the current document's timestamp/size ----------
    // Only metadata is polled — the file is never held open, so editors stay
    // free to write, rename, or delete it. A transient failed stat (save in
    // progress) is simply retried on the next tick.
    {
        let watch_doc = current_doc.clone();
        let watch_proxy = proxy.clone();
        std::thread::spawn(move || {
            let mut last: Option<(PathBuf, SystemTime, u64)> = None;
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let path = watch_doc.lock().unwrap().clone();
                let Ok(meta) = std::fs::metadata(&path) else { continue };
                let Ok(modified) = meta.modified() else { continue };
                let stamp = (path.clone(), modified, meta.len());
                match &last {
                    Some(prev) if prev.0 == stamp.0 && (prev.1 != stamp.1 || prev.2 != stamp.2) => {
                        last = Some(stamp);
                        let _ = watch_proxy.send_event(UserEvent::ReloadDocument);
                    }
                    _ => last = Some(stamp),
                }
            }
        });
    }

    let mut zoom = config.zoom;
    // Last known un-maximized window geometry, updated as the user moves or
    // resizes the window and written back to the config on exit.
    let mut win_geom = config.window;
    // Export smoke test: the saves finished so far, and whether the page
    // was already asked to press the keys and click the tray.
    let mut smoke_saves: usize = 0;
    let mut smoke_started = false;
    // Publish smoke test: uploads done, and whether "replace?" was asked.
    let mut smoke_published: usize = 0;
    let mut smoke_overwrite_asked = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &publish_settings.lock().unwrap());
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    // Track normal geometry only: while maximized the saved
                    // values must stay at the pre-maximize state, and a
                    // minimized window reports the (-32000, -32000) parking
                    // position, which sane_geometry rejects.
                    if !window.is_maximized() {
                        if let Ok(pos) = window.outer_position() {
                            let size = window.inner_size();
                            if let Some(geom) =
                                sane_geometry(pos.x, pos.y, size.width, size.height)
                            {
                                win_geom = Some(geom);
                            }
                        }
                    }
                }
                _ => {}
            },
            Event::UserEvent(user) => match user {
                UserEvent::PageLoaded(report) => {
                    if let Some(name) = &smoke_publish {
                        if !smoke_started {
                            smoke_started = true;
                            eprintln!("mdread: publish smoke: page loaded ({report}); using the export button");
                            let _ = webview.evaluate_script(
                                &SMOKE_PUBLISH_JS
                                    .replace("__TRAY_REPORT__", SMOKE_TRAY_REPORT_JS)
                                    .replace("__NAME__", &js_string(name)),
                            );
                        }
                        return;
                    }
                    if smoke_export.is_some() {
                        if !smoke_started {
                            smoke_started = true;
                            eprintln!("mdread: export smoke: page loaded ({report}); pressing keys, clicking tray");
                            let _ = webview.evaluate_script(&SMOKE_EXPORT_JS.replace("__TRAY_REPORT__", SMOKE_TRAY_REPORT_JS));
                        }
                        return;
                    }
                    if let Some(dir) = &smoke_diagrams {
                        if !smoke_started {
                            smoke_started = true;
                            eprintln!("mdread: diagram smoke: page loaded ({report}); drawing the diagrams");
                            let (dir, doc) = (dir.clone(), current_doc.lock().unwrap().clone());
                            let (done, jobs) = (proxy.clone(), diagram_jobs.clone());
                            // Drawing waits for the page: off the event loop.
                            std::thread::spawn(move || std::process::exit(smoke_draw_diagrams(&doc, &dir, &done, &jobs)));
                        }
                        return;
                    }
                    if smoke_test {
                        eprintln!("mdread: smoke test OK (page loaded; {report})");
                        std::process::exit(0);
                    }
                    if (zoom - 1.0).abs() > f64::EPSILON {
                        let _ = webview.zoom(zoom);
                    }
                }
                UserEvent::ItamdHidden(hidden) => {
                    itamd_view.hidden.store(hidden, Ordering::Relaxed);
                    persist_state(&window, zoom, win_geom, hidden, &publish_settings.lock().unwrap());
                }
                UserEvent::ItamdChooseProfile => {
                    let chosen = rfd::FileDialog::new()
                        .set_title(pick("Podgląd dla profilu: plik faktów ITA-MD", "Preview for a profile: ITA-MD fact file"))
                        .add_filter(pick("Fakty ITA-MD (JSON)", "ITA-MD facts (JSON)"), &["json"])
                        .pick_file();
                    if let Some(path) = chosen {
                        *itamd_view.profile.lock().unwrap() = Some(path);
                        let _ = webview.evaluate_script("location.reload()");
                    }
                }
                UserEvent::ItamdSource => {
                    *itamd_view.profile.lock().unwrap() = None;
                    let _ = webview.evaluate_script("location.reload()");
                }
                UserEvent::ReloadDocument => {
                    let _ = webview.evaluate_script("location.reload()");
                }
                UserEvent::OpenDialog => {
                    if let Some(path) = pick_markdown_file() {
                        let _ = webview.load_url(&page_url(&path, None));
                    }
                }
                UserEvent::OpenExternal(url) => {
                    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
                        let _ = open::that_detached(&url);
                    }
                }
                UserEvent::SetTitle(name) => {
                    window.set_title(&format!("{name} - mdread"));
                }
                UserEvent::Save(kind, via) => {
                    let doc = current_doc.lock().unwrap().clone();
                    let target = match &smoke_export {
                        Some(dir) => Some(dir.join(smoke_target_name(&doc, kind, via))),
                        None => ask_save_path(&doc, kind),
                    };
                    let Some(target) = target else { return }; // dialog cancelled: nothing saved
                    let profile = itamd_view.profile.lock().unwrap().clone();
                    let done = proxy.clone();
                    let jobs = diagram_jobs.clone();
                    let _ = webview.evaluate_script(&toast_script(pick("Zapisywanie…", "Saving…"), "busy"));
                    // Conversion runs off the event loop: a large document
                    // never freezes the window (and the page stays free to
                    // draw the diagrams of a Word export).
                    std::thread::spawn(move || {
                        let draw = |codes: &[String]| draw_diagrams_in_page(codes, &done, &jobs);
                        let result = export_document(kind, &doc, profile.as_deref(), &target, &draw);
                        let _ = done.send_event(UserEvent::Saved(result));
                    });
                }
                UserEvent::RenderDiagrams(job, codes) => {
                    let list: Vec<String> = codes.iter().map(|c| js_string(c)).collect();
                    let _ = webview.evaluate_script(&format!(
                        "window.__mdreadRenderDiagrams ? window.__mdreadRenderDiagrams({job}, [{}]) : window.ipc.postMessage('diagrams-done:{job}')",
                        list.join(",")
                    ));
                }
                UserEvent::SettingsGet => {
                    let _ = webview.evaluate_script(&settings_script(&publish_settings.lock().unwrap()));
                }
                UserEvent::SettingsSave(target, url) => match publish::PublishSettings::from_input(&target, &url) {
                    Ok(settings) => {
                        let message = if settings.is_set() {
                            pick("Zapisano ustawienia eksportu", "Export settings saved")
                        } else {
                            pick("Eksport wyłączony", "Export switched off")
                        };
                        *publish_settings.lock().unwrap() = settings.clone();
                        persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &settings);
                        let _ = webview.evaluate_script(&settings_script(&settings));
                        let _ = webview.evaluate_script(&toast_script(message, "ok"));
                    }
                    Err(e) => {
                        let _ = webview.evaluate_script(&format!("window.__mdreadSettingsError && window.__mdreadSettingsError({})", js_string(&e)));
                    }
                },
                UserEvent::PublishAsk => {
                    let settings = publish_settings.lock().unwrap().clone();
                    let script = if settings.is_set() {
                        let doc = current_doc.lock().unwrap().clone();
                        format!(
                            "window.__mdreadPublishAsk && window.__mdreadPublishAsk({}, {}, '')",
                            js_string(&publish::suggested_name(&doc)),
                            js_string(&settings.url)
                        )
                    } else {
                        toast_script(
                            pick(
                                "Eksport nie jest ustawiony: ustaw miejsce docelowe w Ustawieniach",
                                "Export is not set up: set the destination in Settings",
                            ),
                            "error",
                        )
                    };
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::Publish(name, overwrite) => {
                    let settings = publish_settings.lock().unwrap().clone();
                    let name = match publish::checked_name(&name) {
                        Ok(n) => n,
                        Err(e) => {
                            let _ = webview.evaluate_script(&format!(
                                "window.__mdreadPublishAsk && window.__mdreadPublishAsk({}, {}, {})",
                                js_string(&name),
                                js_string(&settings.url),
                                js_string(&e)
                            ));
                            return;
                        }
                    };
                    let doc = current_doc.lock().unwrap().clone();
                    let profile = itamd_view.profile.lock().unwrap().clone();
                    let done = proxy.clone();
                    let _ = webview.evaluate_script(&toast_script(&t!("Wysyłanie {name}…", "Sending {name}…"), "busy"));
                    std::thread::spawn(move || {
                        let result = html_export(&doc, profile.as_deref()).and_then(|(bytes, _notes)| {
                            match publish::publish(&settings, &name, &bytes, overwrite)? {
                                publish::Uploaded::Written => {
                                    Ok(PublishOutcome::Written(publish::public_url(&settings.url, &name)))
                                }
                                publish::Uploaded::AlreadyThere => Ok(PublishOutcome::AlreadyThere(name.clone())),
                            }
                        });
                        let _ = done.send_event(UserEvent::PublishDone(result));
                    });
                }
                UserEvent::PublishDone(result) => {
                    let script = match result {
                        Ok(PublishOutcome::Written(url)) => {
                            // Tests never touch the user's clipboard.
                            let copied = smoke_publish.is_none() && copy_to_clipboard(&url).is_ok();
                            if smoke_publish.is_some() {
                                smoke_published += 1;
                                eprintln!("mdread: publish smoke: published {url}");
                                if smoke_published == 2 {
                                    if smoke_overwrite_asked {
                                        eprintln!("mdread: publish smoke OK (published twice, replace asked once)");
                                        std::process::exit(0);
                                    }
                                    eprintln!("mdread: publish smoke FAILED: the second publish did not ask to replace");
                                    std::process::exit(4);
                                }
                            }
                            format!("window.__mdreadPublished && window.__mdreadPublished({}, {copied})", js_string(&url))
                        }
                        Ok(PublishOutcome::AlreadyThere(name)) => {
                            if smoke_publish.is_some() {
                                smoke_overwrite_asked = true;
                                eprintln!("mdread: publish smoke: {name} already there, replace asked");
                            }
                            format!("window.__mdreadPublishOverwrite && window.__mdreadPublishOverwrite({})", js_string(&name))
                        }
                        Err(e) => {
                            if smoke_publish.is_some() {
                                eprintln!("mdread: publish smoke FAILED: {e}");
                                std::process::exit(4);
                            }
                            toast_script(&t!("Eksport nie powiódł się: {e}", "Export failed: {e}"), "error")
                        }
                    };
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::CopyText(text) => {
                    let script = match copy_to_clipboard(&text) {
                        Ok(()) => toast_script(pick("Skopiowano adres do schowka", "Address copied to the clipboard"), "ok"),
                        Err(e) => toast_script(&t!("Nie można skopiować: {e}", "Cannot copy: {e}"), "error"),
                    };
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::Saved(result) => {
                    if let Some(dir) = &smoke_export {
                        smoke_saves += 1;
                        match &result {
                            Ok(msg) => eprintln!("mdread: export smoke: {msg}"),
                            Err(e) => {
                                eprintln!("mdread: export smoke FAILED: {e}");
                                std::process::exit(4);
                            }
                        }
                        if smoke_saves == 6 {
                            let doc = current_doc.lock().unwrap().clone();
                            match verify_smoke_export(dir, &doc) {
                                Ok(report) => {
                                    eprintln!("mdread: export smoke OK ({report})");
                                    std::process::exit(0);
                                }
                                Err(e) => {
                                    eprintln!("mdread: export smoke FAILED: {e}");
                                    std::process::exit(4);
                                }
                            }
                        }
                    }
                    let script = match &result {
                        Ok(msg) => toast_script(msg, "ok"),
                        Err(e) => toast_script(e, "error"),
                    };
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::SmokeTray(report) => {
                    eprintln!("mdread: smoke: tray {report}");
                    // At rest one icon; unfolded the three save buttons
                    // (and "Eksport" when the publish test configured it).
                    let tray_ok = report.starts_with("rest=1,")
                        && report.contains(",saves=3,")
                        && (smoke_publish.is_none() || report.contains(",export=1,"));
                    if !tray_ok {
                        eprintln!("mdread: smoke FAILED: the tray is not as expected");
                        std::process::exit(5);
                    }
                }
                UserEvent::ZoomIn => {
                    zoom = (zoom * 1.1).min(5.0);
                    let _ = webview.zoom(zoom);
                    persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &publish_settings.lock().unwrap());
                }
                UserEvent::ZoomOut => {
                    zoom = (zoom / 1.1).max(0.25);
                    let _ = webview.zoom(zoom);
                    persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &publish_settings.lock().unwrap());
                }
                UserEvent::ZoomReset => {
                    zoom = 1.0;
                    let _ = webview.zoom(zoom);
                    persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &publish_settings.lock().unwrap());
                }
                UserEvent::Close => {
                    persist_state(&window, zoom, win_geom, itamd_view.hidden.load(Ordering::Relaxed), &publish_settings.lock().unwrap());
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}

/// Translate a message from the page script into an event-loop request.
fn parse_ipc(msg: &str) -> Option<UserEvent> {
    if let Some(url) = msg.strip_prefix("open-external:") {
        return Some(UserEvent::OpenExternal(url.to_string()));
    }
    if let Some(report) = msg.strip_prefix("loaded") {
        return Some(UserEvent::PageLoaded(report.trim_start_matches(':').to_string()));
    }
    if let Some(report) = msg.strip_prefix("smoke-tray:") {
        return Some(UserEvent::SmokeTray(report.to_string()));
    }
    // "save-<md|html|docx>:<key|btn>"; a bare "save-<kind>" counts as a key.
    if let Some(rest) = msg.strip_prefix("save-") {
        let (kind, via) = rest.split_once(':').unwrap_or((rest, "key"));
        let via = match via {
            "key" => SaveVia::Key,
            "btn" => SaveVia::Button,
            _ => return None,
        };
        return ExportKind::from_ipc(kind).map(|k| UserEvent::Save(k, via));
    }
    // Values the page sends are URI-encoded (they may hold ':' and '&').
    if let Some(rest) = msg.strip_prefix("settings-save:") {
        let (target, url) = rest.split_once('&')?;
        return Some(UserEvent::SettingsSave(percent_decode(target), percent_decode(url)));
    }
    if let Some(rest) = msg.strip_prefix("publish:") {
        let (overwrite, name) = rest.split_once(':')?;
        return Some(UserEvent::Publish(percent_decode(name), overwrite == "1"));
    }
    if let Some(text) = msg.strip_prefix("copy:") {
        return Some(UserEvent::CopyText(percent_decode(text)));
    }
    match msg {
        "settings-get" => Some(UserEvent::SettingsGet),
        "publish-ask" => Some(UserEvent::PublishAsk),
        "open-dialog" => Some(UserEvent::OpenDialog),
        "zoom-in" => Some(UserEvent::ZoomIn),
        "zoom-out" => Some(UserEvent::ZoomOut),
        "zoom-reset" => Some(UserEvent::ZoomReset),
        "close" => Some(UserEvent::Close),
        "itamd-ukryj" => Some(UserEvent::ItamdHidden(true)),
        "itamd-pokaz" => Some(UserEvent::ItamdHidden(false)),
        "itamd-profil" => Some(UserEvent::ItamdChooseProfile),
        "itamd-zrodlo" => Some(UserEvent::ItamdSource),
        _ => None,
    }
}

/// Serve one request of the `mdfiles` protocol.
///
/// Routes:
/// * `/page?p=<encoded abs path>` — render that markdown file as a full page
/// * `/assets/<bundle>`           — embedded mermaid/highlight bundles
/// * `/root/<encoded root>/<rel…>`— a file on disk under that serve root
///   (image references are rewritten to this form at render time, so every
///   page carries its own serve root and history navigation across folders
///   keeps working)
fn serve(
    request: &Request<Vec<u8>>,
    dark_mode: bool,
    current_doc: &Arc<Mutex<PathBuf>>,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
    itamd_view: &ItamdView,
) -> Response<Cow<'static, [u8]>> {
    let uri = request.uri();
    let path = uri.path();

    if path == "/page" {
        let Some(doc) = uri.query().and_then(query_path) else {
            return not_found("missing p= query parameter");
        };
        return match render_page(&doc, dark_mode, itamd_view) {
            Ok(html) => {
                *current_doc.lock().unwrap() = doc.clone();
                let name = doc
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let _ = proxy.send_event(UserEvent::SetTitle(name));
                respond(html.into_bytes(), "text/html; charset=utf-8")
            }
            Err(e) => {
                let msg = format!(
                    "<!DOCTYPE html><meta charset=\"utf-8\"><h2>{}</h2><p>{}</p><p>{}</p>",
                    pick("Nie można otworzyć dokumentu", "Cannot open document"),
                    md_core::escape_html(&doc.to_string_lossy()),
                    md_core::escape_html(&e.to_string())
                );
                respond(msg.into_bytes(), "text/html; charset=utf-8")
            }
        };
    }

    if let Some(asset) = path.strip_prefix("/assets/") {
        return match asset {
            "mermaid.min.js" => respond(
                md_core::assets::MERMAID_JS.as_bytes().to_vec(),
                "text/javascript; charset=utf-8",
            ),
            "highlight.min.js" => respond(
                md_core::assets::HIGHLIGHT_JS.as_bytes().to_vec(),
                "text/javascript; charset=utf-8",
            ),
            _ => not_found("unknown asset"),
        };
    }

    if let Some(rest) = path.strip_prefix("/root/") {
        return match resolve_root_file(rest) {
            Some(file) => match std::fs::read(&file) {
                Ok(bytes) => respond(bytes, md_core::mime_for(&file)),
                Err(_) => not_found("file not found"),
            },
            None => not_found("bad path segment"),
        };
    }

    not_found("unknown route")
}

/// Resolve a `/root/<encoded abs root>/<rel segments…>` URL path (with the
/// `/root/` prefix already stripped) to the on-disk file it addresses. The
/// first segment is the percent-encoded absolute serve root; the remaining
/// segments are the file's path below it. Returns `None` for traversal or
/// separator-carrying segments — the root already encodes the full allowed
/// prefix.
fn resolve_root_file(rest: &str) -> Option<PathBuf> {
    let mut segments = rest.split('/');
    let root_enc = segments.next()?;
    let mut file = PathBuf::from(percent_decode(root_enc));
    for seg in segments {
        let decoded = percent_decode(seg);
        if decoded == ".." || decoded.contains('\\') || decoded.contains('/') {
            return None;
        }
        file.push(decoded);
    }
    Some(file)
}

/// Extract and decode the `p=` parameter of a page URL's query string.
fn query_path(query: &str) -> Option<PathBuf> {
    query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == "p").then(|| PathBuf::from(percent_decode(v)))
    })
}

/// Render one markdown file into a complete HTML page.
fn render_page(doc: &Path, dark_mode: bool, itamd_view: &ItamdView) -> std::io::Result<String> {
    let source = std::fs::read_to_string(doc)?;
    let base_dir = md_core::doc_base_dir(doc)
        .ok_or_else(|| std::io::Error::other("document has no parent folder"))?;
    let profile = itamd_view.profile.lock().unwrap().clone();
    let (markdown, compiled) = itamd_view_of(&source, &base_dir, profile.as_deref());

    // Image URLs carry their serve root: /root/<encoded root>/<rel…>.
    let serve_root = md_core::serve_root_for(&markdown, &base_dir);
    let doc_url_base = format!(
        "{}/root/{}",
        proto_base(),
        percent_encode(&serve_root.to_string_lossy())
    );

    // Local .md links become /page URLs so clicking them is a plain
    // navigation and the WebView's history drives Back/Forward.
    let link_hook = |abs: &Path, frag: Option<&str>| page_url(abs, frag);

    let rendered = md_core::render(
        &markdown,
        &md_core::RenderOptions {
            base_dir: Some(&base_dir),
            doc_url_base: Some(&doc_url_base),
            md_link_rewrite: Some(&link_hook),
        },
    );

    let title = doc
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Markdown".to_string());

    // A compiled preview reads its "not applicable" stubs as secondary text.
    let body = if compiled { itamd::dim_stubs(&rendered.body, itamd::settings_for(&base_dir).0.as_ref()) } else { rendered.body };

    Ok(md_core::wrap_html(
        &body,
        &md_core::PageOptions {
            dark_mode,
            title: &title,
            assets: md_core::AssetMode::BaseUrl(format!("{}/assets", proto_base())),
            extra_js: "",
            itamd_hidden: itamd_view.hidden.load(Ordering::Relaxed),
        },
    ))
}

/// What the reader shows of a source: the annotated source (directives as
/// frames and chips, every branch visible), or — with a fact set chosen in
/// "Podgląd dla profilu…" — the text compiled for that configuration under a
/// preview toolbar. A preview that cannot compile shows its errors above the
/// annotated source. Returns the Markdown to render and whether it is a
/// compiled text.
fn itamd_view_of(source: &str, base_dir: &Path, profile: Option<&Path>) -> (String, bool) {
    let (vocabulary, mut vocabulary_problems) = itamd::vocabulary_for(base_dir);
    let (settings, settings_problems) = itamd::settings_for(base_dir);
    vocabulary_problems.extend(settings_problems);
    let Some(facts_path) = profile else {
        let annotated = itamd::annotate(
            source,
            &itamd::AnnotateOptions {
                vocabulary: vocabulary.as_ref(),
                settings: settings.as_ref(),
                extra: vocabulary_problems,
                bare: false,
            },
        );
        return (annotated.markdown, false);
    };
    let name = facts_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| facts_path.display().to_string());
    match itamd::compile_with_facts_file(source, Some(base_dir), facts_path) {
        Ok(c) => (format!("{}\n\n{}", itamd::preview_toolbar(&name, Ok(c.stubs)), c.text), true),
        Err(problems) => {
            let errors = problems.iter().filter(|d| d.is_error()).count();
            let annotated = itamd::annotate(
                source,
                &itamd::AnnotateOptions {
                    vocabulary: vocabulary.as_ref(),
                    settings: settings.as_ref(),
                    extra: Vec::new(),
                    bare: true,
                },
            );
            let page = format!(
                "{}\n\n{}\n\n{}",
                itamd::preview_toolbar(&name, Err(errors)),
                itamd::diagnostics_panel(&problems),
                annotated.markdown
            );
            (page, false)
        }
    }
}

fn respond(bytes: Vec<u8>, mime: &str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header(CONTENT_TYPE, mime)
        .body(Cow::Owned(bytes))
        .unwrap()
}

fn not_found(msg: &str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(404)
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Cow::Owned(msg.as_bytes().to_vec()))
        .unwrap()
}

fn pick_markdown_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Markdown", &["md", "markdown"])
        .pick_file()
}

// ---- saving the document on screen (tray buttons, Ctrl+S / Ctrl+H / Ctrl+W) --

/// The "Save as" dialog for `kind`, opened in the document's folder with the
/// document's name and the kind's extension suggested. `None`: cancelled.
fn ask_save_path(doc: &Path, kind: ExportKind) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title(t!("Zapisz jako: {}", "Save as: {}", kind.filter_name()))
        .add_filter(kind.filter_name(), &[kind.extension()])
        .set_file_name(suggested_name(doc, kind));
    if let Some(dir) = doc.parent() {
        dialog = dialog.set_directory(dir);
    }
    dialog.save_file().map(|p| with_extension_if_missing(p, kind))
}

/// `<document stem>.<kind's extension>`.
fn suggested_name(doc: &Path, kind: ExportKind) -> String {
    let stem = doc.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| pick("dokument", "document").into());
    format!("{stem}.{}", kind.extension())
}

/// A name typed without an extension gets the kind's one.
fn with_extension_if_missing(path: PathBuf, kind: ExportKind) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension(kind.extension())
    }
}

/// The export smoke test's file name: one file per format and per path.
fn smoke_target_name(doc: &Path, kind: ExportKind, via: SaveVia) -> String {
    let stem = doc.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let via = match via {
        SaveVia::Key => "key",
        SaveVia::Button => "btn",
    };
    format!("{stem}.{via}.{}", kind.extension())
}

/// Whether two paths name the same existing file.
fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Draws mermaid diagrams for a Word export: one result per diagram source,
/// `Some((png, width in CSS px))` or `None` when it could not be drawn.
type DrawDiagrams<'a> = &'a dyn Fn(&[String]) -> Vec<Option<(Vec<u8>, u32)>>;

/// Save the document `doc` as `kind` to `target`. Markdown is a byte copy
/// of the source; HTML and Word get the deliverable (notes stripped, ITA-MD
/// compiled for `facts` when a profile preview is active; in Word the
/// diagrams are pictures drawn by `draw`). Returns the message shown to the
/// user.
fn export_document(
    kind: ExportKind,
    doc: &Path,
    facts: Option<&Path>,
    target: &Path,
    draw: DrawDiagrams,
) -> Result<String, String> {
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let not_saved = |e: &dyn std::fmt::Display| t!("Nie zapisano {name}: {e}", "{name} not saved: {e}");
    let saved = || t!("Zapisano: {name}", "Saved: {name}");
    if same_file(doc, target) {
        // Never overwrite the source with itself or with a conversion.
        return match kind {
            ExportKind::Md => Ok(t!(
                "{name} to oglądany plik — jest już zapisany, nic nie zmieniono",
                "{name} is the file on screen — it is already saved, nothing changed"
            )),
            _ => Err(t!("Nie zapisano: {name} to oglądany plik źródłowy", "Not saved: {name} is the source file on screen")),
        };
    }
    if kind == ExportKind::Md {
        std::fs::copy(doc, target).map_err(|e| not_saved(&e))?;
        return Ok(saved());
    }
    let (bytes, notes) = match kind {
        ExportKind::Html => html_export(doc, facts),
        _ => docx_export(doc, facts, draw),
    }
    .map_err(|e| not_saved(&e))?;
    std::fs::write(target, bytes).map_err(|e| not_saved(&e))?;
    Ok(with_notes(saved(), &notes))
}

/// `message` followed by the notes in brackets, if any.
fn with_notes(message: String, notes: &[String]) -> String {
    if notes.is_empty() {
        message
    } else {
        format!("{message} ({})", notes.join("; "))
    }
}

/// The deliverable of `doc` (see [`md_core::export::deliverable`]), its
/// folder, and the notes for the user.
fn prepared(doc: &Path, facts: Option<&Path>) -> Result<(md_core::export::Deliverable, PathBuf, Vec<String>), String> {
    let source = std::fs::read_to_string(doc)
        .map_err(|e| t!("nie można odczytać {}: {e}", "cannot read {}: {e}", doc.display()))?;
    let base_dir = md_core::doc_base_dir(doc).ok_or_else(|| pick("dokument nie ma folderu", "the document has no folder").to_string())?;
    let deliverable = md_core::export::deliverable(&source, &base_dir, facts).map_err(|problems| {
        let first = problems.first().map(|p| format!(" — {p}")).unwrap_or_default();
        t!("błędy ITA-MD ({}){first}", "ITA-MD errors ({}){first}", problems.len())
    })?;
    let mut notes = Vec::new();
    if deliverable.uncompiled_directives > 0 {
        notes.push(itamd::warning_uncompiled().to_string());
    }
    Ok((deliverable, base_dir, notes))
}

/// The self-contained HTML page of `doc` (Ctrl+H and "Eksport").
fn html_export(doc: &Path, facts: Option<&Path>) -> Result<(Vec<u8>, Vec<String>), String> {
    let (deliverable, base_dir, notes) = prepared(doc, facts)?;
    let title = doc.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok((md_core::export::standalone_html(&deliverable, Some(&base_dir), &title).into_bytes(), notes))
}

/// The Word document of `doc`, its mermaid diagrams drawn by `draw`.
fn docx_export(doc: &Path, facts: Option<&Path>, draw: DrawDiagrams) -> Result<(Vec<u8>, Vec<String>), String> {
    let (mut deliverable, base_dir, mut notes) = prepared(doc, facts)?;
    let blocks = md_core::export::mermaid_blocks(&deliverable.text);
    let mut pictures_dir = None;
    if !blocks.is_empty() {
        let codes: Vec<String> = blocks.into_iter().map(|b| b.code).collect();
        let pictures = draw(&codes);
        let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("mdread-diagrams-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| t!("folder tymczasowy: {e}", "temporary folder: {e}"))?;
        let images: Vec<Option<md_core::export::DiagramImage>> = pictures
            .iter()
            .enumerate()
            .map(|(i, picture)| {
                let (png, width_px) = picture.as_ref()?;
                let path = dir.join(format!("diagram-{}.png", i + 1));
                std::fs::write(&path, png).ok()?;
                Some(md_core::export::DiagramImage { path, width_px: *width_px })
            })
            .collect();
        deliverable.text = md_core::export::replace_mermaid_blocks(&deliverable.text, &images);
        pictures_dir = Some(dir);
    }
    let built = md_core::export::docx_bytes(&deliverable, Some(&base_dir));
    if let Some(dir) = pictures_dir {
        let _ = std::fs::remove_dir_all(dir);
    }
    let (bytes, remarks) = built?;
    notes.extend(remark_notes(&remarks));
    Ok((bytes, notes))
}

/// Ask the page to draw `codes` with its mermaid.js and wait (up to a
/// minute) for the pictures; `None` for a diagram that was not drawn.
fn draw_diagrams_in_page(
    codes: &[String],
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
    jobs: &DiagramJobs,
) -> Vec<Option<(Vec<u8>, u32)>> {
    static NEXT_JOB: AtomicU64 = AtomicU64::new(1);
    let job = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel();
    jobs.lock().unwrap().insert(job, tx);
    let mut out = vec![None; codes.len()];
    if proxy.send_event(UserEvent::RenderDiagrams(job, codes.to_vec())).is_ok() {
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
                Ok(DiagramMessage::Picture(i, png, width)) if i < out.len() => out[i] = Some((png, width)),
                Ok(DiagramMessage::Failed(i, why)) => eprintln!("mdread: diagram {} not drawn: {why}", i + 1),
                Ok(DiagramMessage::Done) | Err(_) => break,
                Ok(_) => {}
            }
        }
    }
    jobs.lock().unwrap().remove(&job);
    out
}

/// The diagram smoke test (MDREAD_SMOKE_DIAGRAMS): draw every mermaid
/// diagram of `doc` in the page, as a Word export does, and write them to
/// `dir` as `diagram-<n>.png`. Returns the exit code: 0 when every diagram
/// was drawn, 4 otherwise.
fn smoke_draw_diagrams(
    doc: &Path,
    dir: &Path,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
    jobs: &DiagramJobs,
) -> i32 {
    let source = std::fs::read_to_string(doc).unwrap_or_default();
    let codes: Vec<String> = md_core::export::mermaid_blocks(&source).into_iter().map(|b| b.code).collect();
    if codes.is_empty() {
        eprintln!("mdread: diagram smoke FAILED: the document has no mermaid diagram");
        return 4;
    }
    let pictures = draw_diagrams_in_page(&codes, proxy, jobs);
    let mut drawn = 0;
    for (i, picture) in pictures.iter().enumerate() {
        let Some((png, width)) = picture else {
            eprintln!("mdread: diagram smoke: diagram {} not drawn", i + 1);
            continue;
        };
        let path = dir.join(format!("diagram-{}.png", i + 1));
        if let Err(e) = std::fs::write(&path, png) {
            eprintln!("mdread: diagram smoke: {} not written: {e}", path.display());
            continue;
        }
        eprintln!("mdread: diagram smoke: {} ({width} px wide, {} bytes)", path.display(), png.len());
        drawn += 1;
    }
    if drawn == codes.len() {
        eprintln!("mdread: diagram smoke OK ({drawn} diagrams)");
        0
    } else {
        eprintln!("mdread: diagram smoke FAILED: {drawn} of {} diagrams drawn", codes.len());
        4
    }
}

/// The Word converter's remarks for the user: known ones in the interface
/// language and counted, others verbatim.
fn remark_notes(remarks: &[md_core::export::Remark]) -> Vec<String> {
    let mermaid = remarks.iter().filter(|r| r.code == "mermaid-not-rendered").count();
    let mut notes: Vec<String> = Vec::new();
    if mermaid > 0 {
        notes.push(t!("diagramy mermaid zapisane jako tekst: {mermaid}", "mermaid diagrams saved as text: {mermaid}"));
    }
    notes.extend(remarks.iter().filter(|r| r.code != "mermaid-not-rendered").map(|r| r.message.clone()));
    notes
}

/// A script that hands the export settings to the page (the tray shows
/// "Eksport" only when they are set).
fn settings_script(settings: &publish::PublishSettings) -> String {
    format!(
        "window.__mdreadSettings && window.__mdreadSettings({}, {}, {})",
        js_string(&settings.target),
        js_string(&settings.url),
        settings.is_set()
    )
}

/// Put `text` on the system clipboard.
fn copy_to_clipboard(text: &str) -> Result<(), String> {
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_string())).map_err(|e| e.to_string())
}

/// A script that shows `message` in the page's corner notice.
fn toast_script(message: &str, kind: &str) -> String {
    format!("window.__mdreadToast && window.__mdreadToast({}, {})", js_string(message), js_string(kind))
}

/// A JavaScript string literal of `s` (safe inside a script).
fn js_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The export smoke test's check of the six saved files: the Markdown copies
/// equal the source, the HTML pages are complete and self-contained, the
/// Word files are zips with a document part.
fn verify_smoke_export(dir: &Path, doc: &Path) -> Result<String, String> {
    let source = std::fs::read(doc).map_err(|e| format!("cannot read {}: {e}", doc.display()))?;
    let mut sizes = Vec::new();
    for via in [SaveVia::Key, SaveVia::Button] {
        for kind in [ExportKind::Md, ExportKind::Html, ExportKind::Docx] {
            let path = dir.join(smoke_target_name(doc, kind, via));
            let bytes = std::fs::read(&path).map_err(|e| format!("{} missing: {e}", path.display()))?;
            let ok = match kind {
                ExportKind::Md => bytes == source,
                ExportKind::Html => {
                    let text = String::from_utf8_lossy(&bytes);
                    text.starts_with("<!DOCTYPE html>") && text.contains("</html>") && !text.contains("<script src=")
                }
                ExportKind::Docx => {
                    bytes.starts_with(b"PK\x03\x04") && bytes.windows(17).any(|w| w == b"word/document.xml")
                }
            };
            if !ok {
                return Err(format!("{} is not a valid {} file", path.display(), kind.extension()));
            }
            sizes.push(format!("{}={}", path.file_name().unwrap().to_string_lossy(), bytes.len()));
        }
    }
    Ok(sizes.join(", "))
}

// ---- persisted settings (zoom + window geometry) ----------------------------

/// Un-maximized window geometry in physical pixels: outer position (x, y) and
/// inner size (w, h).
type WindowGeom = (i32, i32, u32, u32);

/// Everything mdread remembers between sessions, stored as `key=value` lines
/// in the config file.
#[derive(Debug, Clone, PartialEq)]
struct Config {
    zoom: f64,
    window: Option<WindowGeom>,
    maximized: bool,
    /// ITA-MD "Warunki: ukryj": directive decorations hidden.
    itamd_hidden: bool,
    /// Where "Eksport" publishes pages (empty: export off).
    publish: publish::PublishSettings,
}

impl Default for Config {
    fn default() -> Self {
        Config { zoom: 1.0, window: None, maximized: false, itamd_hidden: false, publish: Default::default() }
    }
}

/// The config file: `MDREAD_CONFIG` when set (tests never touch the user's
/// own file), else `<config dir>/md-files/mdread.conf`.
fn config_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("MDREAD_CONFIG") {
        return Some(PathBuf::from(path));
    }
    Some(dirs::config_dir()?.join("md-files").join("mdread.conf"))
}

fn load_config() -> Config {
    let Some(path) = config_file() else { return Config::default() };
    let Ok(text) = std::fs::read_to_string(path) else { return Config::default() };
    parse_config(&text)
}

/// Parse the config file's text; anything missing, unparsable, or out of
/// bounds falls back to its default so a damaged file never breaks startup.
fn parse_config(text: &str) -> Config {
    let mut cfg = Config::default();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("zoom=") {
            if let Some(z) = v.trim().parse::<f64>().ok().filter(|z| (0.25..=5.0).contains(z)) {
                cfg.zoom = z;
            }
        } else if let Some(v) = line.strip_prefix("window=") {
            let mut nums = v.trim().split(',');
            if let (Some(Ok(x)), Some(Ok(y)), Some(Ok(w)), Some(Ok(h)), None) = (
                nums.next().map(str::parse),
                nums.next().map(str::parse),
                nums.next().map(str::parse),
                nums.next().map(str::parse),
                nums.next(),
            ) {
                cfg.window = sane_geometry(x, y, w, h);
            }
        } else if let Some(v) = line.strip_prefix("maximized=") {
            cfg.maximized = v.trim() == "1";
        } else if let Some(v) = line.strip_prefix("itamd_hidden=") {
            cfg.itamd_hidden = v.trim() == "1";
        } else if let Some(v) = line.strip_prefix("publish_target=") {
            cfg.publish.target = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("publish_url=") {
            cfg.publish.url = v.trim().to_string();
        }
    }
    // A damaged pair switches the export off rather than half-configuring it.
    cfg.publish = publish::PublishSettings::from_input(&cfg.publish.target, &cfg.publish.url).unwrap_or_default();
    cfg
}

/// Accept a geometry only if it can plausibly be a real on-screen window.
/// Rejects Windows' (-32000, -32000) minimized parking position, zero sizes,
/// and absurd values from a corrupted config file.
fn sane_geometry(x: i32, y: i32, w: u32, h: u32) -> Option<WindowGeom> {
    const POS: std::ops::RangeInclusive<i32> = -16384..=16384;
    ((POS.contains(&x) && POS.contains(&y)) && (200..=16384).contains(&w) && (200..=16384).contains(&h))
        .then_some((x, y, w, h))
}

fn serialize_config(cfg: &Config) -> String {
    let mut out = format!("zoom={:.3}\n", cfg.zoom);
    if let Some((x, y, w, h)) = cfg.window {
        out.push_str(&format!("window={x},{y},{w},{h}\n"));
    }
    out.push_str(&format!("maximized={}\n", u8::from(cfg.maximized)));
    out.push_str(&format!("itamd_hidden={}\n", u8::from(cfg.itamd_hidden)));
    if cfg.publish.is_set() {
        out.push_str(&format!("publish_target={}\n", cfg.publish.target));
        out.push_str(&format!("publish_url={}\n", cfg.publish.url));
    }
    out
}

fn save_config(cfg: &Config) {
    let Some(path) = config_file() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, serialize_config(cfg));
}

/// Write the current zoom and window state to the config file. `geom` is the
/// last geometry tracked from Moved/Resized events; if none arrived yet the
/// window is queried directly (unless maximized, where the query would return
/// the maximized rectangle instead of the state to restore to).
fn persist_state(window: &Window, zoom: f64, geom: Option<WindowGeom>, itamd_hidden: bool, publish: &publish::PublishSettings) {
    let maximized = window.is_maximized();
    let mut geom = geom;
    if geom.is_none() && !maximized {
        if let Ok(pos) = window.outer_position() {
            let size = window.inner_size();
            geom = sane_geometry(pos.x, pos.y, size.width, size.height);
        }
    }
    save_config(&Config { zoom, window: geom, maximized, itamd_hidden, publish: publish.clone() });
}

// ---- the glue script injected into every page ------------------------------

/// The glue script for a page: the protocol's address, the colour scheme and
/// the texts of the current language put in.
fn glue_script(dark_mode: bool) -> String {
    GLUE_JS
        .replace("__PROTO_BASE__", proto_base())
        .replace("__DARK__", if dark_mode { "true" } else { "false" })
        .replace("__TEXTS__", &texts::page_texts_json())
        // The smoke test's text to look for on the page (MDREAD_SMOKE_FIND).
        .replace("__SMOKE_FIND__", &js_string(&std::env::var("MDREAD_SMOKE_FIND").unwrap_or_default()))
}

// Runs before the page's own scripts on every navigation. Handles: scroll
// persistence across reloads (sessionStorage), external-link interception,
// the keyboard/zoom/save shortcuts, the tray in the top-right corner (one
// faint icon that unfolds under the mouse into the full, opaque row of
// buttons, taking no space from the document), the dialogs of "Ustawienia"
// and "Eksport", the corner notice that reports each save, and the drawing
// of mermaid diagrams as pictures for a Word export.
const GLUE_JS: &str = r##"
(function(){
  var BASE = "__PROTO_BASE__";
  var DARK = __DARK__;
  // The texts in the interface language (mdread's texts table); {name}
  // placeholders are filled from `vars`.
  var TEXTS = __TEXTS__;
  function T(key, vars){
    var text = TEXTS.hasOwnProperty(key) ? TEXTS[key] : key;
    for (var v in (vars || {})) text = text.split('{' + v + '}').join(vars[v]);
    return text;
  }
  var SAVE = '<path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" d="M3.5 1.5h6l3 3v10h-9z M9.5 1.5v3h3"/><path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" d="M8 6.5v5 M6 9.5l2 2 2-2"/>';
  var UPLOAD = '<path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" d="M4.5 12.5h-.5a3 3 0 0 1-.4-6 4 4 0 0 1 7.8-1A2.8 2.8 0 0 1 12 12.5h-.5 M8 14.5v-6 M6 10.5l2-2 2 2"/>';
  var GEAR = '<circle cx="8" cy="8" r="2.2" fill="none" stroke="currentColor" stroke-width="1.3"/><path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" d="M8 1.5l1 1.8 2-.5.6 2 1.9.8-.6 1.9 1.1 1.7-1.6 1.2.1 2-2 .3-.8 1.9-1.9-.8L8 14.5l-1.3-1.4-1.9.8-.8-1.9-2-.3.1-2L.5 8.6 1.6 6.9 1 5l1.9-.8.6-2 2 .5z"/>';
  function svg(paths){ return '<svg viewBox="0 0 16 16" aria-hidden="true">' + paths + '</svg>'; }
  var TRAY = [
    ['md', T('save_md_tip'), T('save_md'), SAVE],
    ['html', T('save_html_tip'), T('save_html'), SAVE],
    ['docx', T('save_docx_tip'), T('save_docx'), SAVE],
    ['publish', T('publish_tip'), T('publish'), UPLOAD],
    ['settings', T('settings_tip'), T('settings'), GEAR]
  ];
  var C = DARK
    ? {bg: '#2d2d2d', line: '#4a4a4a', fg: '#d4d4d4', hover: '#3c3c3c', field: '#1e1e1e', muted: '#9da5b4', accent: '#3b82f6'}
    : {bg: '#ffffff', line: '#d0d7de', fg: '#24292e', hover: '#eef1f4', field: '#ffffff', muted: '#57606a', accent: '#0969da'};
  var FONT = '-apple-system,"Segoe UI",system-ui,sans-serif';
  var CSS =
    '#mdread-tray{position:fixed;right:14px;top:8px;z-index:2147483000;display:flex;gap:2px;padding:3px;' +
    'border-radius:8px;background:' + C.bg + ';border:1px solid ' + C.line + ';box-shadow:0 1px 4px rgba(0,0,0,.18);' +
    'opacity:.2;transition:opacity .15s ease;user-select:none;-webkit-user-select:none}' +
    '#mdread-tray:hover,#mdread-tray:focus-within,#mdread-tray.open{opacity:1}' +
    '#mdread-tray .mdread-btn{display:none}' +
    '#mdread-tray:hover .mdread-btn,#mdread-tray:focus-within .mdread-btn,#mdread-tray.open .mdread-btn{display:flex}' +
    '#mdread-tray:hover .mdread-handle,#mdread-tray:focus-within .mdread-handle,#mdread-tray.open .mdread-handle{display:none}' +
    '#mdread-tray .mdread-btn.off{display:none!important}' +
    '.mdread-btn,.mdread-handle{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:1px;' +
    'min-width:40px;height:36px;padding:2px 4px;margin:0;border:0;border-radius:6px;background:transparent;color:' + C.fg + ';' +
    'cursor:pointer;font:600 9px/1 ' + FONT + ';letter-spacing:.02em;white-space:nowrap}' +
    '.mdread-handle{min-width:30px;width:30px;height:30px;padding:2px}' +
    '.mdread-btn:hover,.mdread-btn:focus-visible{background:' + C.hover + ';outline:none}' +
    '.mdread-btn svg,.mdread-handle svg{width:16px;height:16px}' +
    '#mdread-toast{position:fixed;right:14px;bottom:14px;z-index:2147483000;max-width:min(560px,80vw);' +
    'padding:8px 12px;border-radius:6px;background:' + C.bg + ';color:' + C.fg + ';border:1px solid ' + C.line + ';' +
    'box-shadow:0 2px 8px rgba(0,0,0,.2);font:13px/1.4 ' + FONT + ';' +
    'opacity:0;transform:translateY(6px);transition:opacity .15s ease,transform .15s ease;pointer-events:none}' +
    '#mdread-toast.show{opacity:1;transform:none}' +
    '#mdread-toast.ok{border-left:4px solid #2da44e}#mdread-toast.error{border-left:4px solid #cf222e}' +
    '#mdread-toast.busy{border-left:4px solid #8c959f}' +
    '#mdread-dialog{position:fixed;right:14px;top:56px;z-index:2147483001;width:min(460px,calc(100vw - 28px));' +
    'padding:14px 16px;border-radius:10px;background:' + C.bg + ';color:' + C.fg + ';border:1px solid ' + C.line + ';' +
    'box-shadow:0 6px 24px rgba(0,0,0,.25);font:13px/1.45 ' + FONT + '}' +
    '#mdread-dialog h3{margin:0 0 10px;font-size:14px}' +
    '#mdread-dialog label{display:block;margin:8px 0 3px;font-weight:600}' +
    '#mdread-dialog input{box-sizing:border-box;width:100%;padding:6px 8px;border-radius:6px;border:1px solid ' + C.line + ';' +
    'background:' + C.field + ';color:' + C.fg + ';font:13px ' + FONT + '}' +
    '#mdread-dialog .note{margin:8px 0 0;color:' + C.muted + ';font-size:12px}' +
    '#mdread-dialog .err{margin:8px 0 0;color:#cf222e;font-size:12px;min-height:1em}' +
    '#mdread-dialog .row{display:flex;gap:6px;align-items:center}' +
    '#mdread-dialog .buttons{display:flex;gap:8px;justify-content:flex-end;margin-top:12px}' +
    '#mdread-dialog button{padding:6px 12px;border-radius:6px;border:1px solid ' + C.line + ';background:' + C.hover + ';' +
    'color:' + C.fg + ';cursor:pointer;font:600 12px ' + FONT + '}' +
    '#mdread-dialog button.primary{background:' + C.accent + ';border-color:' + C.accent + ';color:#fff}' +
    '@media print{#mdread-tray,#mdread-toast,#mdread-dialog{display:none}}';
  var pub = {target: '', url: '', set: false};
  function save(kind, via){ window.ipc.postMessage('save-' + kind + ':' + via); }
  // Below the sticky ITA-MD toolbar when the page has one, else in the corner.
  function placeTray(){
    var tray = document.getElementById('mdread-tray');
    if (!tray) return;
    var bar = document.getElementById('imd-pasek');
    var top = 8;
    if (bar) top = Math.max(8, Math.round(bar.getBoundingClientRect().bottom) + 6);
    tray.style.top = top + 'px';
    var dialog = document.getElementById('mdread-dialog');
    if (dialog) dialog.style.top = (top + 48) + 'px';
  }
  function trayButton(kind){ return document.querySelector('#mdread-tray .mdread-btn[data-kind="' + kind + '"]'); }
  function act(kind){
    if (kind === 'settings') openSettings();
    else if (kind === 'publish') window.ipc.postMessage('publish-ask');
    else save(kind, 'btn');
  }
  function buildTray(){
    if (document.getElementById('mdread-tray') || !document.body) return;
    var style = document.createElement('style');
    style.textContent = CSS;
    document.head.appendChild(style);
    var tray = document.createElement('div');
    tray.id = 'mdread-tray';
    tray.setAttribute('role', 'toolbar');
    tray.setAttribute('aria-label', T('tray_label'));
    var handle = document.createElement('button');
    handle.type = 'button';
    handle.className = 'mdread-handle';
    handle.title = T('tray_handle');
    handle.setAttribute('aria-label', T('tray_handle'));
    handle.innerHTML = svg(SAVE);
    handle.addEventListener('click', function(e){ e.preventDefault(); tray.classList.toggle('open'); });
    tray.appendChild(handle);
    TRAY.forEach(function(t){
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'mdread-btn' + (t[0] === 'publish' ? ' off' : '');
      b.setAttribute('data-kind', t[0]);
      b.title = t[1];
      b.setAttribute('aria-label', t[1]);
      b.innerHTML = svg(t[3]) + '<span>' + t[2] + '</span>';
      b.addEventListener('click', function(e){ e.preventDefault(); e.stopPropagation(); tray.classList.remove('open'); act(t[0]); });
      tray.appendChild(b);
    });
    tray.addEventListener('mouseleave', function(){ tray.classList.remove('open'); });
    document.body.appendChild(tray);
    var toast = document.createElement('div');
    toast.id = 'mdread-toast';
    toast.setAttribute('role', 'status');
    document.body.appendChild(toast);
    placeTray();
    window.addEventListener('resize', placeTray);
    window.addEventListener('scroll', placeTray, {passive:true});
    var bar = document.getElementById('imd-pasek');
    if (bar && window.ResizeObserver) new ResizeObserver(placeTray).observe(bar);
    window.ipc.postMessage('settings-get');
  }
  window.__mdreadToast = function(msg, kind){
    var t = document.getElementById('mdread-toast');
    if (!t) return;
    t.textContent = msg;
    t.className = 'show ' + (kind || 'ok');
    clearTimeout(t._hide);
    if (kind !== 'busy') t._hide = setTimeout(function(){ t.className = ''; }, kind === 'error' ? 9000 : 4000);
  };
  function hideToast(){ var t = document.getElementById('mdread-toast'); if (t) t.className = ''; }

  // ---- dialogs ("Ustawienia", "Eksport") ----------------------------------
  function el(tag, attrs, text){
    var e = document.createElement(tag);
    for (var k in attrs) e.setAttribute(k, attrs[k]);
    if (text !== undefined) e.textContent = text;
    return e;
  }
  function closeDialog(){
    var d = document.getElementById('mdread-dialog');
    if (!d) return false;
    d.remove();
    return true;
  }
  // A dialog: title, body nodes, buttons [label, primary, action]; Enter runs
  // the primary button, Escape closes.
  function dialog(title, nodes, buttons){
    closeDialog();
    var d = el('div', {id: 'mdread-dialog', role: 'dialog', 'aria-label': title});
    d.appendChild(el('h3', {}, title));
    nodes.forEach(function(n){ d.appendChild(n); });
    var row = el('div', {'class': 'buttons'});
    var primary = null;
    buttons.forEach(function(b){
      var btn = el('button', {type: 'button', 'class': b[1] ? 'primary' : ''}, b[0]);
      btn.addEventListener('click', function(e){ e.preventDefault(); b[2](); });
      if (b[1]) primary = btn;
      row.appendChild(btn);
    });
    d.appendChild(row);
    d.addEventListener('keydown', function(e){
      if (e.key === 'Enter' && primary && e.target.tagName === 'INPUT') { e.preventDefault(); primary.click(); }
    });
    document.body.appendChild(d);
    placeTray();
    var first = d.querySelector('input');
    if (first) { first.focus(); first.select(); }
    return d;
  }
  function openSettings(){
    var target = el('input', {type: 'text', spellcheck: 'false', placeholder: T('target_example')});
    target.value = pub.target;
    var url = el('input', {type: 'text', spellcheck: 'false', placeholder: T('url_example')});
    url.value = pub.url;
    var err = el('p', {'class': 'err', id: 'mdread-settings-err'});
    dialog(T('settings_tip'), [
      el('label', {}, T('target_label')), target,
      el('label', {}, T('url_label')), url,
      el('p', {'class': 'note'}, T('settings_note')),
      err
    ], [
      [T('cancel'), false, closeDialog],
      [T('save'), true, function(){
        window.ipc.postMessage('settings-save:' + encodeURIComponent(target.value) + '&' + encodeURIComponent(url.value));
      }]
    ]);
  }
  window.__mdreadSettings = function(target, url, set){
    pub = {target: target, url: url, set: set};
    var b = trayButton('publish');
    if (b) b.classList.toggle('off', !set);
    if (document.getElementById('mdread-settings-err')) closeDialog();
  };
  window.__mdreadSettingsError = function(msg){
    var err = document.getElementById('mdread-settings-err');
    if (err) err.textContent = msg; else window.__mdreadToast(msg, 'error');
  };
  window.__mdreadPublishAsk = function(name, base, error){
    hideToast();
    var input = el('input', {type: 'text', spellcheck: 'false'});
    input.value = name;
    var preview = el('p', {'class': 'note'});
    function show(){ preview.textContent = base + '/' + (input.value.trim() || '…'); }
    input.addEventListener('input', show);
    show();
    dialog(T('publish_tip'), [
      el('label', {}, T('name_label')), input, preview,
      el('p', {'class': 'err'}, error || '')
    ], [
      [T('cancel'), false, closeDialog],
      [T('send'), true, function(){ closeDialog(); window.ipc.postMessage('publish:0:' + encodeURIComponent(input.value)); }]
    ]);
    if (window.__mdreadSmoke) setTimeout(function(){
      input.value = window.__mdreadSmoke;
      document.querySelector('#mdread-dialog button.primary').click();
    }, 0);
  };
  window.__mdreadPublishOverwrite = function(name){
    hideToast();
    dialog(T('exists_title'), [
      el('p', {}, T('exists_question', {name: name}))
    ], [
      [T('cancel'), false, closeDialog],
      [T('replace'), true, function(){ closeDialog(); window.ipc.postMessage('publish:1:' + encodeURIComponent(name)); }]
    ]);
    if (window.__mdreadSmoke) setTimeout(function(){ document.querySelector('#mdread-dialog button.primary').click(); }, 0);
  };
  window.__mdreadPublished = function(url, copied){
    hideToast();
    var field = el('input', {type: 'text', readonly: 'readonly'});
    field.value = url;
    var copy = el('button', {type: 'button'}, T('copy'));
    copy.addEventListener('click', function(e){ e.preventDefault(); window.ipc.postMessage('copy:' + encodeURIComponent(url)); });
    var open = el('button', {type: 'button'}, T('open'));
    open.addEventListener('click', function(e){ e.preventDefault(); window.ipc.postMessage('open-external:' + url); });
    var row = el('div', {'class': 'row'});
    row.appendChild(field); row.appendChild(copy); row.appendChild(open);
    dialog(T('published_title'), [
      el('label', {}, T('published_label')), row,
      el('p', {'class': 'note'}, copied ? T('published_copied') : T('published_copy_hint'))
    ], [[T('close'), true, closeDialog]]);
    if (window.__mdreadSmoke && !window.__mdreadSmokeAgain) {
      window.__mdreadSmokeAgain = true;
      setTimeout(function(){ closeDialog(); trayButton('publish').click(); }, 0);
    }
  };

  // ---- mermaid diagrams as pictures (Word export) --------------------------
  function loadMermaid(){
    if (window.mermaid) return Promise.resolve(window.mermaid);
    return new Promise(function(resolve, reject){
      var s = document.createElement('script');
      s.src = BASE + '/assets/mermaid.min.js';
      s.onload = function(){ try { window.mermaid.initialize({startOnLoad: false}); } catch (e) {} resolve(window.mermaid); };
      s.onerror = function(){ reject(new Error('mermaid.js not loaded')); };
      document.head.appendChild(s);
    });
  }
  // A picture for Word's light AND dark mode. Word's dark mode turns the
  // page black but never recolours pictures, so the picture has no
  // background (transparent) and its colours read on white and on black:
  // lines, arrows and text that stand on the page in a mid grey (#767676:
  // contrast 4.5:1 on white, 4.6:1 on black), boxes, notes and actors with
  // their own light fill and dark text, edge labels on a light box. Plain
  // SVG text labels: no HTML inside the SVG (a canvas would refuse it).
  var INK = '#767676', TEXT = '#1f2328', FILL = '#eef2f8', FILL2 = '#f3f4f6', FILL3 = '#f6f8fa';
  var DIAGRAM_CONFIG = {
    theme: 'base', htmlLabels: false, flowchart: {htmlLabels: false},
    themeVariables: {
      darkMode: false, background: '#ffffff',
      primaryColor: FILL, primaryTextColor: TEXT, primaryBorderColor: INK,
      secondaryColor: FILL2, secondaryTextColor: TEXT, secondaryBorderColor: INK,
      tertiaryColor: FILL3, tertiaryTextColor: TEXT, tertiaryBorderColor: INK,
      lineColor: INK, textColor: INK, titleColor: INK,
      mainBkg: FILL, nodeBorder: INK, nodeTextColor: TEXT,
      clusterBkg: FILL3, clusterBorder: INK, edgeLabelBackground: FILL2,
      noteBkgColor: '#fff8c5', noteTextColor: TEXT, noteBorderColor: INK,
      actorBkg: FILL, actorBorder: INK, actorTextColor: TEXT, actorLineColor: INK,
      signalColor: INK, signalTextColor: INK, labelBoxBkgColor: FILL, labelBoxBorderColor: INK,
      labelTextColor: TEXT, loopTextColor: INK, activationBkgColor: FILL2, activationBorderColor: INK,
      sequenceNumberColor: '#ffffff',
      classText: TEXT,
      sectionBkgColor: FILL3, altSectionBkgColor: FILL2, sectionBkgColor2: FILL,
      gridColor: INK, taskBkgColor: FILL, taskBorderColor: INK, taskTextColor: TEXT,
      taskTextLightColor: TEXT, taskTextDarkColor: TEXT, taskTextOutsideColor: INK,
      activeTaskBkgColor: '#dbe4f0', activeTaskBorderColor: INK,
      doneTaskBkgColor: '#e5e7eb', doneTaskBorderColor: INK,
      critBkgColor: '#fde2e1', critBorderColor: '#cf222e', todayLineColor: '#cf222e',
      excludeBkgColor: FILL2
    }
  };
  var LIGHT = '%%{init: ' + JSON.stringify(DIAGRAM_CONFIG) + '}%%\n';
  // What the theme cannot set: half-transparent fills would take the
  // page's colour (an edge label's box, gantt's grid; gantt's row bands are
  // hidden), and lines drawn in currentColor (gantt's grid) take the ink.
  var PICTURE_CSS =
    '.edgeLabel rect{opacity:1!important}' +
    '.grid .tick{opacity:1!important}' +
    '.section{opacity:0!important}';
  function toPng(svgText){
    return new Promise(function(resolve, reject){
      var doc = new DOMParser().parseFromString(svgText, 'image/svg+xml');
      var root = doc.documentElement;
      var box = (root.getAttribute('viewBox') || '').split(/[\s,]+/).map(Number);
      var w = box.length === 4 && box[2] > 0 ? box[2] : (parseFloat(root.getAttribute('width')) || 800);
      var h = box.length === 4 && box[3] > 0 ? box[3] : (parseFloat(root.getAttribute('height')) || 600);
      root.setAttribute('width', w);
      root.setAttribute('height', h);
      root.setAttribute('style', 'color:' + INK);
      var fix = doc.createElementNS('http://www.w3.org/2000/svg', 'style');
      fix.textContent = PICTURE_CSS;
      root.appendChild(fix);
      var xml = new XMLSerializer().serializeToString(root);
      var img = new Image();
      img.onload = function(){
        var scale = 2;
        var canvas = document.createElement('canvas');
        canvas.width = Math.ceil(w * scale);
        canvas.height = Math.ceil(h * scale);
        // No fill: the page (white or black in Word) shows through.
        var g = canvas.getContext('2d');
        g.drawImage(img, 0, 0, canvas.width, canvas.height);
        try { resolve({w: Math.round(w), data: canvas.toDataURL('image/png')}); } catch (e) { reject(e); }
      };
      img.onerror = function(){ reject(new Error('the diagram picture could not be loaded')); };
      img.src = 'data:image/svg+xml;base64,' + btoa(unescape(encodeURIComponent(xml)));
    });
  }
  window.__mdreadRenderDiagrams = function(job, codes){
    loadMermaid().then(async function(m){
      for (var i = 0; i < codes.length; i++) {
        try {
          var code = codes[i];
          var src = /^\s*---/.test(code) ? code : LIGHT + code;
          var out = await m.render('mdread-diagram-' + job + '-' + i, src);
          var png = await toPng(out.svg);
          window.ipc.postMessage('diagram:' + job + ':' + i + ':' + png.w + ':' + png.data);
        } catch (e) {
          window.ipc.postMessage('diagram-failed:' + job + ':' + i + ':' + String((e && e.message) || e));
        }
      }
      window.ipc.postMessage('diagrams-done:' + job);
    }, function(){ window.ipc.postMessage('diagrams-done:' + job); });
  };
  function skey(){ return "mdread-scroll:" + location.href.split('#')[0]; }
  var scrollTimer = null;
  window.addEventListener('scroll', function(){
    if (scrollTimer) return;
    scrollTimer = setTimeout(function(){
      scrollTimer = null;
      try { sessionStorage.setItem(skey(), String(Math.round(window.scrollY || 0))); } catch (e) {}
    }, 100);
  }, {passive:true});
  window.addEventListener('DOMContentLoaded', function(){
    buildTray();
    try {
      var y = sessionStorage.getItem(skey());
      if (y && !location.hash) window.scrollTo(0, parseInt(y, 10));
    } catch (e) {}
    // The load report names what the WebView actually rendered of ITA-MD
    // (chips of an annotated source, dimmed stubs of a compiled preview),
    // its internal links (each target as id:TAG, or "missing"), anchors
    // left as text, and, for the smoke test, whether a text is on the page.
    var chips = document.querySelectorAll('.imd-chip').length;
    var stubs = document.querySelectorAll('.imd-nd').length;
    var targets = Array.prototype.map.call(document.querySelectorAll('a[href^="#"]'), function(a){
      var id = decodeURIComponent(a.getAttribute('href').slice(1));
      var t = id ? document.getElementById(id) : null;
      return t ? id + ':' + t.tagName : 'missing';
    }).join('|');
    var text = document.body ? document.body.innerText : '';
    var report = 'itamd-chips=' + chips + ',itamd-stubs=' + stubs + ',internal-links=' + targets +
      ',raw-anchors=' + (text.match(/\{#/g) || []).length;
    var FIND = __SMOKE_FIND__;
    if (FIND) report += ',found=' + (text.indexOf(FIND) >= 0 ? 1 : 0);
    try { window.ipc.postMessage('loaded:' + report); } catch (e) {}
  });
  document.addEventListener('click', function(e){
    var link = e.target && e.target.closest ? e.target.closest('a') : null;
    if (!link) return;
    var href = link.getAttribute('href') || '';
    if (!href || href.charAt(0) === '#') return;
    var abs = link.href || href;
    if (abs.indexOf(BASE) === 0) return; // internal: native navigation + history
    e.preventDefault();
    window.ipc.postMessage('open-external:' + abs);
  });
  document.addEventListener('keydown', function(e){
    if (e.key === 'Escape') {
      // Escape closes an open dialog first, the window only when none is open.
      if (closeDialog()) { e.preventDefault(); return; }
      window.ipc.postMessage('close');
      return;
    }
    if (!(e.ctrlKey || e.metaKey)) return;
    var k = (e.key || '').toLowerCase();
    if (k === 'o') { e.preventDefault(); window.ipc.postMessage('open-dialog'); }
    else if (k === 's') { e.preventDefault(); save('md', 'key'); }
    else if (k === 'h') { e.preventDefault(); save('html', 'key'); }
    else if (k === 'w') { e.preventDefault(); save('docx', 'key'); }
    else if (k === '0') { e.preventDefault(); window.ipc.postMessage('zoom-reset'); }
    else if (k === '+' || k === '=') { e.preventDefault(); window.ipc.postMessage('zoom-in'); }
    else if (k === '-') { e.preventDefault(); window.ipc.postMessage('zoom-out'); }
  });
  window.addEventListener('wheel', function(e){
    if (!e.ctrlKey) return;
    e.preventDefault();
    window.ipc.postMessage(e.deltaY < 0 ? 'zoom-in' : 'zoom-out');
  }, {passive:false});
})();
"##;

// What the tray shows, for the smoke tests: visible controls at rest (one
// faint icon), its opacity and position, then the same unfolded (the
// buttons a mouse-over shows, the save buttons among them).
const SMOKE_TRAY_REPORT_JS: &str = r##"
  function visible(sel){ return Array.prototype.filter.call(document.querySelectorAll(sel), function(b){ return b.offsetParent !== null; }).length; }
  var tray = document.getElementById('mdread-tray');
  var rest = visible('#mdread-tray button');
  var opacity = tray ? getComputedStyle(tray).opacity : 'none';
  var pos = tray ? getComputedStyle(tray).position : 'none';
  // Measured without the fade, which would still be at its start value.
  if (tray) { tray.style.transition = 'none'; tray.classList.add('open'); void tray.offsetWidth; }
  var open = visible('#mdread-tray .mdread-btn');
  var saves = visible('#mdread-tray .mdread-btn[data-kind="md"],#mdread-tray .mdread-btn[data-kind="html"],#mdread-tray .mdread-btn[data-kind="docx"]');
  var exportShown = visible('#mdread-tray .mdread-btn[data-kind="publish"]');
  var openOpacity = tray ? getComputedStyle(tray).opacity : 'none';
  // The texts in the interface language: every button's label, the
  // tooltip of the export button, and the title of the settings dialog
  // (opened and closed again).
  var labels = Array.prototype.map.call(document.querySelectorAll('#mdread-tray .mdread-btn span'), function(s){ return s.textContent; }).join('|');
  var exportTip = (document.querySelector('#mdread-tray .mdread-btn[data-kind="publish"]') || {}).title;
  var settingsBtn = document.querySelector('#mdread-tray .mdread-btn[data-kind="settings"]');
  if (settingsBtn) settingsBtn.click();
  var dialogBox = document.getElementById('mdread-dialog');
  var dialogTitle = dialogBox ? dialogBox.querySelector('h3').textContent : 'none';
  if (dialogBox) dialogBox.remove();
  window.ipc.postMessage('smoke-tray:rest=' + rest + ',opacity=' + opacity + ',position=' + pos +
    ',open=' + open + ',saves=' + saves + ',export=' + exportShown + ',open-opacity=' + openOpacity +
    ',labels=' + labels + ',export-tip=' + exportTip + ',settings-dialog=' + dialogTitle);
"##;

// The export smoke test (MDREAD_SMOKE_EXPORT): after the tray report, press
// the three shortcuts and click the three save buttons the way a user does,
// through the page's own handlers.
const SMOKE_EXPORT_JS: &str = r##"
(function(){
  __TRAY_REPORT__
  ['s', 'h', 'w'].forEach(function(k){
    document.dispatchEvent(new KeyboardEvent('keydown', {key: k, ctrlKey: true, bubbles: true, cancelable: true}));
  });
  ['md', 'html', 'docx'].forEach(function(k){
    document.querySelector('#mdread-tray .mdread-btn[data-kind="' + k + '"]').click();
  });
})();
"##;

// The publish smoke test (MDREAD_SMOKE_PUBLISH): once the settings have
// arrived, click "Eksport"; the dialogs answer themselves with the test's
// file name, publish, publish again and accept "replace".
const SMOKE_PUBLISH_JS: &str = r##"
(function(){
  window.__mdreadSmoke = __NAME__;
  var tries = 0;
  (function go(){
    var b = document.querySelector('#mdread-tray .mdread-btn[data-kind="publish"]');
    if (b && !b.classList.contains('off')) {
      __TRAY_REPORT__
      b.click();
    } else if (++tries < 100) {
      setTimeout(go, 50);
    } else {
      window.ipc.postMessage('smoke-tray:rest=0,export=missing');
    }
  })();
})();
"##;

#[cfg(test)]
mod tests {
    use super::*;
    use md_core::i18n::{with_lang, Lang};

    #[test]
    fn test_page_url_encodes_path_and_keeps_fragment() {
        let url = page_url(Path::new("C:\\docs\\my notes.md"), Some("top"));
        assert!(url.starts_with(proto_base()), "got: {url}");
        assert!(url.contains("/page?p="), "got: {url}");
        // Space and backslash are percent-encoded, fragment survives verbatim.
        assert!(url.contains("%20"), "got: {url}");
        assert!(!url[url.find("p=").unwrap()..].contains(' '), "got: {url}");
        assert!(url.ends_with("#top"), "got: {url}");
    }

    #[test]
    fn test_query_path_roundtrips_through_page_url() {
        let original = Path::new("C:\\docs\\my notes.md");
        let url = page_url(original, None);
        let query = url.split('?').nth(1).unwrap();
        assert_eq!(query_path(query), Some(original.to_path_buf()));
    }

    #[test]
    fn test_query_path_picks_p_among_other_params() {
        assert_eq!(query_path("a=1&p=x.md&b=2"), Some(PathBuf::from("x.md")));
        assert_eq!(query_path("a=1&b=2"), None);
        assert_eq!(query_path(""), None);
    }

    #[test]
    fn test_resolve_root_file_joins_segments() {
        let root_enc = percent_encode("C:\\serve root");
        let resolved = resolve_root_file(&format!("{root_enc}/figures/fig%201.png")).unwrap();
        assert_eq!(
            resolved,
            Path::new("C:\\serve root").join("figures").join("fig 1.png")
        );
    }

    #[test]
    fn test_resolve_root_file_rejects_traversal() {
        let root_enc = percent_encode("C:\\serve");
        // Literal, encoded, and separator-smuggling traversal all rejected.
        assert!(resolve_root_file(&format!("{root_enc}/../secret.txt")).is_none());
        assert!(resolve_root_file(&format!("{root_enc}/%2E%2E/secret.txt")).is_none());
        assert!(resolve_root_file(&format!("{root_enc}/a%5Cb.txt")).is_none()); // encoded '\'
        assert!(resolve_root_file(&format!("{root_enc}/a%2Fb.txt")).is_none()); // encoded '/'
    }

    #[test]
    fn test_parse_config_zoom_bounds() {
        assert_eq!(parse_config("zoom=1.500\n").zoom, 1.5);
        assert_eq!(parse_config("zoom=99").zoom, 1.0); // out of range -> default
        assert_eq!(parse_config("zoom=0.1").zoom, 1.0); // below minimum -> default
        assert_eq!(parse_config("garbage").zoom, 1.0);
        assert_eq!(parse_config("").zoom, 1.0);
    }

    #[test]
    fn test_parse_config_window_and_maximized() {
        let cfg = parse_config("zoom=1.200\nwindow=100,-50,1400,900\nmaximized=1\n");
        assert_eq!(cfg.zoom, 1.2);
        assert_eq!(cfg.window, Some((100, -50, 1400, 900)));
        assert!(cfg.maximized);

        // Missing lines leave the defaults in place.
        let cfg = parse_config("zoom=1.000\n");
        assert_eq!(cfg.window, None);
        assert!(!cfg.maximized);
    }

    #[test]
    fn test_parse_config_rejects_bad_window_lines() {
        // Wrong arity, junk values, and out-of-bounds geometry all -> None.
        assert_eq!(parse_config("window=1,2,3\n").window, None);
        assert_eq!(parse_config("window=1,2,3,4,5\n").window, None);
        assert_eq!(parse_config("window=a,b,c,d\n").window, None);
        assert_eq!(parse_config("window=-32000,-32000,1000,800\n").window, None); // minimized parking pos
        assert_eq!(parse_config("window=0,0,50,50\n").window, None); // too small
        assert_eq!(parse_config("window=0,0,99999,800\n").window, None); // absurdly wide
    }

    #[test]
    fn test_config_roundtrips_through_serialize() {
        let cfg = Config {
            zoom: 1.331,
            window: Some((-8, 42, 1920, 1042)),
            maximized: false,
            itamd_hidden: true,
            publish: Default::default(),
        };
        assert_eq!(parse_config(&serialize_config(&cfg)), cfg);

        let cfg = Config { zoom: 1.0, window: None, maximized: true, itamd_hidden: false, publish: Default::default() };
        assert_eq!(parse_config(&serialize_config(&cfg)), cfg);
    }

    #[test]
    fn test_parse_config_itamd_hidden() {
        assert!(parse_config("itamd_hidden=1\n").itamd_hidden);
        assert!(!parse_config("itamd_hidden=0\n").itamd_hidden);
        // Configs written before the setting existed keep decorations shown.
        assert!(!parse_config("zoom=1.000\nmaximized=0\n").itamd_hidden);
    }

    #[test]
    fn test_parse_ipc_messages() {
        assert!(matches!(parse_ipc("loaded"), Some(UserEvent::PageLoaded(r)) if r.is_empty()));
        assert!(matches!(
            parse_ipc("loaded:itamd-chips=3,itamd-stubs=0"),
            Some(UserEvent::PageLoaded(r)) if r == "itamd-chips=3,itamd-stubs=0"
        ));
        assert!(matches!(parse_ipc("itamd-ukryj"), Some(UserEvent::ItamdHidden(true))));
        assert!(matches!(parse_ipc("itamd-pokaz"), Some(UserEvent::ItamdHidden(false))));
        assert!(matches!(parse_ipc("itamd-profil"), Some(UserEvent::ItamdChooseProfile)));
        assert!(matches!(parse_ipc("itamd-zrodlo"), Some(UserEvent::ItamdSource)));
        assert!(matches!(parse_ipc("open-external:https://x"), Some(UserEvent::OpenExternal(u)) if u == "https://x"));
        assert!(parse_ipc("something-else").is_none());
    }

    /// A block directive on a numbered point (a synthetic delivery option).
    const ITAMD_BLOCK: &str = "> 🔀 ⟦JEŻELI express⟧\n\n6. **Dostawa ekspresowa.** W ciągu doby.\n> 🔀 ⟦KONIEC⟧\n";

    #[test]
    fn test_itamd_view_annotates_and_previews() {
        let dir = std::env::temp_dir().join("mdread_itamd_view_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        with_lang(Lang::Pl, || {
            let (annotated, compiled) = itamd_view_of(ITAMD_BLOCK, &dir, None);
            assert!(!compiled && annotated.contains("imd-pasek") && annotated.contains("imd-blok"));
            std::fs::write(dir.join("f.json"), r#"{"express": false}"#).unwrap();
            let (preview, compiled) = itamd_view_of(ITAMD_BLOCK, &dir, Some(&dir.join("f.json")));
            assert!(compiled, "{preview}");
            // The point keeps its number and gets the stub sentence.
            assert!(preview.contains("Podgląd egzemplarza") && preview.contains("6. Nie dotyczy"), "{preview}");
            assert!(!preview.contains("Dostawa ekspresowa"), "{preview}");
            // A preview that cannot compile shows why, above the source.
            let (failed, compiled) = itamd_view_of(ITAMD_BLOCK, &dir, Some(&dir.join("missing.json")));
            assert!(!compiled && failed.contains("podgląd niemożliwy") && failed.contains("IMD-506") && failed.contains("imd-blok"));
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_parse_ipc_save_messages() {
        assert!(matches!(parse_ipc("save-md:key"), Some(UserEvent::Save(ExportKind::Md, SaveVia::Key))));
        assert!(matches!(parse_ipc("save-html:btn"), Some(UserEvent::Save(ExportKind::Html, SaveVia::Button))));
        assert!(matches!(parse_ipc("save-docx"), Some(UserEvent::Save(ExportKind::Docx, SaveVia::Key))));
        assert!(parse_ipc("save-pdf:key").is_none());
        assert!(parse_ipc("save-md:mouse").is_none());
        assert!(matches!(parse_ipc("smoke-tray:rest=1,opacity=0.2"), Some(UserEvent::SmokeTray(r)) if r == "rest=1,opacity=0.2"));
    }

    /// `export_document` without a page: no diagram gets drawn.
    fn export(kind: ExportKind, doc: &Path, facts: Option<&Path>, target: &Path) -> Result<String, String> {
        export_document(kind, doc, facts, target, &|codes: &[String]| vec![None; codes.len()])
    }

    #[test]
    fn test_docx_export_puts_drawn_diagrams_in_as_pictures() {
        let dir = export_dir("diagrams");
        let doc = dir.join("d.md");
        std::fs::write(&doc, "# D\n\n```mermaid\ngraph TD; A-->B\n```\n\n```mermaid\nbroken\n```\n").unwrap();
        // A 1x1 PNG for the first diagram; the second one is "not drawn".
        let png = md_core::base64_decode(
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACklEQVR4nGMAAQAABQABDQottAAAAABJRU5ErkJggg==",
        )
        .unwrap();
        let seen = std::cell::RefCell::new(Vec::new());
        let draw = |codes: &[String]| {
            seen.borrow_mut().extend(codes.iter().cloned());
            vec![Some((png.clone(), 300)), None]
        };
        let msg = with_lang(Lang::Pl, || export_document(ExportKind::Docx, &doc, None, &dir.join("d.docx"), &draw)).unwrap();
        assert_eq!(*seen.borrow(), vec!["graph TD; A-->B\n".to_string(), "broken\n".to_string()]);
        assert!(msg.contains("diagramy mermaid zapisane jako tekst: 1"), "only the undrawn one: {msg}");
        let bytes = std::fs::read(dir.join("d.docx")).unwrap();
        assert!(bytes.windows(10).any(|w| w == b"word/media"), "the picture is in the document");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_parse_ipc_settings_publish_and_diagrams() {
        assert!(matches!(
            parse_ipc("settings-save:www%3A%2Fvar%2Fwww%2Fa%2F&https%3A%2F%2Fx.pl"),
            Some(UserEvent::SettingsSave(t, u)) if t == "www:/var/www/a/" && u == "https://x.pl"
        ));
        assert!(matches!(parse_ipc("settings-get"), Some(UserEvent::SettingsGet)));
        assert!(matches!(parse_ipc("publish-ask"), Some(UserEvent::PublishAsk)));
        assert!(matches!(parse_ipc("publish:1:Mapa%20%C5%BC.html"), Some(UserEvent::Publish(n, true)) if n == "Mapa ż.html"));
        assert!(matches!(parse_ipc("publish:0:a.html"), Some(UserEvent::Publish(n, false)) if n == "a.html"));
        assert!(matches!(parse_ipc("copy:https%3A%2F%2Fx.pl%2Fa.html"), Some(UserEvent::CopyText(u)) if u == "https://x.pl/a.html"));
        assert_eq!(
            parse_diagram_ipc("diagram:7:1:320:data:image/png;base64,Zm9v"),
            Some((7, DiagramMessage::Picture(1, b"foo".to_vec(), 320)))
        );
        assert_eq!(parse_diagram_ipc("diagram-failed:7:0:Parse error: x"), Some((7, DiagramMessage::Failed(0, "Parse error: x".into()))));
        assert_eq!(parse_diagram_ipc("diagrams-done:7"), Some((7, DiagramMessage::Done)));
        assert_eq!(parse_diagram_ipc("diagram:7:1:320:not-a-data-url"), None);
        assert_eq!(parse_diagram_ipc("save-md:key"), None);
    }

    #[test]
    fn test_config_keeps_publish_settings_and_drops_damaged_ones() {
        let cfg = parse_config("zoom=1.000\npublish_target=www:/var/www/a/\npublish_url=https://x.pl\n");
        assert_eq!(cfg.publish.target, "www:/var/www/a/");
        assert_eq!(cfg.publish.url, "https://x.pl");
        assert_eq!(parse_config(&serialize_config(&cfg)), cfg);
        // Half a pair or a broken value switches the export off.
        assert!(!parse_config("publish_target=www:/var/www/a/\n").publish.is_set());
        assert!(!parse_config("publish_target=C:\\x\npublish_url=https://x.pl\n").publish.is_set());
        // Configs written before the export existed: export off.
        assert!(!parse_config("zoom=1.000\n").publish.is_set());
    }

    fn export_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mdread_export_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_export_document_writes_all_three_formats() {
        let dir = export_dir("all");
        let doc = dir.join("notatki.md");
        let src = "# Tytuł\n\n> 📝 **[WORKING NOTE]** tylko w źródle\n\nTreść.\n\n```mermaid\ngraph TD; A-->B\n```\n";
        std::fs::write(&doc, src).unwrap();

        with_lang(Lang::Pl, || {
            let md = export(ExportKind::Md, &doc, None, &dir.join("kopia.md")).unwrap();
            assert_eq!(md, "Zapisano: kopia.md");
            assert_eq!(std::fs::read(dir.join("kopia.md")).unwrap(), src.as_bytes(), "a byte copy of the source");

            let html = export(ExportKind::Html, &doc, None, &dir.join("n.html")).unwrap();
            assert_eq!(html, "Zapisano: n.html");
            let page = std::fs::read_to_string(dir.join("n.html")).unwrap();
            assert!(page.contains("Treść.") && !page.contains("WORKING NOTE"), "the deliverable, notes stripped");

            let docx = export(ExportKind::Docx, &doc, None, &dir.join("n.docx")).unwrap();
            assert!(docx.starts_with("Zapisano: n.docx"), "{docx}");
            assert!(docx.contains("diagramy mermaid zapisane jako tekst: 1"), "{docx}");
            assert!(std::fs::read(dir.join("n.docx")).unwrap().starts_with(b"PK"));
        });
        // The same notices in English.
        with_lang(Lang::En, || {
            assert_eq!(export(ExportKind::Md, &doc, None, &dir.join("copy.md")).unwrap(), "Saved: copy.md");
            let docx = export(ExportKind::Docx, &doc, None, &dir.join("e.docx")).unwrap();
            assert_eq!(docx, "Saved: e.docx (mermaid diagrams saved as text: 1)");
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_export_document_never_overwrites_the_source() {
        let dir = export_dir("guard");
        let doc = dir.join("zrodlo.md");
        std::fs::write(&doc, "# Źródło\n").unwrap();
        with_lang(Lang::Pl, || {
            // Ctrl+S onto the file itself: nothing changes (no truncation).
            let md = export(ExportKind::Md, &doc, None, &doc).unwrap();
            assert!(md.contains("nic nie zmieniono"), "{md}");
            assert_eq!(std::fs::read_to_string(&doc).unwrap(), "# Źródło\n");
            // A conversion aimed at the source is refused.
            let err = export(ExportKind::Docx, &doc, None, &doc).unwrap_err();
            assert!(err.contains("oglądany plik źródłowy"), "{err}");
        });
        let err = with_lang(Lang::En, || export(ExportKind::Html, &doc, None, &doc)).unwrap_err();
        assert_eq!(err, "Not saved: zrodlo.md is the source file on screen");
        assert_eq!(std::fs::read_to_string(&doc).unwrap(), "# Źródło\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_export_document_itamd_profile_and_warning() {
        let dir = export_dir("itamd");
        let doc = dir.join("katalog.md");
        std::fs::write(&doc, ITAMD_BLOCK).unwrap();
        with_lang(Lang::Pl, || {
            // Without a profile: every branch kept, the user is warned.
            let msg = export(ExportKind::Html, &doc, None, &dir.join("a.html")).unwrap();
            assert!(msg.contains(itamd::warning_uncompiled()), "{msg}");
            // With the active profile: compiled for it.
            std::fs::write(dir.join("f.json"), r#"{"express": false}"#).unwrap();
            let msg = export(ExportKind::Html, &doc, Some(&dir.join("f.json")), &dir.join("b.html")).unwrap();
            assert_eq!(msg, "Zapisano: b.html");
            let page = std::fs::read_to_string(dir.join("b.html")).unwrap();
            assert!(page.contains("Nie dotyczy") && !page.contains("Dostawa ekspresowa"), "{page}");
            // A profile that cannot compile: nothing written, the reason shown.
            let err = export(ExportKind::Docx, &doc, Some(&dir.join("brak.json")), &dir.join("c.docx")).unwrap_err();
            assert!(err.contains("błędy ITA-MD") && err.contains("IMD-506"), "{err}");
        });
        assert!(!dir.join("c.docx").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_export_document_reports_write_errors() {
        let dir = export_dir("err");
        let doc = dir.join("a.md");
        std::fs::write(&doc, "# A\n").unwrap();
        let target = dir.join("brak").join("a.html");
        let err = with_lang(Lang::Pl, || export(ExportKind::Html, &doc, None, &target)).unwrap_err();
        assert!(err.starts_with("Nie zapisano a.html:"), "{err}");
        let err = with_lang(Lang::En, || export(ExportKind::Html, &doc, None, &target)).unwrap_err();
        assert!(err.starts_with("a.html not saved:"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_save_names() {
        // A path built for the running system (on Linux and macOS a
        // backslash is a plain character of a file name).
        let doc = Path::new("docs").join("Raport roczny.md");
        assert_eq!(suggested_name(&doc, ExportKind::Docx), "Raport roczny.docx");
        assert_eq!(smoke_target_name(&doc, ExportKind::Html, SaveVia::Button), "Raport roczny.btn.html");
        assert_eq!(with_extension_if_missing(PathBuf::from("x"), ExportKind::Html), PathBuf::from("x.html"));
        assert_eq!(with_extension_if_missing(PathBuf::from("x.htm"), ExportKind::Html), PathBuf::from("x.htm"));
    }

    #[test]
    fn test_js_string_escapes() {
        assert_eq!(js_string("a\"b\\c\nd"), r#""a\"b\\c\nd""#);
        assert_eq!(js_string("</script>"), r#""\u003c/script>""#);
        assert_eq!(js_string("Zapisano: ł.docx"), "\"Zapisano: ł.docx\"");
    }

    #[test]
    fn test_glue_js_placeholders_are_all_replaced() {
        let script = with_lang(Lang::En, || glue_script(false));
        for placeholder in ["__PROTO_BASE__", "__DARK__", "__TEXTS__", "__SMOKE_FIND__"] {
            assert!(!script.contains(placeholder), "{placeholder} replaced");
        }
        assert!(script.contains("var DARK = false;"));
        assert!(script.contains(r#""settings": "Settings""#), "the English texts");
        assert!(with_lang(Lang::Pl, || glue_script(true)).contains(r#""settings": "Ustaw.""#), "the Polish texts");
        // Diagrams for Word: no white fill under the picture, the theme for
        // a light and a dark page.
        assert!(!script.contains("fillRect"), "a transparent picture");
        assert!(script.contains("theme: 'base'") && script.contains("htmlLabels: false"));
        // The three shortcuts, the faint folded tray, export and settings.
        for needle in [
            "save('md', 'key')",
            "save('html', 'key')",
            "save('docx', 'key')",
            "mdread-tray",
            "opacity:.2",
            "'publish-ask'",
            "'settings-get'",
            "__mdreadRenderDiagrams",
        ] {
            assert!(script.contains(needle), "{needle}");
        }
        let smoke = SMOKE_EXPORT_JS.replace("__TRAY_REPORT__", SMOKE_TRAY_REPORT_JS);
        assert!(!smoke.contains("__TRAY_REPORT__") && smoke.contains("smoke-tray:rest="));
    }

    #[test]
    fn test_every_page_text_is_in_the_texts_table() {
        // Every T('key') of the page script names a text of the table, and
        // every text of the table is used.
        let used: Vec<&str> = GLUE_JS.split("T('").skip(1).filter_map(|rest| rest.split('\'').next()).collect();
        assert!(used.len() > 20, "the page script reads its texts from the table: {used:?}");
        for key in &used {
            assert!(texts::PAGE_TEXTS.iter().any(|(k, _, _)| k == key), "T('{key}') is not in the texts table");
        }
        for (key, _, _) in texts::PAGE_TEXTS {
            assert!(used.contains(key), "{key} is never used by the page script");
        }
    }

    #[test]
    fn test_save_dialog_texts_follow_the_language() {
        assert_eq!(with_lang(Lang::Pl, || ExportKind::Docx.filter_name()), "Dokument Word");
        assert_eq!(with_lang(Lang::En, || ExportKind::Docx.filter_name()), "Word document");
        assert_eq!(with_lang(Lang::En, || ExportKind::Html.filter_name()), "HTML page");
        assert!(with_lang(Lang::Pl, || pick(USAGE_PL, USAGE_EN)).contains("Użycie:"));
        assert!(with_lang(Lang::En, || pick(USAGE_PL, USAGE_EN)).contains("Usage:"));
    }

    #[test]
    fn test_sane_geometry_bounds() {
        assert_eq!(sane_geometry(0, 0, 1000, 800), Some((0, 0, 1000, 800)));
        // Slightly negative positions are real (borderless window edges,
        // secondary monitors left of the primary).
        assert!(sane_geometry(-8, -8, 1000, 800).is_some());
        assert_eq!(sane_geometry(-32000, -32000, 1000, 800), None);
        assert_eq!(sane_geometry(0, 0, 199, 800), None);
        assert_eq!(sane_geometry(0, 0, 1000, 20000), None);
    }
}

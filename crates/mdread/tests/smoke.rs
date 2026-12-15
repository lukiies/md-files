//! End-to-end render smoke test: launches the real mdread binary in
//! MDREAD_SMOKE mode, which exits 0 only once the page's DOMContentLoaded
//! reaches the app through IPC — i.e. the custom protocol actually served
//! the document and the WebView rendered it. This is the test that catches
//! protocol-registration bugs (e.g. the wry http-vs-https scheme mismatch
//! that made every page fail with ERR_CONNECTION_REFUSED).
//!
//! Windows-only: it needs a desktop session and the WebView2 runtime. The
//! smoke modes never show the window (it stays hidden and unfocused).

#![cfg(windows)]

use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

/// The smoke tests start real mdread processes one at a time: WebView2
/// instances that start at the same moment can fail to share their user
/// data folder (E_INVALIDARG), which would make the tests flaky.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn first_page_actually_renders() {
    let _guard = serial();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("demo")
        .join("manual-test.md");
    assert!(demo.is_file(), "demo fixture missing: {}", demo.display());

    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .arg(&demo)
        .env("MDREAD_SMOKE", "1")
        .env("MDFILES_LANG", "en")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "mdread did not render the page (exit {:?}); stderr:\n{stderr}",
        out.status.code()
    );
    assert!(stderr.contains("smoke test OK"), "stderr:\n{stderr}");
}

/// The ITA-MD example of the handbook (docs/ITA-MD/przyklady).
fn itamd_example(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("ITA-MD")
        .join("przyklady")
        .join(name)
}

/// Run the smoke mode and return the page's load report, e.g.
/// `itamd-chips=12,itamd-stubs=0` (counted in the rendered DOM).
fn smoke_report(args: &[&std::ffi::OsStr]) -> (usize, usize) {
    let _guard = serial();
    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .args(args)
        .env("MDREAD_SMOKE", "1")
        .env("MDFILES_LANG", "pl")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "exit {:?}; stderr:\n{stderr}", out.status.code());
    let number = |key: &str| -> usize {
        let at = stderr.find(key).unwrap_or_else(|| panic!("no {key} in stderr:\n{stderr}"));
        stderr[at + key.len()..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()
    };
    (number("itamd-chips="), number("itamd-stubs="))
}

#[test]
fn itamd_source_renders_its_directives_as_chips() {
    let source = itamd_example("cennik-fragment.md");
    let (chips, stubs) = smoke_report(&[source.as_os_str()]);
    // 4 blocks, 1 inline group (2 chips: JEŻELI and the closing bracket),
    // 7 rows, 1 table directive.
    assert_eq!(chips, 4 + 2 + 7 + 1, "ITA-MD chips rendered");
    assert_eq!(stubs, 0, "an annotated source has no stubs");
}

/// The save tray and shortcuts end to end in the interface language `lang`:
/// the page itself presses Ctrl+S, Ctrl+H and Ctrl+W and clicks the three
/// tray buttons; mdread exits 0 only when all six files are written and
/// valid (MDREAD_SMOKE_EXPORT). Returns mdread's report (stderr).
fn export_smoke(lang: &str) -> String {
    let _guard = serial();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("demo").join("manual-test.md");
    let out_dir = std::env::temp_dir().join(format!("mdread_smoke_export_{lang}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .arg(&demo)
        .env("MDREAD_SMOKE_EXPORT", &out_dir)
        .env("MDREAD_CONFIG", out_dir.join("mdread.conf"))
        .env("MDFILES_LANG", lang)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "export smoke failed (exit {:?}); stderr:\n{stderr}", out.status.code());
    assert!(stderr.contains("export smoke OK"), "stderr:\n{stderr}");
    // At rest one faint icon; unfolded, opaque, with the three save buttons
    // (no export button: nothing is configured).
    assert!(stderr.contains("tray rest=1,opacity=0.2,position=fixed,"), "stderr:\n{stderr}");
    assert!(stderr.contains(",saves=3,export=0,open-opacity=1,"), "stderr:\n{stderr}");
    for name in ["key.md", "btn.md", "key.html", "btn.html", "key.docx", "btn.docx"] {
        assert!(out_dir.join(format!("manual-test.{name}")).is_file(), "{name} missing");
    }
    // The mermaid diagram became a picture next to the document's image.
    assert!(
        !stderr.contains("zapisane jako tekst") && !stderr.contains("saved as text"),
        "a diagram was left as text; stderr:\n{stderr}"
    );
    for name in ["key.docx", "btn.docx"] {
        let bytes = std::fs::read(out_dir.join(format!("manual-test.{name}"))).unwrap();
        let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let media = archive.file_names().filter(|n| n.starts_with("word/media/")).count();
        assert_eq!(media, 2, "{name}: the image and the diagram");
    }
    let _ = std::fs::remove_dir_all(&out_dir);
    stderr
}

#[test]
fn save_tray_and_shortcuts_write_md_html_and_docx_in_polish() {
    let stderr = export_smoke("pl");
    // The tray, the settings dialog and the save notices speak Polish.
    assert!(
        stderr.contains(",labels=MD|HTML|DOCX|Eksport|Ustaw.,export-tip=Eksport na serwer WWW,settings-dialog=Ustawienia eksportu"),
        "stderr:\n{stderr}"
    );
    assert!(stderr.contains("export smoke: Zapisano: manual-test.key.md"), "stderr:\n{stderr}");
}

#[test]
fn save_tray_and_shortcuts_write_md_html_and_docx_in_english() {
    let stderr = export_smoke("en");
    // The tray, the settings dialog and the save notices speak English.
    assert!(
        stderr.contains(",labels=MD|HTML|DOCX|Export|Settings,export-tip=Export to a web server,settings-dialog=Export settings"),
        "stderr:\n{stderr}"
    );
    assert!(stderr.contains("export smoke: Saved: manual-test.key.md"), "stderr:\n{stderr}");
    assert!(!stderr.contains("Zapisano"), "no Polish notice; stderr:\n{stderr}");
}

#[path = "support/sftp_server.rs"]
mod sftp_server;

/// "Eksport" end to end against an SSH/SFTP server inside this test: the
/// page clicks the export button, answers the name dialog, publishes, then
/// publishes again and accepts "replace". mdread reads its settings, ssh
/// config, key and known_hosts only from the test's own files.
#[test]
fn export_button_publishes_to_the_configured_server() {
    let _guard = serial();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("demo").join("manual-test.md");
    let dir = std::env::temp_dir().join(format!("mdread_smoke_publish_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let (private_key, public_key) = sftp_server::client_key();
    let server = sftp_server::TestServer::start(public_key);
    let key_path = dir.join("id_ed25519");
    std::fs::write(&key_path, private_key).unwrap();
    std::fs::write(dir.join("known_hosts"), server.known_hosts_line()).unwrap();
    std::fs::write(
        dir.join("config"),
        format!(
            "Host testsrv\n    HostName 127.0.0.1\n    Port {}\n    User tester\n    IdentityFile {}\n",
            server.port,
            key_path.to_string_lossy().replace('\\', "/")
        ),
    )
    .unwrap();
    let config = dir.join("mdread.conf");
    std::fs::write(&config, "publish_target=testsrv:/srv/site/\npublish_url=https://files.example.test\n").unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .arg(&demo)
        .env("MDREAD_SMOKE_PUBLISH", "raport testowy.html")
        .env("MDREAD_CONFIG", &config)
        .env("MDREAD_SSH_DIR", &dir)
        .env("MDFILES_LANG", "en")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "publish smoke failed (exit {:?}); stderr:\n{stderr}", out.status.code());
    assert!(stderr.contains("publish smoke OK"), "stderr:\n{stderr}");
    assert!(stderr.contains(",export=1,"), "the export button is offered; stderr:\n{stderr}");
    assert!(stderr.contains(",export-tip=Export to a web server,"), "stderr:\n{stderr}");
    assert!(stderr.contains("already there, replace asked"), "stderr:\n{stderr}");
    assert!(stderr.contains("https://files.example.test/raport%20testowy.html"), "stderr:\n{stderr}");
    let files = server.files.lock().unwrap();
    let page = files.get("/srv/site/raport testowy.html").expect("the page is on the server");
    assert!(page.starts_with(b"<!DOCTYPE html>"), "a complete HTML page");
    drop(files);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn itamd_profile_preview_renders_the_compiled_text() {
    let source = itamd_example("cennik-fragment.md");
    let facts = itamd_example("fakty-T3.json");
    let (chips, stubs) = smoke_report(&["--itamd-profile".as_ref(), facts.as_os_str(), source.as_os_str()]);
    assert_eq!(chips, 0, "a compiled preview shows no directives");
    // T3: lit. c and d, E3, and the E5.2/E5.3 rows are stubs.
    assert_eq!(stubs, 5, "dimmed stubs rendered");
}

// ---- diagrams for Word in light and dark mode ------------------------------

/// The four kinds of diagram a document most often holds (synthetic data).
const DIAGRAMS_DOC: &str = "# Diagrams\n\n\
```mermaid\nflowchart LR\n  A[Order received] --> B{In stock?}\n  B -->|yes| C[Ship the parcel]\n  \
B -->|no| D[Order from the supplier]\n  D --> C\n  subgraph Warehouse\n    C\n  end\n```\n\n\
```mermaid\nsequenceDiagram\n  participant C as Customer\n  participant S as Shop\n  C->>S: Place the order\n  \
S-->>C: Confirmation\n  Note right of S: Packed within a day\n  loop Every morning\n    S->>S: Check the stock\n  end\n```\n\n\
```mermaid\ngantt\n  title Delivery plan\n  dateFormat YYYY-MM-DD\n  section Preparation\n  \
Pick the items :done, a1, 2024-01-01, 2d\n  Pack :active, a2, after a1, 2d\n  section Shipping\n  \
Courier :crit, b1, after a2, 3d\n  Delivered :milestone, m1, after b1, 0d\n```\n\n\
```mermaid\nclassDiagram\n  class Order {\n    +int number\n    +ship()\n  }\n  class Parcel {\n    +float weight\n  }\n  \
Order \"1\" --> \"*\" Parcel : contains\n  Customer <|-- Company\n```\n";

/// An RGBA picture.
struct Picture {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Picture {
    fn load(path: &Path) -> Picture {
        let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
        let mut reader = png::Decoder::new(file).read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        // The picture must carry its transparency for Word to show the page.
        assert_eq!(
            (info.color_type, info.bit_depth),
            (png::ColorType::Rgba, png::BitDepth::Eight),
            "{}: an 8-bit RGBA picture",
            path.display()
        );
        rgba.truncate(info.buffer_size());
        Picture { width: info.width as usize, height: info.height as usize, rgba }
    }

    fn alpha(&self, x: usize, y: usize) -> u8 {
        self.rgba[(y * self.width + x) * 4 + 3]
    }

    fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }
}

/// WCAG relative luminance of an sRGB colour.
fn luminance([r, g, b]: [u8; 3]) -> f64 {
    let channel = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// WCAG contrast ratio of two luminances.
fn contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// What one diagram picture shows on a white and on a black page.
#[derive(Debug)]
struct PageReadability {
    /// Share of fully transparent pixels (the page shows through).
    transparent: f64,
    /// Share of pixels inside half-transparent areas (a fill that takes the
    /// page's colour; anti-aliased edges do not count).
    translucent: f64,
    /// Pixels that stand on the page (an opaque pixel next to the page):
    /// lines, arrows, text outside boxes and the edges of boxes.
    on_page: usize,
    /// Of those, mid-tone ink: readable on white and on black.
    ink: usize,
    /// The ink's most frequent colour and its contrast on white / black.
    ink_colour: [u8; 3],
    ink_on_white: f64,
    ink_on_black: f64,
    /// The lowest contrast of any ink pixel on white / black.
    min_on_white: f64,
    min_on_black: f64,
    /// Dark pixels on the page (unreadable on black).
    dark_on_page: usize,
    /// Light pixels on the page that are not part of a box's fill (light
    /// text or lines, unreadable on white).
    light_ink_on_page: usize,
}

/// Measure a diagram picture the way Word shows it: the transparent page
/// white in light mode, black in dark mode.
fn page_readability(p: &Picture) -> PageReadability {
    let (w, h) = (p.width, p.height);
    let opaque = |x: usize, y: usize| p.alpha(x, y) >= 128;
    let lum = |x: usize, y: usize| luminance(p.rgb(x, y));
    // Light: unreadable as ink on white (a box's fill is light on purpose).
    let light = |x: usize, y: usize| opaque(x, y) && contrast(lum(x, y), 1.0) < 3.0 && contrast(lum(x, y), 0.0) >= 3.0;
    // Light regions (4-connected): a box's fill is large, a glyph small.
    let mut region = vec![0usize; w * h];
    let mut sizes = vec![0usize];
    for start in 0..w * h {
        if region[start] != 0 || !light(start % w, start / w) {
            continue;
        }
        let id = sizes.len();
        let mut stack = vec![start];
        region[start] = id;
        let mut size = 0;
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            let mut visit = |nx: usize, ny: usize| {
                let n = ny * w + nx;
                if region[n] == 0 && light(nx, ny) {
                    region[n] = id;
                    stack.push(n);
                }
            };
            if x > 0 {
                visit(x - 1, y);
            }
            if x + 1 < w {
                visit(x + 1, y);
            }
            if y > 0 {
                visit(x, y - 1);
            }
            if y + 1 < h {
                visit(x, y + 1);
            }
        }
        sizes.push(size);
    }
    // A light region smaller than this (in device pixels, the picture is
    // drawn at twice the CSS size) is a glyph or a line, not a box.
    const MIN_BOX: usize = 1500;

    let mut r = PageReadability {
        transparent: 0.0,
        translucent: 0.0,
        on_page: 0,
        ink: 0,
        ink_colour: [0; 3],
        ink_on_white: 0.0,
        ink_on_black: 0.0,
        min_on_white: f64::MAX,
        min_on_black: f64::MAX,
        dark_on_page: 0,
        light_ink_on_page: 0,
    };
    let mut colours: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
    let mut transparent = 0usize;
    let mut translucent = 0usize;
    let half = |x: usize, y: usize| (16..=239).contains(&p.alpha(x, y));
    let neighbours = |x: usize, y: usize| {
        (y.saturating_sub(1)..=(y + 1).min(h - 1))
            .flat_map(move |ny| (x.saturating_sub(1)..=(x + 1).min(w - 1)).map(move |nx| (nx, ny)))
    };
    for y in 0..h {
        for x in 0..w {
            if p.alpha(x, y) == 0 {
                transparent += 1;
            }
            if half(x, y) && neighbours(x, y).all(|(nx, ny)| half(nx, ny)) {
                translucent += 1;
            }
            if !opaque(x, y) {
                continue;
            }
            if neighbours(x, y).all(|(nx, ny)| opaque(nx, ny)) {
                continue;
            }
            r.on_page += 1;
            let l = lum(x, y);
            let (on_white, on_black) = (contrast(l, 1.0), contrast(l, 0.0));
            if on_white >= 3.0 && on_black >= 3.0 {
                r.ink += 1;
                r.min_on_white = r.min_on_white.min(on_white);
                r.min_on_black = r.min_on_black.min(on_black);
                *colours.entry(p.rgb(x, y)).or_default() += 1;
            } else if on_black < 3.0 {
                r.dark_on_page += 1;
            } else if sizes[region[y * w + x]] < MIN_BOX {
                r.light_ink_on_page += 1;
            }
        }
    }
    r.transparent = transparent as f64 / (w * h) as f64;
    r.translucent = translucent as f64 / (w * h) as f64;
    if let Some((colour, _)) = colours.into_iter().max_by_key(|(_, n)| *n) {
        let l = luminance(colour);
        r.ink_colour = colour;
        r.ink_on_white = contrast(l, 1.0);
        r.ink_on_black = contrast(l, 0.0);
    }
    r
}

/// Word's light and dark mode: the diagrams of a Word export are drawn with
/// a transparent background, and everything that stands on the page (lines,
/// arrows, text outside boxes) reads on white and on black with a contrast
/// of at least 3:1. Drawn by the real page (MDREAD_SMOKE_DIAGRAMS), the
/// pictures decoded and measured here.
#[test]
fn word_diagrams_read_on_a_white_and_on_a_black_page() {
    let _guard = serial();
    let dir = std::env::temp_dir().join(format!("mdread_smoke_diagrams_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let doc = dir.join("diagrams.md");
    std::fs::write(&doc, DIAGRAMS_DOC).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .arg(&doc)
        .env("MDREAD_SMOKE_DIAGRAMS", &dir)
        .env("MDREAD_CONFIG", dir.join("mdread.conf"))
        .env("MDFILES_LANG", "en")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "diagram smoke failed (exit {:?}); stderr:\n{stderr}", out.status.code());
    assert!(stderr.contains("diagram smoke OK (4 diagrams)"), "stderr:\n{stderr}");

    for (n, kind) in ["flowchart", "sequence", "gantt", "class"].iter().enumerate() {
        let picture = Picture::load(&dir.join(format!("diagram-{}.png", n + 1)));
        let r = page_readability(&picture);
        eprintln!(
            "{kind}: {}x{} px, transparent {:.0} %, translucent {:.2} %, on the page {} px: ink {} px, \
             colour #{:02x}{:02x}{:02x} {:.2}:1 on white, {:.2}:1 on black (lowest {:.2}:1 / {:.2}:1), \
             dark {} px, light ink {} px",
            picture.width,
            picture.height,
            r.transparent * 100.0,
            r.translucent * 100.0,
            r.on_page,
            r.ink,
            r.ink_colour[0],
            r.ink_colour[1],
            r.ink_colour[2],
            r.ink_on_white,
            r.ink_on_black,
            r.min_on_white,
            r.min_on_black,
            r.dark_on_page,
            r.light_ink_on_page
        );
        // The page shows through: the corners and most of the picture.
        let (w, h) = (picture.width - 1, picture.height - 1);
        for (x, y) in [(0, 0), (w, 0), (0, h), (w, h)] {
            assert_eq!(picture.alpha(x, y), 0, "{kind}: corner ({x}, {y}) is not transparent");
        }
        assert!(r.transparent > 0.25, "{kind}: the background is not transparent: {r:?}");
        // No half-transparent fill: it would take the page's colour.
        assert!(r.translucent < 0.002, "{kind}: half-transparent areas: {r:?}");
        // What stands on the page is mid-tone ink, readable on both.
        assert!(r.ink > 500, "{kind}: no lines or text on the page: {r:?}");
        assert!(r.ink_on_white >= 3.0 && r.ink_on_black >= 3.0, "{kind}: {r:?}");
        // Neither dark nor light ink stands on the page (a few anti-aliased
        // pixels where a line meets a box's edge are tolerated).
        let stray = r.dark_on_page + r.light_ink_on_page;
        assert!(stray * 200 <= r.on_page, "{kind}: unreadable pixels on the page: {r:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

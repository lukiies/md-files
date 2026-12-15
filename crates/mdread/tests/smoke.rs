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
    let out =Command::new(env!("CARGO_BIN_EXE_mdread")).args(args).env("MDREAD_SMOKE", "1").output().unwrap();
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

/// The save tray and shortcuts end to end: the page itself presses Ctrl+S,
/// Ctrl+H and Ctrl+W and clicks the three tray buttons; mdread exits 0 only
/// when all six files are written and valid (MDREAD_SMOKE_EXPORT).
#[test]
fn save_tray_and_shortcuts_write_md_html_and_docx() {
    let _guard = serial();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("demo").join("manual-test.md");
    let out_dir = std::env::temp_dir().join(format!("mdread_smoke_export_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_mdread"))
        .arg(&demo)
        .env("MDREAD_SMOKE_EXPORT", &out_dir)
        .env("MDREAD_CONFIG", out_dir.join("mdread.conf"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "export smoke failed (exit {:?}); stderr:\n{stderr}", out.status.code());
    assert!(stderr.contains("export smoke OK"), "stderr:\n{stderr}");
    // At rest one faint icon; unfolded, opaque, with the three save buttons
    // (no "Eksport": nothing is configured).
    assert!(stderr.contains("tray rest=1,opacity=0.2,position=fixed,"), "stderr:\n{stderr}");
    assert!(stderr.contains(",saves=3,export=0,open-opacity=1"), "stderr:\n{stderr}");
    for name in ["key.md", "btn.md", "key.html", "btn.html", "key.docx", "btn.docx"] {
        assert!(out_dir.join(format!("manual-test.{name}")).is_file(), "{name} missing");
    }
    // The mermaid diagram became a picture next to the document's image.
    assert!(!stderr.contains("zapisane jako tekst"), "a diagram was left as text; stderr:\n{stderr}");
    for name in ["key.docx", "btn.docx"] {
        let bytes = std::fs::read(out_dir.join(format!("manual-test.{name}"))).unwrap();
        let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let media = archive.file_names().filter(|n| n.starts_with("word/media/")).count();
        assert_eq!(media, 2, "{name}: the image and the diagram");
    }
    let _ = std::fs::remove_dir_all(&out_dir);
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
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "publish smoke failed (exit {:?}); stderr:\n{stderr}", out.status.code());
    assert!(stderr.contains("publish smoke OK"), "stderr:\n{stderr}");
    assert!(stderr.contains(",export=1,"), "the export button is offered; stderr:\n{stderr}");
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

//! Smoke runs on Windows happen on a desktop of their own that is never shown.
//!
//! A hidden window alone is not enough: WebView2 moves the keyboard focus
//! while it starts, which takes the focus from the program the user is
//! working in. So every smoke mode starts a copy of mdread on a separate,
//! never-switched-to desktop (`CreateDesktopW`) and waits for it: nothing
//! the test does can reach the user's screen, keyboard or focus. The copy
//! gets a WebView2 data folder of its own, so it never joins a browser
//! process of an mdread the user has open.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::null;

use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_ALL, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::StationsAndDesktops::{CloseDesktop, CreateDesktopW};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, GetExitCodeProcess, TerminateProcess, WaitForSingleObject,
    PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
};

/// Set in the copy on the hidden desktop, so it does not start another one.
const ON_HIDDEN_DESKTOP: &str = "MDREAD_SMOKE_HIDDEN_DESKTOP";

/// Set only on a machine without a user (CI): run on the current desktop.
/// A Windows CI runner is a service session where WebView2 cannot start on
/// a second desktop ("Invalid window handle"), and there is nobody whose
/// focus a test could take. Never set on a computer someone works on.
const ON_CURRENT_DESKTOP: &str = "MDREAD_SMOKE_ON_CURRENT_DESKTOP";

/// The copy has its own 60 s watchdog; this is the outer limit.
const WAIT_MS: u32 = 120_000;

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

/// In a smoke run: run this mdread again on a hidden desktop and return its
/// exit code. `None` in the copy itself (it is already there).
pub fn run_smoke_on_hidden_desktop() -> Option<i32> {
    if std::env::var_os(ON_HIDDEN_DESKTOP).is_some() {
        return None;
    }
    if std::env::var_os(ON_CURRENT_DESKTOP).is_some() {
        eprintln!("mdread: smoke test on the current desktop ({ON_CURRENT_DESKTOP} is set: a machine without a user)");
        return None;
    }
    let name = format!("mdread-smoke-{}", std::process::id());
    let desktop_name = wide(OsStr::new(&name));
    // SAFETY: plain Win32 calls with valid, NUL-terminated buffers that live
    // until the calls return; every handle is closed below.
    unsafe {
        let desktop = CreateDesktopW(desktop_name.as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        if desktop.is_null() {
            eprintln!(
                "mdread: smoke test refused: could not create a hidden desktop ({}); \
                 a test never runs on the user's desktop",
                std::io::Error::last_os_error()
            );
            return Some(5);
        }

        let data_dir: PathBuf = std::env::temp_dir().join(&name);
        std::env::set_var(ON_HIDDEN_DESKTOP, "1");
        if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
            std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &data_dir);
        }

        let exe = std::env::current_exe().expect("the path of mdread.exe");
        let exe_w = wide(exe.as_os_str());
        // The same command line as this process (CreateProcessW may write
        // into the buffer, so it is a copy).
        let mut cmdline = wide(&std::env::args_os().map(quote_arg).collect::<Vec<_>>().join(OsStr::new(" ")));

        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut desktop_w = desktop_name.clone();
        si.lpDesktop = desktop_w.as_mut_ptr();
        si.dwFlags = STARTF_USESTDHANDLES;
        si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
        si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
        si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();

        let started = CreateProcessW(
            exe_w.as_ptr(),
            cmdline.as_mut_ptr(),
            null(),
            null(),
            1, // inherit the standard handles: the test reads the copy's stderr
            0,
            null(),
            null(),
            &si,
            &mut pi,
        );
        if started == 0 {
            eprintln!(
                "mdread: smoke test failed: could not start mdread on the hidden desktop ({})",
                std::io::Error::last_os_error()
            );
            CloseDesktop(desktop);
            return Some(5);
        }

        let mut code: u32 = 3;
        if WaitForSingleObject(pi.hProcess, WAIT_MS) == WAIT_OBJECT_0 {
            GetExitCodeProcess(pi.hProcess, &mut code);
        } else {
            eprintln!("mdread: smoke test timed out ({} s) on the hidden desktop", WAIT_MS / 1000);
            TerminateProcess(pi.hProcess, 3);
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        CloseDesktop(desktop);
        remove_data_dir(&data_dir);
        Some(code as i32)
    }
}

/// Quote one argument the way the C runtime splits a command line.
fn quote_arg(arg: std::ffi::OsString) -> std::ffi::OsString {
    let s = arg.to_string_lossy();
    if !s.is_empty() && !s.contains([' ', '\t', '"']) {
        return arg;
    }
    let mut out = String::from("\"");
    let mut backslashes = 0;
    for c in s.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(backslashes));
                out.push(c);
                backslashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(backslashes * 2));
    out.push('"');
    out.into()
}

/// The WebView2 helper processes may hold the folder for a moment after the
/// copy exits; a folder that cannot be removed stays in the temp folder.
fn remove_data_dir(dir: &std::path::Path) {
    for _ in 0..20 {
        if !dir.exists() || std::fs::remove_dir_all(dir).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests {
    use super::quote_arg;

    #[test]
    fn arguments_are_quoted_like_the_c_runtime_reads_them() {
        let q = |s: &str| quote_arg(s.into()).to_string_lossy().into_owned();
        assert_eq!(q("plain.md"), "plain.md");
        assert_eq!(q(r"C:\a b\c.md"), r#""C:\a b\c.md""#);
        assert_eq!(q(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(q(r"dir with space\"), r#""dir with space\\""#);
        assert_eq!(q(""), r#""""#);
    }
}

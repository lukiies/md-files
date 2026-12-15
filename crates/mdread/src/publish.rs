//! Publishing the document on screen to a web server: the export settings,
//! the file name and public address rules, and a built-in SFTP client (the
//! protocol today's `scp` uses), so no `scp`/`ssh` program is run.
//!
//! The server is named the way `scp` names it — an alias of the user's
//! `~/.ssh/config` and a folder (`www:/var/www/site/`). The alias's
//! HostName, Port, User and IdentityFile come from that file; the server's
//! key must already be in `~/.ssh/known_hosts` (an unknown or changed key is
//! refused, never accepted silently). Nothing of the key or the settings is
//! ever logged.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use md_core::i18n::pick;
use md_core::t;

/// Where exported pages go and where the world reads them. Empty fields
/// switch the export off.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishSettings {
    /// `<ssh alias>:/folder/`, e.g. `www:/var/www/site/`.
    pub target: String,
    /// The folder's public address, e.g. `https://files.example.com`.
    pub url: String,
}

impl PublishSettings {
    /// Both fields are set: the export button is offered.
    pub fn is_set(&self) -> bool {
        !self.target.is_empty() && !self.url.is_empty()
    }

    /// Check and normalise what the user typed. Both empty: export off.
    pub fn from_input(target: &str, url: &str) -> Result<PublishSettings, String> {
        let (target, url) = (target.trim(), url.trim());
        if target.is_empty() && url.is_empty() {
            return Ok(PublishSettings::default());
        }
        if target.chars().chain(url.chars()).any(char::is_control) {
            return Err(pick("Ustawienia nie mogą zawierać znaków sterujących", "The settings cannot hold control characters").into());
        }
        let parsed = Target::parse(target)?;
        let url = normalize_url(url)?;
        Ok(PublishSettings { target: format!("{}:{}", parsed.alias, parsed.dir), url })
    }
}

/// A parsed `<alias>:/folder` target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub alias: String,
    pub dir: String,
}

impl Target {
    pub fn parse(text: &str) -> Result<Target, String> {
        let fail = || {
            t!(
                "Miejsce docelowe ma postać host:/folder/ (np. www:/var/www/strona/), a jest: {text}",
                "The destination has the form host:/folder/ (e.g. www:/var/www/site/), but it is: {text}"
            )
        };
        let (alias, dir) = text.trim().split_once(':').ok_or_else(fail)?;
        let alias_ok = !alias.is_empty()
            && alias.chars().all(|c| c.is_ascii_alphanumeric() || "._-@".contains(c))
            && !alias.starts_with('-');
        // "C:\folder" is a Windows path, not a server.
        if !alias_ok || alias.len() == 1 || !dir.starts_with('/') || dir.contains('\\') || dir.contains("..") {
            return Err(fail());
        }
        let dir = if dir.ends_with('/') { dir.to_string() } else { format!("{dir}/") };
        Ok(Target { alias: alias.to_string(), dir })
    }

    /// The remote path of `name` in this folder.
    pub fn remote_path(&self, name: &str) -> String {
        format!("{}{name}", self.dir)
    }
}

/// `https://` added when no scheme is given; no trailing slash; only http(s)
/// with a host.
pub fn normalize_url(text: &str) -> Result<String, String> {
    let text = text.trim().trim_end_matches('/');
    let with_scheme =
        if text.contains("://") { text.to_string() } else { format!("https://{text}") };
    let rest = with_scheme
        .strip_prefix("https://")
        .or_else(|| with_scheme.strip_prefix("http://"))
        .ok_or_else(|| t!("Adres publiczny musi zaczynać się od https:// (jest: {text})", "The public address must start with https:// (it is: {text})"))?;
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || host.contains(char::is_whitespace) || rest.contains(['<', '>']) {
        return Err(t!("Adres publiczny jest niepoprawny: {text}", "The public address is not valid: {text}"));
    }
    Ok(with_scheme)
}

/// The name offered for a document: its name with spaces as `-`, `.html`.
pub fn suggested_name(doc: &Path) -> String {
    let stem = doc.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| pick("dokument", "document").into());
    let stem: String = stem.split_whitespace().collect::<Vec<_>>().join("-");
    format!("{stem}.html")
}

/// Check the name the user gave; `.html` is added when it has no HTML
/// extension.
pub fn checked_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(pick("Podaj nazwę pliku", "Enter a file name").into());
    }
    if name.contains(['/', '\\']) || name.starts_with('.') || name.chars().any(char::is_control) {
        return Err(t!(
            "Nazwa nie może zawierać / ani \\ ani zaczynać się kropką: {name}",
            "The name cannot hold / or \\ or start with a dot: {name}"
        ));
    }
    let lower = name.to_lowercase();
    Ok(if lower.ends_with(".html") || lower.ends_with(".htm") { name.to_string() } else { format!("{name}.html") })
}

/// The public address of `name`: the base address and the name, encoded so
/// spaces and Polish letters work in any browser.
pub fn public_url(base: &str, name: &str) -> String {
    let mut encoded = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            encoded.push(b as char);
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    format!("{}/{encoded}", base.trim_end_matches('/'))
}

// ---- ssh_config ------------------------------------------------------------

/// How to reach an alias, as `ssh` would.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub host_name: String,
    pub port: u16,
    pub user: String,
    pub identity_files: Vec<PathBuf>,
}

/// Resolve `alias` through the ssh config text `config` (the user's
/// `~/.ssh/config`), with OpenSSH's defaults: the alias itself as the host,
/// port 22, the local user, and the default key files that exist in
/// `ssh_dir`.
pub fn resolve_host(alias: &str, config: &str, ssh_dir: &Path, local_user: &str) -> Result<Host, String> {
    use ssh2_config::{ParseRule, SshConfig};
    let parsed = SshConfig::default()
        .parse(&mut config.as_bytes(), ParseRule::ALLOW_UNKNOWN_FIELDS)
        .map_err(|e| t!("Nie można odczytać ~/.ssh/config: {e}", "Cannot read ~/.ssh/config: {e}"))?;
    let params = parsed.query(alias);
    let identity_files = match params.identity_file {
        Some(files) if !files.is_empty() => files,
        _ => ["id_ed25519", "id_ecdsa", "id_rsa"].iter().map(|f| ssh_dir.join(f)).filter(|p| p.is_file()).collect(),
    };
    Ok(Host {
        host_name: params.host_name.unwrap_or_else(|| alias.to_string()),
        port: params.port.unwrap_or(22),
        user: params.user.unwrap_or_else(|| local_user.to_string()),
        identity_files,
    })
}

/// The ssh folder: `MDREAD_SSH_DIR` when set (tests use their own server,
/// key and known_hosts), else the user's `~/.ssh`.
pub fn ssh_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("MDREAD_SSH_DIR") {
        return Some(PathBuf::from(dir));
    }
    dirs::home_dir().map(|h| h.join(".ssh"))
}

/// Publish `bytes` as `name` to the configured server: resolve the alias in
/// `<ssh dir>/config`, check the server key in `<ssh dir>/known_hosts`, log
/// in with the alias's key, upload. Blocking (worker thread).
pub fn publish(settings: &PublishSettings, name: &str, bytes: &[u8], overwrite: bool) -> Result<Uploaded, String> {
    let target = Target::parse(&settings.target)?;
    let dir = ssh_dir().ok_or_else(|| pick("Nie znaleziono folderu .ssh", "The .ssh folder was not found").to_string())?;
    let config = std::fs::read_to_string(dir.join("config")).unwrap_or_default();
    let local_user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let host = resolve_host(&target.alias, &config, &dir, &local_user)?;
    let remote = target.remote_path(name);
    upload(&Upload {
        host: &host,
        known_hosts: &dir.join("known_hosts"),
        remote_path: &remote,
        bytes,
        overwrite,
        timeout: Duration::from_secs(60),
    })
}

// ---- SFTP upload ------------------------------------------------------------

/// What an upload did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uploaded {
    /// The file was written.
    Written,
    /// A file of that name is already there and `overwrite` was false:
    /// nothing written; ask the user.
    AlreadyThere,
}

/// Everything one upload needs.
pub struct Upload<'a> {
    pub host: &'a Host,
    pub known_hosts: &'a Path,
    pub remote_path: &'a str,
    pub bytes: &'a [u8],
    pub overwrite: bool,
    pub timeout: Duration,
}

/// Upload a file over SFTP. Blocking: runs its own small async runtime, so
/// call it from a worker thread, never from the window's event loop.
pub fn upload(job: &Upload) -> Result<Uploaded, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| t!("Wysyłka: {e}", "Upload: {e}"))?;
    runtime.block_on(async {
        match tokio::time::timeout(job.timeout, upload_async(job)).await {
            Ok(result) => result,
            Err(_) => Err(t!(
                "Serwer {}:{} nie odpowiedział w ciągu {} s",
                "The server {}:{} did not answer within {} s",
                job.host.host_name,
                job.host.port,
                job.timeout.as_secs()
            )),
        }
    })
}

/// Checks the server's key against known_hosts and remembers why a key was
/// refused (the client library only reports "refused").
struct KnownHostsCheck {
    host: String,
    port: u16,
    known_hosts: PathBuf,
    refusal: Arc<std::sync::Mutex<Option<String>>>,
}

impl russh::client::Handler for KnownHostsCheck {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let russh::keys::PublicKeyOrCertificate::PublicKey { key, .. } = server_key else {
            *self.refusal.lock().unwrap() = Some(pick("serwer przedstawił certyfikat, a nie klucz", "the server presented a certificate, not a key").into());
            return Ok(false);
        };
        let verdict = match russh::keys::check_known_hosts_path(&self.host, self.port, key, &self.known_hosts) {
            Ok(true) => None,
            Ok(false) => Some(t!(
                "klucza serwera {}:{} nie ma w {} — połącz się raz przez ssh, aby go zatwierdzić",
                "the key of the server {}:{} is not in {} — connect once with ssh to accept it",
                self.host,
                self.port,
                self.known_hosts.display()
            )),
            Err(russh::keys::Error::KeyChanged { line }) => Some(t!(
                "klucz serwera {}:{} jest INNY niż zapisany w {} (wiersz {line}) — wysyłka przerwana",
                "the key of the server {}:{} is DIFFERENT from the one in {} (line {line}) — upload stopped",
                self.host,
                self.port,
                self.known_hosts.display()
            )),
            Err(e) => Some(t!("nie można sprawdzić klucza serwera: {e}", "cannot check the server key: {e}")),
        };
        let accepted = verdict.is_none();
        *self.refusal.lock().unwrap() = verdict;
        Ok(accepted)
    }
}

async fn upload_async(job: &Upload<'_>) -> Result<Uploaded, String> {
    use russh_sftp::protocol::OpenFlags;
    use tokio::io::AsyncWriteExt;

    let host = job.host;
    let refusal = Arc::new(std::sync::Mutex::new(None));
    let check = KnownHostsCheck {
        host: host.host_name.clone(),
        port: host.port,
        known_hosts: job.known_hosts.to_path_buf(),
        refusal: refusal.clone(),
    };
    let config = Arc::new(russh::client::Config::default());
    let mut session = match russh::client::connect(config, (host.host_name.as_str(), host.port), check).await {
        Ok(s) => s,
        Err(e) => {
            let why = refusal.lock().unwrap().clone();
            return Err(match why {
                Some(why) => t!("Odmowa połączenia: {why}", "Connection refused: {why}"),
                None => t!("Nie można połączyć się z {}:{}: {e}", "Cannot connect to {}:{}: {e}", host.host_name, host.port),
            });
        }
    };

    // Log in with the first key the server accepts.
    if host.identity_files.is_empty() {
        return Err(pick(
            "Brak klucza SSH (~/.ssh/id_ed25519, id_ecdsa ani id_rsa)",
            "No SSH key (~/.ssh/id_ed25519, id_ecdsa or id_rsa)",
        )
        .into());
    }
    let mut logged_in = false;
    let mut problems = Vec::new();
    for path in &host.identity_files {
        let key = match russh::keys::load_secret_key(path, None) {
            Ok(k) => k,
            Err(e) => {
                problems.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        let hash = session.best_supported_rsa_hash().await.map_err(|e| e.to_string())?.flatten();
        let auth = session
            .authenticate_publickey(&host.user, russh::keys::PrivateKeyWithHashAlg::new(Arc::new(key), hash))
            .await
            .map_err(|e| t!("Logowanie: {e}", "Login: {e}"))?;
        if auth.success() {
            logged_in = true;
            break;
        }
        problems.push(t!("{}: serwer nie przyjął klucza", "{}: the server did not accept the key", path.display()));
    }
    if !logged_in {
        return Err(t!("Logowanie jako {} nie powiodło się ({})", "Login as {} failed ({})", host.user, problems.join("; ")));
    }

    let channel = session.channel_open_session().await.map_err(|e| format!("SFTP: {e}"))?;
    channel.request_subsystem(true, "sftp").await.map_err(|e| format!("SFTP: {e}"))?;
    let sftp = russh_sftp::client::SftpSession::new(channel.into_stream()).await.map_err(|e| format!("SFTP: {e}"))?;

    let exists = sftp.try_exists(job.remote_path).await.map_err(|e| format!("SFTP: {e}"))?;
    if exists && !job.overwrite {
        let _ = sftp.close().await;
        return Ok(Uploaded::AlreadyThere);
    }
    let mut file = sftp
        .open_with_flags(job.remote_path, OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE)
        .await
        .map_err(|e| t!("Nie można zapisać {}: {e}", "Cannot write {}: {e}", job.remote_path))?;
    let interrupted = |e: std::io::Error| t!("Wysyłka przerwana: {e}", "Upload interrupted: {e}");
    file.write_all(job.bytes).await.map_err(interrupted)?;
    file.shutdown().await.map_err(interrupted)?;
    let _ = sftp.close().await;
    let _ = session.disconnect(russh::Disconnect::ByApplication, "", md_core::i18n::lang().code()).await;
    Ok(Uploaded::Written)
}

// The test SSH/SFTP server, shared with the smoke tests. Declared here (not
// inside `mod tests`) so the path only walks through folders that exist —
// Linux and macOS resolve `..` on the file system, Windows by text.
#[cfg(test)]
#[path = "../tests/support/sftp_server.rs"]
mod sftp_server;

#[cfg(test)]
mod tests {
    use super::*;
    use md_core::i18n::{with_lang, Lang};

    #[test]
    fn test_settings_errors_follow_the_language() {
        let pl = with_lang(Lang::Pl, || PublishSettings::from_input("www", "x.com")).unwrap_err();
        assert!(pl.starts_with("Miejsce docelowe ma postać host:/folder/"), "{pl}");
        let en = with_lang(Lang::En, || PublishSettings::from_input("www", "x.com")).unwrap_err();
        assert_eq!(en, "The destination has the form host:/folder/ (e.g. www:/var/www/site/), but it is: www");
        assert_eq!(with_lang(Lang::En, || checked_name(" ")).unwrap_err(), "Enter a file name");
        assert_eq!(with_lang(Lang::Pl, || checked_name(" ")).unwrap_err(), "Podaj nazwę pliku");
    }

    #[test]
    fn test_settings_from_input() {
        let s = PublishSettings::from_input(" www:/var/www/site ", "files.example.com/").unwrap();
        assert_eq!(s.target, "www:/var/www/site/");
        assert_eq!(s.url, "https://files.example.com");
        assert!(s.is_set());
        assert_eq!(PublishSettings::from_input("", "").unwrap(), PublishSettings::default());
        assert!(PublishSettings::from_input("www", "x.com").is_err(), "no folder");
        assert!(PublishSettings::from_input("C:\\dir", "x.com").is_err(), "a Windows path");
        assert!(PublishSettings::from_input("www:var/www", "x.com").is_err(), "relative folder");
        assert!(PublishSettings::from_input("www:/var/../etc", "x.com").is_err());
        assert!(PublishSettings::from_input("www:/var/www/", "ftp://x.com").is_err());
        assert!(PublishSettings::from_input("www:/var/www/", "https://x.com/<nazwa pliku>").is_err());
        assert_eq!(PublishSettings::from_input("me@host-1:/srv/", "http://x.com").unwrap().url, "http://x.com");
    }

    #[test]
    fn test_names_and_addresses() {
        // A path built for the running system (a backslash is a plain
        // character of a file name on Linux and macOS).
        assert_eq!(suggested_name(&Path::new("docs").join("Mapa NP i DP.md")), "Mapa-NP-i-DP.html");
        assert_eq!(checked_name(" raport ").unwrap(), "raport.html");
        assert_eq!(checked_name("raport.HTML").unwrap(), "raport.HTML");
        assert!(checked_name("").is_err());
        assert!(checked_name("../x.html").is_err());
        assert!(checked_name("a/b.html").is_err());
        assert!(checked_name(".hidden").is_err());
        assert_eq!(public_url("https://x.com/", "Mapa NP ż.html"), "https://x.com/Mapa%20NP%20%C5%BC.html");
        let t = Target::parse("www:/var/www/site").unwrap();
        assert_eq!(t.remote_path("a.html"), "/var/www/site/a.html");
    }

    #[test]
    fn test_resolve_host_from_ssh_config() {
        let dir = std::env::temp_dir().join(format!("mdread_ssh_cfg_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("id_rsa"), "key").unwrap();
        let config = "Host *\n    ServerAliveInterval 30\n    HostkeyAlgorithms +ssh-rsa\n\
                      Host www\n    User web\n    HostName 192.0.2.10\n    Port 2222\n\
                      Host other\n    HostName other.example\n";
        let h = resolve_host("www", config, &dir, "me").unwrap();
        assert_eq!((h.host_name.as_str(), h.port, h.user.as_str()), ("192.0.2.10", 2222, "web"));
        assert_eq!(h.identity_files, vec![dir.join("id_rsa")], "the default key that exists");
        let h = resolve_host("unknown", config, &dir, "me").unwrap();
        assert_eq!((h.host_name.as_str(), h.port, h.user.as_str()), ("unknown", 22, "me"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---- uploads against an SSH/SFTP server inside the test ---------------

    use super::sftp_server;

    struct Fixture {
        dir: PathBuf,
        host: Host,
        known_hosts: PathBuf,
        files: sftp_server::Files,
        _server: sftp_server::TestServer,
    }

    fn fixture(name: &str, trust_server: bool) -> Fixture {
        let dir = std::env::temp_dir().join(format!("mdread_sftp_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (private, public) = sftp_server::client_key();
        let key_path = dir.join("id_ed25519");
        std::fs::write(&key_path, private).unwrap();
        let server = sftp_server::TestServer::start(public);
        let known_hosts = dir.join("known_hosts");
        std::fs::write(&known_hosts, if trust_server { server.known_hosts_line() } else { String::new() }).unwrap();
        let host =
            Host { host_name: "127.0.0.1".into(), port: server.port, user: "tester".into(), identity_files: vec![key_path] };
        Fixture { dir, host, known_hosts, files: server.files.clone(), _server: server }
    }

    fn job<'a>(f: &'a Fixture, path: &'a str, bytes: &'a [u8], overwrite: bool) -> Upload<'a> {
        Upload {
            host: &f.host,
            known_hosts: &f.known_hosts,
            remote_path: path,
            bytes,
            overwrite,
            timeout: Duration::from_secs(20),
        }
    }

    #[test]
    fn test_upload_writes_then_asks_before_overwriting() {
        let f = fixture("write", true);
        assert_eq!(upload(&job(&f, "/srv/a.html", b"<html>1</html>", false)).unwrap(), Uploaded::Written);
        assert_eq!(f.files.lock().unwrap()["/srv/a.html"], b"<html>1</html>");
        // A file of that name is there: nothing written without consent.
        assert_eq!(upload(&job(&f, "/srv/a.html", b"<html>2</html>", false)).unwrap(), Uploaded::AlreadyThere);
        assert_eq!(f.files.lock().unwrap()["/srv/a.html"], b"<html>1</html>");
        assert_eq!(upload(&job(&f, "/srv/a.html", b"<html>2</html>", true)).unwrap(), Uploaded::Written);
        assert_eq!(f.files.lock().unwrap()["/srv/a.html"], b"<html>2</html>");
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn test_upload_refuses_an_unknown_server_key() {
        let f = fixture("unknown", false);
        let err = with_lang(Lang::Pl, || upload(&job(&f, "/srv/a.html", b"x", true))).unwrap_err();
        assert!(err.contains("Odmowa połączenia") && err.contains("known_hosts"), "{err}");
        let err = with_lang(Lang::En, || upload(&job(&f, "/srv/a.html", b"x", true))).unwrap_err();
        assert!(err.starts_with("Connection refused: the key of the server") && err.contains("known_hosts"), "{err}");
        assert!(f.files.lock().unwrap().is_empty(), "nothing sent to an untrusted server");
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn test_upload_refuses_a_changed_server_key() {
        let f = fixture("changed", true);
        let other = russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519).unwrap();
        std::fs::write(
            &f.known_hosts,
            format!("[127.0.0.1]:{} {}\n", f.host.port, other.public_key().to_openssh().unwrap()),
        )
        .unwrap();
        let err = with_lang(Lang::Pl, || upload(&job(&f, "/srv/a.html", b"x", true))).unwrap_err();
        assert!(err.contains("INNY"), "{err}");
        assert!(f.files.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn test_upload_reports_a_key_the_server_refuses() {
        let f = fixture("badkey", true);
        let stranger = russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519).unwrap();
        std::fs::write(&f.host.identity_files[0], stranger.to_openssh(russh::keys::ssh_key::LineEnding::LF).unwrap().as_bytes())
            .unwrap();
        let err = with_lang(Lang::Pl, || upload(&job(&f, "/srv/a.html", b"x", true))).unwrap_err();
        assert!(err.contains("Logowanie jako tester nie powiodło się"), "{err}");
        let _ = std::fs::remove_dir_all(&f.dir);
    }
}

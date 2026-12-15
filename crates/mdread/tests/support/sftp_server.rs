//! An SSH/SFTP server for tests: in-process, on a free local port, files in
//! memory, one accepted client key. Shared by mdread's unit tests (the
//! publish module) and its real-binary smoke test, so no test ever talks to
//! a real server.

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use russh::server::{Auth, ChannelOpenHandle, Msg, Session, VerifiedPublicKey};
use russh::{Channel, ChannelId};
use russh_sftp::protocol::{Attrs, FileAttributes, Handle, OpenFlags, SftpHandle, Status, StatusCode, Version};

/// The files the test server holds, by path.
pub type Files = Arc<Mutex<HashMap<String, Vec<u8>>>>;

/// A running test server.
pub struct TestServer {
    pub port: u16,
    pub files: Files,
    /// The server's host key (to write a known_hosts line).
    pub host_key: russh::keys::PublicKey,
    /// Keeps the server alive.
    pub runtime: tokio::runtime::Runtime,
}

impl TestServer {
    /// Start a server that accepts only `client_key`.
    pub fn start(client_key: russh::keys::PublicKey) -> TestServer {
        let host_key = russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519).unwrap();
        let host_public = host_key.public_key().clone();
        let config = Arc::new(russh::server::Config { keys: vec![host_key], ..Default::default() });
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        let listener = runtime.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
        let port = listener.local_addr().unwrap().port();
        let files: Files = Default::default();
        let served = files.clone();
        runtime.spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let handler = Ssh { files: served.clone(), allowed: client_key.clone(), channels: HashMap::new() };
                let config = config.clone();
                tokio::spawn(async move {
                    if let Ok(session) = russh::server::run_stream(config, socket, handler).await {
                        let _ = session.await;
                    }
                });
            }
        });
        TestServer { port, files, host_key: host_public, runtime }
    }

    /// The known_hosts line that trusts this server.
    pub fn known_hosts_line(&self) -> String {
        format!("[127.0.0.1]:{} {}\n", self.port, self.host_key.to_openssh().unwrap())
    }
}

/// A fresh client key pair: the private key in OpenSSH format, and its
/// public half.
pub fn client_key() -> (String, russh::keys::PublicKey) {
    let key = russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519).unwrap();
    let private = key.to_openssh(russh::keys::ssh_key::LineEnding::LF).unwrap().to_string();
    (private, key.public_key().clone())
}

struct Ssh {
    files: Files,
    allowed: russh::keys::PublicKey,
    channels: HashMap<ChannelId, Channel<Msg>>,
}

impl russh::server::Handler for Ssh {
    type Error = russh::Error;

    async fn auth_publickey(&mut self, _user: &str, key: VerifiedPublicKey<'_>) -> Result<Auth, Self::Error> {
        Ok(if *key.public_key == self.allowed { Auth::Accept } else { Auth::reject() })
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.channels.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn subsystem_request(&mut self, id: ChannelId, name: &str, session: &mut Session) -> Result<(), Self::Error> {
        match (name, self.channels.remove(&id)) {
            ("sftp", Some(channel)) => {
                session.channel_success(id)?;
                russh_sftp::server::run(channel.into_stream(), Sftp { files: self.files.clone() }).await;
            }
            _ => session.channel_failure(id)?,
        }
        Ok(())
    }
}

struct Sftp {
    files: Files,
}

fn key(handle: &SftpHandle) -> String {
    String::from_utf8_lossy(handle.as_bytes()).into_owned()
}

fn ok(id: u32) -> Status {
    Status { id, status_code: StatusCode::Ok, error_message: "Ok".into(), language_tag: "en".into() }
}

impl russh_sftp::server::Handler for Sftp {
    type Error = StatusCode;

    fn unimplemented(&self) -> Self::Error {
        StatusCode::OpUnsupported
    }

    async fn init(&mut self, _version: u32, _extensions: HashMap<String, String>) -> Result<Version, Self::Error> {
        Ok(Version::new())
    }

    async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, Self::Error> {
        match self.files.lock().unwrap().get(&path) {
            Some(_) => Ok(Attrs { id, attrs: FileAttributes::default() }),
            None => Err(StatusCode::NoSuchFile),
        }
    }

    async fn lstat(&mut self, id: u32, path: String) -> Result<Attrs, Self::Error> {
        self.stat(id, path).await
    }

    async fn open(
        &mut self,
        id: u32,
        filename: String,
        pflags: OpenFlags,
        _attrs: FileAttributes,
    ) -> Result<Handle, Self::Error> {
        if pflags.contains(OpenFlags::TRUNCATE) {
            self.files.lock().unwrap().insert(filename.clone(), Vec::new());
        }
        Ok(Handle { id, handle: filename.into() })
    }

    async fn write(&mut self, id: u32, handle: SftpHandle, offset: u64, data: Vec<u8>) -> Result<Status, Self::Error> {
        let mut files = self.files.lock().unwrap();
        let file = files.entry(key(&handle)).or_default();
        let end = offset as usize + data.len();
        if file.len() < end {
            file.resize(end, 0);
        }
        file[offset as usize..end].copy_from_slice(&data);
        Ok(ok(id))
    }

    async fn close(&mut self, id: u32, _handle: SftpHandle) -> Result<Status, Self::Error> {
        Ok(ok(id))
    }
}

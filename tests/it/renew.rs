//! The button that updates, with the real program and a site of releases of our own. The newer version is a script that
//! starts the same program under another number.
#![cfg(target_os = "linux")]

use std::path::Path;
use std::time::{Duration, Instant};

use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
use axum::extract::Path as Asked;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use axum::routing::get;
use base64::prelude::{BASE64_STANDARD, Engine as _};
use reqwest::Method as M;
use serde_json::{Value, json};
use sha2::{Digest, Sha256, Sha512};

use crate::start::{Running, free_port, started};

const NEW: &str = "99.0.0";

fn line(pieces: &[&[u8]]) -> Vec<u8> {
    pieces.iter().flat_map(|p| [&(p.len() as u32).to_be_bytes()[..], p].concat()).collect()
}

/// What `ssh-keygen -Y sign -n file` writes, and the line with the key that `release-signers` holds.
fn sign(pair: &Ed25519KeyPair, text: &[u8]) -> (String, String) {
    let key = line(&[b"ssh-ed25519", pair.public_key().as_ref()]);
    let said = [b"SSHSIG".to_vec(), line(&[b"file", b"", b"sha512", &Sha512::digest(text)])].concat();
    let made = line(&[b"ssh-ed25519", pair.sign(&said).as_ref()]);
    let seal = [b"SSHSIG\0\0\0\x01".to_vec(), line(&[&key, b"file", b"", b"sha512", &made])].concat();
    let seal =
        format!("-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n", BASE64_STANDARD.encode(seal));
    (seal, format!("wavepost namespaces=\"file\" ssh-ed25519 {}", BASE64_STANDARD.encode(key)))
}

/// A site with one release, whose program is this script. Returns its address and the key it is signed with.
async fn site(script: &str) -> (String, String) {
    let kind = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => "armv7",
    };
    let name = format!("wavepost-{NEW}-linux-{kind}");
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
    let mut about = tar::Header::new_gnu();
    about.set_size(script.len() as u64);
    about.set_mode(0o755);
    archive.append_data(&mut about, format!("{name}/wavepost"), script.as_bytes()).unwrap();
    let archive = archive.into_inner().unwrap().finish().unwrap();
    let sum = |of: &[u8]| hex::encode(Sha256::digest(of));
    let sums = format!("{}  {name}.tar.gz\n{}  {name}/wavepost\n", sum(&archive), sum(script.as_bytes()));
    let pair = Ed25519KeyPair::generate().unwrap();
    let (seal, signers) = sign(&pair, sums.as_bytes());
    let give = move |Asked(file): Asked<String>| async move {
        match file.as_str() {
            "SHA256SUMS" => sums.clone().into_response(),
            "SHA256SUMS.sig" => seal.clone().into_response(),
            file if *file == format!("{name}.tar.gz") => archive.clone().into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        }
    };
    let app = axum::Router::new()
        .route("/one/releases/latest", get(async || Redirect::to(&format!("/one/releases/tag/v{NEW}"))))
        .route(&format!("/one/releases/download/v{NEW}/{{file}}"), get(give));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}/one/releases/latest", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    (at, signers)
}

struct Server {
    data: tempfile::TempDir,
    port: String,
    settings: Vec<(&'static str, String)>,
    child: Running,
}

impl Server {
    async fn new(script: &str, signers: Option<&str>) -> Self {
        let (at, ours) = site(script).await;
        let (data, port) = (tempfile::tempdir().unwrap(), free_port());
        let settings =
            vec![("PORT", port.clone()), ("TRY_RELEASES", at), ("TRY_SIGNERS", signers.map_or(ours, str::to_owned))];
        let child = Self::begin(data.path(), &settings);
        let mut server = Self { data, port, settings, child };
        assert_eq!(server.ask(M::POST, "/devices", json!({ "id": "shop" })).await.unwrap().0, 201);
        server
    }

    fn begin(data: &Path, settings: &[(&str, String)]) -> Running {
        let settings: Vec<_> = settings.iter().map(|(name, value)| (*name, value.as_str())).collect();
        started(data, &settings).0
    }

    async fn ask(&mut self, method: M, path: &str, body: Value) -> Option<(u16, Value)> {
        let key = std::fs::read_to_string(self.data.path().join("api-key")).unwrap();
        let to = format!("http://127.0.0.1:{}/v1{path}", self.port);
        let answer =
            reqwest::Client::new().request(method, to).bearer_auth(key.trim()).json(&body).send().await.ok()?;
        Some((answer.status().as_u16(), answer.json().await.unwrap_or_default()))
    }

    async fn until_it_is(&mut self, version: &str) -> Value {
        let from = Instant::now();
        loop {
            if let Some((200, info)) = self.ask(M::GET, "/server", Value::Null).await
                && info["version"] == version
            {
                return info;
            }
            assert!(from.elapsed() < Duration::from_secs(30), "WavePost {version} does not run");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

const NOW: &str = env!("CARGO_PKG_VERSION");

#[tokio::test]
async fn the_button_installs_a_new_version_and_everything_goes_on() {
    let script = format!("#!/bin/sh\nTRY_VERSION={NEW} exec {} \"$@\"\n", env!("CARGO_BIN_EXE_wavepost"));
    let mut server = Server::new(&script, None).await;
    let process = server.child.0.id();
    let key = std::fs::read_to_string(server.data.path().join("api-key")).unwrap();
    crate::browser::look_at(&format!("http://127.0.0.1:{}", server.port), key.trim(), "flows", "update").await;
    // Without a browser nobody pressed it.
    if server.ask(M::GET, "/server", Value::Null).await.unwrap().1["version"] == NOW {
        let (status, done) = server.ask(M::POST, "/server/update", json!({})).await.unwrap();
        assert_eq!((status, &done["version"]), (200, &json!(NEW)), "{done}");
    }
    let info = server.until_it_is(NEW).await;
    assert_eq!((&info["update"], &info["update_failed"]), (&Value::Null, &Value::Null));
    assert_eq!(server.child.0.id(), process, "the same process, so Docker and systemd see no end");
    assert_eq!(server.ask(M::GET, "/devices/shop", Value::Null).await.unwrap().0, 200, "the numbers are still there");
    assert_eq!(server.ask(M::POST, "/server/update", json!({})).await.unwrap().1["error"]["code"], "UPDATE_NONE");
    // Docker starts the program of the image, and that one hands over again.
    drop(std::mem::replace(&mut server.child, Running(std::process::Command::new("true").spawn().unwrap())));
    server.child = Server::begin(server.data.path(), &server.settings);
    server.until_it_is(NEW).await;
    // Somebody writes into the data folder. What was not signed does not run.
    drop(std::mem::replace(&mut server.child, Running(std::process::Command::new("true").spawn().unwrap())));
    let program = server.data.path().join(format!("program/{NEW}/wavepost"));
    std::fs::write(&program, format!("{script}# more\n")).unwrap();
    server.child = Server::begin(server.data.path(), &server.settings);
    server.until_it_is(NOW).await;
}

#[tokio::test]
async fn a_new_version_that_does_not_start_is_left_and_the_one_before_goes_on() {
    let mut server = Server::new("#!/bin/sh\n[ \"$1\" = check ] || exit 7\n", None).await;
    assert_eq!(server.ask(M::POST, "/server/update", json!({})).await.unwrap().0, 200);
    let ended = server.child.0.wait().unwrap();
    assert_eq!(ended.code(), Some(7), "the new one took its place and ended");
    // This is what Docker and systemd do then.
    server.child = Server::begin(server.data.path(), &server.settings);
    let info = server.until_it_is(NOW).await;
    assert_eq!(info["update_failed"]["version"], NEW);
    assert_eq!(server.ask(M::GET, "/devices/shop", Value::Null).await.unwrap().0, 200);
    let health = server.ask(M::GET, "/server/health", Value::Null).await.unwrap().1;
    assert!(health.to_string().contains("did not start here"), "{health}");
}

#[tokio::test]
async fn a_new_version_that_cannot_read_the_data_or_is_not_ours_changes_nothing() {
    let (_, other) = sign(&Ed25519KeyPair::generate().unwrap(), b"");
    for (script, signers, why) in [
        ("#!/bin/sh\necho 'there is no such table' >&2\nexit 1\n", None, "there is no such table"),
        ("#!/bin/sh\n", Some(other.as_str()), "not signed by us"),
    ] {
        let mut server = Server::new(script, signers).await;
        let (status, said) = server.ask(M::POST, "/server/update", json!({})).await.unwrap();
        assert_eq!((status, &said["error"]["code"]), (502, &json!("UPDATE_FAILED")), "{said}");
        let text = said["error"]["message"].as_str().unwrap();
        assert!(text.contains(why) && text.contains("nothing was changed"), "{text}");
        assert_eq!(server.until_it_is(NOW).await["update_failed"], Value::Null);
        assert!(!server.data.path().join(format!("program/{NEW}")).exists());
    }
}

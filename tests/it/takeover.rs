//! Two servers and one bucket: the real program, stopped, killed and cut off.
#![cfg(unix)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::engine::linked::Linked;

use crate::start::{Running, free_port};

/// Long enough for a busy machine, short enough for a test.
const LEASE: Duration = Duration::from_millis(3000);

/// A bucket that keeps conditions, unless it is told to ignore them.
#[derive(Default)]
pub struct Bucket {
    files: Mutex<HashMap<String, Vec<u8>>>,
    copies: Mutex<usize>,
    down: AtomicBool,
    simple: AtomicBool,
    refuse_copy: AtomicBool,
    /// It takes small files and no parts of a database any more.
    pub full: AtomicBool,
    stop_at_part: AtomicUsize,
}

fn tag(bytes: &[u8]) -> String {
    format!("\"{}\"", hex::encode(<sha2::Sha256 as sha2::Digest>::digest(bytes)))
}

async fn serve(
    State(here): State<Arc<Bucket>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, [(&'static str, String); 1], Vec<u8>) {
    let say = |status, tag, bytes| (status, [("etag", tag)], bytes);
    if here.down.load(Ordering::Relaxed) {
        return say(StatusCode::SERVICE_UNAVAILABLE, String::new(), b"<Code>SlowDown</Code>".into());
    }
    let Some(name) = uri.path().strip_prefix("/files/").map(str::to_owned) else {
        eprintln!("the bucket was asked for {method} {uri}");
        return say(StatusCode::NOT_FOUND, String::new(), vec![]);
    };
    if method == Method::PUT && name == "takeover/copy" && here.refuse_copy.load(Ordering::Relaxed) {
        return say(StatusCode::FORBIDDEN, String::new(), b"<Code>QuotaExceeded</Code>".into());
    }
    if method == Method::PUT && name.contains("/parts/") {
        if here.stop_at_part.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)) == Ok(1) {
            here.full.store(true, Ordering::Relaxed);
        }
        if here.full.load(Ordering::Relaxed) {
            return say(StatusCode::FORBIDDEN, String::new(), b"<Code>QuotaExceeded</Code>".into());
        }
    }
    let mut files = here.files.lock();
    let now = files.get(&name).map(|f| tag(f));
    match method {
        Method::PUT => {
            let of = |name: &str| headers.get(name).map(|v| v.to_str().unwrap().to_owned());
            let holds =
                of("if-none-match").is_none_or(|_| now.is_none()) && of("if-match").is_none_or(|t| Some(t) == now);
            if !holds && !here.simple.load(Ordering::Relaxed) {
                return say(StatusCode::PRECONDITION_FAILED, String::new(), vec![]);
            }
            *here.copies.lock() += usize::from(name == "takeover/copy");
            let tag = tag(&body);
            files.insert(name, body.into());
            say(StatusCode::OK, tag, vec![])
        }
        Method::DELETE => {
            files.remove(&name);
            say(StatusCode::NO_CONTENT, String::new(), vec![])
        }
        _ => match now {
            None => say(StatusCode::NOT_FOUND, String::new(), vec![]),
            Some(tag) => say(StatusCode::OK, tag, files[&name].clone()),
        },
    }
}

pub async fn bucket() -> (Arc<Bucket>, String) {
    let here = Arc::new(Bucket::default());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", socket.local_addr().unwrap());
    let app = Router::new().fallback(serve).with_state(here.clone());
    tokio::spawn(async { axum::serve(socket, app).await });
    (here, at)
}

struct Machine {
    data: PathBuf,
    port: String,
    program: Running,
}

fn start(data: &Path, bucket: &str, change: &[(&str, &str)]) -> Machine {
    std::fs::create_dir_all(data).unwrap();
    let (port, log) = (free_port(), std::fs::File::create(data.join(".log")).unwrap());
    let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
    program.env_clear().env("PATH", std::env::var_os("PATH").unwrap_or_default());
    program.env("WAVEPOST_DATA", data).env("PORT", &port).env("TRY_LEASE", LEASE.as_millis().to_string());
    program.env("WAVEPOST_STANDBY", "yes").env("WAVEPOST_BACKUP_PASSWORD", "a long enough password");
    program.env("WAVEPOST_S3_BUCKET", "files").env("WAVEPOST_S3_ENDPOINT", bucket);
    program.env("WAVEPOST_S3_KEY_ID", "me").env("WAVEPOST_S3_SECRET", "quiet").envs(change.iter().copied());
    program.arg("--demo").stderr(log.try_clone().unwrap()).stdout(log);
    Machine { data: data.to_owned(), port, program: Running(program.spawn().unwrap()) }
}

impl Machine {
    fn log(&self) -> String {
        std::fs::read_to_string(self.data.join(".log")).unwrap()
    }

    fn is_ready(&self) -> bool {
        self.log().contains("/dashboard/")
    }

    fn is_open(&self) -> bool {
        std::net::TcpStream::connect(format!("127.0.0.1:{}", self.port)).is_ok()
    }

    async fn says(&self, text: &str) {
        let from = Instant::now();
        while !self.log().contains(text) {
            assert!(from.elapsed() < Duration::from_secs(60), "never said {text:?}: {}", self.log());
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    async fn ask(&self, method: Method, path: &str, body: Value) -> Value {
        let key = std::fs::read_to_string(self.data.join("api-key")).unwrap();
        let to = format!("http://127.0.0.1:{}/v1{path}", self.port);
        let answer =
            reqwest::Client::new().request(method, to).bearer_auth(key.trim()).json(&body).send().await.unwrap();
        let (status, text) = (answer.status(), answer.text().await.unwrap());
        assert!(status.is_success(), "{path}: {status} {text}");
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    }

    async fn is_linked(&self, id: &str) {
        let from = Instant::now();
        while self.ask(Method::GET, &format!("/devices/{id}"), Value::Null).await["state"] != "logged_in" {
            assert!(from.elapsed() < Duration::from_secs(30), "{id} is not linked");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn link(&self, id: &str) {
        self.ask(Method::POST, "/devices", json!({ "id": id })).await;
        self.ask(Method::GET, &format!("/devices/{id}/qr"), Value::Null).await;
        self.is_linked(id).await;
    }

    fn stop(&mut self) {
        let id = rustix::process::Pid::from_child(&self.program.0);
        rustix::process::kill_process(id, rustix::process::Signal::TERM).unwrap();
        assert!(self.program.0.wait().unwrap().success(), "{}", self.log());
    }

    fn replaced(&self) -> Vec<PathBuf> {
        let all = std::fs::read_dir(&self.data).unwrap().map(|e| e.unwrap());
        all.filter(|e| e.file_name().to_string_lossy().starts_with("replaced-")).map(|e| e.path()).collect()
    }
}

/// Two more copies, so the last one was begun after this moment. A server where nothing happens copies nothing.
async fn copied(bucket: &Bucket, from: &Machine) {
    for text in ["one", "two"] {
        let (before, since) = (*bucket.copies.lock(), Instant::now());
        let template = json!({ "content": { "type": "text", "text": text } });
        from.ask(Method::PUT, "/templates/note", template).await;
        while *bucket.copies.lock() == before {
            assert!(since.elapsed() < Duration::from_secs(30), "nothing was copied: {}", from.log());
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_crash_the_other_one_goes_on_with_the_same_numbers() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let first = dir.path().join("a");
    std::fs::create_dir_all(&first).unwrap();
    // The pretend WhatsApp has no keys, so the file for them is made here.
    drop(Linked::open(&first.join("sessions.db")).await.unwrap());
    let mut a = start(&first, &at, &[]);
    a.says("/dashboard/").await;
    let b = start(&dir.path().join("b"), &at, &[]);
    b.says("This one waits").await;
    a.link("shop").await;
    let base64 = base64::Engine::encode(&base64::prelude::BASE64_STANDARD, "a price list");
    let file = a.ask(Method::POST, "/media", json!({ "file": { "base64": base64 } })).await["id"].clone();
    let file = file.as_str().unwrap();
    let sent = json!({ "to": "6281200000031", "text": "the price is five" });
    a.ask(Method::POST, "/devices/shop/messages/text", sent).await;
    copied(&bucket, &a).await;
    copied(&bucket, &a).await;
    assert!(bucket.files.lock().contains_key(file), "the file of a message is in the bucket already");
    assert!(!b.is_open() && !b.is_ready(), "one that waits has no port");
    a.program.0.kill().unwrap();
    a.program.0.wait().unwrap();

    b.says("This server took over: 1 numbers").await;
    b.says("/dashboard/").await;
    assert!(b.log().contains("The last copy may be missing recent messages"));
    // Nobody asks for a code here.
    b.is_linked("shop").await;
    let key = |m: &Machine| std::fs::read_to_string(m.data.join("api-key")).unwrap();
    assert_eq!(key(&a), key(&b), "programs go on with the key they have");
    let db = rusqlite::Connection::open(b.data.join("wavepost.db")).unwrap();
    let known: i64 =
        db.query_row("SELECT count(*) FROM messages WHERE body = 'the price is five'", [], |r| r.get(0)).unwrap();
    assert_eq!(known, 1);
    assert!(b.data.join("sessions.db").is_file(), "the keys came along");
    assert_eq!(b.ask(Method::GET, &format!("/media/{file}"), Value::Null).await, "a price list");

    for (name, bytes) in bucket.files.lock().iter().filter(|(name, _)| name.starts_with("takeover/")) {
        if name == "takeover/lease.json" {
            let lease: Value = serde_json::from_slice(bytes).unwrap();
            let names: Vec<&String> = lease.as_object().unwrap().keys().collect();
            assert_eq!(names.len(), 5, "only who has it and until when: {names:?}");
        } else {
            assert!(bytes.starts_with(b"age-encryption.org/"), "{name} is not sealed");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn two_at_once_take_turns() {
    let (dir, (_bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let both = ["a", "b"].map(|name| start(&dir.path().join(name), &at, &[]));
    let from = Instant::now();
    while !both.iter().any(Machine::is_ready) {
        assert!(from.elapsed() < Duration::from_secs(60), "{}", both[0].log());
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(LEASE * 2).await;
    let [mut one, mut two] = both;
    if two.is_ready() {
        std::mem::swap(&mut one, &mut two);
    }
    assert!(one.is_ready() && !two.is_ready() && !two.is_open(), "{}", two.log());
    one.link("early").await;
    one.stop();
    two.says("/dashboard/").await;
    assert!(!two.log().contains("on their way out"), "nothing is unknown after an orderly end");
    assert!(!two.log().contains("The last copy may be missing recent messages"));
    two.is_linked("early").await;
    two.link("late").await;

    // The first one comes back with a folder that is older now.
    let back = start(&one.data, &at, &[]);
    back.says("This one waits").await;
    two.stop();
    back.says("/dashboard/").await;
    back.is_linked("late").await;
    let aside = back.replaced();
    assert!(aside.len() == 1 && aside[0].join("wavepost.db").is_file(), "the old folder is kept: {aside:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn without_the_bucket_it_stops_before_its_time_ends() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let a = start(&dir.path().join("a"), &at, &[]);
    a.says("/dashboard/").await;
    bucket.down.store(true, Ordering::Relaxed);
    let from = Instant::now();
    while a.is_open() {
        assert!(from.elapsed() < LEASE, "it still runs when another one may start");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    a.says("so this one waits").await;
    assert!(!a.is_open());
    bucket.down.store(false, Ordering::Relaxed);
    let from = Instant::now();
    while a.log().matches("is ready on").count() < 2 {
        assert!(from.elapsed() < Duration::from_secs(60), "{}", a.log());
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(a.replaced().is_empty(), "its own folder is the newest");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_older_copy_never_replaces_a_newer_folder() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let mut a = start(&dir.path().join("a"), &at, &[]);
    a.says("/dashboard/").await;
    let from = Instant::now();
    while !bucket.files.lock().keys().any(|name| name.starts_with("takeover/parts/")) {
        assert!(from.elapsed() < Duration::from_secs(60), "nothing was copied");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let older = bucket.files.lock().clone();
    a.link("shop").await;
    a.stop();
    *bucket.files.lock() = older;
    let mut a = start(&a.data, &at, &[]);
    a.says("/dashboard/").await;
    a.is_linked("shop").await;
    assert!(a.replaced().is_empty());
    a.stop();

    // A folder that never took part, with numbers of its own: nobody can say which of the two is meant.
    std::fs::remove_file(a.data.join("takeover.json")).unwrap();
    let mut a = start(&a.data, &at, &[]);
    assert!(!a.program.0.wait().unwrap().success());
    assert!(a.log().contains("has numbers of its own"), "{}", a.log());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_download_does_not_make_an_old_copy_newer_than_the_original_folder() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let mut a = start(&dir.path().join("a"), &at, &[]);
    a.says("/dashboard/").await;
    copied(&bucket, &a).await;
    bucket.full.store(true, Ordering::Relaxed);
    a.link("latest").await;
    a.says("the copy in the bucket is not up to date").await;
    a.program.0.kill().unwrap();
    a.program.0.wait().unwrap();

    // The next machine has the lease but cannot download the databases.
    let before = *bucket.copies.lock();
    let parts: Vec<_> = bucket.files.lock().extract_if(|name, _| name.starts_with("takeover/parts/")).collect();
    assert!(!parts.is_empty());
    let mut b = start(&dir.path().join("b"), &at, &[]);
    b.says("the copy in the bucket cannot be used").await;
    assert!(!b.program.0.wait().unwrap().success());
    assert_eq!(*bucket.copies.lock(), before);

    bucket.files.lock().extend(parts);
    bucket.full.store(false, Ordering::Relaxed);

    // A successful download is not a handoff if the standby cannot install it.
    std::fs::create_dir(b.data.join("takeover.json.new")).unwrap();
    let mut b = start(&b.data, &at, &[]);
    assert!(!b.program.0.wait().unwrap().success());
    assert!(!b.is_ready());
    let copies = *bucket.copies.lock();

    let mut a = start(&a.data, &at, &[]);
    a.says("/dashboard/").await;
    let devices = a.ask(Method::GET, "/devices", Value::Null).await;
    eprintln!(
        "Published copies before: {before}, after: {copies}, devices on original server: {}",
        devices.as_array().unwrap().len()
    );
    assert_eq!(devices.as_array().unwrap().len(), 1);
    assert_eq!(copies, before);
    a.is_linked("latest").await;
    assert!(a.replaced().is_empty());
    a.stop();
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unpublished_installation_checks_for_a_later_copy_from_the_same_server() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let mut a = start(&dir.path().join("a"), &at, &[]);
    a.says("/dashboard/").await;
    copied(&bucket, &a).await;
    let early = bucket.files.lock().clone();
    a.link("latest").await;
    a.stop();
    let later = bucket.files.lock().clone();

    // The standby has installed the earlier copy, but its own publication never gets through.
    *bucket.files.lock() = early;
    bucket.refuse_copy.store(true, Ordering::Relaxed);
    let mut b = start(&dir.path().join("b"), &at, &[]);
    assert!(!b.program.0.wait().unwrap().success());
    assert!(!b.is_ready() && b.data.join("wavepost.db").is_file());

    // The first server's last upload now appears. Both copies were made under the same lease.
    bucket.files.lock().extend(later.into_iter().filter(|(name, _)| name != "takeover/lease.json"));
    bucket.refuse_copy.store(false, Ordering::Relaxed);
    let mut b = start(&b.data, &at, &[]);
    b.says("/dashboard/").await;
    b.is_linked("latest").await;
    b.stop();
}

#[tokio::test(flavor = "multi_thread")]
async fn one_that_was_killed_before_its_first_copy_is_no_obstacle() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    // The bucket took the first file but had no room for the next one.
    bucket.stop_at_part.store(2, Ordering::Relaxed);
    let mut a = start(&dir.path().join("a"), &at, &[]);
    a.says("/dashboard/").await;
    a.says("the copy in the bucket is not up to date").await;
    assert_eq!(*bucket.copies.lock(), 1, "the unfinished copy must not be published");
    a.program.0.kill().unwrap();
    a.program.0.wait().unwrap();
    assert!(bucket.files.lock().contains_key("takeover/copy"), "it said that it was there");
    bucket.full.store(false, Ordering::Relaxed);
    let b = start(&dir.path().join("b"), &at, &[]);
    b.says("/dashboard/").await;
    b.link("shop").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn it_refuses_what_cannot_keep_two_apart() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    bucket.simple.store(true, Ordering::Relaxed);
    let without = [("WAVEPOST_S3_BUCKET", ""), ("WAVEPOST_BACKUP_PASSWORD", "")];
    let cases: [(&[(&str, &str)], &str); 2] = [
        (&[], "conditional writes"),
        (&without, "WAVEPOST_STANDBY needs WAVEPOST_S3_BUCKET and WAVEPOST_BACKUP_PASSWORD as well."),
    ];
    for (change, why) in cases {
        let mut a = start(&dir.path().join("a"), &at, change);
        assert!(!a.program.0.wait().unwrap().success());
        assert!(a.log().contains(why), "{}", a.log());
    }
    assert!(bucket.files.lock().is_empty(), "nothing stays of the try");
}

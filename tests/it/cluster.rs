//! Several machines as one gateway: the real program, a bucket and requests through every door.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use wavepost::engine::linked::Linked;

use crate::relay::{SECRET, program};
use crate::start::{Running, free_port};
use crate::takeover::bucket;

const SHARDS: usize = 4;
const KEY: &str = "wavepost_the_same_key_for_every_machine";

struct Machine {
    data: PathBuf,
    port: String,
    program: Running,
    http: reqwest::Client,
}

async fn start(data: &Path, bucket: &str) -> Machine {
    for shard in 1..=SHARDS {
        // The pretend WhatsApp has no keys, so the files for them are made here.
        let folder = data.join(format!("shards/{shard:02}"));
        std::fs::create_dir_all(&folder).unwrap();
        drop(Linked::open(&folder.join("sessions.db")).await.unwrap());
    }
    std::fs::write(data.join("api-key"), KEY).unwrap();
    let (port, log) = (free_port(), std::fs::File::create(data.join(".log")).unwrap());
    let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
    program.env_clear().env("PATH", std::env::var_os("PATH").unwrap_or_default());
    program.env("WAVEPOST_DATA", data).env("PORT", &port).env("TRY_LEASE", "3000");
    program.env("WAVEPOST_CLUSTER", format!("127.0.0.1:{}", free_port()));
    program.env("WAVEPOST_CLUSTER_SHARDS", SHARDS.to_string());
    program.env("WAVEPOST_BACKUP_PASSWORD", "a long enough password");
    program.env("WAVEPOST_S3_BUCKET", "files").env("WAVEPOST_S3_ENDPOINT", bucket);
    program.env("WAVEPOST_S3_KEY_ID", "me").env("WAVEPOST_S3_SECRET", "quiet");
    program.arg("--demo").stderr(log.try_clone().unwrap()).stdout(log);
    let program = Running(program.spawn().unwrap());
    Machine { data: data.to_owned(), port, program, http: reqwest::Client::new() }
}

impl Machine {
    fn log(&self) -> String {
        std::fs::read_to_string(self.data.join(".log")).unwrap()
    }

    /// What all machines of the test said, because the cause is often at the other one.
    fn logs(&self) -> String {
        let all = std::fs::read_dir(self.data.parent().unwrap()).unwrap().flatten();
        let mut all: Vec<_> = all.map(|m| m.path().join(".log")).filter(|log| log.is_file()).collect();
        all.sort();
        all.iter().map(|log| format!("--- {}\n{}", log.display(), std::fs::read_to_string(log).unwrap())).collect()
    }

    async fn try_it(&self, method: Method, path: &str, body: &Value) -> Result<(StatusCode, Value), reqwest::Error> {
        let ask = self.http.request(method, format!("http://127.0.0.1:{}{path}", self.port)).bearer_auth(KEY);
        let answer = ask.json(body).timeout(Duration::from_secs(70)).send().await?;
        let (status, text) = (answer.status(), answer.text().await?);
        Ok((status, serde_json::from_str(&text).unwrap_or(Value::String(text))))
    }

    async fn ask(&self, method: Method, path: &str, body: Value) -> Value {
        let (status, answer) = self.try_it(method, path, &body).await.unwrap();
        assert!(status.is_success(), "{path}: {status} {answer}\n{}", self.logs());
        answer
    }

    async fn get(&self, path: &str) -> Value {
        self.ask(Method::GET, path, Value::Null).await
    }

    /// The door is open and every shard answers through it.
    async fn is_ready(&self) {
        let from = Instant::now();
        loop {
            if let Ok((StatusCode::OK, _)) = self.try_it(Method::GET, "/v1/devices", &Value::Null).await {
                return;
            }
            assert!(from.elapsed() < Duration::from_secs(90), "not ready: {}", self.log());
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn link(&self, id: &str) {
        self.ask(Method::POST, "/v1/devices", json!({ "id": id })).await;
        self.get(&format!("/v1/devices/{id}/qr")).await;
        self.is(&format!("/v1/devices/{id}"), "logged_in").await;
    }

    async fn is(&self, path: &str, state: &str) {
        let from = Instant::now();
        loop {
            let now = self.get(path).await;
            if now["state"] == state {
                return;
            }
            assert!(from.elapsed() < Duration::from_secs(30), "{path} is not {state}: {now}\n{}", self.logs());
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn numbers(&self) -> Vec<String> {
        let all = self.get("/v1/devices").await;
        let mut all: Vec<String> =
            all.as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_owned()).collect();
        // Those of the same second have no order.
        all.sort();
        all
    }

    /// The shards whose programs run here, with their processes.
    fn shards(&self) -> BTreeMap<String, u32> {
        let parent = self.program.0.id().to_string();
        // The kernel lists a child under the thread that started it, and that can be any of them.
        let threads = std::fs::read_dir(format!("/proc/{parent}/task")).unwrap().flatten();
        let children = threads.filter_map(|t| std::fs::read_to_string(t.path().join("children")).ok());
        let children = children.collect::<Vec<_>>().join(" ");
        let shard = |pid: &str| {
            let all = std::fs::read(format!("/proc/{pid}/environ")).ok()?;
            let mut all = all.split(|b| *b == 0).map(String::from_utf8_lossy);
            let shard = all.find_map(|v| v.strip_prefix("WAVEPOST_SHARD=").map(str::to_owned))?;
            Some((shard, pid.parse().ok()?))
        };
        children.split_whitespace().filter_map(shard).collect()
    }

    /// Comes back when this machine has so many shards.
    async fn has(&self, count: usize) {
        let from = Instant::now();
        while self.shards().len() != count {
            assert!(
                from.elapsed() < Duration::from_secs(90),
                "{:?} instead of {count}: {}",
                self.shards(),
                self.logs()
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn two_machines_answer_as_one_gateway() {
    let (dir, (_bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let a = start(&dir.path().join("a"), &at).await;
    a.is_ready().await;
    let b = start(&dir.path().join("b"), &at).await;
    b.is_ready().await;
    tokio::join!(a.has(SHARDS / 2), b.has(SHARDS / 2));
    // What it gave away it does not start again.
    assert_eq!(a.log().matches("is ready after").count(), SHARDS, "{}", a.logs());

    // An event of any number reaches a client at any door.
    let live = b.http.get(format!("http://127.0.0.1:{}/v1/events?events=message", b.port)).bearer_auth(KEY);
    let live = live.header("accept", "text/event-stream").send().await.unwrap();
    assert!(live.status().is_success());
    for id in ["one", "two", "three", "four"] {
        a.link(id).await;
    }
    assert_eq!(a.numbers().await, ["four", "one", "three", "two"]);
    assert_eq!(b.numbers().await, a.numbers().await);
    let again = b.try_it(Method::POST, "/v1/devices", &json!({ "id": "one" })).await.unwrap();
    assert_eq!(again.0, StatusCode::CONFLICT, "{again:?}");

    for door in [&a, &b] {
        for id in ["one", "two", "three", "four"] {
            // The practice number that writes back, so each number also gets a message.
            let text = json!({ "to": "447700900001", "text": format!("hello from {id}") });
            door.ask(Method::POST, &format!("/v1/devices/{id}/messages/text"), text).await;
            // The words of another gateway, with the number in the body, reach it as well.
            let gowa = json!({ "phone": "6281200000032", "message": "hello", "device_id": id });
            door.ask(Method::POST, "/send/message", gowa).await;
        }
        // Nobody can know which number is meant, so nothing goes out through the wrong one.
        let text = json!({ "phone": "6281200000032", "message": "hello" });
        let unclear = door.try_it(Method::POST, "/send/message", &text).await.unwrap();
        assert_eq!(unclear.0, StatusCode::BAD_REQUEST, "{unclear:?}");
    }
    // The lists of the other gateways name the numbers of all machines, too, and their requests find each one.
    for door in [&a, &b] {
        for list in ["/instance/fetchInstances", "/api/sessions", "/openwa/api/sessions"] {
            let theirs = door.get(list).await;
            let names = theirs.as_array().unwrap().iter().filter_map(|i| i["name"].as_str());
            assert_eq!(names.collect::<BTreeSet<_>>(), BTreeSet::from(["one", "two", "three", "four"]), "{theirs}");
        }
        assert_eq!(door.get("/openwa/api/sessions?limit=3&offset=2").await.as_array().unwrap().len(), 2);
        for id in ["one", "two", "three", "four"] {
            let waha = json!({ "session": id, "chatId": "6281200000033@c.us", "text": "hello" });
            door.ask(Method::POST, "/api/sendText", waha).await;
            let openwa = json!({ "chatId": "6281200000034@c.us", "text": "hello" });
            door.ask(Method::POST, &format!("/openwa/api/sessions/{id}/messages/send-text"), openwa).await;
        }
    }
    // WuzAPI's users: the token alone finds the machine, and a name is taken everywhere.
    let user = json!({ "name": "Five wide", "token": "token-of-five" });
    a.ask(Method::POST, "/admin/users", user.clone()).await;
    assert_eq!(b.try_it(Method::POST, "/admin/users", &user).await.unwrap().0, StatusCode::CONFLICT);
    for door in [&a, &b] {
        let all = door.get("/admin/users").await;
        assert_eq!((all["success"].as_bool(), all["data"].as_array().unwrap().len()), (Some(true), 5), "{all}");
        let status = door.http.get(format!("http://127.0.0.1:{}/session/status", door.port));
        let status: Value = status.header("token", "token-of-five").send().await.unwrap().json().await.unwrap();
        assert_eq!(status["data"]["name"], "Five-wide", "{status}");
    }
    b.ask(Method::DELETE, "/admin/users/Five-wide", Value::Null).await;
    let found = a.get("/v1/messages?query=hello&limit=100").await;
    let from: BTreeSet<&str> =
        found["messages"].as_array().unwrap().iter().filter_map(|m| m["device_id"].as_str()).collect();
    assert_eq!(from.len(), 4, "{found}");

    let mut heard = BTreeSet::new();
    let mut pieces = live.bytes_stream();
    let all = async {
        let mut text = String::new();
        while heard.len() < 4 {
            text.push_str(&String::from_utf8_lossy(&pieces.next().await.unwrap().unwrap()));
            heard.extend(["one", "two", "three", "four"].into_iter().filter(|id| text.contains(&format!("\"{id}\""))));
        }
    };
    let done = tokio::time::timeout(Duration::from_secs(30), all).await.is_ok();
    assert!(done, "an event of every number, not only {heard:?}\n{}", a.logs());

    // A key made at one door opens the other at once, and is gone there at once.
    let made = a.ask(Method::POST, "/v1/keys", json!({ "name": "shop", "permissions": ["read"] })).await;
    let with = |secret: &str| b.http.get(format!("http://127.0.0.1:{}/v1/devices", b.port)).bearer_auth(secret).send();
    let secret = made["secret"].as_str().or_else(|| made["key"].as_str()).unwrap().to_owned();
    assert_eq!(with(&secret).await.unwrap().status(), StatusCode::OK);
    b.ask(Method::DELETE, &format!("/v1/keys/{}", made["id"].as_str().unwrap()), Value::Null).await;
    assert_eq!(with(&secret).await.unwrap().status(), StatusCode::UNAUTHORIZED);

    // An important message goes through another number, also when that one lives in another shard.
    let (program, url) = program().await;
    b.ask(Method::POST, "/v1/devices", json!({ "id": "sms" })).await;
    let wish = json!({ "url": url, "number": "628111111111", "name": "SMS", "secret": SECRET });
    a.ask(Method::PUT, "/v1/devices/sms/relay", wish).await;
    a.is("/v1/devices/sms", "logged_in").await;
    for id in ["one", "two"] {
        let at = format!("/v1/devices/{id}");
        b.ask(Method::PATCH, &format!("{at}/settings"), json!({ "important_via": "sms" })).await;
        a.ask(Method::POST, &format!("{at}/logout"), Value::Null).await;
        let code = json!({ "to": "6281200000002", "text": "Your code is 1234", "important": true });
        let sent = a.ask(Method::POST, &format!("{at}/messages/text"), code).await["id"].as_str().unwrap().to_owned();
        let message = format!("{at}/messages/{sent}");
        b.is(&message, "accepted").await;
        assert_eq!(b.get(&message).await["via"], "sms");
        assert_eq!(program.got("message").last().unwrap()["id"], sent);
        // What the other number hears about it reaches the one that sent it.
        let status = json!({ "ids": [sent], "state": "delivered" });
        b.ask(Method::POST, "/v1/devices/sms/relay/status", status).await;
        a.is(&message, "delivered").await;
    }

    b.ask(Method::DELETE, "/v1/devices/two", Value::Null).await;
    assert_eq!(a.try_it(Method::GET, "/v1/devices/two", &Value::Null).await.unwrap().0, StatusCode::NOT_FOUND);
    assert_eq!(a.numbers().await, ["four", "one", "sms", "three"]);
    // What is between the machines is not for visitors.
    assert_eq!(a.try_it(Method::GET, "/inside/state", &Value::Null).await.unwrap().0, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_request_is_refused_while_a_machine_leaves_and_a_dead_one_is_replaced() {
    let (dir, (_bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let b = start(&dir.path().join("b"), &at).await;
    b.is_ready().await;
    let mut a = start(&dir.path().join("a"), &at).await;
    a.is_ready().await;
    tokio::join!(a.has(SHARDS / 2), b.has(SHARDS / 2));
    let names = ["four", "one", "three", "two"];
    for id in names {
        b.link(id).await;
    }

    let (over, count) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
    let asking = names.map(|id| {
        let (over, count, http, port) = (over.clone(), count.clone(), b.http.clone(), b.port.clone());
        tokio::spawn(async move {
            let mut wrong = Vec::new();
            for n in 0.. {
                if over.load(Ordering::Relaxed) {
                    break;
                }
                let to = format!("http://127.0.0.1:{port}/v1/devices/{id}/messages/text");
                let text = json!({ "to": "6281200000031", "text": format!("{id} {n}") });
                match http.post(to).bearer_auth(KEY).json(&text).send().await {
                    Ok(answer) if answer.status().is_success() => drop(count.fetch_add(1, Ordering::Relaxed)),
                    Ok(answer) => wrong.push(format!("{id} {n}: {} {:?}", answer.status(), answer.text().await)),
                    Err(e) => wrong.push(format!("{id} {n}: {e}")),
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            wrong
        })
    });
    let id = rustix::process::Pid::from_child(&a.program.0);
    rustix::process::kill_process(id, rustix::process::Signal::TERM).unwrap();
    let ended = tokio::task::spawn_blocking(move || a.program.0.wait().unwrap());
    let ended = tokio::time::timeout(Duration::from_secs(90), ended).await.expect("it ends").unwrap();
    assert!(ended.success());
    b.has(SHARDS).await;
    // Every number answers here once more before the asking ends.
    b.is_ready().await;
    over.store(true, Ordering::Relaxed);
    for one in asking {
        let wrong = one.await.unwrap();
        assert!(wrong.is_empty(), "{wrong:#?}\n{}", b.log());
    }
    assert!(count.load(Ordering::Relaxed) >= names.len());

    let mut c = start(&dir.path().join("c"), &at).await;
    c.is_ready().await;
    tokio::join!(b.has(SHARDS / 2), c.has(SHARDS / 2));
    let known = b.get("/v1/messages?query=one&limit=1&count=true").await;
    c.program.0.kill().unwrap();
    c.program.0.wait().unwrap();
    b.has(SHARDS).await;
    b.is_ready().await;
    assert_eq!(b.numbers().await, names);
    assert_eq!(b.get("/v1/messages?query=one&limit=1&count=true").await["total"], known["total"], "nothing got lost");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_stays_where_its_last_changes_are_and_a_killed_one_comes_back() {
    let (dir, (bucket, at)) = (tempfile::tempdir().unwrap(), bucket().await);
    let a = start(&dir.path().join("a"), &at).await;
    a.is_ready().await;
    let names = ["four", "one", "three", "two"];
    for id in names {
        a.link(id).await;
    }
    // From here on nothing gets into the bucket but the leases.
    bucket.full.store(true, Ordering::Relaxed);
    for id in names {
        let text = json!({ "to": "6281200000031", "text": "only in the folder of its shard" });
        a.ask(Method::POST, &format!("/v1/devices/{id}/messages/text"), text).await;
    }
    let b = start(&dir.path().join("b"), &at).await;
    b.is_ready().await;
    let from = Instant::now();
    while !a.log().contains("stays here, because") {
        assert!(from.elapsed() < Duration::from_secs(60), "{}\n{}", a.log(), b.log());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    for id in names {
        b.is(&format!("/v1/devices/{id}"), "logged_in").await;
    }
    let list = "/v1/messages?query=folder&limit=1&count=true";
    assert_eq!(b.get(list).await["total"], names.len(), "{}", a.log());
    a.has(SHARDS).await;

    // A program that takes a delivery and never says a word.
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", silent.local_addr().unwrap());
    let hook = a.ask(Method::POST, "/v1/webhooks", json!({ "url": url, "events": ["message"] })).await;
    let test = format!("/v1/webhooks/{}/test", hook["id"].as_str().unwrap());
    let killed = async {
        let _open = silent.accept().await.unwrap();
        for pid in a.shards().into_values() {
            let pid = rustix::process::Pid::from_raw(pid.cast_signed()).unwrap();
            rustix::process::kill_process(pid, rustix::process::Signal::KILL).unwrap();
        }
    };
    let (answer, ()) = tokio::join!(a.try_it(Method::POST, &test, &Value::Null), killed);
    let (status, why) = answer.unwrap();
    assert_eq!((status, &why["error"]["code"]), (StatusCode::BAD_GATEWAY, &json!("SHARD_LOST")), "{why}");
    for id in names {
        a.is(&format!("/v1/devices/{id}"), "logged_in").await;
    }
    assert_eq!(a.get(list).await["total"], names.len(), "{}", a.log());
}

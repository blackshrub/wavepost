//! The real program: its settings, its start, its end, and what it says when it cannot start.
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const NOBODY: u32 = 65534;

pub fn wavepost(data: &Path, settings: &[(&str, &str)]) -> Command {
    let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
    // Only what a test sets, so the environment of whoever runs it changes nothing.
    program.env_clear().env("PATH", std::env::var_os("PATH").unwrap_or_default());
    program.env("WAVEPOST_DATA", data).envs(settings.iter().copied()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // macOS asks the person at the computer about a program that listens for others, so there the tests stay inside. The
    // certificates come from the file of the system, and nobody's keychain is asked.
    #[cfg(target_os = "macos")]
    {
        program.env("SSL_CERT_FILE", "/etc/ssl/cert.pem");
        let set = |name: &str| settings.iter().find(|(n, _)| *n == name).map(|(_, value)| *value);
        if let (Some(port), None) = (set("PORT").filter(|p| p.parse::<u16>().is_ok()), set("WAVEPOST_LISTEN")) {
            program.env("WAVEPOST_LISTEN", format!("127.0.0.1:{port}"));
        }
    }
    program
}

/// The address that a program with only a `PORT` listens on in these tests, and how it writes it.
const ANY: (&str, &str) = if cfg!(target_os = "macos") { ("127.0.0.1", "127.0.0.1") } else { ("0.0.0.0", "localhost") };

pub fn free_port() -> String {
    let free = |port: &u16| std::net::TcpListener::bind((ANY.0, *port)).is_ok();
    let mut any = std::iter::repeat_with(|| 20_000 + (uuid::Uuid::new_v4().as_u128() % 12_000) as u16);
    any.find(free).unwrap().to_string()
}

/// A program that ends with its test, also when the test fails.
pub struct Running(pub Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = (self.0.kill(), self.0.wait());
    }
}

/// Starts it and reads its log up to the line with the dashboard.
pub fn started(data: &Path, settings: &[(&str, &str)]) -> (Running, String) {
    for wait in [1, 3, 0] {
        let mut child = wavepost(data, settings).arg("--demo").spawn().unwrap();
        let mut log = String::new();
        for line in BufReader::new(child.stdout.take().unwrap()).lines() {
            log += &line.unwrap();
            log.push('\n');
            if log.contains("/dashboard/") {
                return (Running(child), log);
            }
        }
        // Its log has ended, so the program has too.
        let why = told(&child.wait_with_output().unwrap());
        // Any program on this computer may have got the port for a call of its own since `free_port` looked.
        assert!(why.contains("in use") && wait > 0, "it did not start: {log}{why}");
        std::thread::sleep(Duration::from_secs(wait));
    }
    unreachable!()
}

fn stop(mut child: Running) {
    let id = rustix::process::Pid::from_child(&child.0);
    rustix::process::kill_process(id, rustix::process::Signal::TERM).unwrap();
    let from = Instant::now();
    let end = child.0.wait().unwrap();
    assert!(end.success(), "it ends in order, not with {end}");
    assert!(from.elapsed() < Duration::from_secs(9), "Docker would have killed it");
}

fn told(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A number is linked, used and logged out. None of that is a fault, so the log says nothing about it, and it never holds the
/// code that links, a phone number or the words of a message.
#[tokio::test]
async fn a_good_day_leaves_a_quiet_log() {
    use reqwest::Method as M;
    use serde_json::{Value, json};
    let mut logs = Vec::new();
    for level in ["", "error"] {
        let dir = tempfile::tempdir().unwrap();
        let (port, log) = (free_port(), dir.path().join("log"));
        let mut settings = vec![("PORT", port.as_str())];
        settings.extend((!level.is_empty()).then_some(("WAVEPOST_LOG", level)));
        let mut program = wavepost(dir.path(), &settings);
        let child = Running(program.arg("--demo").stdout(std::fs::File::create(&log).unwrap()).spawn().unwrap());
        let from = Instant::now();
        while !health(dir.path(), &settings) {
            assert!(from.elapsed() < Duration::from_secs(20), "it did not start");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let key = std::fs::read_to_string(dir.path().join("api-key")).unwrap();
        let http = reqwest::Client::new();
        let ask = async |method: M, path: &str, body: Value| {
            let to = format!("http://127.0.0.1:{port}/v1/devices{path}");
            let answer = http.request(method, to).bearer_auth(key.trim()).json(&body).send().await.unwrap();
            assert!(answer.status().is_success(), "{path}: {}", answer.status());
            answer.json::<Value>().await.unwrap_or_default()
        };
        ask(M::POST, "", json!({ "id": "quiet" })).await;
        let code = ask(M::GET, "/quiet/qr", Value::Null).await["code"].as_str().unwrap().to_owned();
        while ask(M::GET, "/quiet", Value::Null).await["state"] != "logged_in" {
            assert!(from.elapsed() < Duration::from_secs(40), "it was not linked");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        for _ in 0..20 {
            ask(M::GET, "/quiet/chats", Value::Null).await;
        }
        let words = json!({ "to": "6281200000001", "text": "The door code is 4711" });
        let sent = ask(M::POST, "/quiet/messages/text", words).await["id"].as_str().unwrap().to_owned();
        while ask(M::GET, &format!("/quiet/messages/{sent}"), Value::Null).await["state"] != "read" {
            assert!(from.elapsed() < Duration::from_secs(60), "it was not read");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        ask(M::POST, "/quiet/logout", json!({})).await;
        stop(child);
        let log = std::fs::read_to_string(&log).unwrap();
        for private in [code.as_str(), "6281200000001", "door code", key.trim()] {
            assert!(!log.contains(private), "{private} is in the log: {log}");
        }
        logs.push(log);
    }
    assert_eq!(logs[1], "", "only faults were asked for");
    for line in logs[0].lines() {
        assert!(line.starts_with("20") && line.as_bytes()[10] == b'T', "no time, or a colour: {line:?}");
        assert!(!line.contains("WARN") && !line.contains("ERROR"), "{line}");
        assert!(!line.contains("/chats"), "a line for every request: {line}");
    }
    assert!(logs[0].contains(concat!("WavePost ", env!("CARGO_PKG_VERSION"), " is ready")), "{}", logs[0]);
}

/// Memory that grows for days begins with something small that is not given back. Listeners come and go, numbers are made and
/// taken away and messages are sent and read, round after round, and then it holds as many files and threads as before and
/// about as much memory. `bench/steady.mjs` does the same with the traffic of days.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn what_comes_and_goes_leaves_nothing_behind() {
    use reqwest::Method as M;
    use serde_json::{Value, json};
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    let (at, to) = (data.clone(), port.clone());
    let (child, _) = tokio::task::spawn_blocking(move || started(&at, &[("PORT", &to)])).await.unwrap();
    let key = std::fs::read_to_string(data.join("api-key")).unwrap();
    // Every request has a connection of its own, so none that waits for the next one is counted.
    let http = reqwest::Client::builder().pool_max_idle_per_host(0).build().unwrap();
    let ask = async |method: M, path: &str, body: Value| {
        let to = format!("http://127.0.0.1:{port}/v1/{path}");
        let answer = http.request(method, to).bearer_auth(key.trim()).json(&body).send().await.unwrap();
        assert!(answer.status().is_success(), "{path}: {}", answer.status());
        answer
    };
    let state =
        async |path: String| ask(M::GET, &path, Value::Null).await.json::<Value>().await.unwrap()["state"].clone();
    ask(M::POST, "devices", json!({ "id": "shop" })).await;
    ask(M::GET, "devices/shop/qr", Value::Null).await;
    let from = Instant::now();
    while state("devices/shop".into()).await != "logged_in" {
        assert!(from.elapsed() < Duration::from_secs(40), "it was not linked");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let round = async |n: usize| {
        let live = futures_util::future::join_all((0..40).map(|_| ask(M::GET, "events", Value::Null))).await;
        let mut last = String::new();
        for i in 0..4 {
            let words = json!({ "to": "6281200000001", "text": format!("Message {i} of round {n}") });
            let sent = ask(M::POST, "devices/shop/messages/text", words).await.json::<Value>().await.unwrap();
            last = sent["id"].as_str().unwrap().to_owned();
        }
        for _ in 0..40 {
            ask(M::GET, "devices/shop/chats", Value::Null).await;
        }
        for i in 0..5 {
            let id = format!("guest-{n}-{i}");
            ask(M::POST, "devices", json!({ "id": id })).await;
            ask(M::GET, &format!("devices/{id}/qr"), Value::Null).await;
            ask(M::DELETE, &format!("devices/{id}"), Value::Null).await;
        }
        let from = Instant::now();
        while state(format!("devices/shop/messages/{last}")).await == "queued" {
            assert!(from.elapsed() < Duration::from_secs(60), "the queue did not empty");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        drop(live);
    };
    let about = format!("/proc/{}", child.0.id());
    let holds = || {
        let status = std::fs::read_to_string(format!("{about}/status")).unwrap();
        let value = |name: &str| -> usize {
            let line = status.lines().find_map(|l| l.strip_prefix(name)).unwrap();
            line.trim().trim_end_matches(" kB").parse().unwrap()
        };
        let files = std::fs::read_dir(format!("{about}/fd")).unwrap().count();
        (files, value("Threads:"), value("VmRSS:") / 1024)
    };
    // The first rounds fill what it keeps on purpose: connections to the database, pages, threads.
    for n in 0..3 {
        round(n).await;
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    let before = holds();
    for n in 3..9 {
        round(n).await;
    }
    let from = Instant::now();
    loop {
        let now = holds();
        // A busy machine opens two more connections to the database, of two files each. One file kept per round would be six.
        if now.0 <= before.0 + 5 && now.1 <= before.1 + 3 && now.2 <= before.2 + 16 {
            println!("files, threads and MB: {before:?} before, {now:?} after six more rounds");
            break;
        }
        assert!(
            from.elapsed() < Duration::from_secs(25),
            "files, threads and MB: {before:?} before, {now:?} after six more rounds"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    stop(child);
}

fn health(data: &Path, settings: &[(&str, &str)]) -> bool {
    wavepost(data, settings).arg("health").output().unwrap().status.success()
}

#[test]
fn it_listens_where_the_settings_say_and_ends_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("made/by/it");
    let (panel, own) = (free_port(), free_port());
    let port = [("PORT", panel.as_str())];
    assert!(!health(&data, &port), "nobody is there yet");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("api-key.part"), "partial").unwrap();
    let (child, log) = started(&data, &port);
    let key = std::fs::read(data.join("api-key")).unwrap();
    assert!(key.starts_with(b"wavepost_") && !data.join("api-key.part").exists());
    assert!(log.contains(&format!("{}:{panel}", ANY.1)) && log.contains("#start="), "{log}");
    assert!(health(&data, &port));
    stop(child);

    // Nobody has opened the link yet, so the next start shows a new one. Its own setting is stronger than the one of
    // the panel.
    let own = format!("127.0.0.1:{own}");
    let both = [("PORT", panel.as_str()), ("WAVEPOST_LISTEN", own.as_str()), ("WAVEPOST_BASE_PATH", "/wa")];
    let (child, log) = started(&data, &both);
    assert_eq!(std::fs::read(data.join("api-key")).unwrap(), key);
    assert!(log.contains(&format!("{own}/wa/dashboard/#start=")), "{log}");
    assert!(health(&data, &both) && !health(&data, &port));
    stop(child);
}

#[test]
fn a_secret_can_stand_in_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let (login, data, port) = (dir.path().join("login"), dir.path().join("data"), free_port());
    std::fs::write(&login, "ana:from-a-file\n").unwrap();
    let settings = [("PORT", port.as_str()), ("WAVEPOST_BASIC_AUTH_FILE", login.to_str().unwrap())];
    let (child, log) = started(&data, &settings);
    assert!(!log.contains("WAVEPOST_BASIC_AUTH_FILE"), "it is a setting that is known: {log}");
    let ask = |login: &str| {
        let url = format!("http://{login}@127.0.0.1:{port}/v1/devices");
        let code = Command::new("curl").args(["-s", "-o", "/dev/null", "-w", "%{http_code}", &url]).output().unwrap();
        String::from_utf8(code.stdout).unwrap()
    };
    assert_eq!((ask("ana:from-a-file").as_str(), ask("ana:wrong").as_str()), ("200", "401"));
    stop(child);

    let gone = [("WAVEPOST_BASIC_AUTH_FILE", "/not/there")];
    let refused = wavepost(&data, &gone).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("WAVEPOST_BASIC_AUTH_FILE names /not/there"));
}

/// A setting that is changed over the API counts after a restart that is asked for the same way.
#[tokio::test]
async fn it_starts_again_with_the_settings_it_was_given() {
    use serde_json::{Value, json};
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let settings = [("PORT", port.as_str())];
    let (child, _) = started(dir.path(), &settings);
    let id = child.0.id();
    let key = std::fs::read_to_string(dir.path().join("api-key")).unwrap();
    let http = reqwest::Client::new();
    let ask = async |method: reqwest::Method, path: &str, body: Value| {
        let to = format!("http://127.0.0.1:{port}/v1{path}");
        let answer = http.request(method, to).bearer_auth(key.trim()).json(&body).send().await.ok()?;
        Some((answer.status().as_u16(), answer.json::<Value>().await.unwrap_or_default()))
    };
    let change = json!({ "settings": { "WAVEPOST_NEW_CHATS_PER_MINUTE": "3" } });
    let (status, after) = ask(reqwest::Method::PATCH, "/server/settings", change).await.unwrap();
    let changed = after.as_array().unwrap().iter().find(|s| s["name"] == "WAVEPOST_NEW_CHATS_PER_MINUTE").unwrap();
    assert_eq!((status, &changed["from"]), (200, &json!("file")), "{changed}");
    let data = json!({ "settings": { "WAVEPOST_DATA": "/elsewhere" } });
    assert_eq!(ask(reqwest::Method::PATCH, "/server/settings", data).await.unwrap().0, 422);
    let limit =
        async || Some(ask(reqwest::Method::GET, "/server", Value::Null).await?.1["new_chats_per_minute"].clone());
    assert_eq!(limit().await, Some(json!(6)));
    assert_eq!(ask(reqwest::Method::POST, "/server/restart", json!({})).await.unwrap().0, 200);
    let from = Instant::now();
    while limit().await != Some(json!(3)) {
        assert!(from.elapsed() < Duration::from_secs(20), "it did not come back");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(child.0.id(), id, "the same process, so Docker and systemd see no end");
    stop(child);
}

/// Whoever writes `never` wants no question to go out. It has to work, or be refused.
#[test]
fn the_look_for_updates_is_yes_or_no() {
    let dir = tempfile::tempdir().unwrap();
    let refused = wavepost(dir.path(), &[("WAVEPOST_UPDATE_CHECK", "never")]).arg("--demo").output().unwrap();
    assert!(!refused.status.success());
    assert!(told(&refused).contains("WAVEPOST_UPDATE_CHECK is yes or no, not \"never\""), "{}", told(&refused));
    let port = free_port();
    let settings = [("PORT", port.as_str()), ("WAVEPOST_UPDATE_CHECK", "No")];
    let (child, log) = started(dir.path(), &settings);
    assert!(
        health(dir.path(), &settings) && !log.contains("WAVEPOST_UPDATE_CHECK"),
        "it is a setting that is known: {log}"
    );
    stop(child);
}

#[test]
fn it_says_why_it_cannot_start() {
    let dir = tempfile::tempdir().unwrap();
    let open = std::os::unix::fs::PermissionsExt::from_mode;
    std::fs::set_permissions(dir.path(), open(0o755)).unwrap();
    let theirs = dir.path().join("theirs");
    std::fs::create_dir(&theirs).unwrap();
    std::fs::set_permissions(&theirs, open(0o555)).unwrap();
    // A volume that belongs to another user. The owner of a computer may write everywhere, so this one is nobody.
    let mut program = wavepost(&theirs, &[]);
    if rustix::process::geteuid().is_root() {
        program.uid(NOBODY).gid(NOBODY).current_dir("/");
        let refused = told(&program.arg("--demo").output().unwrap());
        assert!(refused.contains("cannot use the data folder") && refused.contains("theirs"), "{refused}");
        assert!(refused.contains("Give it to user 65534") && refused.contains("WAVEPOST_DATA"), "{refused}");
    }

    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = taken.local_addr().unwrap().to_string();
    let data = dir.path().join("own");
    let refused = wavepost(&data, &[("WAVEPOST_LISTEN", at.as_str())]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains(&at), "{}", told(&refused));
    assert!(!data.join("running").exists(), "a busy port must not look like a gateway crash");

    let refused = wavepost(&data, &[("PORT", "eighty")]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("PORT is a number"), "{}", told(&refused));
    let refused = wavepost(&data, &[]).arg("--dmeo").output().unwrap();
    assert!(refused.status.code() == Some(2) && told(&refused).contains("does not know \"--dmeo\""));
}

/// What curl prints: the code, and the seconds to wait when it was told any.
fn curl(port: &str, path: &str, more: &[&str]) -> String {
    let url = format!("http://127.0.0.1:{port}{path}");
    let told = ["-s", "-o", "/dev/null", "-w", "%{http_code} %header{retry-after}"];
    let answer = Command::new("curl").args(told).args(more).arg(url).output().unwrap();
    String::from_utf8(answer.stdout).unwrap().trim().to_owned()
}

#[test]
fn an_empty_password_opens_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    // A comma at the end is easily left behind.
    let settings = [("PORT", port.as_str()), ("WAVEPOST_BASIC_AUTH", "ana:secret, budi:one,two, ")];
    let (child, _) = started(&data, &settings);
    let as_user = |login: &str| curl(&port, "/v1/devices", &["-u", login]);
    assert_eq!(
        (as_user("ana:secret").as_str(), as_user(":").as_str(), as_user("ana:").as_str()),
        ("200", "401", "401")
    );
    assert_eq!((as_user("budi:one,two").as_str(), as_user("budi:one").as_str()), ("200", "401"));
    assert_eq!(curl(&port, "/v1/devices", &["-H", "Authorization: Bearer "]), "401");
    stop(child);

    let refused = wavepost(&data, &[("WAVEPOST_BASIC_AUTH", "ana:")]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("a user without a password"), "{}", told(&refused));
    std::fs::write(data.join("api-key"), "\n").unwrap();
    let refused = wavepost(&data, &[]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("api-key is empty"), "{}", told(&refused));
}

#[test]
fn a_password_cannot_be_guessed_one_after_another() {
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    let (child, _) = started(&data, &[("PORT", port.as_str()), ("WAVEPOST_BASIC_AUTH", "ana:secret")]);
    let key = std::fs::read_to_string(data.join("api-key")).unwrap();
    let ask = |login: &str, by: &str| {
        curl(&port, "/v1/devices", &["-u", login, "-H", &format!("X-Forwarded-For: 1.2.3.4, {by}")])
    };
    // A program with an old password is not guessing.
    assert!((0..15).all(|_| ask("ana:old", "203.0.113.7") == "401"));
    assert!((1..10).all(|n| ask(&format!("ana:{n}"), "203.0.113.7") == "401"));
    let refused = ask("ana:secret", "203.0.113.7");
    let wait = refused.strip_prefix("429 ").and_then(|s| s.parse::<u8>().ok());
    assert!(wait.is_some_and(|s| (1..=60).contains(&s)), "also the right one has to wait: {refused}");
    assert_eq!(ask("ana:secret", "203.0.113.8"), "200", "somebody else does not");
    let own = format!("Authorization: Bearer {key}");
    let with_key = curl(&port, "/v1/devices", &["-H", &own, "-H", "X-Forwarded-For: 203.0.113.7"]);
    assert_eq!(with_key, "200", "a long key cannot be guessed");
    // Another address in the header for each try does not help for long.
    let each = (0..120).map(|n| ask(&format!("ana:x{n}"), &format!("198.51.100.{n}")));
    assert!(each.filter(|answer| answer.starts_with("429")).count() >= 20);
    stop(child);
}

#[test]
fn the_settings_in_use_are_listed_without_a_secret() {
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    std::fs::create_dir(&data).unwrap();
    std::fs::write(data.join("settings.env"), "WAVEPOST_KEEP_EVENTS_DAYS=9\n").unwrap();
    let hook = "https://ana:pass@hooks.example.com/in?token=abc";
    let settings = [("PORT", port.as_str()), ("WAVEPOST_WEBHOOK", hook), ("WAVEPOST_WEBHOOK_SECRET", "shh")];
    let (child, _) = started(&data, &settings);
    let key = std::fs::read_to_string(data.join("api-key")).unwrap();
    let url = format!("http://127.0.0.1:{port}/v1/server/settings");
    let answer = Command::new("curl").args(["-s", "-H", &format!("X-Api-Key: {key}"), &url]).output().unwrap();
    let all: serde_json::Value = serde_json::from_slice(&answer.stdout).unwrap();
    let one = |name: &str| all.as_array().unwrap().iter().find(|s| s["name"] == name).cloned().unwrap_or_default();
    assert_eq!(one("WAVEPOST_WEBHOOK")["value"], "https://hooks.example.com/in", "{all}");
    let secret = one("WAVEPOST_WEBHOOK_SECRET");
    assert_eq!((&secret["value"], &secret["from"]), (&serde_json::Value::Null, &serde_json::json!("environment")));
    let days = one("WAVEPOST_KEEP_EVENTS_DAYS");
    assert_eq!((&days["value"], &days["from"]), (&serde_json::json!("9"), &serde_json::json!("file")));
    assert!(!String::from_utf8_lossy(&answer.stdout).contains("shh"));
    stop(child);
}

#[tokio::test]
async fn warnings_can_be_read_without_a_terminal_and_a_cut_run_is_told() {
    let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
    let settings = [
        ("PORT", port.as_str()),
        ("WAVEPOST_BASIC_AUTH", "ana:a-long-password"),
        ("WAVEPOST_LISTNE", "x"),
        ("WAVEPOST_KEY", "mine"),
    ];
    let log = async || -> Vec<String> {
        let ask = reqwest::Client::new().get(format!("http://127.0.0.1:{port}/v1/server/log"));
        let answer = ask.basic_auth("ana", Some("a-long-password")).send().await.unwrap();
        let lines: serde_json::Value = answer.json().await.unwrap();
        lines.as_array().unwrap().iter().map(|l| l["text"].as_str().unwrap().to_owned()).collect()
    };
    let (child, _) = started(dir.path(), &settings);
    let first = log().await;
    assert!(first.iter().any(|l| l.contains("There is no setting WAVEPOST_LISTNE")), "{first:?}");
    assert!(first.iter().any(|l| l.contains("WAVEPOST_KEY is for `wavepost mcp`")), "{first:?}");
    assert!(!first.iter().any(|l| l.contains("mine")), "{first:?}");
    assert!(!first.iter().any(|l| l.contains("was cut off")), "{first:?}");
    // Killed, as a machine without memory does it.
    drop(child);
    let (child, _) = started(dir.path(), &settings);
    let second = log().await;
    assert!(second.iter().any(|l| l.contains("was cut off")), "{second:?}");
    stop(child);
    let (_child, _) = started(dir.path(), &settings);
    let third = log().await;
    assert!(!third.iter().any(|l| l.contains("was cut off")), "{third:?}");
}

/// Whoever waits for the line that it is ready may stop it at once, and that is no run that was cut off.
#[test]
fn a_stop_right_after_the_start_is_in_order() {
    let dir = tempfile::tempdir().unwrap();
    for _ in 0..5 {
        let port = free_port();
        let (child, log) = started(dir.path(), &[("PORT", &port)]);
        assert!(!log.contains("was cut off"), "{log}");
        stop(child);
    }
}

#[test]
fn a_quiet_start_writes_no_warning() {
    let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
    let (_child, log) = started(dir.path(), &[("PORT", &port)]);
    assert!(!log.contains("WARN") && !log.contains("ERROR"), "{log}");
}

#[tokio::test]
async fn a_page_of_a_named_host_may_call_the_api_and_another_may_not() {
    let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
    let wrong = wavepost(dir.path(), &[("WAVEPOST_CORS_ORIGINS", "app.example.com")]).arg("--demo").output().unwrap();
    assert!(told(&wrong).contains("is no origin"), "{}", told(&wrong));

    let (_child, _) = started(dir.path(), &[("PORT", &port), ("WAVEPOST_CORS_ORIGINS", "https://app.example.com")]);
    let preflight = async |origin: &str| {
        let ask =
            reqwest::Client::new().request(reqwest::Method::OPTIONS, format!("http://127.0.0.1:{port}/v1/devices"));
        let ask = ask.header("Origin", origin).header("Access-Control-Request-Method", "PATCH");
        ask.header("Access-Control-Request-Headers", "authorization,content-type").send().await.unwrap()
    };
    let named = preflight("https://app.example.com").await;
    let allowed = |name: &str| named.headers().get(name).map(|v| v.to_str().unwrap().to_owned()).unwrap_or_default();
    assert!(named.status().is_success());
    assert_eq!(allowed("access-control-allow-origin"), "https://app.example.com");
    assert_eq!(allowed("access-control-allow-methods"), "PATCH");
    assert!(allowed("access-control-allow-headers").contains("authorization"));
    // The cookie of the dashboard stays out of it.
    assert_eq!(allowed("access-control-allow-credentials"), "");
    assert!(preflight("https://other.example.com").await.headers().get("access-control-allow-origin").is_none());
}

fn openssl(dir: &Path, line: &str) {
    let new = "req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 2";
    let args = new.split(' ').chain(line.split(' '));
    assert!(Command::new("openssl").current_dir(dir).args(args).output().unwrap().status.success(), "{line}");
}

/// Somebody who signs certificates, as `ca.pem`.
fn authority(dir: &Path) {
    openssl(dir, "-keyout ca.key -out ca.pem -subj /CN=Company");
}

/// A certificate for this computer, as `name.pem` and `name.key`.
fn certificate(dir: &Path, name: &str, subject: &str) {
    let line = format!(
        "-keyout {name}.key -out {name}.pem -subj /CN={subject} -CA ca.pem -CAkey ca.key \
         -addext subjectAltName=DNS:localhost -addext basicConstraints=critical,CA:FALSE"
    );
    openssl(dir, &line);
}

/// A company signs the certificates of its own servers. The receiver of a webhook has such a one here.
#[tokio::test]
async fn a_certificate_of_an_own_authority_is_trusted() {
    use serde_json::{Value, json};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_rustls::rustls::ServerConfig;
    use tokio_rustls::rustls::crypto::aws_lc_rs;
    use tokio_rustls::rustls::pki_types::pem::PemObject;
    use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};

    let dir = tempfile::tempdir().unwrap();
    authority(dir.path());
    certificate(dir.path(), "own", "localhost");
    let certificate = CertificateDer::from_pem_file(dir.path().join("own.pem")).unwrap();
    let secret = PrivateKeyDer::from_pem_file(dir.path().join("own.key")).unwrap();
    let config = ServerConfig::builder_with_provider(std::sync::Arc::new(aws_lc_rs::default_provider()));
    let config = config.with_safe_default_protocol_versions().unwrap().with_no_client_auth();
    let config = config.with_single_cert(vec![certificate], secret).unwrap();
    let tls = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(config));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let place = socket.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((line, _)) = socket.accept().await {
            let Ok(mut line) = tls.accept(line).await else { continue };
            let _ = line.read(&mut [0; 4096]).await;
            let _ = line.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
            let _ = line.shutdown().await;
        }
    });

    let own = dir.path().join("ca.pem");
    let own = own.to_str().unwrap();
    let mut told = Vec::new();
    for settings in [vec![], vec![("WAVEPOST_CA_FILE", own)]] {
        let (data, port) = (tempfile::tempdir().unwrap(), free_port());
        let (_running, _) = started(data.path(), &[settings, vec![("PORT", port.as_str())]].concat());
        let key = std::fs::read_to_string(data.path().join("api-key")).unwrap();
        let http = reqwest::Client::new();
        let post = async |path: &str, body: Value| -> Value {
            let ask = http.post(format!("http://127.0.0.1:{port}/v1/webhooks{path}")).bearer_auth(key.trim());
            ask.json(&body).send().await.unwrap().json().await.unwrap()
        };
        for url in [format!("https://localhost:{place}/"), format!("https://localhost:{port}/")] {
            let id = post("", json!({ "url": url })).await["id"].clone();
            told.push(post(&format!("/{}/test", id.as_str().unwrap()), json!({})).await);
        }
    }
    assert!(told[0]["error"].as_str().unwrap().contains("WAVEPOST_CA_FILE"), "{}", told[0]);
    assert!(told[1]["error"].as_str().unwrap().contains("speaks plain HTTP"), "{}", told[1]);
    assert_eq!((&told[2]["ok"], &told[2]["status"]), (&json!(true), &json!(200)), "{}", told[2]);

    let (data, port) = (tempfile::tempdir().unwrap(), free_port());
    let wrong = wavepost(data.path(), &[("PORT", &port), ("WAVEPOST_CA_FILE", "/nowhere.pem")]).output().unwrap();
    assert!(!wrong.status.success() && self::told(&wrong).contains("WAVEPOST_CA_FILE names /nowhere.pem"));
}

/// The dashboard sends it with every request.
const OURS: &str = "x-wavepost: 1";

/// Two settings and no proxy. What asks from this computer itself finds the way too.
#[test]
fn it_speaks_https_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    authority(dir.path());
    certificate(dir.path(), "own", "localhost");
    let at = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let (data, port, cert, key) = (dir.path().join("data"), free_port(), at("own.pem"), at("own.key"));
    let settings = [("PORT", port.as_str()), ("WAVEPOST_TLS_CERT", &cert), ("WAVEPOST_TLS_KEY", &key)];
    let (_running, log) = started(&data, &settings);
    assert!(log.contains(&format!("https://localhost:{port}/dashboard/#start=")), "{log}");

    let ask = |url: &str, more: &[&str]| {
        let done = Command::new("curl").args(["-s", "-i", "--cacert", &at("ca.pem")]).args(more).arg(url).output();
        String::from_utf8_lossy(&done.unwrap().stdout).into_owned()
    };
    let safe = format!("https://localhost:{port}");
    assert!(ask(&format!("{safe}/health"), &[]).ends_with("OK"));
    let secret = std::fs::read_to_string(data.join("api-key")).unwrap();
    let body = format!(r#"{{"key":"{}"}}"#, secret.trim());
    // Somebody who claims to come over plain HTTP gets the safe cookie all the same.
    let more = ["-H", OURS, "-H", "Content-Type: application/json", "-H", "X-Forwarded-Proto: http", "-d", &body];
    let inside = ask(&format!("{safe}/v1/session"), &more);
    assert!(inside.lines().any(|l| l.starts_with("set-cookie:") && l.trim_end().ends_with("; Secure")), "{inside}");
    let upgrade = [
        "--http1.1",
        "-m",
        "2",
        "-H",
        "Connection: Upgrade",
        "-H",
        "Upgrade: websocket",
        "-H",
        "Sec-WebSocket-Version: 13",
        "-H",
        "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==",
        "-H",
        &format!("X-Api-Key: {}", secret.trim()),
    ];
    assert!(ask(&format!("{safe}/v1/events"), &upgrade).starts_with("HTTP/1.1 101"), "the live stream opens");
    let plain = ask(&format!("http://localhost:{port}/health"), &[]);
    assert!(plain.starts_with("HTTP/1.1 400") && plain.contains("Write https:// in front of it"), "{plain}");

    assert!(wavepost(&data, &settings).arg("health").status().unwrap().success());
    let doctor = wavepost(&data, &settings).args(["doctor", "--offline"]).output().unwrap();
    let doctor = String::from_utf8_lossy(&doctor.stdout).into_owned();
    assert!(doctor.contains(&format!("WavePost answers on https://127.0.0.1:{port}.")), "{doctor}");
    let mut tools = wavepost(&data, &settings).arg("mcp").stdin(Stdio::piped()).spawn().unwrap();
    std::io::Write::write_all(
        &mut tools.stdin.take().unwrap(),
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n",
    )
    .unwrap();
    let tools = String::from_utf8_lossy(&tools.wait_with_output().unwrap().stdout).into_owned();
    assert!(tools.contains("\"result\""), "{tools}");

    let refused = |settings: &[(&str, &str)]| {
        let done = wavepost(&dir.path().join("other"), settings).arg("--demo").output().unwrap();
        assert!(!done.status.success());
        told(&done)
    };
    let free = free_port();
    let half = refused(&[("PORT", &free), ("WAVEPOST_TLS_CERT", &cert)]);
    assert!(half.contains("go together"), "{half}");
    let gone = refused(&[("PORT", &free), ("WAVEPOST_TLS_CERT", "/nowhere.pem"), ("WAVEPOST_TLS_KEY", &key)]);
    assert!(gone.contains("WAVEPOST_TLS_CERT names /nowhere.pem"), "{gone}");
    certificate(dir.path(), "other", "localhost");
    let mixed = refused(&[("PORT", &free), ("WAVEPOST_TLS_CERT", &cert), ("WAVEPOST_TLS_KEY", &at("other.key"))]);
    assert!(mixed.contains("do not work together"), "{mixed}");
    // Written into the setting itself, the key may not come back in the answer.
    let inside = std::fs::read_to_string(&key).unwrap();
    let inside = refused(&[("PORT", &free), ("WAVEPOST_TLS_CERT", &cert), ("WAVEPOST_TLS_KEY", &inside)]);
    assert!(inside.contains("the path of a file") && !inside.contains("BEGIN"), "{inside}");
}

/// certbot writes new files, and nobody starts the gateway again for them. Half of a change breaks nothing.
#[tokio::test]
async fn a_renewed_certificate_is_taken_without_a_restart() {
    use wavepost::https::{Files, Listener};
    let dir = tempfile::tempdir().unwrap();
    authority(dir.path());
    for name in ["first", "second"] {
        certificate(dir.path(), name, name);
    }
    let put = |name: &str, end: &str| {
        std::fs::copy(dir.path().join(format!("{name}.{end}")), dir.path().join(format!("live.{end}"))).unwrap();
    };
    put("first", "pem");
    put("first", "key");
    let files = Files { certificate: dir.path().join("live.pem"), key: dir.path().join("live.key") };
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let place = socket.local_addr().unwrap();
    let listener = Listener::new(socket, files, Duration::from_millis(50)).unwrap();
    let app = axum::Router::new().route("/", axum::routing::get(async || "OK"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    // Somebody who opens a connection and says nothing holds nobody up.
    let _silent = tokio::net::TcpStream::connect(place).await.unwrap();

    let ca = dir.path().join("ca.pem");
    let shown = async || {
        let mut ask = tokio::process::Command::new("curl");
        ask.args(["-s", "-v", "--cacert"]).arg(&ca).arg(format!("https://localhost:{}/", place.port()));
        let done = ask.output().await.unwrap();
        assert_eq!(String::from_utf8_lossy(&done.stdout), "OK", "{}", told(&done));
        ["first", "second"].into_iter().find(|name| told(&done).contains(&format!("CN={name}"))).unwrap()
    };
    assert_eq!(shown().await, "first");
    put("second", "pem");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(shown().await, "first", "the key is still the old one");
    put("second", "key");
    let from = Instant::now();
    while shown().await != "second" {
        assert!(from.elapsed() < Duration::from_secs(10), "the new certificate is not used");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// What nginx, Caddy and Traefik add to a request: how the visitor came, and from where.
#[test]
fn what_a_proxy_says_of_a_visitor_counts() {
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    let settings =
        [("PORT", port.as_str()), ("WAVEPOST_BASIC_AUTH", "ana:secret"), ("WAVEPOST_BASE_PATH", "/whatsapp")];
    let (_running, _) = started(&data, &settings);
    let cookie = |how: &str| {
        let (how, url) = (format!("X-Forwarded-Proto: {how}"), format!("http://127.0.0.1:{port}/whatsapp/v1/session"));
        let more = ["-H", OURS, "-H", "Content-Type: application/json", "-d", r#"{"key":"ana:secret"}"#, "-H", &how];
        let done = Command::new("curl").args(["-s", "-i"]).args(more).arg(url).output().unwrap();
        let done = String::from_utf8_lossy(&done.stdout).into_owned();
        done.lines().find(|l| l.starts_with("set-cookie:")).unwrap_or_else(|| panic!("{done}")).trim().to_owned()
    };
    assert!(cookie("https").ends_with("; Secure") && cookie("https").contains("Path=/whatsapp/"));
    assert!(!cookie("http").contains("Secure"), "a browser would throw it away");

    let guess = |from: &str, word: usize| {
        let from = format!("X-Forwarded-For: 198.51.100.200, {from}");
        curl(&port, "/whatsapp/v1/devices", &["-u", &format!("ana:{word}"), "-H", &from])
    };
    let first: Vec<String> = (0..12).map(|word| guess("203.0.113.7", word)).collect();
    assert!(first[..10].iter().all(|a| a == "401") && first[11].starts_with("429"), "{first:?}");
    assert_eq!(guess("203.0.113.8", 1), "401", "somebody else behind the same proxy does not wait");
}

/// Pictures, text and files that already fit need no other program. Only the one request that does says what to install.
#[test]
fn it_runs_without_ffmpeg() {
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let settings = [("PATH", "/nowhere"), ("WAVEPOST_LISTEN", &*format!("127.0.0.1:{port}"))];
    let (_running, _) = started(dir.path(), &settings);
    let key = std::fs::read_to_string(dir.path().join("api-key")).unwrap();
    let key = format!("Authorization: Bearer {}", key.trim());
    let ask = |path: &str, body: &str| {
        let url = format!("http://127.0.0.1:{port}/v1/devices{path}");
        let head = ["-s", "-H", &key, "-H", "Content-Type: application/json"];
        let more: &[&str] = if body.is_empty() { &[] } else { &["-d", body] };
        String::from_utf8(Command::new("curl").args(head).args(more).arg(url).output().unwrap().stdout).unwrap()
    };
    ask("", r#"{"id":"shop"}"#);
    ask("/shop/qr", "");
    let linked = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(100));
        ask("/shop", "").contains("\"logged_in\"")
    });
    assert!(linked, "{}", ask("/shop", ""));
    let text = ask("/shop/messages/text", r#"{"to":"6281234567890","text":"Hi"}"#);
    assert!(text.contains("\"id\""), "{text}");
    let photo = format!(r#"{{"to":"6281234567890","file":{{"base64":"{}"}}}}"#, crate::ops::PNG);
    let photo = ask("/shop/messages/image", &photo);
    assert!(photo.contains("\"id\""), "{photo}");
    let sound = "UklGRiQAAABXQVZFZm10IBAAAAABAAEAgD4AAAB9AAACABAAZGF0YQAAAAA=";
    let voice = ask("/shop/messages/voice", &format!(r#"{{"to":"6281234567890","file":{{"base64":"{sound}"}}}}"#));
    assert!(voice.contains("Install ffmpeg"), "{voice}");
}

/// `wavepost call`: the names of the API, from a shell.
#[test]
fn every_operation_can_be_run_from_the_command_line() {
    let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
    let call = |args: &[&str]| {
        let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
        program.env_clear().env("WAVEPOST_DATA", dir.path()).env("PORT", &port).arg("call").args(args);
        let done = program.output().unwrap();
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        (done.status.code(), text(done.stdout), text(done.stderr))
    };
    let (_, listed, _) = call(&[]);
    assert!(listed.lines().count() > 400 && listed.contains("messages.send_text"), "{listed}");
    let (_, about, _) = call(&["messages.send_text", "--help"]);
    assert!(about.contains("text") && about.contains("needed"), "{about}");
    assert!(call(&["devices.list"]).2.contains("api-key"), "nothing runs here yet");

    let (_running, _) = started(dir.path(), &[("PORT", &port)]);
    let read = |args: &[&str]| -> serde_json::Value {
        let (code, out, fault) = call(args);
        assert_eq!(code, Some(0), "{args:?} {fault}");
        serde_json::from_str(&out).unwrap()
    };
    assert_eq!(read(&["devices.create", "id=shop"])["id"], "shop");
    assert_eq!(read(&["devices.list"])[0]["id"], "shop");
    // One device needs no name, and what is no text arrives as what it is.
    let settings = ["devices.change_settings", "ignore_groups=true", "fetch_files_mb=7", "tags=north,test"];
    let set = read(&settings);
    assert_eq!((&set["ignore_groups"], &set["fetch_files_mb"]), (&true.into(), &7.into()));
    assert_eq!(set["tags"][1], "test");
    let file = dir.path().join("menu.txt");
    std::fs::write(&file, "Nasi goreng").unwrap();
    let kept = read(&["media.upload", &format!("file=@{}", file.display())]);
    assert!(kept["id"].is_string(), "{kept}");

    let (code, _, fault) = call(&["devices.get", "device=nobody"]);
    assert_eq!((code, fault.starts_with("DEVICE_NOT_FOUND")), (Some(1), true), "{fault}");
    assert!(call(&["chats.archive"]).2.contains("needs chat=…"));
    assert!(call(&["send_text"]).2.contains("messages.send_text"));
}

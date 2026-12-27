//! Folders and settings of the versions up to 1.2, when the program was called Wigwag, with the real program.
#![cfg(unix)]

use std::fs::{File, TryLockError};
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

use crate::common::Api;
use crate::start::{free_port, started, wavepost};

/// Makes a folder and gives its files the names that 1.2 used.
fn old_folder(data: &Path) {
    drop(started(data, &[("PORT", &free_port())]));
    for end in ["db", "db-wal", "db-shm", "lock"] {
        let new = data.join(format!("wavepost.{end}"));
        if new.exists() {
            std::fs::rename(new, data.join(format!("wigwag.{end}"))).unwrap();
        }
    }
}

fn refused(data: &Path) -> String {
    let Output { status, stderr, .. } = wavepost(data, &[("PORT", &free_port())]).arg("--demo").output().unwrap();
    assert!(!status.success());
    String::from_utf8(stderr).unwrap()
}

#[test]
fn settings_with_their_old_names_count() {
    let dir = tempfile::tempdir().unwrap();
    let (data, port) = (dir.path().join("data"), free_port());
    std::fs::create_dir(&data).unwrap();
    std::fs::write(data.join("settings.env"), "WIGWAG_KEEP_EVENTS_DAYS=8\n").unwrap();
    std::fs::write(dir.path().join("hook"), "https://hooks.example.com/in\n").unwrap();
    let (listen, hook) = (format!("127.0.0.1:{port}"), dir.path().join("hook"));
    let settings = [
        ("WIGWAG_LISTEN", listen.as_str()),
        ("WIGWAG_WEBHOOK_FILE", hook.to_str().unwrap()),
        ("WIGWAG_KEEP_FILES_DAYS", "9"),
        ("WIGWAG_BRAND_NAME", "Old"),
        ("WAVEPOST_BRAND_NAME", "New"),
        ("WIGWAG_KEEP_FILE_DAYS", "9"),
    ];
    let (_child, log) = started(&data, &settings);
    let told = "WIGWAG_KEEP_EVENTS_DAYS, WIGWAG_KEEP_FILES_DAYS, WIGWAG_LISTEN, WIGWAG_WEBHOOK_FILE.";
    assert_eq!(log.lines().filter(|l| l.contains(told)).count(), 1, "{log}");
    assert!(log.contains("There is no setting WIGWAG_KEEP_FILE_DAYS."), "{log}");
    let key = std::fs::read_to_string(data.join("api-key")).unwrap();
    let url = format!("http://{listen}/v1/server/settings");
    let answer = Command::new("curl").args(["-s", "-H", &format!("X-Api-Key: {key}"), &url]).output().unwrap();
    let all: Value = serde_json::from_slice(&answer.stdout).unwrap();
    for (name, value) in [
        ("WAVEPOST_KEEP_EVENTS_DAYS", "8"),
        ("WAVEPOST_KEEP_FILES_DAYS", "9"),
        ("WAVEPOST_WEBHOOK", "https://hooks.example.com/in"),
        ("WAVEPOST_BRAND_NAME", "New"),
    ] {
        assert!(all.as_array().unwrap().iter().any(|s| s["name"] == name && s["value"] == value), "{name}: {all}");
    }
}

#[test]
fn a_folder_of_before_goes_on_under_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path();
    old_folder(data);
    let key = std::fs::read_to_string(data.join("api-key")).unwrap();
    let running = started(data, &[("PORT", &free_port())]);
    assert!(data.join("wigwag.db").is_file() && !data.join("wavepost.db").exists());
    assert_eq!(std::fs::read_to_string(data.join("api-key")).unwrap(), key);
    // What 1.2 does first when it starts.
    let lock = File::options().write(true).open(data.join("wigwag.lock")).unwrap();
    assert!(matches!(lock.try_lock(), Err(TryLockError::WouldBlock)), "1.2 would start beside it");
    drop(running);
    lock.try_lock().unwrap();
    assert!(refused(data).contains("Another WavePost works with the data folder"));
}

#[test]
fn two_databases_in_one_folder_are_not_guessed_about() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["wigwag.db", "wavepost.db"] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    let why = refused(dir.path());
    assert!(why.contains("has two databases, wigwag.db of version 1.2 or before and wavepost.db."), "{why}");
    for name in ["wigwag.db", "wavepost.db"] {
        assert_eq!(std::fs::metadata(dir.path().join(name)).unwrap().len(), 0, "{name} was not touched");
    }
}

#[tokio::test]
async fn programs_written_for_1_2_find_what_they_know() {
    let api = Api::start().await;
    let answer = api.http.get(format!("{}/v1/devices", api.base)).bearer_auth("owner").send().await.unwrap();
    assert_eq!(answer.headers()["x-wigwag-version"], answer.headers()["x-wavepost-version"]);
    let stranger = api.http.get(format!("{}/v1/devices", api.base)).send().await.unwrap();
    assert!(!stranger.headers().contains_key("x-wigwag-version"));
    for word in ["wigwag", "wavepost"] {
        let mut request = format!("{}/v1/events", api.base.replace("http", "ws")).into_client_request().unwrap();
        request.headers_mut().insert("sec-websocket-protocol", format!("{word}, owner").parse().unwrap());
        let (_, answer) = tokio_tungstenite::connect_async(request).await.unwrap();
        assert_eq!(answer.headers()["sec-websocket-protocol"], word);
    }
}

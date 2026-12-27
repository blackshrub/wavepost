//! The dashboard in a real browser. `web/scripts` does the looking, here is the gateway it looks at.
//! Without a browser or Node these tests say so and pass. A browser that `WIGWAG_BROWSER` names has to be there.

use std::process::Stdio;
use std::sync::Arc;

use serde_json::json;
use wigwag::core::now;
use wigwag::engine::fake::Fake;
use wigwag::engine::{LinkEvent, Past, PastChat};
use wigwag::face::{Face, Wish};

use crate::common::Api;

/// People who answer after a moment, as in `--demo`.
async fn gateway() -> Api {
    let mut api = Api::with(Arc::new(Fake::lively()), 0).await;
    link(&mut api, "shop").await;
    api
}

async fn link(api: &mut Api, id: &str) {
    api.call("devices.create", json!({ "id": id })).await;
    let to = format!("/v1/devices/{id}");
    api.ask("owner", "GET", &format!("{to}/qr"), json!(null)).await;
    for _ in 0..1500 {
        if api.ask("owner", "GET", &to, json!(null)).await.1["state"] == "logged_in" {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("{id} did not come online");
}

async fn look(api: &Api, script: &str, only: &str) {
    look_at(&api.base, "owner", script, only).await;
}

pub async fn look_at(at: &str, key: &str, script: &str, only: &str) {
    if reqwest::get(format!("{at}/dashboard/")).await.unwrap().status() == 404 {
        return println!("Left out: this build has no dashboard, see CONTRIBUTING.md.");
    }
    let script = format!("{}/web/scripts/{script}.mjs", env!("CARGO_MANIFEST_DIR"));
    let run = tokio::process::Command::new("node")
        .args([&script, at, key, only])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let ended = match tokio::time::timeout(std::time::Duration::from_secs(240), run).await.expect("no end in sight") {
        Ok(ended) => ended,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return println!("Left out: there is no Node here."),
        Err(e) => panic!("{e}"),
    };
    let said = String::from_utf8_lossy(&ended.stdout) + String::from_utf8_lossy(&ended.stderr);
    println!("{said}");
    if ended.status.code() == Some(3) {
        return;
    }
    assert!(ended.status.success(), "{said}");
}

/// No error, nothing wider than the window, no pale or tiny words, no control without a name, on every screen, in every sheet.
#[tokio::test]
async fn every_screen_reads_well_on_a_desktop_in_light() {
    look(&gateway().await, "screens", "desktop light").await;
}

#[tokio::test]
async fn every_screen_reads_well_on_a_desktop_in_the_dark() {
    look(&gateway().await, "screens", "desktop dark").await;
}

#[tokio::test]
async fn every_screen_reads_well_on_a_phone_in_light() {
    look(&gateway().await, "screens", "phone light").await;
}

#[tokio::test]
async fn every_screen_reads_well_on_a_phone_in_the_dark() {
    look(&gateway().await, "screens", "phone dark").await;
}

#[tokio::test]
async fn a_browser_signs_in_and_out_and_says_when_a_key_is_wrong() {
    look(&gateway().await, "flows", "door").await;
}

#[tokio::test]
async fn new_messages_are_counted_and_the_browser_tells_about_them() {
    look(&gateway().await, "flows", "news").await;
}

#[tokio::test]
async fn a_group_is_run_from_its_chat() {
    look(&gateway().await, "flows", "group").await;
}

#[tokio::test]
async fn the_list_of_numbers_becomes_a_file() {
    look(&gateway().await, "flows", "list").await;
}

#[tokio::test]
async fn saving_a_webhook_in_the_browser_leaves_its_headers_alone() {
    look(&gateway().await, "flows", "headers").await;
}

#[tokio::test]
async fn a_program_is_connected_in_the_browser_and_its_secret_is_shown_once() {
    look(&gateway().await, "flows", "program").await;
}

#[tokio::test]
async fn a_number_at_meta_is_connected_in_the_browser_and_sends_a_template() {
    look(&gateway().await, "flows", "meta").await;
}

#[tokio::test]
async fn a_message_is_edited_and_forwarded_in_the_browser() {
    look(&gateway().await, "flows", "again").await;
}

#[tokio::test]
async fn the_page_of_a_number_counts_its_messages_and_tries_its_proxy() {
    look(&gateway().await, "flows", "record").await;
}

#[tokio::test]
async fn the_server_is_set_up_in_the_browser_and_says_who_did_what() {
    look(&gateway().await, "flows", "server").await;
}

/// The real program, because it ends and starts again.
#[cfg(unix)]
#[tokio::test]
async fn a_setting_changed_in_the_browser_counts_after_the_restart_there() {
    let data = tempfile::tempdir().unwrap();
    let listen = format!("127.0.0.1:{}", crate::start::free_port());
    let settings = [("WIGWAG_LISTEN", listen.as_str()), ("WIGWAG_UPDATE_CHECK", "no")];
    let (_program, _) = crate::start::started(data.path(), &settings);
    let key = std::fs::read_to_string(data.path().join("api-key")).unwrap();
    look_at(&format!("http://{listen}"), key.trim(), "flows", "restart").await;
}

#[tokio::test]
async fn a_language_and_a_look_follow_somebody_into_another_browser() {
    let wish = Wish { name: Some("Kios Sejahtera".into()), ..Wish::default() };
    let face = Face::new(wish, None).unwrap();
    let mut api = Api::set(Arc::new(Fake::lively()), |s| s.face = face.into()).await;
    link(&mut api, "shop").await;
    look(&api, "flows", "language").await;
}

#[tokio::test]
async fn a_key_is_changed_in_the_browser() {
    look(&gateway().await, "flows", "key").await;
}

#[tokio::test]
async fn five_thousand_chats_can_be_scrolled_and_pressed() {
    let mut api = gateway().await;
    link(&mut api, "many").await;
    let chat = |n: i64| PastChat {
        id: format!("62813{n:07}@s.whatsapp.net"),
        name: Some(format!("Customer {n}")),
        last_at: Some(now() - n * 60),
        ..PastChat::default()
    };
    let past = Past { chats: (0..5000).map(chat).collect(), progress: Some(100), ..Past::default() };
    api.whatsapp.tell("many", LinkEvent::Past(past)).await;
    look(&api, "flows", "many").await;
}

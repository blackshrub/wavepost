//! The dashboard in a real browser. `web/scripts` does the looking, here is the gateway it looks at.
//! Without a browser or Node these tests say so and pass. A browser that `WAVEPOST_BROWSER` names has to be there.

use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use wavepost::core::now;
use wavepost::engine::fake::Fake;
use wavepost::engine::{LinkEvent, Past, PastChat};
use wavepost::face::{Face, Wish};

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
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{id} did not come online");
}

async fn look(api: &Api, script: &str, only: &str) {
    look_at(&api.base, "owner", script, only).await;
}

/// Whether a browser really looked. Without one, a test must not ask for what only the browser does.
pub async fn look_at(at: &str, key: &str, script: &str, only: &str) -> bool {
    look_with(at, key, script, &[only]).await
}

async fn look_with(at: &str, key: &str, script: &str, more: &[&str]) -> bool {
    if reqwest::get(format!("{at}/dashboard/")).await.unwrap().status() == 404 {
        println!("Left out: this build has no dashboard, see CONTRIBUTING.md.");
        return false;
    }
    let script = format!("{}/web/scripts/{script}.mjs", env!("CARGO_MANIFEST_DIR"));
    let run = tokio::process::Command::new("node")
        .args([&script, at, key])
        .args(more)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let ended = match tokio::time::timeout(std::time::Duration::from_secs(240), run).await.expect("no end in sight") {
        Ok(ended) => ended,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("Left out: there is no Node here.");
            return false;
        }
        Err(e) => panic!("{e}"),
    };
    let said = String::from_utf8_lossy(&ended.stdout) + String::from_utf8_lossy(&ended.stderr);
    println!("{said}");
    if ended.status.code() == Some(3) {
        return false;
    }
    assert!(ended.status.success(), "{said}");
    true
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
async fn the_dashboard_separates_sent_from_waiting_and_refreshes_between_steps() {
    let mut api = Api::set(Default::default(), |s| s.answer_within = 120).await.link().await;
    api.whatsapp.lose_answers.store(true, std::sync::atomic::Ordering::Relaxed);
    let wish = json!({
        "name": "Arrival", "content": { "type": "text", "text": "The order is here" }, "interval_seconds": 1,
        "recipients": [{ "to": "6281200000001" }, { "to": "6281200000002" }],
    });
    let blast = api.call("blasts.create", wish).await;
    let id = blast["id"].as_str().unwrap();
    crate::automation::until("both messages went out", async || api.whatsapp.seen.lock().len() == 2).await;
    let message = api.whatsapp.seen.lock().keys().next().unwrap().to_owned();
    api.whatsapp.tell("shop", LinkEvent::Ack { id: message, refused: None }).await;
    api.whatsapp.lose_answers.store(false, std::sync::atomic::Ordering::Relaxed);
    crate::automation::until("one message was accepted", async || {
        let counts = api.core.blast("shop", id).unwrap().counts;
        (counts.sent, counts.sending) == (1, 1)
    })
    .await;
    look(&api, "flows", "progress").await;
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

#[tokio::test(flavor = "multi_thread")]
async fn one_press_leads_to_the_code_of_a_new_number() {
    look(&gateway().await, "flows", "scan").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn on_a_phone_the_code_to_type_comes_first() {
    let api = gateway().await;
    look(&api, "flows", "handed").await;
    api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    look(&api, "flows", "typed").await;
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
async fn the_code_on_the_api_page_runs_as_it_stands_there() {
    look(&gateway().await, "flows", "code").await;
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
    let settings = [("WAVEPOST_LISTEN", listen.as_str()), ("WAVEPOST_UPDATE_CHECK", "no")];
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

/// Its files lie on another server, and that one passes only the rest on.
#[tokio::test]
async fn the_dashboard_works_from_another_server() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().to_str().unwrap();
    let mut write = tokio::process::Command::new(env!("CARGO_BIN_EXE_wavepost"));
    write.args(["dashboard", place]).env("WAVEPOST_DATA", place).env("WAVEPOST_BRAND_NAME", "Kios Sejahtera");
    let done = write.output().await.unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    if said.contains("has no dashboard") {
        return println!("Left out: this build has no dashboard, see CONTRIBUTING.md.");
    }
    assert!(done.status.success(), "{said}");
    look_with(&gateway().await.base, "owner", "flows", &["apart", place]).await;
}

#[tokio::test]
async fn a_program_is_let_in_from_the_browser() {
    look(&gateway().await, "flows", "allow").await;
}

#[tokio::test]
async fn an_incoming_webhook_is_made_and_called_in_the_browser() {
    look(&gateway().await, "flows", "incoming").await;
}

#[tokio::test]
async fn a_plugin_is_installed_changed_and_deleted_in_the_browser() {
    look(&gateway().await, "flows", "plugins").await;
}

#[tokio::test]
async fn a_key_is_changed_in_the_browser() {
    look(&gateway().await, "flows", "key").await;
}

/// The dashboard asks for the first two each time somebody opens the inbox.
#[tokio::test]
async fn the_first_of_fifty_thousand_chats_come_at_once() {
    let mut api = gateway().await;
    link(&mut api, "many").await;
    let chat = |n: i64| PastChat {
        id: format!("62813{n:07}@s.whatsapp.net"),
        name: Some(format!("Customer {n}")),
        last_at: Some(now() - n * 60),
        pinned_at: (n == 40_000).then(now),
        archived: n % 10 == 5,
        unread: u32::from(n % 5000 == 4999),
        ..PastChat::default()
    };
    let past = Past { chats: (0..50_000).map(chat).collect(), progress: Some(100), ..Past::default() };
    api.whatsapp.tell("many", LinkEvent::Past(past)).await;
    let mut times = Vec::new();
    for (more, total) in [("", 50_000), ("&archived=false", 45_000), ("&unread=true", 10)] {
        let mut best = Duration::MAX;
        for _ in 0..5 {
            let from = Instant::now();
            let path = format!("/v1/devices/many/chats?limit=50{more}");
            let got = api.ask("owner", "GET", &path, json!(null)).await.1;
            best = best.min(from.elapsed());
            assert_eq!(got["total"], total, "{more}");
            let first = if total == 10 { "Customer 4999" } else { "Customer 40000" };
            assert_eq!(got["chats"][0]["name"], first, "the pinned one comes first, then the newest");
        }
        times.push(best);
    }
    println!("the first 50 of 50,000 chats came after {times:?}");
    // This program is not optimized and runs next to fifteen other tests. A release needs a tenth of it.
    assert!(times.iter().all(|t| *t < Duration::from_millis(400)), "{times:?}");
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

//! A number without a connection: stopped on purpose, pushed out by another program, turned away, or cut off.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wavepost::core::Core;
use wavepost::engine::fake::Fake;
use wavepost::engine::{LinkEvent, Passkey, Sink};

use crate::common::{Api, settings};

fn told(core: &Core, name: &str) -> Vec<Value> {
    let all = core.events_after(0, 1000).unwrap();
    all.into_iter().filter(|e| e.event == name).map(|e| e.data).collect()
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    for _ in 0..800 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never came: {what}");
}

async fn summary(api: &mut Api) -> String {
    api.call("devices.health", json!({})).await["summary"].as_str().unwrap().to_owned()
}

fn cut() -> LinkEvent {
    LinkEvent::Offline { reason: "read error: connection reset".into() }
}

#[tokio::test]
async fn a_stopped_device_stays_stopped_after_a_restart_and_keeps_its_link() {
    let mut api = Api::linked().await;
    api.call("devices.stop", json!({})).await;
    assert_eq!(api.call("devices.get", json!({})).await["state"], "stopped");
    assert_eq!(told(&api.core, "device.disconnected"), [json!({ "reason": "stopped", "auto_reconnect": false })]);
    assert_eq!(summary(&mut api).await, "Somebody stopped this device.");
    // The library's own news about the old connection changes nothing, and neither does the timer.
    api.whatsapp.tell("shop", LinkEvent::Broken).await;
    api.core.hurry("shop");
    api.core.look_after().await.unwrap();
    let waits = api.call("messages.send_text", json!({ "to": "6281200000002", "text": "Later" })).await;
    let refused = api.ask("owner", "GET", "/v1/devices/shop/contacts/6281200000002/picture", Value::Null).await.1;
    assert_eq!(refused["error"]["code"], "DEVICE_STOPPED", "{refused}");
    assert_eq!(api.ask("owner", "GET", "/v1/devices/shop/qr", Value::Null).await.0, 409);

    // The next start of the program leaves it alone.
    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(after.opened.lock().len(), 0);
    let device = core.device("shop").await.unwrap();
    assert_eq!((device.state, device.jid.is_some(), device.waiting), ("stopped", true, 1));

    // Started again it works as before, without a new code, and what waited goes out.
    api.call("devices.start", json!({})).await;
    until("online", || api.core.is_online("shop")).await;
    for _ in 0..500 {
        if api.call("messages.get", json!({ "id": waits["id"] })).await["state"] == "read" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the message never went out");
}

#[tokio::test]
async fn shutdown_waits_for_requests_already_here_and_turns_away_new_ones() {
    use axum::body::Body;
    use axum::http::Request;
    use tokio::sync::oneshot;
    use tower::ServiceExt;

    let api = Api::linked().await;
    let (reading, started) = oneshot::channel();
    let (resume, paused) = oneshot::channel();
    let body = Body::from_stream(futures_util::stream::once(async move {
        reading.send(()).unwrap();
        paused.await.unwrap();
        Ok::<_, std::io::Error>(r#"{"to":"447700900001","text":"Already here"}"#)
    }));
    let path = "/v1/devices/shop/messages/text";
    let request = Request::post(path)
        .header("authorization", "Bearer owner")
        .header("content-type", "application/json")
        .body(body)
        .unwrap();
    let app = wavepost::http::router(api.core.clone());
    let active = tokio::spawn(app.oneshot(request));
    tokio::time::timeout(Duration::from_secs(3), started).await.unwrap().unwrap();
    let mut end = std::pin::pin!(api.core.hang_up());
    assert!(tokio::time::timeout(Duration::from_millis(100), &mut end).await.is_err());
    let (status, body) = api.ask("owner", "POST", path, json!({"to":"447700900001","text":"Too late"})).await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["error"]["code"], "SHUTTING_DOWN");
    resume.send(()).unwrap();
    assert!(active.await.unwrap().unwrap().status().is_success());
    assert!(tokio::time::timeout(Duration::from_secs(3), end).await.unwrap());
    assert_eq!(api.core.device("shop").await.unwrap().waiting, 1);
}

#[tokio::test]
async fn a_number_can_be_linked_again_after_every_kind_of_goodbye() {
    let mut api = Api::linked().await;
    let number = api.call("devices.get", json!({})).await["jid"].clone();
    api.call("devices.change_settings", json!({ "mark_read": true })).await;
    let link = async |api: &mut Api| {
        let scan = api.call("devices.qr", json!({})).await;
        assert!(scan["linked"] == false && scan["code"].is_string(), "{scan}");
        until("online", || api.core.is_online("shop")).await;
        let device = api.call("devices.get", json!({})).await;
        assert_eq!((&device["jid"], &device["state"]), (&number, &json!("logged_in")));
    };
    // Logged out here. WhatsApp never takes the keys of that link again.
    api.call("devices.logout", json!({})).await;
    link(&mut api).await;
    // Logged out while it was stopped.
    api.call("devices.stop", json!({})).await;
    api.call("devices.logout", json!({})).await;
    link(&mut api).await;
    // Removed on the phone, noticed at once or at the next connection.
    for on_connect in [false, true] {
        api.whatsapp.kill("shop");
        let gone = LinkEvent::LoggedOut { reason: "LoggedOut".into(), code: 401, on_connect };
        api.whatsapp.tell("shop", gone).await;
        assert!(!api.core.is_online("shop"));
        assert!(summary(&mut api).await.starts_with("The link with the phone ended."));
        link(&mut api).await;
    }
    assert_eq!(api.call("devices.settings", json!({})).await["mark_read"], true);
    assert_eq!(told(&api.core, "device.logged_out").len(), 4);
}

#[tokio::test]
async fn a_goodbye_that_comes_late_does_not_end_the_next_link() {
    let mut api = Api::linked().await;
    let old: Arc<dyn Sink> = api.whatsapp.ear("shop");
    api.call("devices.reconnect", json!({})).await;
    until("online", || api.core.is_online("shop")).await;
    let gone = LinkEvent::LoggedOut { reason: "LoggedOut".into(), code: 401, on_connect: false };
    let ban = LinkEvent::Banned { code: 101, reason: "Old connection".into(), seconds: 60 };
    for event in [
        gone,
        cut(),
        LinkEvent::Replaced,
        LinkEvent::Refused { code: 429, said: None },
        ban,
        LinkEvent::Restricted { until: Some(wavepost::core::now() + 3600), reason: Some("Previous link".into()) },
        LinkEvent::Paired { business: false },
    ] {
        old.event("shop", event).await;
    }
    let device = api.call("devices.get", json!({})).await;
    assert!(device["state"] == "logged_in" && device["jid"].is_string(), "{device}");
    assert_eq!(device["is_business"], true);
    assert!(device["restricted_until"].is_null());
    assert_eq!(told(&api.core, "device.logged_out").len(), 0);
}

#[tokio::test]
async fn the_end_of_a_temporary_ban_respects_a_later_stop() {
    let mut api = Api::linked().await;
    let ban = LinkEvent::Banned { code: 101, reason: "Temporary".into(), seconds: 1 };
    api.whatsapp.tell("shop", ban).await;
    api.call("devices.stop", json!({})).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(api.call("devices.get", json!({})).await["state"], "stopped");
    assert_eq!(opened(&api), 1);
}

#[tokio::test]
async fn a_restart_and_an_explicit_reconnect_wait_for_a_temporary_ban() {
    let api = Api::linked().await;
    let old = api.whatsapp.ear("shop");
    let ban = LinkEvent::Banned { code: 101, reason: "Temporary".into(), seconds: 2 };
    api.whatsapp.tell("shop", ban).await;
    let jid = api.core.device("shop").await.unwrap().jid.unwrap();
    old.event("shop", LinkEvent::Online { jid, name: "Shop".into() }).await;
    old.event("shop", LinkEvent::Restricted { until: None, reason: None }).await;
    assert!(!api.core.is_online("shop"));
    assert!(api.core.hang_up().await);
    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    core.reconnect("shop").await.unwrap();
    core.hurry("shop");
    core.look_after().await.unwrap();
    assert!(after.opened.lock().is_empty());
    until("end of the restriction", || core.is_online("shop")).await;
    assert_eq!(after.opened.lock()["shop"], 1);
}

#[tokio::test]
async fn leaving_while_a_stop_is_being_written_still_stops_the_number() {
    let api = Api::linked().await;
    let store = api.core.store.clone();
    let (writing, blocked) = tokio::sync::oneshot::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let writer = tokio::spawn(async move {
        store
            .write(move |_| {
                writing.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(5)).unwrap();
                Ok(())
            })
            .await
            .unwrap();
    });
    blocked.await.unwrap();
    let mut request = Box::pin(api.core.stop_device("shop"));
    assert!(futures_util::poll!(&mut request).is_pending());
    drop(request);
    release.send(()).unwrap();
    writer.await.unwrap();
    until("the stop", || !api.core.is_online("shop")).await;
    assert_eq!(api.core.device("shop").await.unwrap().state, "stopped");
    let after = Core::start(api.core.store.clone(), Arc::new(Fake::default()), settings()).await.unwrap();
    assert_eq!(after.device("shop").await.unwrap().state, "stopped");
}

#[tokio::test]
async fn a_failed_removal_leaves_the_number_available() {
    let api = Api::linked().await;
    let sql = "CREATE TRIGGER full_disk BEFORE DELETE ON devices BEGIN SELECT raise(ABORT, 'full'); END";
    api.core.store.write(|c| c.execute_batch(sql)).await.unwrap();
    assert!(api.core.remove_device("shop", true).await.is_err());
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER full_disk")).await.unwrap();
    api.core.start_device("shop").await.unwrap();
    until("reopened", || api.core.is_online("shop")).await;
    assert!(api.core.device("shop").await.unwrap().jid.is_some());
}

#[tokio::test]
async fn a_failed_change_of_the_stop_setting_keeps_the_previous_state() {
    let mut api = Api::linked().await;
    for (action, change, before) in [("stop", "INSERT", "logged_in"), ("start", "DELETE", "stopped")] {
        let sql = format!("CREATE TRIGGER full_disk BEFORE {change} ON stopped BEGIN SELECT raise(ABORT, 'full'); END");
        api.core.store.write(move |c| c.execute_batch(&sql)).await.unwrap();
        assert_eq!(asks(&api, "POST", action, json!({})).await.0, 500);
        api.core.store.write(|c| c.execute_batch("DROP TRIGGER full_disk")).await.unwrap();
        assert_eq!(api.call("devices.get", json!({})).await["state"], before);
        if action == "stop" {
            assert_eq!(asks_for_qr(&api).await.0, 200);
            api.call("devices.stop", json!({})).await;
        }
    }
}

#[tokio::test]
async fn another_program_with_the_same_login_is_named_and_not_fought() {
    let mut api = Api::linked().await;
    api.whatsapp.tell("shop", LinkEvent::Replaced).await;
    assert!(!api.core.is_online("shop"), "it said connected while nothing came in");
    api.core.hurry("shop");
    api.core.look_after().await.unwrap();
    until("online", || api.core.is_online("shop")).await;

    // Again. Two programs would push each other out for ever.
    api.whatsapp.tell("shop", LinkEvent::Replaced).await;
    let left = told(&api.core, "device.disconnected");
    let again: Vec<_> = left.iter().map(|e| (e["reason"].as_str().unwrap(), e["auto_reconnect"] == true)).collect();
    assert_eq!(again, [("replaced", true), ("replaced", false)]);
    api.core.look_after().await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!api.core.is_online("shop"));
    assert!(summary(&mut api).await.starts_with("Another program uses the login of this device"));
    // Until a person says so.
    api.call("devices.reconnect", json!({})).await;
    until("online", || api.core.is_online("shop")).await;
}

#[tokio::test]
async fn a_number_that_is_turned_away_says_why_and_tries_again_later() {
    let mut api = Api::linked().await;
    let refused = || LinkEvent::Refused { code: 429, said: None };
    api.whatsapp.tell("shop", refused()).await;
    let says = summary(&mut api).await;
    assert!(says.contains("Too many connections came from this internet address (code 429)"), "{says}");
    assert!(says.ends_with("The next try is within 1 minute."), "{says}");
    // The same answer again and again is told once, and each pause is longer.
    for _ in 0..4 {
        api.core.reconnect_for("shop", "away").await.unwrap();
        until("online", || api.core.is_online("shop")).await;
        api.whatsapp.tell("shop", refused()).await;
    }
    let says = summary(&mut api).await;
    assert!(says.ends_with("The next try is within 16 minutes."), "{says}");
    api.core.hurry("shop");
    api.core.look_after().await.unwrap();
    until("online", || api.core.is_online("shop")).await;
}

#[tokio::test]
async fn a_network_that_was_down_brings_the_number_back_by_itself() {
    let api = Api::linked().await;
    api.whatsapp.away.store(true, Ordering::Relaxed);
    api.whatsapp.tell("shop", cut()).await;
    let opened = || api.whatsapp.opened.lock()["shop"];
    let before = opened();
    for _ in 0..3 {
        api.core.hurry("shop");
        api.core.look_after().await.unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(opened(), before, "nothing is opened while WhatsApp cannot be reached");
    api.whatsapp.away.store(false, Ordering::Relaxed);
    api.core.hurry("shop");
    api.core.look_after().await.unwrap();
    until("online", || api.core.is_online("shop")).await;
    let log = told(&api.core, "device.disconnected");
    assert_eq!(log, [json!({ "reason": "read error: connection reset", "auto_reconnect": true })]);
}

#[tokio::test]
async fn a_delayed_disconnect_does_not_belong_to_a_replacement_device() {
    let mut api = Api::linked().await;
    api.call("devices.change_settings", json!({ "tell_offline_after": 1 })).await;
    api.whatsapp.tell("shop", cut()).await;
    api.call("devices.delete", json!({})).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert!(told(&api.core, "device.disconnected").is_empty());
}

#[tokio::test]
async fn a_short_cut_stays_quiet_when_asked() {
    let mut api = Api::linked().await;
    until("connected", || told(&api.core, "device.connected").len() == 1).await;
    api.call("devices.change_settings", json!({ "tell_offline_after": 4 })).await;
    let number = api.call("devices.get", json!({})).await["jid"].as_str().unwrap().to_owned();
    api.whatsapp.tell("shop", cut()).await;
    assert_eq!(api.call("devices.get", json!({})).await["state"], "disconnected");
    api.whatsapp.tell("shop", LinkEvent::Online { jid: number, name: "Demo".into() }).await;
    // A longer one is told, and it counts from its own beginning, not from that of the short one.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let from = Instant::now();
    api.whatsapp.tell("shop", cut()).await;
    until("disconnected", || told(&api.core, "device.disconnected").len() == 1).await;
    assert!(from.elapsed() >= Duration::from_secs(4), "told after {:?}", from.elapsed());
    assert_eq!(told(&api.core, "device.connected").len(), 1);
}

#[tokio::test]
async fn a_number_shows_once_a_day_that_it_is_in_use() {
    let mut api = Api::linked().await;
    let shown = || api.whatsapp.world.lock().presence.iter().map(|(_, online)| *online).collect::<Vec<_>>();
    for _ in 0..3 {
        api.core.look_after().await.unwrap();
    }
    until("offline again", || shown().len() == 2).await;
    assert_eq!(shown(), [true, false], "WhatsApp unlinks a device that never shows itself");
    // A number that was asked to stay online stays so over a new connection.
    api.call("profile.presence", json!({ "presence": "online" })).await;
    assert_eq!(api.call("devices.settings", json!({})).await["show_online"], true);
    api.call("devices.reconnect", json!({})).await;
    until("online again", || api.whatsapp.world.lock().presence.len() == 4).await;
    api.call("devices.change_settings", json!({ "show_online": false })).await;
    let all: Vec<_> = api.whatsapp.world.lock().presence.iter().map(|(_, online)| *online).collect();
    assert_eq!(all, [true, false, true, true, false]);
}

#[tokio::test]
async fn many_numbers_connect_one_after_another_when_the_program_starts() {
    let api = Api::start().await;
    for n in 0..16 {
        let id = format!("n{n}");
        assert_eq!(api.ask("owner", "POST", "/v1/devices", json!({ "id": id })).await.0, 201);
        api.ask("owner", "GET", &format!("/v1/devices/{id}/qr"), Value::Null).await;
        until("online", || api.core.is_online(&id)).await;
    }
    assert!(api.core.hang_up().await);
    // A shard can move while some of its connections are still waiting for their turn.
    let first =
        Core::start(api.core.store.clone(), Arc::new(Fake::remembering(&api.whatsapp)), settings()).await.unwrap();
    let ended = Arc::downgrade(&first);
    assert!(first.hang_up().await);
    drop(first);
    tokio::time::timeout(Duration::from_millis(600), until("the old gateway to let go", || ended.upgrade().is_none()))
        .await
        .unwrap();
    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    assert!(after.opened.lock().len() <= 11, "all at once");
    until("all sixteen", || (0..16).all(|n| core.is_online(&format!("n{n}")))).await;
    assert!(after.opened.lock().values().all(|times| *times == 1));
}

/// A device that nobody has scanned yet. When `silent`, WhatsApp sends no code either.
async fn unlinked(silent: bool) -> Api {
    let whatsapp = Arc::new(Fake::default());
    whatsapp.no_hands.store(true, Ordering::Relaxed);
    if silent {
        whatsapp.silent.lock().insert("qr");
    }
    let mut api = Api::set(whatsapp, |s| s.link_wait = Some(Duration::from_secs(1))).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    api
}

/// The status, and the code and the words of an error.
async fn asks(api: &Api, method: &str, path: &str, body: Value) -> (u16, String, String) {
    let (status, said) = api.ask("owner", method, &format!("/v1/devices/shop/{path}"), body).await;
    let words = |name: &str| said["error"][name].as_str().unwrap_or_default().to_owned();
    (status, words("code"), words("message"))
}

async fn asks_for_qr(api: &Api) -> (u16, String, String) {
    asks(api, "GET", "qr", Value::Null).await
}

async fn asks_to_type(api: &Api) -> (u16, String, String) {
    asks(api, "POST", "pair-code", json!({ "phone": "6281234567890" })).await
}

fn opened(api: &Api) -> u32 {
    api.whatsapp.opened.lock().get("shop").copied().unwrap_or_default()
}

fn turned_away() -> LinkEvent {
    LinkEvent::Refused { code: 429, said: Some("go away".into()) }
}

#[tokio::test]
async fn a_linked_number_is_left_alone_when_somebody_asks_for_a_code() {
    let mut api = Api::linked().await;
    let number = api.call("devices.get", json!({})).await["jid"].clone();
    // Online, cut off for a moment, and turned away until the next try.
    for news in [None, Some(cut()), Some(turned_away())] {
        if let Some(news) = news {
            api.whatsapp.tell("shop", news).await;
            assert!(!api.core.is_online("shop"));
        }
        let asked = Instant::now();
        assert_eq!(api.call("devices.qr", json!({})).await["linked"], true);
        let (status, code, _) = asks_to_type(&api).await;
        assert_eq!((status, code.as_str()), (409, "ALREADY_LOGGED_IN"));
        assert!(asked.elapsed() < Duration::from_secs(5), "it waited for the connection");
        assert_eq!(opened(&api), 1, "the connection was opened again");
        assert_eq!(api.call("devices.get", json!({})).await["jid"], number);
    }
    assert!(told(&api.core, "device.logged_out").is_empty());

    // The phone took the code, and the link is not ready yet.
    let mut api = unlinked(false).await;
    assert_eq!(api.call("devices.qr", json!({})).await["linked"], false);
    api.whatsapp.tell("shop", LinkEvent::Paired { business: false }).await;
    for (status, _, said) in [asks_for_qr(&api).await, asks_to_type(&api).await] {
        assert_eq!(status, 409);
        assert!(said.contains("still linking"), "{said}");
    }
    let online = LinkEvent::Online { jid: "6281234567890@s.whatsapp.net".into(), name: "Shop".into() };
    api.whatsapp.tell("shop", online).await;
    assert_eq!(api.call("devices.qr", json!({})).await["linked"], true);
}

#[tokio::test]
async fn a_code_that_does_not_come_says_why() {
    let banned = || LinkEvent::Banned { code: 101, reason: "too many people".into(), seconds: 3600 };
    let failed = LinkEvent::LinkFailed { reason: "x", message: "The phone said no.".into(), todo: "Update WhatsApp." };
    let causes = [
        (turned_away(), "(code 429). It said: go away"),
        (banned(), "WhatsApp banned this number until 20"),
        (failed, "The phone said no. Update WhatsApp."),
    ];
    for (news, words) in causes {
        let api = unlinked(true).await;
        let (refused, ban) = (matches!(news, LinkEvent::Refused { .. }), matches!(news, LinkEvent::Banned { .. }));
        let tell = async {
            until("a connection", || opened(&api) == 1).await;
            api.whatsapp.tell("shop", news).await;
        };
        let ((status, code, said), ()) = tokio::join!(asks_for_qr(&api), tell);
        assert_eq!((status, code.as_str()), (409, "DEVICE_NOT_READY"), "{said}");
        assert!(said.contains(words), "{said}");
        if refused {
            // Another try gets the same words, and the event is not told twice.
            let tell = async {
                until("a second connection", || opened(&api) == 2).await;
                api.whatsapp.tell("shop", turned_away()).await;
            };
            let ((_, _, again), ()) = tokio::join!(asks_to_type(&api), tell);
            assert_eq!(again, said);
            assert_eq!(told(&api.core, "device.disconnected").len(), 1);
        }
        if ban {
            assert!(said.contains("too many people"), "{said}");
            assert_eq!(asks_to_type(&api).await.2, said);
            assert_eq!(opened(&api), 1, "a banned number was tried again");
        }
    }

    // A version that no newer one replaces.
    let api = unlinked(true).await;
    api.whatsapp.outdated.store(true, Ordering::Relaxed);
    api.whatsapp.refuses.lock().insert("renew");
    let (status, _, said) = asks_for_qr(&api).await;
    assert_eq!(status, 409);
    assert!(said.contains("Update WavePost."), "{said}");

    // Codes that ran out while somebody waited: new ones are asked for.
    let api = unlinked(true).await;
    let tell = async {
        until("a connection", || opened(&api) == 1).await;
        api.whatsapp.silent.lock().clear();
        api.whatsapp.tell("shop", LinkEvent::QrExpired).await;
    };
    let ((status, _, said), ()) = tokio::join!(asks_for_qr(&api), tell);
    assert_eq!((status, opened(&api)), (200, 2), "{said}");

    // Real silence, and a server from which WhatsApp cannot be reached.
    let api = unlinked(true).await;
    assert_eq!(asks_for_qr(&api).await.2, "WhatsApp can be reached and gave no code. Try again.");
    api.whatsapp.away.store(true, Ordering::Relaxed);
    let (status, code, said) = asks_for_qr(&api).await;
    assert_eq!((status, code.as_str()), (409, "DEVICE_NOT_READY"));
    assert!(said.contains("cannot be reached: connection refused") && said.contains("port 443"), "{said}");

    // A code to type that WhatsApp refuses, and one that it never answers.
    let api = unlinked(false).await;
    api.whatsapp.refuses.lock().insert("pair_code");
    let (status, code, said) = asks_to_type(&api).await;
    assert_eq!((status, code.as_str()), (409, "PAIR_CODE_REFUSED"));
    assert!(said.contains("rate-overlimit"), "{said}");
    api.whatsapp.silent.lock().insert("pair_code");
    let (status, code, _) = asks_to_type(&api).await;
    assert_eq!((status, code.as_str()), (504, "WA_NO_ANSWER"));
}

#[tokio::test]
async fn a_passkey_step_that_ends_says_so() {
    let asked = || LinkEvent::Passkey(Passkey::Asked(json!({ "challenge": "AAAA" }).to_string()));
    let compare = || LinkEvent::Passkey(Passkey::Compare { code: "DEMO-2345".into(), known: false });
    let ends = [
        LinkEvent::QrExpired,
        turned_away(),
        LinkEvent::LoggedOut { reason: "x".into(), code: 401, on_connect: true },
        LinkEvent::Outdated,
        LinkEvent::Banned { code: 101, reason: "x".into(), seconds: 3600 },
        LinkEvent::Passkey(Passkey::Failed("the key does not fit".into())),
    ];
    for end in ends {
        let mut api = unlinked(false).await;
        let what = format!("{end:?}");
        api.call("devices.qr", json!({})).await;
        api.whatsapp.tell("shop", asked()).await;
        assert_eq!(api.call("devices.passkey", json!({})).await["status"], "awaiting_response");
        api.whatsapp.tell("shop", end).await;
        let step = api.call("devices.passkey", json!({})).await;
        assert_eq!(step["status"], "none", "{what}");
        assert!(step["error"].as_str().unwrap_or_default().ends_with("Ask for a new code and link again."), "{what}");
        let news = told(&api.core, "device.passkey");
        assert_eq!((news.len(), &news[1]["status"], &news[1]["error"]), (2, &json!("none"), &step["error"]), "{what}");
    }

    // WhatsApp refuses the confirmation, or takes it and no link follows.
    for refuses in [true, false] {
        let mut api = unlinked(false).await;
        let list = if refuses { &api.whatsapp.refuses } else { &api.whatsapp.silent };
        list.lock().insert("confirm_passkey");
        api.call("devices.qr", json!({})).await;
        api.whatsapp.tell("shop", compare()).await;
        let (status, code, said) = asks(&api, "POST", "passkey/confirm", json!({})).await;
        if refuses {
            assert_eq!((status, code.as_str()), (409, "PASSKEY_REFUSED"));
            assert!(said.contains("the time for it is over"), "{said}");
        } else {
            assert_eq!(status, 200, "{said}");
        }
        let (status, code, _) = asks(&api, "POST", "passkey/confirm", json!({})).await;
        assert_eq!((status, code.as_str()), (409, "NO_PASSKEY_STEP"), "one confirmation per try");
        until("the end of the step", || told(&api.core, "device.passkey").len() == 2).await;
        let step = api.call("devices.passkey", json!({})).await;
        assert_eq!(step["status"], "none");
        assert!(step["error"].as_str().unwrap().ends_with("Ask for a new code and link again."), "{step}");
        // The next code comes over a new connection.
        assert_eq!(api.call("devices.qr", json!({})).await["linked"], false);
        assert_eq!(opened(&api), 2);
    }
}

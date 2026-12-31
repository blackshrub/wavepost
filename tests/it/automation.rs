//! What runs by itself: webhooks, the event stream, schedules, blasts, templates and rules.

use std::sync::Arc;
use std::time::Duration;

use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use futures_util::StreamExt;
use parking_lot::Mutex;
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;
use wavepost::core::now;
use wavepost::engine::Inbound;

use crate::common::Api;
use crate::content::{received, words};

/// One call to every operation of this area.
pub async fn every_operation(api: &mut Api) {
    let hook = api.call("webhooks.create", json!({ "url": "http://127.0.0.1:9/x", "events": ["message"] })).await;
    let id = hook["id"].clone();
    assert_eq!((&hook["device"], &hook["has_secret"]), (&Value::Null, &json!(false)));
    let changed = api.call("webhooks.update", json!({ "id": id, "secret": "s", "headers": { "X-Team": "a" } })).await;
    assert_eq!((&changed["has_secret"], &changed["headers"]["X-Team"]), (&json!(true), &json!("hidden")));
    assert_eq!((&changed["url"], &changed["secret"]), (&json!("http://127.0.0.1:9/x"), &Value::Null));
    assert_eq!(api.call("webhooks.list", json!({})).await.as_array().unwrap().len(), 1);
    api.call("webhooks.get", json!({ "id": id })).await;
    let sheet = api.call("webhooks.sheet_script", json!({})).await;
    assert!(sheet["script"].as_str().unwrap().contains(sheet["secret"].as_str().unwrap()));
    let tried = api.call("webhooks.test", json!({ "id": id })).await;
    let tests = api.call("webhooks.deliveries", json!({ "id": id, "state": "failed" })).await;
    assert_eq!(
        (&tried["ok"], &tests[0]["event"], &tests[0]["id"]),
        (&json!(false), &json!("test"), &tried["delivery"])
    );
    assert_eq!(api.call("webhooks.list", json!({})).await[0]["last"]["state"], "failed");
    api.whatsapp.deliver("shop", received("W1", words("hello"), None)).await.unwrap();
    let sent = api.call("webhooks.deliveries", json!({ "id": id })).await;
    assert_eq!((&sent[0]["event"], &sent[0]["body"]["payload"]["id"]), (&json!("message"), &json!("W1")));
    assert_eq!(api.call("webhooks.resend", json!({ "id": sent[0]["id"] })).await["count"], 1);
    assert_eq!(api.call("webhooks.resend_failed", json!({ "id": id })).await["count"], 1);
    api.call("webhooks.delete", json!({ "id": id })).await;
    let log = api.call("events.list", json!({ "after": 0, "limit": 500 })).await;
    assert!(log.as_array().unwrap().iter().any(|e| e["event"] == "message" && e["data"]["id"] == "W1"));

    let settings = api.call("devices.change_settings", json!({ "opt_out_words": ["enough"] })).await;
    assert_eq!((&settings["opt_out_words"][0], &settings["opt_in_words"][0]), (&json!("enough"), &json!("start")));
    assert_eq!(api.call("devices.settings", json!({})).await["opt_out_words"][0], "enough");

    let rule = json!({ "name": "Hours", "words": ["open"], "reply": { "type": "text", "text": "From nine." } });
    let rule = api.call("rules.create", rule).await["id"].clone();
    let changed = api.call("rules.update", json!({ "id": rule, "paused": true })).await;
    assert_eq!((&changed["paused"], &changed["words"][0]), (&json!(true), &json!("open")));
    api.call("rules.get", json!({ "id": rule })).await;
    assert_eq!(api.call("rules.list", json!({})).await.as_array().unwrap().len(), 1);
    assert_eq!(api.call("rules.test", json!({ "text": "Open?" })).await[0]["fits"], false);
    api.call("rules.delete", json!({ "id": rule })).await;
    let server = api.call("server.info", json!({})).await;
    assert!(server["new_chats_per_minute"].is_i64(), "{server}");

    let hi = json!({ "id": "hi", "content": { "type": "text", "text": "Hi {{name}}" } });
    assert_eq!(api.call("templates.save", hi).await["variables"], json!(["name"]));
    api.call("templates.get", json!({ "id": "hi" })).await;
    let sent = json!({ "template": "hi", "to": "6281200000001", "variables": { "name": "Ana" } });
    assert_eq!(api.call("templates.send", sent).await["content"]["text"], "Hi Ana");
    assert_eq!(api.call("templates.list", json!({})).await.as_array().unwrap().len(), 1);
    api.call("templates.delete", json!({ "id": "hi" })).await;

    let later = json!({
        "to": "6281200000001", "content": { "type": "text", "text": "Later" }, "first_at": now() + 3600, "repeat": "daily",
    });
    let id = api.call("schedules.create", later).await["id"].clone();
    assert_eq!(api.call("schedules.pause", json!({ "id": id })).await["status"], "paused");
    let next = api.call("schedules.resume", json!({ "id": id })).await["next_run_at"].as_i64().unwrap();
    assert!(next - now() > 3500);
    api.call("schedules.get", json!({ "id": id })).await;
    assert_eq!(api.call("schedules.cancel", json!({ "id": id })).await["next_run_at"], Value::Null);
    assert_eq!(api.call("schedules.list", json!({ "status": "cancelled" })).await.as_array().unwrap().len(), 1);

    api.call("opt_outs.add", json!({ "contact": "6281200000009" })).await;
    assert_eq!(api.call("opt_outs.list", json!({})).await[0]["source"], "api");
    let news = json!({
        "name": "News", "csv": "phone,name\n6281200000001,Ana\n6281200000009,Budi\n0812,Cici",
        "content": { "type": "text", "text": "Hi {{name}}" }, "starts_at": now() + 3600,
    });
    let seen = api.call("blasts.preview", news.clone()).await;
    assert_eq!((&seen["valid"], &seen["invalid"], &seen["opted_out"]), (&json!(1), &json!(1), &json!(1)));
    assert_eq!((&seen["samples"][0]["content"]["text"], &seen["errors"][0]["row"]), (&json!("Hi Ana"), &json!(4)));
    api.call("opt_outs.remove", json!({ "contact": "6281200000009" })).await;
    let (status, refused) = api.ask("owner", "POST", "/v1/devices/shop/blasts", news).await;
    assert_eq!((status, &refused["error"]["code"]), (422, &json!("INVALID_RECIPIENTS")));
    let people = json!([{ "to": "6281200000001" }, { "to": "6281200000009" }]);
    let blast = json!({
        "name": "News", "recipients": people, "content": { "type": "text", "text": "Hi" }, "starts_at": now() + 3600,
    });
    let id = api.call("blasts.create", blast).await["id"].clone();
    assert_eq!(api.call("blasts.pause", json!({ "id": id })).await["status"], "paused");
    api.call("blasts.resume", json!({ "id": id })).await;
    assert_eq!(api.call("blasts.get", json!({ "id": id })).await["counts"]["pending"], 2);
    assert_eq!(api.call("blasts.cancel", json!({ "id": id })).await["counts"]["cancelled"], 2);
    assert_eq!(api.call("blasts.recipients", json!({ "id": id, "after": 1 })).await[0]["n"], 2);
    assert_eq!(api.call("blasts.list", json!({})).await.as_array().unwrap().len(), 1);
    // In a_blast_goes_once_more_to_those_it_failed_for.
    api.called.insert("blasts.retry".into());
}

/// Half a minute at most, because a full machine is slow. Who waits for something that comes does not wait longer for it.
pub async fn until(what: &str, mut fits: impl AsyncFnMut() -> bool) {
    for _ in 0..3000 {
        if fits().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("this did not happen: {what}");
}

fn texts(api: &Api) -> Vec<(String, String)> {
    let sent = api.whatsapp.sent.lock();
    sent.iter().map(|o| (o.chat.clone(), o.content.text().unwrap_or_default().to_owned())).collect()
}

#[tokio::test]
async fn a_newer_setting_survives_a_rollback_without_resetting_existing_limits() {
    let mut api = Api::linked().await;
    let save = "UPDATE devices SET settings = json_object('new_chats_per_day', 3, 'ignore_groups', json('true'),
        'future_option', json_object('level', 2)) WHERE id = 'shop'";
    api.core.store.write(move |c| c.execute(save, [])).await.unwrap();
    let settings = api.call("devices.change_settings", json!({ "reconnect_tries": 4 })).await;
    assert_eq!(settings["new_chats_per_day"], 3);
    assert_eq!(settings["ignore_groups"], true);
    assert_eq!(settings["reconnect_tries"], 4);
    let read = "SELECT json_extract(settings, '$.future_option.level') FROM devices WHERE id = 'shop'";
    assert_eq!(api.core.store.read_now(|c| c.query_row(read, [], |r| r.get::<_, i64>(0))).unwrap(), 2);

    let bad = "UPDATE devices SET settings = json_set(settings, '$.new_chats_per_day', 'broken') WHERE id = 'shop'";
    api.core.store.write(move |c| c.execute(bad, [])).await.unwrap();
    assert!(api.core.device_settings("shop").is_err(), "a damaged limit cannot mean the defaults");
}

#[tokio::test]
async fn simultaneous_settings_edits_do_not_undo_one_another() {
    let api = Api::linked().await;
    let change = |patch| api.ask("owner", "PATCH", "/v1/devices/shop/settings", patch);
    let (a, b, c) = tokio::join!(
        change(json!({ "self_test_hours": 6 })),
        change(json!({ "reconnect_tries": 4 })),
        change(json!({ "new_chats_per_day": 16 })),
    );
    assert_eq!((a.0, b.0, c.0), (200, 200, 200));
    let settings = api.core.device_settings("shop").unwrap();
    assert_eq!(settings.self_test_hours, 6);
    assert_eq!(settings.reconnect_tries, Some(4));
    assert_eq!(settings.new_chats_per_day, Some(16));
}

#[tokio::test]
async fn rules_answer_once_and_opting_out_is_remembered() {
    let mut api = Api::linked().await;
    api.call("devices.change_settings", json!({ "opt_out_reply": "You get no more news." })).await;
    let price = json!({
        "name": "Price", "words": ["price"], "react": "👍", "quote": true,
        "reply": { "type": "text", "text": "Hi {{name}}, it is 5." },
    });
    api.call("rules.create", price).await;
    let welcome = json!({ "name": "Welcome", "first_only": true, "reply": { "type": "text", "text": "Welcome!" } });
    api.call("rules.create", welcome).await;
    let whatsapp = api.whatsapp.clone();
    let say = async |id: &str, text: &str| whatsapp.deliver("shop", received(id, words(text), None)).await.unwrap();
    say("R1", "What is the PRICE?").await;
    until("an answer", async || texts(&api).len() == 1).await;
    say("R2", "price again").await;
    say("R3", " Stop ").await;
    until("the opt-out answer", async || texts(&api).len() == 2).await;
    let old = Inbound { at: now() - 3600, ..received("R4", words("price"), None) };
    whatsapp.deliver("shop", old).await.unwrap();
    let late = Inbound { at: now() - 60, ..received("R0", words("start"), None) };
    whatsapp.deliver("shop", late).await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    let sent: Vec<String> = texts(&api).into_iter().map(|(_, text)| text).collect();
    assert_eq!(sent, ["Hi Ana, it is 5.", "You get no more news."]);
    assert_eq!(whatsapp.sent.lock()[0].reply.as_ref().unwrap().id, "R1");
    assert_eq!(api.call("opt_outs.list", json!({})).await[0]["source"], "message");
    assert_eq!(api.call("rules.list", json!({})).await[0]["hits"], 1);
    say("R5", "start").await;
    assert_eq!(api.call("opt_outs.list", json!({})).await, json!([]));
}

#[tokio::test]
async fn a_broken_plan_cannot_stop_the_clock_or_hide_other_schedules() {
    let mut api = Api::linked().await;
    let mut plan =
        json!({ "to": "6281200000004", "content": { "type": "text", "text": "Once" }, "first_at": now() + 600 });
    let id = api.call("schedules.create", plan.clone()).await["id"].as_str().unwrap().to_owned();
    api.core.store.write(|c| c.execute("UPDATE schedules SET plan = '{}', next_run_at = 1", [])).await.unwrap();
    plan["first_at"] = json!(now());
    api.call("schedules.create", plan).await;
    until("the other schedule", async || texts(&api).len() == 1).await;
    let broken = api.core.schedule("shop", &id).unwrap();
    assert_eq!((broken.status.as_str(), broken.next_run_at), ("failed", None));
    assert!(broken.last_error.is_some());
    assert_eq!(api.core.schedules("shop", None).await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_single_run_waits_for_the_outbox_to_be_writable() {
    let mut api = Api::linked().await;
    let fail = "CREATE TRIGGER unavailable BEFORE INSERT ON messages BEGIN SELECT raise(ABORT, 'busy'); END";
    api.core.store.write(move |c| c.execute_batch(fail)).await.unwrap();
    let soon = json!({ "to": "6281200000004", "content": { "type": "text", "text": "Once" }, "first_at": now() });
    let id = api.call("schedules.create", soon).await["id"].as_str().unwrap().to_owned();
    until("the attempt", async || api.core.schedule("shop", &id).unwrap().last_error.is_some()).await;
    let waiting = api.core.schedule("shop", &id).unwrap();
    assert_eq!((waiting.status.as_str(), waiting.runs), ("active", 0));
    assert!(waiting.next_run_at.unwrap() > now());
    assert!(texts(&api).is_empty());
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER unavailable")).await.unwrap();
    api.call("schedules.pause", json!({ "id": id })).await;
    api.call("schedules.resume", json!({ "id": id })).await;
    until("the retry", async || {
        api.core.schedule("shop", &id).unwrap().status == "completed" && texts(&api).len() == 1
    })
    .await;
    let after = api.core.schedule("shop", &id).unwrap();
    assert_eq!((after.runs, after.last_error), (1, None));
    assert_eq!(texts(&api)[0].1, "Once");
}

#[tokio::test]
async fn blasts_and_schedules_send_each_message_once() {
    let mut api = Api::linked().await;
    api.call("opt_outs.add", json!({ "contact": "6281200000002" })).await;
    let news = json!({
        "name": "News", "content": { "type": "text", "text": "Hi {{name}}" }, "interval_seconds": 1,
        "csv": "name;phone\nAna;6281200000001\nBudi;6281200000002\n\"Cici; Dewi\";6281200000003",
    });
    let id = api.call("blasts.create", news).await["id"].clone();
    let soon = json!({
        "to": "6281200000004", "content": { "type": "text", "text": "Now" }, "first_at": now(), "repeat": "hourly", "most": 1,
    });
    let schedule = api.call("schedules.create", soon).await["id"].clone();
    let mut done = Value::Null;
    until("the end of the blast", async || {
        done = api.call("blasts.get", json!({ "id": id })).await;
        done["status"] == "completed" && done["counts"]["delivered"] == 2
    })
    .await;
    assert_eq!((&done["counts"]["total"], &done["counts"]["sent"]), (&json!(2), &json!(2)));
    let ended = api.call("schedules.get", json!({ "id": schedule })).await;
    assert_eq!((&ended["status"], &ended["runs"]), (&json!("completed"), &json!(1)));
    let mut sent = texts(&api);
    sent.sort();
    let to = |n: u8, text: &str| (format!("628120000000{n}@s.whatsapp.net"), text.to_owned());
    assert_eq!(sent, [to(1, "Hi Ana"), to(3, "Hi Cici; Dewi"), to(4, "Now")]);
}

#[tokio::test]
async fn a_blast_leaves_a_question_where_it_stands() {
    let mut api = Api::linked().await;
    let ask = |id: &str, n: u8, at: i64| {
        let who = format!("628120000000{n}@s.whatsapp.net");
        Inbound { chat: who.clone(), sender: who, at, ..received(id, words("How much is it?"), None) }
    };
    for (id, n, ago) in [("Q1", 1, 60), ("Q2", 2, 30)] {
        api.whatsapp.deliver("shop", ask(id, n, now() - ago)).await.unwrap();
    }
    let news = json!({
        "name": "Sunday", "content": { "type": "text", "text": "Open on Sunday" }, "interval_seconds": 1,
        "csv": "phone\n6281200000001\n6281200000003",
    });
    let id = api.call("blasts.create", news).await["id"].clone();
    until("the end of the blast", async || api.call("blasts.get", json!({ "id": id })).await["counts"]["sent"] == 2)
        .await;
    let seen = async |api: &mut Api, wish: Value| {
        let found = api.call("chats.list", wish).await;
        let row = |c: &Value| format!("{} {}", &c["id"].as_str().unwrap()[12..13], c["last_text"].as_str().unwrap());
        found["chats"].as_array().unwrap().iter().map(row).collect::<Vec<_>>()
    };
    let (one, two) = ("1 How much is it?", "2 How much is it?");
    assert_eq!(seen(&mut api, json!({})).await, ["3 Open on Sunday", two, one], "only a new chat shows the blast");
    assert_eq!(seen(&mut api, json!({ "unanswered": true })).await, [two, one]);
    api.call("messages.send_text", json!({ "to": "6281200000001", "text": "Rp 20.000", "wait_seconds": 10 })).await;
    assert_eq!(seen(&mut api, json!({ "unanswered": true })).await, [two]);
    assert_eq!(seen(&mut api, json!({ "limit": 1 })).await, ["1 Rp 20.000"]);
}

#[tokio::test]
async fn a_committed_event_wakes_the_stream_even_if_the_caller_is_gone() {
    let api = Api::linked().await;
    let filter = wavepost::events::Filter::of(Some("message"), Some("shop".into()));
    let events = api.core.events(wavepost::ops::Caller::owner(), filter, None);
    let mut events = std::pin::pin!(events);
    api.core
        .store
        .write(|c| {
            c.execute("INSERT INTO events(device_id, event, data, at) VALUES('shop', 'message', '{}', ?1)", [now()])
        })
        .await
        .unwrap();
    let saved = tokio::time::timeout(Duration::from_secs(3), events.next()).await.unwrap().unwrap();
    assert!(saved.id.is_some());
    assert_eq!(saved.event, "message");
}

#[tokio::test]
async fn the_event_stream_continues_where_it_stopped() {
    let api = Api::linked().await;
    let get =
        |after: &str| api.http.get(format!("{}/v1/events?after={after}&events=message", api.base)).bearer_auth("owner");
    let read = async |after: &str, count: usize| {
        let mut body = get(after).send().await.unwrap().bytes_stream();
        let mut text = String::new();
        while text.matches("\nid:").count() + usize::from(text.starts_with("id:")) < count || !text.ends_with("\n\n") {
            let more = tokio::time::timeout(Duration::from_secs(5), body.next()).await.expect("events in time");
            text.push_str(std::str::from_utf8(&more.unwrap().unwrap()).unwrap());
        }
        let data = text.lines().filter_map(|l| l.strip_prefix("data:"));
        data.map(|d| serde_json::from_str::<Value>(d.trim()).unwrap()).collect::<Vec<_>>()
    };
    for n in 1..=3 {
        api.whatsapp.deliver("shop", received(&format!("E{n}"), words("x"), None)).await.unwrap();
    }
    let first = read("0", 3).await;
    let ids: Vec<&str> = first.iter().map(|e| e["data"]["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["E1", "E2", "E3"]);
    let whatsapp = api.whatsapp.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        whatsapp.deliver("shop", received("E4", words("x"), None)).await.unwrap();
    });
    let rest = read(&first[1]["id"].to_string(), 2).await;
    assert_eq!((&rest[0]["data"]["id"], &rest[1]["data"]["id"]), (&json!("E3"), &json!("E4")));

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let host = api.base.strip_prefix("http://").unwrap();
    let mut socket = tokio::net::TcpStream::connect(host).await.unwrap();
    let hello = format!(
        "GET /v1/events?after=0 HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer owner\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\
         Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
    );
    socket.write_all(hello.as_bytes()).await.unwrap();
    let mut seen = Vec::new();
    while !String::from_utf8_lossy(&seen).contains("\"E4\"") {
        let more = tokio::time::timeout(Duration::from_secs(5), socket.read_buf(&mut seen)).await;
        assert!(more.expect("frames in time").unwrap() > 0);
    }
    assert!(seen.starts_with(b"HTTP/1.1 101"));
}

#[tokio::test]
async fn webhooks_filter_and_can_be_sent_again() {
    let seen: Arc<Mutex<Vec<(HeaderMap, Value)>>> = Arc::default();
    let (record, open) = (seen.clone(), Arc::new(Mutex::new(false)));
    let gate = open.clone();
    let app = axum::Router::new().route(
        "/",
        post(move |headers: HeaderMap, body: axum::Json<Value>| async move {
            record.lock().push((headers, body.0));
            if *gate.lock() { StatusCode::OK } else { StatusCode::IM_A_TEAPOT }
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    let mut api = Api::linked().await;
    let wish = json!({ "device": "shop", "url": url, "events": ["message"], "skip_groups": true, "headers": { "X-Team": "sales" } });
    let id = api.call("webhooks.create", wish).await["id"].clone();
    let group = Inbound { chat: "120363000000000001@g.us".into(), ..received("G1", words("x"), None) };
    api.whatsapp.deliver("shop", group).await.unwrap();
    api.whatsapp.deliver("shop", received("P1", words("x"), None)).await.unwrap();
    until("a refusal in the log", async || {
        api.call("webhooks.deliveries", json!({ "id": id })).await[0]["status"] == 418
    })
    .await;
    *open.lock() = true;
    api.call("webhooks.resend_failed", json!({ "id": id })).await;
    until("the second try", async || {
        api.call("webhooks.deliveries", json!({ "id": id })).await[0]["state"] == "delivered"
    })
    .await;
    {
        let seen = seen.lock();
        assert_eq!(seen.len(), 2);
        assert!(seen.iter().all(|(h, b)| h["x-team"] == "sales" && b["payload"]["id"] == "P1"));
    }

    // The receiver lost its data. Everything since a moment comes again, also what it had accepted.
    let ago = |seconds: i64| wavepost::core::now() - seconds;
    let again = api.call("webhooks.resend_failed", json!({ "id": id, "since": ago(60) })).await;
    assert_eq!(again["count"], 1, "the group is left out as always");
    until("it comes once more", async || seen.lock().len() == 3).await;
    {
        let seen = seen.lock();
        assert_eq!(seen[1].1, seen[2].1, "with the time it happened");
        assert_ne!(seen[1].0["x-webhook-request-id"], seen[2].0["x-webhook-request-id"]);
    }
    for (none, why) in [
        (json!({ "id": id, "since": ago(60), "events": ["message.ack"] }), "another event"),
        (json!({ "id": id, "since": ago(60), "until": ago(30) }), "another time"),
    ] {
        assert_eq!(api.call("webhooks.resend_failed", none).await["count"], 0, "{why}");
    }
    let path = format!("/v1/webhooks/{}/resend", id.as_str().unwrap());
    let (status, _) = api.ask("owner", "POST", &path, json!({ "events": ["message"] })).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn a_blast_waits_while_whatsapp_limits_the_number() {
    let mut api = Api::linked().await;
    api.call("messages.send_text", json!({ "to": "6281200000463", "text": "Hi", "wait_seconds": 5 })).await;
    until("the limit", async || api.core.device("shop").await.unwrap().restricted_until.is_some()).await;
    let blast = json!({
        "name": "News", "recipients": [{ "to": "6281200000001" }], "content": { "type": "text", "text": "Hi" },
    });
    let id = api.call("blasts.create", blast).await["id"].as_str().unwrap().to_owned();
    until("a rest", async || api.core.blast("shop", &id).unwrap().status == "paused").await;
    let (status, refused) =
        api.ask("owner", "POST", &format!("/v1/devices/shop/blasts/{id}/resume"), Value::Null).await;
    assert_eq!((status, &refused["error"]["code"]), (409, &json!("NUMBER_LIMITED")), "{refused}");
    assert_eq!(api.core.blast("shop", &id).unwrap().status, "paused");
}

#[tokio::test]
async fn a_blast_stops_after_five_failures_in_a_row() {
    let mut api = Api::linked().await;
    // From now on nothing arrives.
    let lost = "CREATE TRIGGER lost AFTER UPDATE OF state ON messages WHEN new.state >= 2
        BEGIN UPDATE messages SET state = -1, error = 'lost' WHERE seq = new.seq; END";
    api.core.store.write(move |c| c.execute_batch(lost)).await.unwrap();
    let people: Vec<Value> = (1..=8).map(|n| json!({ "to": format!("628120000000{n}") })).collect();
    let text = json!({ "type": "text", "text": "Hi" });
    let blast = json!({ "name": "News", "recipients": people, "content": text, "interval_seconds": 1 });
    let id = api.call("blasts.create", blast).await["id"].as_str().unwrap().to_owned();
    until("the stop", async || api.core.blast("shop", &id).unwrap().status == "paused").await;
    let stopped = api.call("blasts.get", json!({ "id": id })).await;
    assert_eq!((&stopped["counts"]["failed"], &stopped["counts"]["pending"]), (&json!(5), &json!(3)), "{stopped}");
    assert!(stopped["last_error"].as_str().unwrap().starts_with("The last 5 messages failed."), "{stopped}");
    // Once the cause is gone, it goes on with the others.
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER lost")).await.unwrap();
    api.call("blasts.resume", json!({ "id": id })).await;
    until("the end", async || api.core.blast("shop", &id).unwrap().status == "completed").await;
    assert_eq!(api.core.blast("shop", &id).unwrap().counts.sent, 3);
}

#[tokio::test]
async fn a_blast_goes_once_more_to_those_it_failed_for() {
    let mut api = Api::linked().await;
    let people = |numbers: &[&str]| numbers.iter().map(|to| json!({ "to": to })).collect::<Vec<_>>();
    let text = json!({ "type": "text", "text": "Hi" });
    let first = people(&["6281200000001", "6281200000002", "6281200000003"]);
    let blast = json!({ "name": "News", "recipients": first, "content": text, "interval_seconds": 1 });
    let id = api.call("blasts.create", blast).await["id"].as_str().unwrap().to_owned();
    until("the end", async || api.core.blast("shop", &id).unwrap().status == "completed").await;
    let nothing = format!("/v1/devices/shop/blasts/{id}/retry");
    let (status, no) = api.ask("owner", "POST", &nothing, Value::Null).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("NOTHING_FAILED")));

    // The second person did not get it.
    let sql = "UPDATE messages SET state = -1, error = 'lost' WHERE chat = '6281200000002@s.whatsapp.net'";
    api.core.store.write(move |c| c.execute(sql, [])).await.unwrap();
    assert_eq!(api.core.blast("shop", &id).unwrap().counts.failed, 1);
    let before = api.whatsapp.sent.lock().len();
    let again = api.call("blasts.retry", json!({ "id": id })).await;
    assert_eq!((&again["status"], &again["counts"]["pending"]), (&json!("running"), &json!(1)));
    until("the end", async || api.core.blast("shop", &id).unwrap().status == "completed").await;
    let counts = api.core.blast("shop", &id).unwrap().counts;
    assert_eq!((counts.sent, counts.failed, counts.total), (3, 0, 3));
    let chats: Vec<String> = api.whatsapp.sent.lock()[before..].iter().map(|s| s.chat.clone()).collect();
    assert_eq!(chats, ["6281200000002@s.whatsapp.net"]);

    // The next one leaves them out.
    let more = people(&["6281200000001", "6281200000002", "6281200000004"]);
    let next = json!({ "name": "More", "recipients": more, "content": text, "skip_blasts": [id] });
    let seen = api.call("blasts.preview", next.clone()).await;
    assert_eq!((&seen["valid"], &seen["had_earlier"]), (&json!(1), &json!(2)));
    let mut wrong = next;
    wrong["skip_blasts"] = json!(["none"]);
    assert_eq!(api.ask("owner", "POST", "/v1/devices/shop/blasts/preview", wrong).await.0, 404);
}

#[tokio::test]
async fn a_delivery_says_where_it_went_and_whom_it_is_about() {
    let mut api = Api::linked().await;
    let url = "http://me:hidden@127.0.0.1:9/orders?token=hidden";
    let id = api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await["id"].clone();
    api.call("contacts.save", json!({ "contact": "6281234567890", "name": "Ana" })).await;
    api.whatsapp.deliver("shop", received("N1", words("hello"), None)).await.unwrap();
    until("one try", async || {
        let hooks = api.core.list_webhooks(None).await.unwrap();
        hooks[0].last.as_ref().is_some_and(|last| last.state == "waiting" && last.error.is_some())
    })
    .await;
    let sent = api.call("webhooks.deliveries", json!({ "id": id })).await;
    assert_eq!((&sent[0]["url"], &sent[0]["name"]), (&json!("http://127.0.0.1:9/orders"), &json!("Ana")));
    let story = api.call("messages.story", json!({ "id": "N1" })).await;
    assert_eq!(story["webhooks"][0]["url"], "http://127.0.0.1:9/orders");

    // The names come with the messages, so that nobody has to ask for each person.
    let found = api.call("messages.list", json!({})).await;
    assert_eq!(found["names"], json!({ "6281234567890@s.whatsapp.net": "Ana" }));
    let found = api.call("messages.search", json!({ "query": "hello" })).await;
    assert_eq!(found["names"], json!({ "6281234567890@s.whatsapp.net": "Ana" }));
    // Also of somebody who never wrote back, so that WhatsApp told no name.
    api.call("contacts.save", json!({ "contact": "6281200000009", "name": "Eka" })).await;
    api.call("messages.send_text", json!({ "to": "6281200000009", "text": "Hi", "wait_seconds": 5 })).await;
    let found = api.call("messages.list", json!({ "chat": "6281200000009" })).await;
    assert_eq!(found["names"], json!({ "6281200000009@s.whatsapp.net": "Eka" }));

    // A webhook that is gone is no longer part of what happened to a message.
    api.call("webhooks.delete", json!({ "id": id })).await;
    assert_eq!(api.call("messages.story", json!({ "id": "N1" })).await["webhooks"], json!([]));
}

#[tokio::test]
async fn nothing_goes_to_an_address_that_was_removed() {
    let mut seen: Vec<Arc<Mutex<Vec<String>>>> = Vec::new();
    let mut urls = Vec::new();
    for answer in [StatusCode::IM_A_TEAPOT, StatusCode::OK] {
        let record = Arc::<Mutex<Vec<String>>>::default();
        seen.push(record.clone());
        let take = move |body: axum::Json<Value>| async move {
            record.lock().push(body.0["payload"]["id"].as_str().unwrap_or_default().to_owned());
            answer
        };
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        urls.push(format!("http://{}/", socket.local_addr().unwrap()));
        tokio::spawn(async { axum::serve(socket, axum::Router::new().route("/", post(take))).await });
    }
    let (refuses, takes) = (urls[0].as_str(), urls[1].as_str());
    let got = |which: usize| seen[which].lock().clone();
    let mut api = Api::linked().await;
    let waiting =
        async |api: &Api| api.core.deliveries(None, Some("waiting".into()), None, None, 50).await.unwrap().len();

    // Of two addresses one goes. What waited for it ends, and the other gets nothing twice.
    let both = json!({ "url": format!("{refuses}, {takes}"), "events": ["message"] });
    let id = api.call("webhooks.create", both).await["id"].clone();
    api.whatsapp.deliver("shop", received("A1", words("x"), None)).await.unwrap();
    until("both were asked", async || (got(0).len(), got(1).len()) == (1, 1) && waiting(&api).await == 1).await;
    api.call("webhooks.update", json!({ "id": id, "url": takes })).await;
    assert_eq!(waiting(&api).await, 0);
    let story = api.call("webhooks.deliveries", json!({ "id": id, "state": "failed" })).await;
    assert_eq!(story[0]["error"], "The webhook or its address was removed.");

    // A wrong address is put right: what waited goes to the new one.
    api.call("webhooks.delete", json!({ "id": id })).await;
    let id = api.call("webhooks.create", json!({ "url": refuses, "events": ["message"] })).await["id"].clone();
    api.whatsapp.deliver("shop", received("A2", words("x"), None)).await.unwrap();
    until("the refusal", async || got(0).len() == 2 && waiting(&api).await == 1).await;
    api.call("webhooks.update", json!({ "id": id, "url": takes })).await;
    api.call("webhooks.resend_failed", json!({ "id": id })).await;
    until("the new address has it", async || got(1).contains(&"A2".to_owned())).await;

    // The webhook itself goes, and one with the same name comes back later with another address.
    api.call("webhooks.delete", json!({ "id": id })).await;
    api.call("devices.set_webhook", json!({ "url": refuses, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("A3", words("x"), None)).await.unwrap();
    until("the refusal", async || got(0).contains(&"A3".to_owned()) && waiting(&api).await == 1).await;
    api.call("webhooks.delete", json!({ "id": "device:shop" })).await;
    assert_eq!(waiting(&api).await, 0, "nothing waits for a webhook that is gone");
    api.call("devices.set_webhook", json!({ "url": takes, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("A4", words("x"), None)).await.unwrap();
    until("the next one", async || got(1).contains(&"A4".to_owned())).await;
    assert_eq!(
        (got(0), got(1)),
        (vec!["A1".into(), "A2".into(), "A3".into()], ["A1", "A2", "A4"].map(String::from).to_vec())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stream_ends_with_the_key_that_opened_it() {
    let mut api = Api::linked().await;
    let mut key = async |ends: Option<i64>| {
        let new = json!({ "name": "Screen", "permissions": ["read"], "expires_at": ends });
        let made = api.call("keys.create", new).await;
        (made["id"].as_str().unwrap().to_owned(), made["secret"].as_str().unwrap().to_owned())
    };
    let (id, secret) = key(None).await;
    let (_, short) = key(Some(now() + 2)).await;
    let path = "/v1/events?events=message";
    let mut socket = crate::calls::socket(&api, path, Some(&secret)).await;
    let mut timed = crate::calls::socket(&api, path, Some(&short)).await;
    let mut other = crate::calls::socket(&api, path, Some("owner")).await;
    let lines = api.http.get(format!("{}{path}", api.base)).bearer_auth(&secret).send().await.unwrap();

    let says = |m: Option<Message>, id: &str| matches!(m, Some(Message::Text(text)) if text.contains(id));
    api.whatsapp.deliver("shop", received("BEFORE", words("x"), None)).await.unwrap();
    for open in [&mut socket, &mut timed, &mut other] {
        assert!(says(crate::calls::next(open).await, "BEFORE"));
    }
    assert_eq!(api.ask("owner", "DELETE", &format!("/v1/keys/{id}"), Value::Null).await.0, 200);
    api.whatsapp.deliver("shop", received("AFTER", words("x"), None)).await.unwrap();

    let ended = |m: Option<Message>| matches!(m, Some(Message::Close(Some(why))) if u16::from(why.code) == 1008);
    assert!(ended(crate::calls::next(&mut socket).await), "a removed key goes on listening");
    let all = tokio::time::timeout(Duration::from_secs(5), lines.text()).await.expect("the stream ends").unwrap();
    assert!(all.contains("BEFORE") && !all.contains("AFTER"), "{all}");
    // The others are not disturbed, and the one with an end date closes by itself.
    assert!(says(crate::calls::next(&mut other).await, "AFTER"));
    let mut last = crate::calls::next(&mut timed).await;
    if says(last.clone(), "AFTER") {
        last = crate::calls::next(&mut timed).await;
    }
    assert!(ended(last), "a key that ran out goes on listening");
}

#[tokio::test]
async fn a_text_is_tried_on_the_automatic_answers_without_sending() {
    let mut api = Api::linked().await;
    let reply = |text: &str| json!({ "type": "text", "text": text });
    for rule in [
        json!({ "name": "Off", "words": ["open"], "paused": true, "reply": reply("Off") }),
        json!({ "name": "Groups", "words": ["open"], "chats": "groups", "reply": reply("Group") }),
        json!({ "name": "Hours", "words": ["open"], "reply": reply("Hi {{name}}, from nine.") }),
        json!({ "name": "Rest", "reply": reply("One moment.") }),
    ] {
        api.call("rules.create", rule).await;
    }
    let tried = api.call("rules.test", json!({ "text": "Are you OPEN today?" })).await;
    let fits = |tried: &Value| tried.as_array().unwrap().iter().map(|t| t["fits"] == true).collect::<Vec<_>>();
    assert_eq!(fits(&tried), [false, false, true, false], "{tried}");
    assert_eq!(tried[2]["reply"]["text"], "Hi Ana, from nine.");
    assert_eq!((&tried[0]["why"], &tried[1]["why"]), (&json!("It is off."), &json!("It listens only in groups.")));
    assert_eq!(fits(&api.call("rules.test", json!({ "text": "Thanks" })).await), [false, false, false, true]);
    assert_eq!(
        fits(&api.call("rules.test", json!({ "text": "open", "group": true })).await),
        [false, true, false, false]
    );

    // Nothing went out, and no rule counted it.
    let rules = api.call("rules.list", json!({})).await;
    assert!(rules.as_array().unwrap().iter().all(|r| r["hits"] == 0), "{rules}");
    assert_eq!(api.call("messages.list", json!({ "from_me": true })).await["messages"], json!([]));
}

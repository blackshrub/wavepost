//! What receivers of webhooks asked for most: files inside the event, a choice of events, and nothing left untold.

use std::sync::Arc;

use axum::routing::post;
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::{ChatChange, Inbound, LinkEvent, fake::Fake};
use wavepost::keep::Keep;

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, sample, words};
use crate::payloads::media;

const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const GROUP: &str = "120363000000000001@g.us";

pub type Heard = Arc<Mutex<Vec<Value>>>;

/// A receiver that takes everything, and its address.
pub async fn receiver() -> (Heard, String) {
    let heard = Heard::default();
    let record = heard.clone();
    let app = axum::Router::new().route("/", post(async move |body: axum::Json<Value>| record.lock().push(body.0)));
    let app = app.layer(axum::extract::DefaultBodyLimit::disable());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    (heard, url)
}

fn ids(heard: &Heard) -> Vec<String> {
    heard.lock().iter().map(|b| b["payload"]["id"].as_str().unwrap_or_default().to_owned()).collect()
}

fn photo(id: &str) -> Inbound {
    let content =
        Content::Image { file: media("image/jpeg"), caption: Some("Here".into()), view_once: false, compress: false };
    Inbound { raw: Some(sample("photo.jpg")), ..received(id, content, None) }
}

#[tokio::test]
async fn a_webhook_holds_the_file_when_asked() {
    use base64::Engine;
    let mut api = Api::linked().await;
    let ((with, url), (without, plain)) = (receiver().await, receiver().await);
    api.call("webhooks.create", json!({ "url": url, "events": ["message"], "embed_files_mb": 5 })).await;
    api.call("webhooks.create", json!({ "url": plain, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", photo("P1")).await.unwrap();
    api.whatsapp.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    until("both receivers hear both", async || with.lock().len() == 2 && without.lock().len() == 2).await;

    let (with, without) = (with.lock().clone(), without.lock().clone());
    let file = &with[0]["payload"]["file"];
    let bytes = base64::prelude::BASE64_STANDARD.decode(file["base64"].as_str().unwrap()).unwrap();
    assert_eq!((bytes, &file["mime"]), (sample("photo.jpg"), &json!("image/jpeg")));
    assert_eq!((&with[0]["payload"]["body"], &with[1]["payload"]["file"]), (&json!("Here"), &Value::Null));
    assert!(without[0]["payload"]["file"].is_null() && without[0]["payload"]["image"].is_object());
}

#[tokio::test]
async fn a_webhook_holds_the_original_message_when_asked() {
    let mut api = Api::linked().await;
    let ((with, url), (without, plain)) = (receiver().await, receiver().await);
    let hook = api.call("webhooks.create", json!({ "url": url, "events": ["message"], "embed_raw": true })).await;
    api.call("webhooks.create", json!({ "url": plain, "events": ["message"] })).await;
    let original = json!({ "extendedTextMessage": { "text": "Hello", "contextInfo": { "isForwarded": true } } });
    let raw = Some(wavepost::form::write(&original).unwrap());
    api.whatsapp.deliver("shop", Inbound { raw, ..received("T1", words("Hello"), None) }).await.unwrap();
    until("both receivers hear it", async || with.lock().len() == 1 && without.lock().len() == 1).await;

    let told = with.lock()[0]["payload"].clone();
    assert_eq!((&told["body"], &told["raw"]), (&json!("Hello"), &original));
    assert_eq!(told["raw"], api.call("messages.raw", json!({ "id": "T1" })).await["message"]);
    assert_eq!(without.lock()[0]["payload"].get("raw"), None, "nobody asked for it there");
    let log = api.call("webhooks.deliveries", json!({ "id": hook["id"] })).await;
    assert_eq!((&log[0]["body"]["payload"]["id"], log[0]["body"]["payload"].get("raw")), (&json!("T1"), None));
}

/// The receiver never takes anything, and the address says how patient its webhook is.
#[tokio::test]
async fn a_webhook_is_tried_as_often_as_it_says() {
    use axum::extract::Path;
    use axum::http::{HeaderMap, StatusCode};
    let mut api = Api::linked().await;
    let tries = Arc::new(Mutex::new(Vec::new()));
    let record = tries.clone();
    let refuse = async move |Path(who): Path<String>, headers: HeaderMap, body: axum::Json<Value>| {
        let text = |v: &str| v.to_owned();
        let attempt = text(headers["x-webhook-attempt"].to_str().unwrap());
        record.lock().push((who, text(body["event"].as_str().unwrap()), attempt));
        StatusCode::INTERNAL_SERVER_ERROR
    };
    let app = axum::Router::new().route("/{who}", post(refuse));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });

    let mut hooks = Vec::new();
    for (who, retries) in [("never", 0), ("once", 1)] {
        let wish = json!({ "url": format!("{base}/{who}"), "events": ["message", "device.removed"], "retries": retries,
            "retry_wait_seconds": 1 });
        hooks.push((api.call("webhooks.create", wish).await["id"].clone(), retries + 1));
    }
    api.whatsapp.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    // This one is sent from memory, with waits of its own.
    assert_eq!(api.ask("owner", "POST", "/v1/devices", json!({ "id": "till" })).await.0, 201);
    assert!(api.ask("owner", "DELETE", "/v1/devices/till", Value::Null).await.0 < 300);

    for (id, calls) in hooks {
        until("the event is given up", async || {
            let log = api.call("webhooks.deliveries", json!({ "id": id })).await;
            log[0]["state"] == "failed" && log[0]["attempts"] == calls && log[0]["next_at"].is_null()
        })
        .await;
    }
    let of = |who: &str, event: &str| {
        let tries = tries.lock();
        tries.iter().filter(|t| t.0 == who && t.1 == event).map(|t| t.2.clone()).collect::<Vec<_>>()
    };
    until("the removed number is told again", async || of("once", "device.removed").len() == 2).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    for event in ["message", "device.removed"] {
        assert_eq!(
            (of("never", event), of("once", event)),
            (vec!["1".into()], vec!["1".into(), "2".into()]),
            "{event}"
        );
    }

    for (field, value) in [("retries", 101), ("retry_wait_seconds", 0), ("retry_wait_seconds", 28801)] {
        let (status, no) = api.ask("owner", "POST", "/v1/webhooks", json!({ "url": base, field: value })).await;
        let text = no["error"]["message"].as_str().unwrap_or_default();
        assert!(status == 400 && text.starts_with(field), "{status} {no}");
    }
}

#[tokio::test]
async fn the_server_does_not_call_itself_well_while_calls_and_messages_fail() {
    let mut api = Api::linked().await;
    let fact = async |api: &mut Api, about: &str| {
        let facts = api.call("server.health", json!({})).await["facts"].clone();
        facts.as_array().unwrap().iter().find(|f| f["about"] == about).cloned().unwrap_or_default()
    };
    assert!(fact(&mut api, "webhooks").await.is_null() && fact(&mut api, "messages").await.is_null());
    let hook = api.call("webhooks.create", json!({ "url": "http://127.0.0.1:1/", "events": ["message"] })).await;
    api.call("webhooks.test", json!({ "id": hook["id"] })).await;
    api.whatsapp.deliver("shop", received("Q1", words("Are you open?"), None)).await.unwrap();
    until("the call that failed", async || fact(&mut api, "webhooks").await["state"] == "attention").await;
    api.call("messages.send_text", json!({ "to": "6281200000463", "text": "Hello", "wait_seconds": 10 })).await;
    let seen = fact(&mut api, "messages").await;
    assert_eq!(
        (&seen["state"], &seen["text"]),
        (&json!("attention"), &json!("1 of 1 messages of the last day failed."))
    );
    // One that rests on purpose is no fault.
    api.call("webhooks.update", json!({ "id": hook["id"], "paused": true })).await;
    assert!(fact(&mut api, "webhooks").await.is_null());
}

#[tokio::test]
async fn a_webhook_takes_only_the_chats_and_kinds_it_wants() {
    let mut api = Api::linked().await;
    let ((groups, a), (people, b), (texts, c)) = (receiver().await, receiver().await, receiver().await);
    let nowhere = json!({ "skip_direct": true, "skip_channels": true, "skip_statuses": true });
    let mut wish = nowhere;
    (wish["url"], wish["events"]) = (json!(a), json!(["message"]));
    api.call("webhooks.create", wish).await;
    api.call("webhooks.create", json!({ "url": b, "events": ["message"], "skip_groups": true, "skip_statuses": true }))
        .await;
    api.call("webhooks.create", json!({ "url": c, "events": ["message"], "kinds": ["text"] })).await;
    let at = |id: &str, chat: &str| Inbound { chat: chat.into(), ..received(id, words("Hello"), None) };
    for message in [at("GROUP", GROUP), at("STATUS", "status@broadcast"), photo("PHOTO"), at("TEXT", FRIEND_JID)] {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    until("each hears its own", async || ids(&texts).len() == 3 && ids(&people).len() == 2 && !ids(&groups).is_empty())
        .await;
    assert_eq!(ids(&groups), ["GROUP"]);
    assert_eq!(ids(&people), ["PHOTO", "TEXT"]);
    assert_eq!(ids(&texts), ["GROUP", "STATUS", "TEXT"]);
}

#[tokio::test]
async fn a_webhook_for_one_answer_takes_it_and_goes_away() {
    let (usual, url) = receiver().await;
    let mut api = Api::set(Arc::default(), |s| s.webhook_url = Some(url)).await.link().await;
    let (answer, url) = receiver().await;
    let ask = json!({ "device": "shop", "url": url, "events": ["message"], "chats": [FRIEND_JID], "once": true });
    let id = api.call("webhooks.create", ask).await["id"].clone();
    // The test does not count as the answer.
    api.call("webhooks.test", json!({ "id": id })).await;
    let other = "6281200000077@s.whatsapp.net";
    let from = |id: &str, chat: &str| Inbound { chat: chat.into(), ..received(id, words("Yes"), None) };
    for message in [from("OTHER", other), from("ANSWER", FRIEND_JID), from("LATER", FRIEND_JID)] {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    let path = format!("/v1/webhooks/{}", id.as_str().unwrap());
    until("the webhook is gone", async || api.ask("owner", "GET", &path, Value::Null).await.0 == 404).await;
    let messages = |heard: &Heard| {
        let heard = heard.lock().clone();
        let only = heard.iter().filter(|b| b["event"] == "message");
        only.map(|b| b["payload"]["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    until("the usual one hears all", async || messages(&usual).len() == 3).await;
    assert_eq!(messages(&answer), ["ANSWER"], "one event, and the usual webhook goes on beside it");

    let old = json!({ "url": "https://example.com", "until": 1000 });
    let (status, why) = api.ask("owner", "POST", "/v1/webhooks", old).await;
    assert!(status == 400 && why["error"]["message"].as_str().unwrap().starts_with("until"), "{why}");
    let short = json!({ "url": "https://example.com", "until": now() + 60 });
    let id = api.call("webhooks.create", short).await["id"].clone();
    api.core.sweep(now() + 61).await.unwrap();
    let left = api.call("webhooks.list", json!({})).await;
    assert!(!left.to_string().contains(id.as_str().unwrap()), "{left}");
}

#[tokio::test]
async fn own_messages_are_told_with_where_they_were_written() {
    let mut api = Api::linked().await;
    let ((heard, url), (every, all)) = (receiver().await, receiver().await);
    api.call("webhooks.create", json!({ "url": url, "events": ["message", "message.sent"] })).await;
    // A bot that answers everything it hears must not hear its own answers.
    api.call("webhooks.create", json!({ "url": all })).await;
    let sent = json!({ "to": FRIEND_JID, "text": "By a program", "metadata": { "order": 7 } });
    let sent = api.call("messages.send_text", sent).await;
    until("the program's message", async || heard.lock().len() == 1).await;
    let by_hand = Inbound { from_me: true, ..received("HAND", words("By hand"), None) };
    api.whatsapp.deliver("shop", by_hand).await.unwrap();
    api.whatsapp.deliver("shop", received("THEIRS", words("Thanks"), None)).await.unwrap();
    until("all three", async || heard.lock().len() == 3 && ids(&every).contains(&"THEIRS".to_owned())).await;
    assert!(every.lock().iter().all(|b| b["event"] != "message.sent"));

    let heard = heard.lock().clone();
    let said = |n: usize, field: &str| heard[n]["payload"][field].clone();
    assert_eq!(
        (&heard[0]["event"], said(0, "id"), said(0, "source")),
        (&json!("message.sent"), sent["id"].clone(), json!("api"))
    );
    assert_eq!((said(0, "body"), said(0, "metadata")), (json!("By a program"), json!({ "order": 7 })));
    assert_eq!((said(1, "source"), said(1, "is_from_me")), (json!("phone"), json!(true)));
    assert_eq!((said(2, "source"), said(2, "is_from_me")), (Value::Null, json!(false)));
    assert!(heard.iter().all(|b| b["device_id"] == "shop" && b["device_jid"].is_string()), "{heard:?}");
}

#[tokio::test]
async fn a_new_chat_and_every_change_of_it_are_told() {
    let mut api = Api::linked().await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["message", "chat.*", "contact.*"] })).await;
    api.whatsapp.deliver("shop", received("M1", words("Hello"), None)).await.unwrap();
    api.whatsapp.deliver("shop", received("M2", words("Anyone?"), None)).await.unwrap();
    let phone = |change, old| LinkEvent::Chat { chat: FRIEND_JID.into(), change, old };
    // The phone lists what is archived after linking. Nobody archived anything then.
    api.whatsapp.tell("shop", phone(ChatChange::Archived(true), true)).await;
    api.whatsapp.tell("shop", phone(ChatChange::Archived(false), false)).await;
    api.call("chats.archive", json!({ "chat": FRIEND_JID })).await;
    let data = json!({ "id": FRIEND_JID, "old_id": "6281000000000@s.whatsapp.net" });
    api.whatsapp.tell("shop", LinkEvent::Person { event: "contact.number_changed", data }).await;
    until("five events", async || heard.lock().len() == 5).await;

    let heard = heard.lock().clone();
    assert_eq!((&heard[0]["payload"]["new_chat"], &heard[1]["payload"]["new_chat"]), (&json!(true), &Value::Null));
    assert_eq!((&heard[2]["event"], &heard[2]["payload"]["archived"]), (&json!("chat.changed"), &json!(false)));
    assert_eq!((&heard[3]["payload"]["chat_id"], &heard[3]["payload"]["archived"]), (&json!(FRIEND_JID), &json!(true)));
    assert_eq!(heard[4]["event"], "contact.number_changed");
}

#[tokio::test]
async fn labels_set_here_and_new_devices_are_told() {
    let mut api = Api::linked().await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["label.*", "device.created"] })).await;
    api.call("labels.save", json!({ "label": "3", "name": "Paid", "color": 2 })).await;
    api.call("labels.add", json!({ "label": "3", "chat": FRIEND_JID })).await;
    api.call("devices.create", json!({ "id": "second" })).await;
    until("three events", async || heard.lock().len() == 3).await;
    let mut heard = heard.lock().clone();
    heard.sort_by_key(|b| b["event"].to_string());
    assert_eq!((&heard[0]["event"], &heard[0]["device_id"]), (&json!("device.created"), &json!("second")));
    assert_eq!((&heard[2]["event"], &heard[2]["payload"]["name"]), (&json!("label.edit"), &json!("Paid")));
    let label = &heard[1]["payload"];
    assert_eq!(
        (&label["label_id"], &label["chat_id"], &label["labeled"]),
        (&json!("3"), &json!(FRIEND_JID), &json!(true))
    );
}

#[tokio::test]
async fn a_webhook_gives_the_messages_of_a_chat_in_one_event() {
    let (single, plain) = receiver().await;
    let (several, url) = receiver().await;
    let mut api = Api::set(Arc::default(), |s| s.webhook_url = None).await.link().await;
    api.call("webhooks.create", json!({ "url": plain, "events": ["message"] })).await;
    let wish =
        json!({ "url": url, "events": ["message", "message.reaction"], "collect_seconds": 2, "embed_files_mb": 1 });
    let id = api.call("webhooks.create", wish).await["id"].clone();
    let other = "6281200000077@s.whatsapp.net";
    let from = |id: &str, chat: &str| Inbound { chat: chat.into(), ..received(id, words(id), None) };
    for message in [from("A1", FRIEND_JID), from("B1", other), from("A2", FRIEND_JID), from("A3", FRIEND_JID)] {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    // Who wants every message for itself does not wait, and what is collected stands in the queue meanwhile.
    until("the plain one hears four", async || ids(&single).len() == 4).await;
    assert!(single.lock().iter().all(|b| b["payload"]["messages"].is_null()), "nothing changes without the setting");
    assert!(several.lock().is_empty(), "it waits for more");
    let waiting = api.call("webhooks.deliveries", json!({ "id": id, "state": "waiting" })).await;
    assert_eq!(
        waiting.as_array().unwrap().len(),
        2,
        "one for each chat, and a stop of the program loses none: {waiting}"
    );

    until("both chats came", async || several.lock().len() == 2).await;
    let heard = several.lock().clone();
    let all = |chat: &str| -> Vec<String> {
        let one = heard.iter().find(|b| b["payload"]["chat_id"] == chat).unwrap();
        let list = one["payload"]["messages"].as_array().unwrap();
        list.iter().map(|m| m["body"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!((all(FRIEND_JID), all(other)), (vec!["A1".into(), "A2".into(), "A3".into()], vec!["B1".to_owned()]));

    // The next message begins a new event.
    api.whatsapp.deliver("shop", from("A4", FRIEND_JID)).await.unwrap();
    until("the next event", async || several.lock().len() == 3).await;
    assert_eq!(several.lock()[2]["payload"]["messages"].as_array().unwrap().len(), 1);
    let much = json!({ "url": "https://example.com", "collect_seconds": 61 });
    let (status, why) = api.ask("owner", "POST", "/v1/webhooks", much).await;
    assert!(status == 400 && why["error"]["message"].as_str().unwrap().starts_with("collect_seconds"), "{why}");
}

#[tokio::test]
async fn somebody_with_a_username_is_named_in_the_event() {
    let (heard, url) = receiver().await;
    let mut api = Api::set(Arc::default(), |s| s.webhook_url = Some(url)).await.link().await;
    let hidden = "99887766@lid";
    let from = |id: &str, username: Option<&str>| Inbound {
        chat: hidden.into(),
        sender: hidden.into(),
        name: String::new(),
        username: username.map(str::to_owned),
        ..received(id, words("Hello"), None)
    };
    for message in [from("ONE", Some("ana.rahma")), from("TWO", None)] {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    until("both", async || heard.lock().iter().filter(|b| b["event"] == "message").count() == 2).await;
    for body in heard.lock().iter().filter(|b| b["event"] == "message") {
        let who = &body["payload"];
        assert_eq!((&who["from_username"], &who["sender_display_name"]), (&json!("ana.rahma"), &json!("@ana.rahma")));
    }
    assert_eq!(api.call("contacts.get", json!({ "contact": hidden })).await["username"], "ana.rahma");
}

#[tokio::test]
async fn a_name_that_is_no_event_is_refused_with_the_right_one() {
    let api = Api::linked().await;
    let make = async |events: Value| {
        let body = json!({ "url": "http://127.0.0.1:9/", "events": events });
        let (status, body) = api.ask("owner", "POST", "/v1/webhooks", body).await;
        (status, body["error"]["message"].as_str().unwrap_or_default().to_owned())
    };
    for (wrong, right) in
        [("group-participants", "group.participants"), ("messages", "message"), ("call.offered", "call.offer")]
    {
        let (status, text) = make(json!(["message", wrong])).await;
        assert!(status == 400 && text.contains(wrong) && text.contains(right), "{status} {text}");
    }
    assert!(make(json!(["nothing.*"])).await.1.contains("message.*"));
    assert_eq!(make(json!(["message.*", " Group.Info ", "newsletter.joined", "presence"])).await.0, 201);
}

#[tokio::test]
async fn the_webhook_from_the_settings_is_listed_and_changed_only_there() {
    let api = Api::set(Arc::new(wavepost::engine::fake::Fake::default()), |s| {
        (s.webhook_url, s.webhook_secret) = (Some("http://127.0.0.1:9/in".into()), "shh".into());
    });
    let mut api = api.await.link().await;
    let all = api.call("webhooks.list", json!({})).await;
    let one = &all[0];
    assert_eq!(
        (&one["id"], &one["from_environment"], &one["has_secret"]),
        (&json!("server"), &json!(true), &json!(true))
    );
    assert!(one["url"] == "http://127.0.0.1:9/in" && !all.to_string().contains("shh"), "{all}");
    assert_eq!(api.call("webhooks.get", json!({ "id": "server" })).await["from_environment"], true);
    for (method, body) in [("PATCH", json!({ "url": "http://127.0.0.1:9/other" })), ("DELETE", Value::Null)] {
        let (status, answer) = api.ask("owner", method, "/v1/webhooks/server", body).await;
        let text = answer["error"]["message"].as_str().unwrap_or_default();
        assert!(status == 409 && text.contains("WAVEPOST_WEBHOOK"), "{status} {answer}");
    }
}

#[tokio::test]
async fn a_webhook_that_asks_gets_qr_codes_and_hears_of_a_removed_number() {
    let api = Api::start().await;
    // A code that was scanned is used up, and its picture goes with it.
    api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    let ((asks, url), (all, plain)) = (receiver().await, receiver().await);
    for (url, events) in [(url, json!(["device.*"])), (plain, json!([]))] {
        let (status, made) = api.ask("owner", "POST", "/v1/webhooks", json!({ "url": url, "events": events })).await;
        assert_eq!(status, 201, "{made}");
    }
    let (status, _) = api.ask("owner", "POST", "/v1/devices", json!({ "id": "till" })).await;
    assert_eq!(status, 201);
    let (_, scan) = api.ask("owner", "GET", "/v1/devices/till/qr", Value::Null).await;
    let told = |heard: &Heard, name: &str| heard.lock().iter().find(|e| e["event"] == name).cloned();
    until("the code comes", async || told(&asks, "device.qr").is_some()).await;
    let code = told(&asks, "device.qr").unwrap()["payload"].clone();
    for field in ["code", "picture", "expires_at"] {
        assert_eq!(code[field], scan[field], "{field}");
    }
    use base64::Engine;
    let png = code["png"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap();
    let png = base64::prelude::BASE64_STANDARD.decode(png).unwrap();
    let shown = api.http.get(format!("{}{}", api.base, code["picture"].as_str().unwrap())).send().await.unwrap();
    assert_eq!(png, shown.bytes().await.unwrap(), "the picture inside is the one behind the address");

    let mut stream = crate::calls::socket(&api, "/v1/events?events=device.removed", Some("owner")).await;
    assert!(api.ask("owner", "DELETE", "/v1/devices/till", Value::Null).await.0 < 300);
    until("both hear that it is gone", async || {
        told(&asks, "device.removed").is_some() && told(&all, "device.removed").is_some()
    })
    .await;
    let live = crate::calls::next(&mut stream).await.unwrap();
    assert!(live.to_text().unwrap().contains("device.removed"), "{live}");
    assert!(
        told(&all, "device.created").is_some() && told(&all, "device.qr").is_none(),
        "nobody asked for codes there"
    );
}

/// With `WAVEPOST_CALL_INSIDE=no` nobody with a key can make this server call one in its own network.
#[tokio::test]
async fn nothing_calls_an_address_in_the_own_network_when_told_so() {
    let (heard, address) = receiver().await;
    let shut = |hosts: Vec<String>| {
        Api::set(std::sync::Arc::default(), move |s| (s.stay_outside, s.media_hosts) = (true, hosts))
    };
    let mut api = shut(Vec::new()).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let by_name = address.replace("127.0.0.1", "localhost");
    let webhook = |url: &str| json!({ "url": url, "events": ["message"] });
    for (path, body) in [
        ("webhooks", webhook(&address)),
        ("webhooks", webhook(&by_name)),
        ("webhooks", webhook("amqp://guest:guest@10.0.0.7/events")),
        ("devices/shop/relay", json!({ "url": address, "number": "6281234567890" })),
        ("devices/shop/bots", json!({ "name": "Desk", "service": { "type": "http", "url": address } })),
    ] {
        let verb = if path.ends_with("relay") { "PUT" } else { "POST" };
        let (status, answer) = api.ask("owner", verb, &format!("/v1/{path}"), body.clone()).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("ADDRESS_NOT_ALLOWED")), "{path} {body} {answer}");
    }
    // A name can point inside later, so the call itself is stopped too.
    let guard = wavepost::media::Guard::new(false, &[]);
    let client = guard.put_on(reqwest::Client::builder()).build().unwrap();
    assert!(client.post(&address).json(&json!({})).send().await.is_err());
    assert!(client.post(&by_name).json(&json!({})).send().await.is_err());
    assert!(heard.lock().is_empty());

    // The hosts that are named may be called.
    let mut api = shut(vec!["127.0.0.1".into()]).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let made = api.call("webhooks.create", webhook(&address)).await;
    assert_eq!(api.call("webhooks.test", json!({ "id": made["id"] })).await["ok"], true);
}

#[tokio::test]
async fn an_event_says_how_each_of_its_tries_went() {
    use axum::http::StatusCode;
    let keep = Keep::days(30, 90, None, false);
    let mut api = Api::set(Arc::<Fake>::default(), |s| s.keep = keep).await.link().await;
    let calls = Arc::new(Mutex::new(0));
    let answer = async move || {
        let mut calls = calls.lock();
        *calls += 1;
        match *calls {
            1 => StatusCode::INTERNAL_SERVER_ERROR,
            2 => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::OK,
        }
    };
    let app = axum::Router::new().route("/", post(answer));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    let ask = json!({ "url": url, "events": ["message"], "retries": 5, "retry_wait_seconds": 1 });
    let hook = api.call("webhooks.create", ask).await["id"].clone();
    api.whatsapp.deliver("shop", received("A", words("Hello"), None)).await.unwrap();
    let log = format!("/v1/webhooks/{}/deliveries", hook.as_str().unwrap());
    let all = async || api.ask("owner", "GET", &log, Value::Null).await.1;
    until("the third try went through", async || all().await[0]["state"] == "delivered").await;

    let page = all().await;
    assert_eq!(page[0].get("tries"), None, "a page stays small");
    let event = page[0]["id"].clone();
    let one = async || api.ask("owner", "GET", &format!("{log}?delivery={event}"), Value::Null).await.1;
    let found = one().await;
    assert_eq!((found.as_array().unwrap().len(), &found[0]["id"]), (1, &event));
    let tries = found[0]["tries"].as_array().unwrap().clone();
    let states = tries.iter().map(|t| t["status"].as_i64().unwrap()).collect::<Vec<_>>();
    assert_eq!(states, [200, 503, 500], "newest first");
    let error = |n: usize| tries[n]["error"].as_str().unwrap_or_default();
    assert!(error(0).is_empty() && error(1).contains("503") && error(2).contains("500"), "{tries:?}");
    assert!(tries.windows(2).all(|two| two[0]["at"].as_i64() > two[1]["at"].as_i64()), "{tries:?}");
    assert!(tries.iter().all(|t| t["took_ms"].is_u64()), "{tries:?}");

    // Sent again by hand, it keeps what was before, up to twenty in all.
    let more = "INSERT INTO tries SELECT delivery, n + 3 * value, at, status, error, took_ms
        FROM tries, json_each('[1, 2, 3, 4, 5, 6, 7]')";
    api.core.store.write(move |c| c.execute(more, [])).await.unwrap();
    let sent = api.ask("owner", "POST", &format!("/v1/deliveries/{event}/resend"), Value::Null).await;
    assert_eq!(sent, (200, json!({ "count": 1 })));
    until("it went out again", async || one().await[0]["state"] == "delivered").await;
    let tries = one().await[0]["tries"].as_array().unwrap().clone();
    assert_eq!((tries.len(), &tries[0]["status"], &tries[1]["status"]), (20, &json!(200), &json!(200)));

    let left = async || {
        let sql = "SELECT count(*) FROM tries";
        api.core.store.read(move |c| c.query_row(sql, [], |r| r.get::<_, i64>(0))).await.unwrap()
    };
    assert_eq!(left().await, 20);
    api.core.sweep(now() + 31 * 86_400).await.unwrap();
    assert_eq!((all().await, left().await), (json!([]), 0), "they go away with their event");
}

#[tokio::test]
async fn shutdown_saves_the_active_answer_and_leaves_the_next_delivery_for_restart() {
    let mut api = Api::linked().await;
    let heard = Heard::default();
    let (record, release) = (heard.clone(), Arc::new(tokio::sync::Notify::new()));
    let reply = release.clone();
    let app = axum::Router::new().route(
        "/",
        post(async move |body: axum::Json<Value>| {
            let first = body["payload"]["id"] == "A";
            record.lock().push(body.0);
            if first {
                release.notified().await;
            }
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    api.call("webhooks.create", json!({ "url": url, "events": ["message"] })).await;
    api.whatsapp.deliver("shop", received("A", words("one"), None)).await.unwrap();
    until("the first delivery has started", async || ids(&heard) == ["A"]).await;
    api.whatsapp.deliver("shop", received("B", words("two"), None)).await.unwrap();

    let mut end = std::pin::pin!(api.core.hang_up());
    assert!(tokio::time::timeout(std::time::Duration::from_millis(100), &mut end).await.is_err());
    reply.notify_one();
    assert!(tokio::time::timeout(std::time::Duration::from_secs(3), end).await.unwrap());
    assert_eq!(ids(&heard), ["A"]);
    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let next = wavepost::core::Core::start(api.core.store.clone(), after, crate::common::settings()).await.unwrap();
    until("only the pending delivery resumes", async || ids(&heard) == ["A", "B"]).await;
    assert!(next.hang_up().await);
}

#[tokio::test]
async fn a_late_failure_cannot_undo_delivery_at_the_new_address() {
    let mut api = Api::linked().await;
    let (waiting, reply) = (Arc::new(tokio::sync::Notify::new()), Arc::new(tokio::sync::Notify::new()));
    let (old, release) = (waiting.clone(), reply.clone());
    let app = axum::Router::new().route(
        "/",
        post(async move || {
            old.notify_one();
            release.notified().await;
            axum::http::StatusCode::BAD_GATEWAY
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    let hook =
        api.call("webhooks.create", json!({ "url": url, "events": ["message"], "pause_after_failures": 1 })).await;
    api.whatsapp.deliver("shop", received("A", words("one"), None)).await.unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(5), waiting.notified()).await.unwrap();
    let (heard, replacement) = receiver().await;
    api.call("webhooks.update", json!({ "id": hook["id"], "url": replacement })).await;
    let log = format!("/v1/webhooks/{}/deliveries", hook["id"].as_str().unwrap());
    let all = async || api.ask("owner", "GET", &log, Value::Null).await.1;
    until("the new address took it", async || all().await[0]["state"] == "delivered").await;
    reply.notify_one();
    api.whatsapp.deliver("shop", received("B", words("two"), None)).await.unwrap();
    until("delivery continues", async || ids(&heard) == ["A", "B"]).await;
    let deliveries = all().await;
    assert_eq!(deliveries[1]["attempts"], 1);
    assert_eq!(deliveries[1]["state"], "delivered");
    assert_eq!(deliveries[1]["status"], 200);
}

#[tokio::test]
async fn a_webhook_that_keeps_failing_pauses_and_goes_on_by_itself() {
    use axum::http::StatusCode;
    use std::sync::atomic::{AtomicBool, Ordering};
    let mut api = Api::linked().await;
    let (heard, works) = (Heard::default(), Arc::new(AtomicBool::new(false)));
    let (record, answers) = (heard.clone(), works.clone());
    let app = axum::Router::new().route(
        "/",
        post(async move |body: axum::Json<Value>| {
            record.lock().push(body.0);
            if answers.load(Ordering::Relaxed) { StatusCode::OK } else { StatusCode::INTERNAL_SERVER_ERROR }
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    let ask = json!({ "url": url, "events": ["message"], "retries": 0, "pause_after_failures": 2 });
    let hook = api.call("webhooks.create", ask).await;
    assert_eq!(hook.get("paused_by_failures"), None);
    let id = json!({ "id": hook["id"] });

    api.whatsapp.deliver("shop", received("A", words("one"), None)).await.unwrap();
    until("the first one failed", async || heard.lock().len() == 1).await;
    api.whatsapp.deliver("shop", received("B", words("two"), None)).await.unwrap();
    until("the second one failed", async || heard.lock().len() == 2).await;
    let pause = loop {
        let now = api.call("webhooks.get", id.clone()).await;
        if let Some(pause) = now.get("paused_by_failures") {
            break pause.clone();
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    assert!(pause["error"].as_str().unwrap().contains("500") && pause["next_at"].as_i64() > pause["since"].as_i64());

    // What comes now waits and is not sent.
    for (id, text) in [("C", "three"), ("D", "four")] {
        api.whatsapp.deliver("shop", received(id, words(text), None)).await.unwrap();
    }
    let log = api.call("webhooks.deliveries", id.clone()).await;
    let states = |log: &Value| -> Vec<String> {
        log.as_array().unwrap().iter().map(|d| format!("{} {}", d["body"]["payload"]["id"], d["state"])).collect()
    };
    assert_eq!(states(&log), [r#""D" "waiting""#, r#""C" "waiting""#, r#""B" "waiting""#, r#""A" "failed""#], "{log}");
    assert_eq!((&log[0]["next_at"], &log[0]["attempts"]), (&Value::Null, &json!(0)));

    // The receiver is back. The one that knocks goes first, and the others follow in their order.
    works.store(true, Ordering::Relaxed);
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    until("all of them came", async || ids(&heard).ends_with(&["B".into(), "C".into(), "D".into()])).await;
    assert!(!ids(&heard)[2..ids(&heard).len() - 3].iter().any(|id| id != "B"), "only one knocks: {:?}", ids(&heard));
    until("the pause is over", async || {
        let path = format!("/v1/webhooks/{}", hook["id"].as_str().unwrap());
        api.ask("owner", "GET", &path, Value::Null).await.1.get("paused_by_failures").is_none()
    })
    .await;

    // Saving it lets them go on at once.
    works.store(false, Ordering::Relaxed);
    for id in ["E", "F"] {
        api.whatsapp.deliver("shop", received(id, words("again"), None)).await.unwrap();
        until("it was tried", async || heard.lock().iter().any(|b| b["payload"]["id"] == id)).await;
    }
    works.store(true, Ordering::Relaxed);
    api.call("webhooks.update", json!({ "id": hook["id"], "paused": false })).await;
    until("it came at once", async || ids(&heard).iter().filter(|id| *id == "F").count() == 2).await;

    // Erasing the contact whose event tests the receiver must not strand another contact's events.
    api.call("webhooks.update", json!({ "id": hook["id"], "pause_after_failures": 1 })).await;
    works.store(false, Ordering::Relaxed);
    api.whatsapp.deliver("shop", received("G", words("one"), None)).await.unwrap();
    let path = format!("/v1/webhooks/{}", hook["id"].as_str().unwrap());
    until("the receiver paused again", async || {
        api.ask("owner", "GET", &path, Value::Null).await.1.get("paused_by_failures").is_some()
    })
    .await;
    let mut other = received("H", words("two"), None);
    other.chat = "6281234567891@s.whatsapp.net".into();
    other.sender.clone_from(&other.chat);
    api.whatsapp.deliver("shop", other).await.unwrap();
    works.store(true, Ordering::Relaxed);
    api.core.erase("shop", "6281234567890@s.whatsapp.net").await.unwrap();
    until("the next event was tried without a new message", async || ids(&heard).last().is_some_and(|i| i == "H"))
        .await;
}

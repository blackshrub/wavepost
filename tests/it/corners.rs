//! Small promises, one thing each: what happens with nothing in it, with a space too many, or when nobody scans the code.

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::fake::Fake;
use wavepost::engine::{Inbound, Known, LinkEvent};
use wavepost::ops::whatsapp::Action;

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, words};
use crate::hooks::receiver;
use crate::payloads::media;

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";

fn code(answer: &Value) -> &str {
    answer["error"]["code"].as_str().unwrap_or_default()
}

/// Makes a file with ffmpeg and gives it back as base64.
fn made(api: &Api, name: &str, input: &[&str]) -> Value {
    let path = api.folder().join(name);
    let done = Command::new("ffmpeg").args(["-v", "error"]).args(input).arg(&path).status().unwrap();
    assert!(done.success(), "{name}");
    json!({ "base64": BASE64_STANDARD.encode(std::fs::read(path).unwrap()), "name": name })
}

/// A program that lost the answer asks again. Without this it would have two webhooks, two groups or two keys.
#[tokio::test]
async fn a_request_that_comes_again_with_its_key_is_done_once() {
    let api = Api::linked().await;
    let ask = async |key: &str, method: &str, path: &str, body: Value| {
        let request = api.http.request(method.parse().unwrap(), format!("{}/v1{path}", api.base));
        let answer = request.bearer_auth("owner").header("idempotency-key", key).json(&body).send().await.unwrap();
        (answer.status().as_u16(), answer.json::<Value>().await.unwrap())
    };
    let hook = |port: u16| json!({ "url": format!("http://127.0.0.1:{port}/hook") });
    let first = ask("k1", "POST", "/webhooks", hook(9)).await;
    assert_eq!(first.0, 201, "{first:?}");
    assert_eq!(ask("k1", "POST", "/webhooks", hook(9)).await, first, "the first answer comes again");
    let (status, other) = ask("k1", "POST", "/webhooks", hook(10)).await;
    assert_eq!((status, code(&other)), (409, "IDEMPOTENCY_KEY_REUSED"), "{other}");
    // The same key for another operation has nothing to do with it.
    let group = json!({ "name": "Team", "participants": [FRIEND] });
    let both = tokio::join!(
        ask("k1", "POST", "/devices/shop/groups", group.clone()),
        ask("k1", "POST", "/devices/shop/groups", group.clone())
    );
    assert_eq!((both.0.0, &both.0), (200, &both.1), "the second waits for the first");
    assert_ne!(ask("k2", "POST", "/devices/shop/groups", group).await.1["id"], both.0.1["id"]);
    // What failed can be tried again, and a secret is told once.
    assert_eq!(ask("k3", "POST", "/webhooks", json!({ "url": "nowhere" })).await.0, 400);
    assert_eq!(ask("k3", "POST", "/webhooks", hook(11)).await.0, 201);
    let new = json!({ "name": "Till", "permissions": ["send"] });
    let (_, made) = ask("k4", "POST", "/keys", new.clone()).await;
    let (status, again) = ask("k4", "POST", "/keys", new).await;
    assert_eq!((status, &again["id"]), (201, &made["id"]), "{again}");
    assert!(made["secret"].is_string() && again["secret"].is_null(), "{again}");
    let count = async |path: &str| ask("", "GET", path, Value::Null).await.1.as_array().map(Vec::len);
    assert_eq!((count("/webhooks").await, count("/keys").await), (Some(2), Some(1)));

    // Even if the disk fills between the operation and its reply, a retry must not create another webhook.
    let fail = "CREATE TRIGGER full BEFORE UPDATE OF answer ON repeats BEGIN SELECT raise(ABORT, 'full'); END";
    api.core.store.write(move |c| c.execute_batch(fail)).await.unwrap();
    assert_eq!(ask("k5", "POST", "/webhooks", hook(12)).await.0, 201);
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER full")).await.unwrap();
    let (status, other) = ask("k5", "POST", "/webhooks", hook(12)).await;
    assert_eq!((status, code(&other)), (409, "REQUEST_OUTCOME_UNKNOWN"));
    assert_eq!(count("/webhooks").await, Some(3));
}

#[tokio::test]
async fn shutdown_keeps_the_answer_to_a_request_after_the_client_leaves() {
    let api = Api::start().await;
    let core = api.core.clone();
    let (started, working) = tokio::sync::oneshot::channel();
    let (resume, paused) = tokio::sync::oneshot::channel();
    let client = tokio::spawn(async move {
        let request = wavepost::repeat::Request { name: "once".into(), asked: vec![1], secret: None };
        core.once(request, async move {
            started.send(()).unwrap();
            paused.await.unwrap();
            Ok(json!({"saved": true}))
        })
        .await
    });
    tokio::time::timeout(Duration::from_secs(3), working).await.unwrap().unwrap();
    client.abort();
    assert!(client.await.unwrap_err().is_cancelled());
    let mut end = std::pin::pin!(api.core.hang_up());
    assert!(tokio::time::timeout(Duration::from_millis(100), &mut end).await.is_err());
    resume.send(()).unwrap();
    assert!(tokio::time::timeout(Duration::from_secs(3), end).await.unwrap());
    let answer: String = api
        .core
        .store
        .read(|c| c.query_row("SELECT unseal(answer) FROM repeats WHERE name = 'once'", [], |r| r.get(0)))
        .await
        .unwrap();
    assert_eq!(answer, r#"{"saved":true}"#);
}

#[tokio::test]
async fn nothing_empty_is_sent() {
    let mut api = Api::linked().await;
    for text in ["", " ", "\n\n"] {
        let (status, refused) =
            api.ask("owner", "POST", "/v1/devices/shop/messages/text", json!({ "to": FRIEND, "text": text })).await;
        assert_eq!((status, code(&refused)), (400, "VALIDATION_ERROR"), "{text:?}: {refused}");
    }
    assert_eq!(api.call("messages.list", json!({})).await["messages"], json!([]));
    assert!(api.whatsapp.sent.lock().is_empty());
}

/// Copied keys and names often bring a space along.
#[tokio::test]
async fn a_space_too_many_does_no_harm() {
    let api = Api::start().await;
    for value in ["Bearer  owner", "Bearer owner ", "bearer owner"] {
        let answer = api.http.get(format!("{}/v1/devices", api.base)).header("authorization", value).send().await;
        assert_eq!(answer.unwrap().status(), 200, "{value:?}");
    }
    let (status, made) = api.ask("owner", "POST", "/v1/devices", json!({ "id": "front desk " })).await;
    assert_eq!((status, &made["id"]), (201, &json!("front desk")), "{made}");
    assert_eq!(api.ask("owner", "DELETE", "/v1/devices/front%20desk", Value::Null).await.0, 200);
    assert_eq!(api.ask("owner", "GET", "/v1/devices", Value::Null).await.1, json!([]));
}

/// Two numbers know the same person under two names, and one of them has read what the person wrote.
#[tokio::test]
async fn each_number_has_its_own_names_and_its_own_unread_messages() {
    let mut api = Api::linked().await;
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "office" })).await;
    api.ask("owner", "POST", "/v1/devices/office/pair-code", json!({ "phone": "6281234567899" })).await;
    until("the second number is linked", async || api.core.is_online("office")).await;
    for (device, name) in [("shop", "Ana from the market"), ("office", "Ms Ana")] {
        let known = Known { id: FRIEND_JID.into(), saved_name: Some(name.into()), ..Known::default() };
        api.whatsapp.tell(device, LinkEvent::People(vec![known])).await;
        api.whatsapp.deliver(device, received(&format!("{device}-1"), words("Hello"), None)).await.unwrap();
    }
    api.call("chats.read", json!({ "chat": FRIEND_JID })).await;
    for (device, name, unread) in [("shop", "Ana from the market", 0), ("office", "Ms Ana", 1)] {
        let (_, person) =
            api.ask("owner", "GET", &format!("/v1/devices/{device}/contacts/{FRIEND}"), Value::Null).await;
        let (_, chat) = api.ask("owner", "GET", &format!("/v1/devices/{device}/chats/{FRIEND}"), Value::Null).await;
        assert!(person.to_string().contains(name), "{device}: {person}");
        assert_eq!((&chat["name"], &chat["unread"]), (&json!(name), &json!(unread)), "{device}: {chat}");
    }
}

/// The codes run out. The number stays, and shows a new code when somebody asks again.
#[tokio::test]
async fn a_number_stays_when_nobody_scans_its_code() {
    let whatsapp = Arc::new(Fake::default());
    whatsapp.no_hands.store(true, Ordering::Relaxed);
    let mut api = Api::set(whatsapp, |s| s.link_wait = Some(Duration::from_secs(1))).await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    assert!(api.call("devices.qr", json!({})).await["code"].is_string());
    api.whatsapp.tell("shop", LinkEvent::QrExpired).await;
    let shop = api.call("devices.get", json!({})).await;
    assert_ne!(shop["state"], "logged_in");
    assert_eq!(api.ask("owner", "GET", "/v1/devices", Value::Null).await.1.as_array().unwrap().len(), 1);
    assert!(api.call("devices.qr", json!({})).await["code"].is_string());
}

/// WhatsApp gives no code for one number. Whoever lists the numbers does not wait for that.
#[tokio::test]
async fn the_list_of_numbers_waits_for_nobody() {
    let whatsapp = Arc::new(Fake::default());
    whatsapp.no_hands.store(true, Ordering::Relaxed);
    whatsapp.silent.lock().insert("qr");
    let api = Api::set(whatsapp, |s| s.link_wait = Some(Duration::from_secs(3))).await;
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "shop" })).await;
    let slow = async {
        let start = Instant::now();
        api.ask("owner", "GET", "/v1/devices/shop/qr", Value::Null).await;
        start.elapsed()
    };
    let list = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let start = Instant::now();
        let (status, all) = api.ask("owner", "GET", "/v1/devices", Value::Null).await;
        assert_eq!((status, all.as_array().unwrap().len()), (200, 1));
        start.elapsed()
    };
    let (slow, list) = tokio::join!(slow, list);
    assert!(slow > Duration::from_secs(1) && list < Duration::from_millis(500), "{slow:?} {list:?}");
}

#[tokio::test]
async fn an_event_says_why_its_file_is_missing() {
    let mut api = Api::linked().await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["message"], "embed_files_mb": 1 })).await;
    let photo = |id: &str, bytes: usize| {
        let content = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
        Inbound { raw: Some(vec![7; bytes]), ..received(id, content, None) }
    };
    api.whatsapp.deliver("shop", photo("LARGE", 2_000_000)).await.unwrap();
    until("the large one is told", async || heard.lock().len() == 1).await;
    api.whatsapp.refuses.lock().insert("download");
    api.whatsapp.deliver("shop", photo("LOST", 1000)).await.unwrap();
    until("the lost one is told", async || heard.lock().len() == 2).await;
    for (n, wanted) in ["FILE_TOO_LARGE", "MEDIA_UNREACHABLE"].into_iter().enumerate() {
        let file = heard.lock()[n]["payload"]["file"].clone();
        assert_eq!(file["error_code"], wanted, "{file}");
        assert!(file["error"].as_str().unwrap().len() > 10 && file["base64"].is_null(), "{file}");
    }
}

#[tokio::test]
async fn a_file_that_does_not_exist_is_not_found() {
    let api = Api::linked().await;
    api.whatsapp.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    let unknown = format!("/v1/media/{}", "ab".repeat(32));
    for (path, wanted) in [
        (unknown.as_str(), "MEDIA_NOT_FOUND"),
        ("/v1/media/holiday.jpg", "MEDIA_NOT_FOUND"),
        ("/v1/devices/shop/messages/NONE/file", "MESSAGE_NOT_FOUND"),
        ("/v1/devices/shop/messages/T1/file", "NO_FILE"),
    ] {
        let (status, refused) = api.ask("owner", "GET", path, Value::Null).await;
        assert_eq!((status, code(&refused)), (404, wanted), "{path}: {refused}");
    }
}

#[tokio::test]
async fn the_picture_of_a_community_has_its_own_question() {
    let mut api = Api::linked().await;
    let made = api.call("communities.create", json!({ "name": "Market", "description": "" })).await;
    let of = json!({ "group": made["id"], "community": true });
    let path = format!("/v1/devices/shop/groups/{}/picture?community=true", made["id"].as_str().unwrap());
    let (status, answer) = api.ask("owner", "GET", &path, Value::Null).await;
    assert!(status == 200 || (status == 404 && !code(&answer).is_empty()), "{status} {answer}");
    let asked = api.whatsapp.asked.lock();
    let one = asked.iter().rev().find_map(|a| if let Action::GroupPicture(p) = a { Some(p) } else { None }).unwrap();
    assert!(one.community && of["group"] == one.group.0.as_str());
}

/// Phones and recorders write M4A with the index at its end. A film without sound is no voice message.
#[tokio::test]
async fn a_voice_message_from_an_m4a_has_its_sound() {
    let mut api = Api::linked().await;
    let sound = made(&api, "memo.m4a", &["-f", "lavfi", "-i", "sine=duration=2.5", "-c:a", "aac"]);
    let body = json!({ "to": FRIEND, "file": sound, "wait_seconds": 20 });
    let id = api.call("messages.send_voice", body).await["id"].clone();
    let sent = api.whatsapp.sent.lock().iter().find(|m| id == m.id.as_str()).unwrap().content.clone();
    let file = sent.file().unwrap();
    assert_eq!(file.facts.as_ref().unwrap().seconds, Some(3));
    let bytes = std::fs::read(file.file.as_ref().unwrap()).unwrap();
    assert!(bytes.starts_with(b"OggS") && bytes.len() > 5000, "{} bytes", bytes.len());

    let film = made(&api, "silent.mp4", &["-f", "lavfi", "-i", "color=size=64x64:duration=1", "-an"]);
    let (status, refused) =
        api.ask("owner", "POST", "/v1/devices/shop/messages/voice", json!({ "to": FRIEND, "file": film })).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(api.whatsapp.sent.lock().len(), 1);
}

/// Phones stay silent on Opus with two channels or with a cover in it.
#[tokio::test]
async fn a_voice_note_in_stereo_becomes_one_a_phone_plays() {
    let mut api = Api::linked().await;
    let mut channels = Vec::new();
    for (name, count) in [("mono.ogg", "1"), ("stereo.ogg", "2")] {
        let sound = made(&api, name, &["-f", "lavfi", "-i", "sine=duration=2", "-ac", count, "-c:a", "libopus"]);
        let same = sound["base64"].as_str().unwrap().to_owned();
        let id =
            api.call("messages.send_voice", json!({ "to": FRIEND, "file": sound, "wait_seconds": 20 })).await["id"]
                .clone();
        let sent = api.whatsapp.sent.lock().iter().find(|m| id == m.id.as_str()).unwrap().content.clone();
        let bytes = std::fs::read(sent.file().unwrap().file.as_ref().unwrap()).unwrap();
        let head = bytes.windows(8).position(|w| w == b"OpusHead").unwrap();
        channels.push((bytes[head + 9], BASE64_STANDARD.encode(&bytes) == same));
    }
    assert_eq!(channels, [(1, true), (1, false)], "what is fine already goes out as it came");
}

/// Somebody who looks for a request in the log finds it by the name in its answer.
#[tokio::test]
async fn every_request_has_a_name() {
    let api = Api::linked().await;
    let ask = async |path: &str, name: &str| {
        let mut request = api.http.get(format!("{}{path}", api.base)).bearer_auth("owner");
        if !name.is_empty() {
            request = request.header("x-request-id", name);
        }
        request.send().await.unwrap().headers()["x-request-id"].to_str().unwrap().to_owned()
    };
    assert_eq!(ask("/v1/devices", "order-17").await, "order-17");
    assert_eq!(ask("/v1/nowhere", "order-18").await, "order-18", "a refusal too");
    let (one, other) = (ask("/v1/devices", "").await, ask("/v1/devices", &"x".repeat(200)).await);
    assert!(one.len() == 32 && other.len() == 32 && one != other, "{one} {other}");
}

/// Whatever goes wrong, the answer has the same shape, so one piece of code can read it.
#[tokio::test]
async fn every_error_has_one_shape() {
    let api = Api::linked().await;
    let text = format!("{}/v1/devices/shop/messages/text", api.base);
    let json = |body: &'static str| api.http.post(&text).header("content-type", "application/json").body(body);
    let get = |path: &str| api.http.get(format!("{}{path}", api.base));
    for (request, status) in [
        (json("{ not json").bearer_auth("owner"), 400),
        (json("[]").bearer_auth("owner"), 400),
        (json("").bearer_auth("owner"), 400),
        (json(r#"{"to":5}"#).bearer_auth("owner"), 400),
        (json("{}"), 401),
        (get("/v1/nowhere").bearer_auth("owner"), 404),
        (get("/v1/devices/nobody").bearer_auth("owner"), 404),
        (api.http.put(&text).bearer_auth("owner"), 405),
    ] {
        let answer = request.send().await.unwrap();
        let (got, said) = (answer.status(), answer.text().await.unwrap());
        assert_eq!(got, status, "{said}");
        let said: Value = serde_json::from_str(&said).unwrap_or_else(|e| panic!("{status}: {e}: {said}"));
        let error = &said["error"];
        assert!(!code(&said).is_empty() && error["message"].as_str().is_some_and(|m| m.len() > 5), "{status}: {said}");
    }
}

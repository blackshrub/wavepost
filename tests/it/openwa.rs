//! Every path of OpenWA's contract, called the way its clients do, with the answer compared to the contract.
//! openwa/contract.json and events.json were made from the source of OpenWA 0.42.0, see NOTES.md there.

use std::collections::BTreeSet;
use std::sync::Arc;

use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::{Change, Inbound, LinkEvent, Mark};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, sample, words};
use crate::evolution_api::compare;
use crate::payloads::media;

const FRIEND: &str = "6281234567890@c.us";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const S: &str = "/api/sessions/{sessionId}";

struct Client {
    api: Api,
    contract: Vec<Value>,
    called: BTreeSet<String>,
    wrong: Vec<String>,
}

impl Client {
    async fn new() -> Self {
        let contract = serde_json::from_str(include_str!("openwa/contract.json")).unwrap();
        Self { api: Api::linked().await, contract, called: BTreeSet::new(), wrong: Vec::new() }
    }

    async fn raw(&self, method: &str, path: &str, body: &Value) -> (u16, Value) {
        let url = format!("{}/openwa{path}", self.api.base);
        let mut request = self.api.http.request(method.parse().unwrap(), url).header("X-API-Key", "owner");
        if !body.is_null() {
            request = request.json(body);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap_or_default())
    }

    /// `at` is a path of the contract, and `fill` what stands in its braces, in their order.
    async fn call(&mut self, method: &str, at: &str, fill: &[&str], body: Value) -> Value {
        let (path, query) = at.split_once('?').map_or((at, String::new()), |(p, q)| (p, format!("?{q}")));
        let row = self.contract.iter().find(|r| r["method"] == method && r["path"] == path);
        let row = row.unwrap_or_else(|| panic!("no {method} {path}")).clone();
        let mut fill = fill.iter();
        let part = |p: &str| match p {
            "{sessionId}" => "shop".to_owned(),
            p if p.starts_with('{') => (*fill.next().unwrap()).to_owned(),
            p => p.to_owned(),
        };
        let real = path.split('/').map(part).collect::<Vec<_>>().join("/");
        let (status, answer) = self.raw(method, &format!("{real}{query}"), &body).await;
        let at = format!("{method} {path}");
        assert_eq!(json!(status), row["status"], "{at}: {answer}");
        compare(&row["answer"]["application/json"], &answer, &at, &mut self.wrong);
        self.called.insert(at);
        answer
    }

    async fn send(&mut self, what: &str, mut body: Value) -> String {
        body["chatId"] = FRIEND.into();
        let sent = self.call("POST", &format!("{S}/messages/{what}"), &[], body).await;
        sent["messageId"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn every_path_answers_as_in_the_contract() {
    let mut c = Client::new().await;
    sending(&mut c).await;
    chats(&mut c).await;
    groups(&mut c).await;
    webhooks(&mut c).await;
    sessions(&mut c).await;
    assert!(c.wrong.is_empty(), "answers that differ:\n{}", c.wrong.join("\n"));
    let path = |r: &Value| format!("{} {}", r["method"].as_str().unwrap(), r["path"].as_str().unwrap());
    let all: BTreeSet<String> = c.contract.iter().map(path).collect();
    let missing: Vec<_> = all.difference(&c.called).collect();
    assert!(missing.is_empty(), "never called: {missing:#?}");

    // docs/openwa.md says the same as this test.
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/openwa.md")).unwrap();
    let ticked = page.lines().filter_map(|l| l.strip_prefix("- [x] `")?.split('`').next().map(str::to_owned));
    let ticked: BTreeSet<String> = ticked.collect();
    let differ: Vec<_> = ticked.symmetric_difference(&all).collect();
    assert!(differ.is_empty(), "docs/openwa.md is not up to date about {differ:#?}");
}

async fn sending(c: &mut Client) {
    let id = c.send("send-text", json!({ "text": "Hi", "linkPreview": false })).await;
    c.send("reply", json!({ "text": "Yes", "quotedMessageId": id })).await;
    use base64::Engine;
    let data = |name: &str| base64::prelude::BASE64_STANDARD.encode(sample(name));
    let photo =
        json!({ "base64": data("photo.jpg"), "mimetype": "image/jpeg", "filename": "photo.jpg", "caption": "Look" });
    for what in ["send-image", "send-document", "send-sticker"] {
        c.send(what, photo.clone()).await;
    }
    c.send("send-video", json!({ "base64": data("clip.mp4"), "mimetype": "video/mp4" })).await;
    c.send("send-audio", json!({ "base64": data("note.ogg"), "mimetype": "audio/ogg", "ptt": true })).await;
    c.send("send-location", json!({ "latitude": 51.5, "longitude": -0.12, "description": "Shop" })).await;
    c.send("send-contact", json!({ "contactName": "Ana", "contactNumber": "447700900123" })).await;
    c.send("send-poll", json!({ "name": "Tea?", "options": ["Yes", "No"], "allowMultipleAnswers": true })).await;
    let on = json!({ "fromChatId": FRIEND, "toChatId": FRIEND, "messageId": id });
    c.call("POST", &format!("{S}/messages/forward"), &[], on).await;
    let like = json!({ "chatId": FRIEND, "messageId": id, "emoji": "👍" });
    assert_eq!(c.call("POST", &format!("{S}/messages/react"), &[], like).await, json!({ "success": true }));
    let new = json!({ "chatId": FRIEND, "messageId": format!("true_{FRIEND}_{id}"), "body": "Hello" });
    c.call("POST", &format!("{S}/messages/edit"), &[], new).await;
    c.call("POST", &format!("{S}/messages/delete"), &[], json!({ "chatId": FRIEND, "messageId": id })).await;

    let (status, answer) =
        c.raw("POST", "/api/sessions/shop/messages/send-text", &json!({ "chatId": "628", "text": "Hi" })).await;
    assert_eq!(
        (status, &answer["error"], &answer["statusCode"]),
        (400, &json!("Bad Request"), &json!(400)),
        "{answer}"
    );
    let gone = json!({ "chatId": FRIEND, "messageId": "gone", "emoji": "👍" });
    assert_eq!(c.raw("POST", "/api/sessions/shop/messages/react", &gone).await.0, 404);
}

async fn chats(c: &mut Client) {
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("IN1", words("Morning"), None)).await.unwrap();
    let found = c.call("GET", &format!("{S}/messages?limit=3&direction=incoming"), &[], Value::Null).await;
    let one = &found["messages"][0];
    assert_eq!((&found["total"], &one["waMessageId"], &one["body"]), (&json!(1), &json!("IN1"), &json!("Morning")));
    let past = c
        .call("GET", &format!("{S}/messages/{{chatId}}/history?limit=100&includeMedia=true"), &[FRIEND], Value::Null)
        .await;
    let past = past.as_array().unwrap();
    assert_eq!((&past[0]["id"], &past[0]["from"], &past[0]["fromMe"]), (&json!("IN1"), &json!(FRIEND), &json!(false)));
    assert!(past.iter().any(|m| m["type"] == "image" && m["media"]["data"].is_string()), "{past:?}");
    let all = c.call("GET", &format!("{S}/chats"), &[], Value::Null).await;
    let chat = all.as_array().unwrap().iter().find(|c| c["id"] == FRIEND).unwrap();
    assert_eq!(
        (&chat["lastMessage"], &chat["kind"], &chat["unreadCount"]),
        (&json!("Morning"), &json!("individual"), &json!(1))
    );
    c.call("POST", &format!("{S}/chats/read"), &[], json!({ "chatId": FRIEND, "messageIds": ["IN1"] })).await;
    c.call("POST", &format!("{S}/chats/typing"), &[], json!({ "chatId": FRIEND, "state": "typing" })).await;
    let all = c.call("GET", &format!("{S}/contacts"), &[], Value::Null).await;
    assert!(all.as_array().unwrap().iter().any(|p| p["number"] == "6281234567890"), "{all}");
    let there = c.call("GET", &format!("{S}/contacts/check/{{number}}"), &["6281234567890"], Value::Null).await;
    assert_eq!(there, json!({ "number": "6281234567890", "exists": true, "whatsappId": FRIEND }));
    c.call("GET", &format!("{S}/contacts/{{contactId}}/profile-picture"), &[FRIEND], Value::Null).await;
}

async fn groups(c: &mut Client) {
    let at = format!("{S}/groups");
    let made = c.call("POST", &at, &[], json!({ "name": "Team", "participants": [FRIEND] })).await;
    let id = made["id"].as_str().unwrap().to_owned();
    let all = c.call("GET", &at, &[], Value::Null).await;
    assert!(all.as_array().unwrap().iter().any(|g| g["id"] == *id && g["name"] == "Team"), "{all}");
    let one = c.call("GET", &format!("{at}/{{groupId}}"), &[&id], Value::Null).await;
    assert!(one["participants"].as_array().unwrap().iter().any(|p| p["id"] == FRIEND), "{one}");
    for (method, what) in [("POST", "/promote"), ("POST", "/demote"), ("DELETE", ""), ("POST", "")] {
        let who = json!({ "participants": [FRIEND] });
        let done = c.call(method, &format!("{at}/{{groupId}}/participants{what}"), &[&id], who).await;
        assert_eq!(
            (&done["success"], &done["results"][0]["id"]),
            (&json!(true), &json!(FRIEND)),
            "{method} {what}: {done}"
        );
    }
}

async fn webhooks(c: &mut Client) {
    let at = format!("{S}/webhooks");
    let new = json!({ "url": "http://127.0.0.1:9/a", "events": ["message.received", "session.status"], "secret": "s", "headers": { "X-Team": "a" } });
    let made = c.call("POST", &at, &[], new).await;
    assert_eq!((&made["events"], &made["retryCount"]), (&json!(["message.received", "session.status"]), &json!(3)));
    let id = made["id"].as_str().unwrap().to_owned();
    assert_eq!(c.call("GET", &at, &[], Value::Null).await, json!([made]));
    c.call("GET", &format!("{at}/{{id}}"), &[&id], Value::Null).await;
    let changed = c.call("PUT", &format!("{at}/{{id}}"), &[&id], json!({ "active": false, "events": ["*"] })).await;
    assert_eq!((&changed["active"], &changed["events"], &changed["url"]), (&json!(false), &json!(["*"]), &made["url"]));
    let tried = c.call("POST", &format!("{at}/{{id}}/test"), &[&id], Value::Null).await;
    assert_eq!(tried["success"], false, "nobody listens there: {tried}");
    c.call("DELETE", &format!("{at}/{{id}}"), &[&id], Value::Null).await;
    assert_eq!(c.raw("GET", &format!("/api/sessions/shop/webhooks/{id}"), &Value::Null).await.0, 404);
    let odd = json!({ "url": "http://127.0.0.1:9/a", "events": ["nothing"] });
    assert_eq!(c.raw("POST", "/api/sessions/shop/webhooks", &odd).await.0, 400);
}

async fn sessions(c: &mut Client) {
    // Nobody scans a code here, so a new number stays unlinked however long the test takes.
    c.api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    c.call("GET", "/api/health", &[], Value::Null).await;
    let shop = c.call("GET", S, &[], Value::Null).await;
    assert_eq!((&shop["name"], &shop["status"]), (&json!("shop"), &json!("ready")));
    let (status, answer) = c.raw("GET", "/api/sessions/gone", &Value::Null).await;
    assert_eq!((status, &answer["message"]), (404, &json!("Session with id 'gone' not found")));
    let made = c.call("POST", "/api/sessions", &[], json!({ "name": "second" })).await;
    assert_eq!((&made["status"], &made["engineLoaded"]), (&json!("created"), &json!(false)), "{made}");
    assert_eq!(c.raw("POST", "/api/sessions", &json!({ "name": "second" })).await.0, 409);
    let all = c.call("GET", "/api/sessions", &[], Value::Null).await;
    assert_eq!(all.as_array().unwrap().len(), 2, "{all}");
    let text = json!({ "chatId": FRIEND, "text": "Hi" });
    assert_eq!(c.raw("POST", "/api/sessions/second/messages/send-text", &text).await.0, 400, "it was never started");
    assert_eq!(c.raw("GET", "/api/sessions/second/qr", &Value::Null).await.0, 400);
    assert_eq!(c.raw("POST", "/api/sessions/second/start", &Value::Null).await.1["status"], "qr_ready");
    assert_eq!(c.raw("POST", "/api/sessions/second/stop", &Value::Null).await.1["status"], "created");
    assert_eq!(c.raw("GET", "/api/sessions/second/qr", &Value::Null).await.0, 400);
    assert_eq!(c.raw("POST", "/api/sessions/second/start", &Value::Null).await.1["status"], "qr_ready", "once more");
    assert_eq!(c.raw("POST", "/api/sessions/second/messages/send-text", &text).await.0, 409, "nobody scanned it");

    assert_eq!(c.raw("POST", "/api/sessions/shop/start", &Value::Null).await.0, 400, "it runs already");
    c.call("POST", &format!("{S}/stop"), &[], Value::Null).await;
    c.call("POST", &format!("{S}/start"), &[], Value::Null).await;
    c.call("POST", &format!("{S}/logout"), &[], Value::Null).await;
    c.raw("POST", "/api/sessions/shop/start", &Value::Null).await;
    let qr = c.call("GET", &format!("{S}/qr"), &[], Value::Null).await;
    assert!(qr["qrCode"].as_str().unwrap().starts_with("data:image/png;base64,"));
    c.call("POST", &format!("{S}/pairing-code"), &[], json!({ "phoneNumber": "447700900100" })).await;
    c.call("DELETE", S, &[], Value::Null).await;
    let refused = c.api.http.get(format!("{}/openwa/api/sessions", c.api.base)).send().await.unwrap();
    let told = json!({ "message": "API key is required", "error": "Unauthorized", "statusCode": 401 });
    assert_eq!((refused.status().as_u16(), refused.json::<Value>().await.unwrap()), (401, told));
}

#[tokio::test]
async fn a_receiver_hears_what_openwa_would_say() {
    let c = Client::new().await;
    type Heard = Arc<Mutex<Vec<(axum::http::HeaderMap, String, Value)>>>;
    let heard = Heard::default();
    let record = heard.clone();
    let hear = async move |headers: axum::http::HeaderMap, body: String| {
        let told = serde_json::from_str(&body).unwrap();
        record.lock().push((headers, body, told));
    };
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/openwa", socket.local_addr().unwrap());
    let app = axum::Router::new().route("/openwa", axum::routing::post(hear));
    let app = app.layer(axum::extract::DefaultBodyLimit::disable());
    tokio::spawn(async { axum::serve(socket, app).await });

    let hook = json!({ "url": url, "events": ["*"], "secret": "secret" });
    assert_eq!(c.raw("POST", "/api/sessions/shop/webhooks", &hook).await.0, 201);
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    let photo =
        Content::Image { file: media("image/jpeg"), caption: Some("Here".into()), view_once: false, compress: false };
    link.deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("P1", photo, None) }).await.unwrap();
    let gone = Change::Revoke { target: "T1".into(), by_admin: false };
    link.deliver("shop", received("R1", words(""), Some(gone))).await.unwrap();
    let text = json!({ "chatId": FRIEND, "text": "Yes" });
    let id =
        c.raw("POST", "/api/sessions/shop/messages/send-text", &text).await.1["messageId"].as_str().unwrap().to_owned();
    let read = LinkEvent::Receipt {
        ids: vec![id.clone()],
        chat: FRIEND_JID.into(),
        from: FRIEND_JID.into(),
        lid: None,
        mark: Mark::Read,
        at: wavepost::core::now(),
    };
    link.tell("shop", read).await;
    let of = |event: &str| heard.lock().iter().filter(|h| h.2["event"] == event).cloned().collect::<Vec<_>>();
    let read = || of("message.ack").iter().any(|h| h.2["data"]["status"] == "read");
    until("the receiver hears all of it", async || {
        of("message.received").len() >= 2
            && !of("message.sent").is_empty()
            && !of("message.revoked").is_empty()
            && read()
    })
    .await;

    let shapes: Vec<Value> = serde_json::from_str(include_str!("openwa/events.json")).unwrap();
    let mut wrong = Vec::new();
    for (headers, body, told) in heard.lock().iter() {
        let event = told["event"].as_str().unwrap();
        compare(&shapes[0]["envelope"], told, event, &mut wrong);
        let shape = shapes.iter().find(|s| s["event"] == event).unwrap_or_else(|| panic!("no {event}"));
        compare(&shape["data"], &told["data"], event, &mut wrong);
        assert_eq!(headers["x-openwa-event"], event);
        assert_eq!(headers["x-openwa-idempotency-key"], told["idempotencyKey"].as_str().unwrap());
        use hmac::{Hmac, KeyInit, Mac};
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(b"secret").unwrap();
        mac.update(body.as_bytes());
        let signed = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
        assert_eq!(headers["x-openwa-signature"].to_str().unwrap(), signed);
    }
    assert!(wrong.is_empty(), "events that differ:\n{}", wrong.join("\n"));
    let first = &of("message.received")[0].2;
    assert_eq!((&first["sessionId"], &first["data"]["body"]), (&json!("shop"), &json!("Hello")));
    let photo = of("message.received").into_iter().find(|h| h.2["data"]["id"] == "P1").unwrap().2;
    assert!(photo["data"]["media"]["data"].is_string(), "{photo}");
    assert_eq!(of("message.revoked")[0].2["data"]["revokedId"], "T1");
}

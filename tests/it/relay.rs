//! A device whose messages a program carries, against a program that remembers what it got.

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use parking_lot::Mutex;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::automation::until;
use crate::common::Api;
use crate::content::sample;
use crate::hooks::receiver;

const FRIEND: &str = "6281234567890";
const OWN: &str = "628111111111";
const SECRET: &str = "a-shared-secret";

#[derive(Default)]
struct Program {
    got: Mutex<Vec<Value>>,
    /// What the next requests get in place of 200.
    refuse: Mutex<Vec<(u16, &'static str)>>,
}

impl Program {
    fn got(&self, kind: &str) -> Vec<Value> {
        self.got.lock().iter().filter(|b| b["type"] == kind).cloned().collect()
    }
}

async fn take(State(p): State<Arc<Program>>, headers: HeaderMap, body: Bytes) -> (StatusCode, &'static str) {
    let mut mac = Hmac::<Sha256>::new_from_slice(SECRET.as_bytes()).unwrap();
    mac.update(&body);
    let sign = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    if headers.get("x-hub-signature-256").and_then(|v| v.to_str().ok()) != Some(sign.as_str()) {
        return (StatusCode::UNAUTHORIZED, "wrong signature");
    }
    p.got.lock().push(serde_json::from_slice(&body).unwrap());
    match p.refuse.lock().pop() {
        Some((status, why)) => (StatusCode::from_u16(status).unwrap(), why),
        None => (StatusCode::OK, ""),
    }
}

async fn program() -> (Arc<Program>, String) {
    let program = Arc::new(Program::default());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/wavepost", socket.local_addr().unwrap());
    let app = Router::new().fallback(take).with_state(program.clone());
    tokio::spawn(async { axum::serve(socket, app).await });
    (program, url)
}

async fn start() -> (Arc<Program>, Api) {
    let (program, url) = program().await;
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let wish = json!({ "url": url, "number": OWN, "name": "Web chat", "secret": SECRET, "gateway": api.base });
    let made = api.call("relay.connect", wish).await;
    assert_eq!((&made["secret"], &made["number"]), (&json!(SECRET), &json!(format!("{OWN}@s.whatsapp.net"))));
    online(&mut api).await;
    (program, api)
}

async fn online(api: &mut Api) {
    until("the device is ready", async || api.call("devices.get", json!({})).await["state"] == "logged_in").await;
}

async fn becomes(api: &mut Api, id: &Value, state: &str) {
    until(state, async || api.call("messages.get", json!({ "id": id })).await["state"] == state).await;
}

#[tokio::test]
async fn a_program_carries_the_messages_of_a_device_both_ways() {
    let (program, mut api) = start().await;
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["message", "message.ack"] })).await;

    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Hello" })).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    let got = program.got("message");
    assert_eq!(got.len(), 1);
    assert_eq!((&got[0]["id"], &got[0]["device"]), (&sent["id"], &json!("shop")));
    assert_eq!(got[0]["chat"], format!("{FRIEND}@s.whatsapp.net"));
    assert_eq!((&got[0]["content"]["type"], &got[0]["content"]["text"]), (&json!("text"), &json!("Hello")));

    api.call("relay.status", json!({ "ids": [sent["id"]], "state": "delivered" })).await;
    becomes(&mut api, &sent["id"], "delivered").await;
    api.call("relay.status", json!({ "ids": [sent["id"]], "state": "read" })).await;
    becomes(&mut api, &sent["id"], "read").await;

    // The same id is one message, however often the program sends it.
    let words = json!({ "id": "web-1", "from": FRIEND, "name": "Ana", "content": { "type": "text", "text": "Hi there" },
        "reply_to": sent["id"] });
    for _ in 0..2 {
        assert_eq!(api.call("relay.receive", words.clone()).await["id"], "web-1");
    }
    let picture = base64::engine::general_purpose::STANDARD.encode(sample("photo.jpg"));
    let photo = json!({ "type": "image", "file": { "base64": picture }, "caption": "Mine" });
    api.call("relay.receive", json!({ "id": "web-2", "from": FRIEND, "content": photo })).await;
    let of = |id: &str| heard.lock().iter().filter(|b| b["event"] == "message" && b["payload"]["id"] == id).count();
    until("the webhook has both", async || of("web-1") > 0 && of("web-2") > 0).await;
    assert_eq!((of("web-1"), of("web-2")), (1, 1));
    let kept = api.call("messages.get", json!({ "id": "web-1" })).await;
    assert_eq!((&kept["content"]["text"], &kept["reply_to"]), (&json!("Hi there"), &sent["id"]));
    let kept = api.call("messages.get", json!({ "id": "web-2" })).await;
    assert!(kept["content"]["file"]["facts"]["size"].as_u64().unwrap() > 1000, "{kept}");

    // A file goes out as a link that works without a key.
    let file = json!({ "to": FRIEND, "file": { "id": kept["content"]["file"]["id"], "name": "menu.jpg" } });
    let sent = api.call("messages.send_document", file).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    let link = program.got("message")[1]["content"]["file"]["url"].as_str().unwrap().to_owned();
    assert!(link.starts_with(&api.base), "{link}");
    let bytes = api.http.get(&link).send().await.unwrap().bytes().await.unwrap();
    assert_eq!(bytes, sample("photo.jpg"));
}

#[tokio::test]
async fn a_program_that_is_down_gets_the_same_message_later_and_a_refusal_is_final() {
    let (program, mut api) = start().await;
    *program.refuse.lock() = vec![(503, "busy")];
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "One" })).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    let ids: Vec<Value> = program.got("message").iter().map(|m| m["id"].clone()).collect();
    assert_eq!(ids, [sent["id"].clone(), sent["id"].clone()]);

    *program.refuse.lock() = vec![(422, "nobody has this number")];
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Two" })).await;
    becomes(&mut api, &sent["id"], "failed").await;
    let m = api.call("messages.get", json!({ "id": sent["id"] })).await;
    assert_eq!(m["error_code"], "RELAY_REFUSED");
    assert!(m["error"].as_str().unwrap().contains("nobody has this number"), "{m}");
    assert_eq!(program.got("message").len(), 3, "a refused message does not go out again");

    // Taken at first, and failed on its way.
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Three" })).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    api.call("relay.status", json!({ "ids": [sent["id"]], "state": "failed", "reason": "The phone is off." })).await;
    becomes(&mut api, &sent["id"], "failed").await;
    assert_eq!(api.call("messages.get", json!({ "id": sent["id"] })).await["error"], "The phone is off.");
}

#[tokio::test]
async fn a_relay_says_what_it_cannot_do_and_mixes_no_numbers() {
    let (_program, mut api) = start().await;
    let at = "/v1/devices/shop";
    let refused = async |method: &str, path: &str, body: Value| {
        let (status, said) = api.ask("owner", method, &format!("{at}{path}"), body).await;
        (status, said["error"]["code"].as_str().unwrap_or_default().to_owned())
    };
    let template = json!({ "to": FRIEND, "name": "order_ready", "language": "id" });
    assert_eq!(refused("POST", "/messages/template", template).await, (422, "ONLY_ON_CLOUD_API".into()));
    let status = json!({ "ids": ["nobody"], "state": "read" });
    assert_eq!(refused("POST", "/relay/status", status).await, (404, "MESSAGE_NOT_FOUND".into()));
    let other = json!({ "url": "http://127.0.0.1:9/", "number": "628222222222" });
    assert_eq!(refused("PUT", "/relay", other).await, (409, "OTHER_NUMBER".into()));
    let nowhere = json!({ "url": "chat.example.com", "number": OWN });
    assert_eq!(refused("PUT", "/relay", nowhere).await, (400, "VALIDATION_ERROR".into()));

    // Another address keeps the secret, and nothing shows it again.
    let (program, url) = program().await;
    let made = api.call("relay.connect", json!({ "url": url, "number": OWN })).await;
    assert_eq!(made["secret"], SECRET);
    assert!(api.call("relay.get", json!({})).await["secret"].is_null());
    online(&mut api).await;
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Here now" })).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    assert_eq!(program.got("message").len(), 1);

    api.call("relay.disconnect", json!({})).await;
    assert_eq!(refused_code(&api, "GET", "/relay").await, "NOT_A_RELAY");
    let words = json!({ "from": FRIEND, "content": { "type": "text", "text": "Hi" } });
    let (_, said) = api.ask("owner", "POST", &format!("{at}/relay/messages"), words).await;
    assert_eq!(said["error"]["code"], "NOT_A_RELAY", "after that nobody can hand in a message");

    // A device with a phone keeps its phone.
    let api = Api::linked().await;
    let (_, said) = api.ask("owner", "PUT", &format!("{at}/relay"), json!({ "url": url, "number": OWN })).await;
    assert_eq!(said["error"]["code"], "DEVICE_LINKED");
}

async fn refused_code(api: &Api, method: &str, path: &str) -> String {
    let (_, said) = api.ask("owner", method, &format!("/v1/devices/shop{path}"), Value::Null).await;
    said["error"]["code"].as_str().unwrap_or_default().to_owned()
}

/// Every operation once, for the test that none is forgotten.
pub async fn every_operation() -> BTreeSet<String> {
    let (program, mut api) = start().await;
    assert_eq!(api.call("relay.get", json!({})).await["name"], "Web chat");
    let words = json!({ "id": "web-1", "from": FRIEND, "content": { "type": "text", "text": "Hi" } });
    api.call("relay.receive", words).await;
    api.call("messages.react", json!({ "id": "web-1", "emoji": "👍" })).await;
    let told = program.got("reaction");
    assert_eq!((&told[0]["message"], &told[0]["emoji"]), (&json!("web-1"), &json!("👍")));
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Hello" })).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    api.call("relay.status", json!({ "ids": [sent["id"]], "state": "read" })).await;
    api.call("relay.disconnect", json!({})).await;
    api.called
}

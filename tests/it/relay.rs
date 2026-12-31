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
pub const SECRET: &str = "a-shared-secret";

#[derive(Default)]
pub struct Program {
    got: Mutex<Vec<Value>>,
    /// What the next requests get in place of 200.
    refuse: Mutex<Vec<(u16, &'static str)>>,
}

impl Program {
    pub fn got(&self, kind: &str) -> Vec<Value> {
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

pub async fn program() -> (Arc<Program>, String) {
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

#[tokio::test]
async fn an_important_message_goes_another_way_while_the_number_may_not() {
    let (program, url) = program().await;
    let mut api = Api::linked().await;
    let settings = |api: &Api, change: Value| {
        let (http, url) = (api.http.clone(), format!("{}/v1/devices/shop/settings", api.base));
        async move {
            let answer = http.patch(url).bearer_auth("owner").json(&change).send().await.unwrap();
            answer.json::<Value>().await.unwrap()
        }
    };
    for (via, says) in [("shop", "name another device"), ("sms", "")] {
        let said = settings(&api, json!({ "important_via": via })).await;
        assert!(said["error"]["message"].as_str().unwrap().contains(says), "{said}");
    }
    let (_, made) = api.ask("owner", "POST", "/v1/devices", json!({ "id": "sms" })).await;
    assert_eq!(made["id"], "sms", "{made}");
    let said = settings(&api, json!({ "important_via": "sms" })).await;
    assert!(said["error"]["message"].as_str().unwrap().contains("A second linked number is no way out"), "{said}");
    let wish = json!({ "url": url, "number": OWN, "name": "SMS", "secret": SECRET, "gateway": api.base });
    assert_eq!(api.ask("owner", "PUT", "/v1/devices/sms/relay", wish).await.0, 200);
    until("the other way is ready", async || api.core.is_online("sms")).await;
    assert_eq!(settings(&api, json!({ "important_via": "sms" })).await["important_via"], "sms");
    let (heard, hook) = receiver().await;
    api.call("webhooks.create", json!({ "url": hook, "events": ["message.sent", "message.ack", "message.failed"] }))
        .await;

    // The number works, so an important message goes out as any other.
    let to = |to: &str, important: bool| json!({ "to": to, "text": "Your code is 1234", "important": important });
    let sent = api.call("messages.send_text", to("6281200000001", true)).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    assert!(program.got("message").is_empty());

    // The one that WhatsApp refuses starts again on the other way, and the next one goes there at once.
    let mut ids = Vec::new();
    *program.refuse.lock() = vec![(503, "busy")];
    for person in ["6281200000463", "6281200000002"] {
        let sent = api.call("messages.send_text", to(person, true)).await;
        if ids.is_empty() {
            until("the relay has tried once", async || !program.got("message").is_empty()).await;
            let id = sent["id"].as_str().unwrap().to_owned();
            api.whatsapp.tell("shop", wavepost::engine::LinkEvent::Ack { id, refused: Some("463".into()) }).await;
        }
        becomes(&mut api, &sent["id"], "accepted").await;
        let m = api.call("messages.get", json!({ "id": sent["id"] })).await;
        assert_eq!((&m["via"], &m["error"], &m["device_id"]), (&json!("sms"), &Value::Null, &json!("shop")), "{m}");
        ids.push(sent["id"].clone());
    }
    let got = program.got("message");
    assert_eq!(got[0]["id"], ids[0]);
    assert_eq!(got[1..].iter().map(|m| m["id"].clone()).collect::<Vec<_>>(), ids);
    assert_eq!(got[2]["chat"], "6281200000002@s.whatsapp.net");
    assert!(!api.whatsapp.seen.lock().contains_key(ids[1].as_str().unwrap()), "it reached WhatsApp too");

    // What the other way tells about it belongs to this device.
    let status = json!({ "ids": [ids[1]], "state": "delivered" });
    let block = "CREATE TRIGGER no_receipt BEFORE INSERT ON receipts BEGIN SELECT raise(ABORT, 'full'); END";
    api.core.store.write(move |c| c.execute_batch(block)).await.unwrap();
    assert_eq!(api.ask("owner", "POST", "/v1/devices/sms/relay/status", status.clone()).await.0, 500);
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER no_receipt")).await.unwrap();
    assert_eq!(api.ask("owner", "POST", "/v1/devices/sms/relay/status", status).await.0, 200);
    becomes(&mut api, &ids[1], "delivered").await;
    let late = json!({ "ids": [ids[0]], "state": "failed", "reason": "No such number." });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/sms/relay/status", late).await.0, 200);
    becomes(&mut api, &ids[0], "failed").await;
    let told = async |event: &str, id: &Value| {
        let of = |b: &&Value| {
            b["event"] == event && b["device_id"] == "shop" && b["payload"].to_string().contains(id.as_str().unwrap())
        };
        until("the webhook hears it", async || heard.lock().iter().any(|b| of(&b))).await;
        heard.lock().iter().find(of).unwrap()["payload"].clone()
    };
    assert_eq!(told("message.sent", &ids[1]).await["via"], "sms");
    assert_eq!(told("message.ack", &ids[1]).await["receipt_type"], "delivered");
    assert_eq!(told("message.failed", &ids[0]).await["error"], "No such number.");

    // Any other message is refused as before, also to somebody who only got an important one.
    let sent = api.call("messages.send_text", to("6281200000002", false)).await;
    becomes(&mut api, &sent["id"], "failed").await;
    let m = api.call("messages.get", json!({ "id": sent["id"] })).await;
    assert_eq!((&m["error_code"], &m["via"]), (&json!("WA_REACHOUT_TIMELOCK"), &Value::Null));
    // A chat that exists still goes through the number.
    let sent = api.call("messages.send_text", to("6281200000001", true)).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    assert_eq!(api.call("messages.get", json!({ "id": sent["id"] })).await["via"], Value::Null);

    // Without a phone the important ones go, and the others wait for it.
    api.call("devices.logout", json!({})).await;
    let waits = api.call("messages.send_text", to("6281200000001", false)).await;
    let sent = api.call("messages.send_text", to("6281200000001", true)).await;
    becomes(&mut api, &sent["id"], "accepted").await;
    assert_eq!(program.got("message").last().unwrap()["id"], sent["id"]);
    assert_eq!(api.call("messages.get", json!({ "id": waits["id"] })).await["state"], "queued");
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

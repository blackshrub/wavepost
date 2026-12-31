//! Numbers on the official API, against a server that answers like Meta's and remembers what it was asked.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use hmac::{Hmac, KeyInit, Mac};
use parking_lot::Mutex;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::automation::until;
use crate::common::Api;
use crate::hooks::receiver;

const NUMBER: &str = "106540352242922";
const ACCOUNT: &str = "102290129340398";
const FRIEND: &str = "6281234567890";
const SECRET: &str = "app-secret";

#[derive(Default)]
struct Meta {
    /// Verb, path below the version with its query, and the body.
    asked: Mutex<Vec<(String, String, Value)>>,
    /// What the next message gets in place of an id: a status and Meta's error, or nothing for a connection that breaks.
    refuse: Mutex<Vec<(u16, Value)>>,
    home: Mutex<String>,
}

type Shared = Arc<Meta>;

impl Meta {
    fn asked(&self, verb: &str, path: &str) -> Vec<Value> {
        let all = self.asked.lock();
        all.iter().filter(|(v, p, _)| v == verb && p.split('?').next() == Some(path)).map(|a| a.2.clone()).collect()
    }

    fn messages(&self) -> Vec<Value> {
        let all = self.asked("POST", &format!("{NUMBER}/messages"));
        all.into_iter().filter(|m| m["status"].is_null()).collect()
    }
}

async fn answer(State(meta): State<Shared>, verb: Method, uri: Uri, headers: HeaderMap, body: Bytes) -> Response {
    let path = uri.path().trim_start_matches("/v27.0/").to_owned();
    let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    // A form is kept as its text, to look for names in it.
    let said = serde_json::from_slice(&body).unwrap_or_else(|_| json!(String::from_utf8_lossy(&body)));
    meta.asked.lock().push((verb.to_string(), format!("{path}{query}"), said.clone()));
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if path != "oauth/access_token" && path != "flow.json" && !auth.ends_with(" meta-token") {
        let no = json!({ "error": { "message": "Invalid OAuth access token.", "code": 190 } });
        return (StatusCode::UNAUTHORIZED, no.to_string()).into_response();
    }
    let home = meta.home.lock().clone();
    let ok = json!({ "success": true });
    let get = verb == Method::GET;
    let found = match path.strip_prefix(NUMBER).unwrap_or(&path) {
        "" if get => json!({
            "id": NUMBER, "display_phone_number": "+62 811-1111-111", "verified_name": "Kopi Demo", "quality_rating": "GREEN",
            "status": "CONNECTED", "platform_type": "CLOUD_API", "messaging_limit_tier": "TIER_1K", "throughput": { "level": "STANDARD" },
        }),
        "/messages" if said["status"].is_null() => {
            if let Some((status, error)) = meta.refuse.lock().pop() {
                if status == 200 {
                    return (StatusCode::OK, error.to_string()).into_response();
                }
                return (StatusCode::from_u16(status).unwrap(), json!({ "error": error }).to_string()).into_response();
            }
            let count = meta.messages().len();
            json!({ "messaging_product": "whatsapp", "messages": [{ "id": format!("wamid.{count}") }] })
        }
        "/media" => json!({ "id": "9001" }),
        "/block_users" if get => json!({ "data": [{ "wa_id": "6289999" , "messaging_product": "whatsapp" }] }),
        "/whatsapp_business_profile" if get => {
            json!({ "data": [{ "about": "Open", "description": "Coffee", "vertical": "RESTAURANT", "websites": ["https://localhost/"] }] })
        }
        "/whatsapp_commerce_settings" if get => {
            json!({ "data": [{ "id": "1", "is_catalog_visible": true, "is_cart_enabled": false }] })
        }
        "/whatsapp_business_encryption" if get => {
            json!({ "data": [{ "business_public_key_signature_status": "VALID" }] })
        }
        "/message_qrdls" if get => {
            json!({ "data": [{ "code": "ABC", "prefilled_message": "Hi", "deep_link_url": "https://wa.me/message/ABC" }] })
        }
        "/message_qrdls" | "/message_qrdls/ABC" if !verb.eq(&Method::DELETE) => {
            json!({ "code": "ABC", "prefilled_message": said["prefilled_message"].as_str().unwrap_or("Hi"), "deep_link_url": "https://wa.me/message/ABC" })
        }
        "9001" if get => {
            json!({ "id": "9001", "url": format!("{home}/v27.0/file"), "mime_type": "image/png", "file_size": 68, "sha256": "aa" })
        }
        "file" => return crate::content::sample("photo.jpg").into_response(),
        "app" => json!({ "id": "77" }),
        "77/uploads" => json!({ "id": "upload:1" }),
        "upload:1" => json!({ "h": "handle-1" }),
        "oauth/access_token" => json!({ "access_token": "meta-token" }),
        "debug_token" => json!({ "data": { "is_valid": true, "scopes": ["whatsapp_business_messaging"] } }),
        "102290129340398/phone_numbers" => json!({ "data": [{ "id": NUMBER, "verified_name": "Kopi Demo" }] }),
        "102290129340398/message_templates" if get => json!({
            "data": [{ "id": "501", "name": "order_ready", "language": "id", "status": "APPROVED", "category": "UTILITY", "components": [] }],
            "paging": { "cursors": { "after": "NEXT" }, "next": "https://graph.facebook.com/next" },
        }),
        "102290129340398/message_templates" if verb == Method::POST => {
            json!({ "id": "502", "status": "PENDING", "category": "UTILITY" })
        }
        "501" if get => json!({ "id": "501", "name": "order_ready", "language": "id", "status": "APPROVED" }),
        "102290129340398/flows" if get => json!({ "data": [{ "id": "601", "name": "booking", "status": "DRAFT" }] }),
        "102290129340398/flows" => json!({ "id": "602", "success": true }),
        "102290129340398/migrate_flows" => json!({ "migrated_flows": ["booking"] }),
        "601" if get && query.contains("metric") => {
            json!({ "id": "601", "metric": { "name": "ENDPOINT_AVAILABILITY", "data_points": [] } })
        }
        "601" if get => json!({ "id": "601", "name": "booking", "status": "DRAFT", "validation_errors": [] }),
        "601/assets" if get => {
            json!({ "data": [{ "name": "flow.json", "asset_type": "FLOW_JSON", "download_url": format!("{home}/v27.0/flow.json") }] })
        }
        "601/assets" => json!({ "success": true, "validation_errors": [{ "error": "INVALID_PROPERTY" }] }),
        "flow.json" => json!({ "version": "7.0", "screens": [] }),
        ACCOUNT if get => {
            json!({ "id": ACCOUNT, "analytics": { "granularity": "DAY", "data_points": [{ "sent": 3 }] } })
        }
        "102290129340398/template_analytics" => json!({ "data": [{ "granularity": "DAILY", "data_points": [] }] }),
        "102290129340398/assigned_users" => json!({ "data": [{ "id": "1", "name": "Ana" }] }),
        _ => ok,
    };
    found.to_string().into_response()
}

async fn meta() -> (Shared, String) {
    let meta = Shared::default();
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let home = format!("http://{}", socket.local_addr().unwrap());
    *meta.home.lock() = home.clone();
    let app = Router::new().fallback(answer).with_state(meta.clone());
    tokio::spawn(async { axum::serve(socket, app).await });
    (meta, home)
}

fn account(home: &str) -> Value {
    json!({
        "token": "meta-token", "phone_number_id": NUMBER, "account_id": ACCOUNT, "app_secret": SECRET,
        "catalog_id": "777", "gateway": "https://wa.localhost/", "server": home,
    })
}

async fn start() -> (Shared, Api) {
    let (meta, home) = meta().await;
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let made = api.call("cloud.connect", account(&home)).await;
    assert_eq!((&made["number"]["verified_name"], &made["todo"]), (&json!("Kopi Demo"), &Value::Null), "{made}");
    assert_eq!(made["webhook"], "https://wa.localhost/cloud/webhook");
    online(&mut api).await;
    (meta, api)
}

async fn online(api: &mut Api) {
    for _ in 0..500 {
        if api.call("devices.get", json!({})).await["state"] == "logged_in" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the official number did not come online");
}

/// Knocks the way Meta does. Gives the status of the answer.
async fn knock(api: &Api, secret: &str, field: &str, mut value: Value) -> u16 {
    value["messaging_product"] = json!("whatsapp");
    if field != "message_template_status_update" {
        value["metadata"] = json!({ "display_phone_number": "628111111111", "phone_number_id": NUMBER });
    }
    let body = json!({ "object": "whatsapp_business_account", "entry": [{ "id": ACCOUNT, "changes": [{ "field": field, "value": value }] }] });
    let body = body.to_string();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(body.as_bytes());
    let sign = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    let ask = api.http.post(format!("{}/cloud/webhook", api.base)).header("x-hub-signature-256", sign);
    ask.header("content-type", "application/json").body(body).send().await.unwrap().status().as_u16()
}

fn from_friend(id: &str, kind: &str, what: Value) -> Value {
    json!({
        "contacts": [{ "profile": { "name": "Budi" }, "wa_id": FRIEND, "user_id": "ID.99" }],
        "messages": [{ "from": FRIEND, "from_user_id": "ID.99", "id": id, "timestamp": "1798361200", "type": kind, kind: what }],
    })
}

async fn state_of(api: &mut Api, id: &Value, wanted: &str) -> Value {
    for _ in 0..500 {
        let m = api.call("messages.get", json!({ "id": id })).await;
        if m["state"] == wanted {
            return m;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{id} did not become {wanted}: {}", api.call("messages.get", json!({ "id": id })).await)
}

#[tokio::test]
async fn a_message_goes_through_the_official_api_until_it_is_read() {
    let (meta, mut api) = start().await;
    // Meta was told where to knock, and with which word.
    let told = meta.asked("POST", NUMBER);
    assert_eq!(told[0]["webhook_configuration"]["override_callback_uri"], "https://wa.localhost/cloud/webhook");
    let word = api.call("cloud.get", json!({})).await["verify_token"].as_str().unwrap().to_owned();
    assert_eq!(told[0]["webhook_configuration"]["verify_token"], word);
    for (word, status, text) in [(word.as_str(), 200, "42"), ("guess", 403, "")] {
        let url = format!("{}/cloud/webhook?hub.mode=subscribe&hub.challenge=42&hub.verify_token={word}", api.base);
        let answer = api.http.get(url).send().await.unwrap();
        assert_eq!(answer.status(), status);
        assert!(answer.text().await.unwrap().contains(text));
    }

    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Hello", "wait_seconds": 5 })).await;
    assert_eq!(sent["state"], "accepted", "{sent}");
    let out = &meta.messages()[0];
    assert_eq!((&out["to"], &out["text"]["body"]), (&json!(FRIEND), &json!("Hello")));
    assert_eq!((&out["messaging_product"], &out["biz_opaque_callback_data"]), (&json!("whatsapp"), &sent["id"]));

    let status = |what: &str| json!({ "statuses": [{ "id": "wamid.1", "status": what, "timestamp": "1798361201", "recipient_id": FRIEND }] });
    let block = "CREATE TRIGGER no_receipt BEFORE INSERT ON receipts BEGIN SELECT raise(ABORT, 'full'); END";
    api.core.store.write(move |c| c.execute_batch(block)).await.unwrap();
    assert_eq!(knock(&api, SECRET, "messages", status("delivered")).await, 500);
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER no_receipt")).await.unwrap();
    assert_eq!(api.core.message("shop", sent["id"].as_str().unwrap()).await.unwrap().state, "accepted");
    for state in ["delivered", "read"] {
        assert_eq!(knock(&api, SECRET, "messages", status(state)).await, 200);
        state_of(&mut api, &sent["id"], state).await;
    }
    assert_eq!(knock(&api, "another", "messages", status("read")).await, 401, "somebody else signed it");

    // An answer names the message by our id, and a quote goes out with Meta's.
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url })).await;
    let mut said = from_friend("wamid.IN", "text", json!({ "body": "Hi, is it open?" }));
    said["messages"][0]["context"] = json!({ "id": "wamid.1" });
    assert_eq!(knock(&api, SECRET, "messages", said.clone()).await, 200);
    assert_eq!(knock(&api, SECRET, "messages", said).await, 200, "Meta sends the same twice");
    let m = api.call("messages.get", json!({ "id": "wamid.IN" })).await;
    assert_eq!((&m["text"], &m["reply_to"]), (&json!("Hi, is it open?"), &sent["id"]));
    assert_eq!(
        api.call("messages.raw", json!({ "id": "wamid.IN" })).await["message"]["text"]["body"],
        "Hi, is it open?"
    );
    until("the webhook heard it", async || heard.lock().iter().any(|b| b["event"] == "message")).await;
    assert_eq!(heard.lock().iter().filter(|b| b["event"] == "message").count(), 1);
    let answer = json!({ "to": FRIEND, "text": "Until ten", "reply_to": "wamid.IN", "wait_seconds": 5 });
    api.call("messages.send_text", answer).await;
    assert_eq!(meta.messages()[1]["context"]["message_id"], "wamid.IN");

    // The id of the business stands for a person who keeps the number to themselves.
    let to = json!({ "to": "ID.13491208655302741918", "text": "Hello", "wait_seconds": 5 });
    api.call("messages.send_text", to).await;
    let out = &meta.messages()[2];
    assert_eq!((&out["recipient"], &out["to"]), (&json!("ID.13491208655302741918"), &Value::Null));
}

#[tokio::test]
async fn what_meta_refuses_says_why_and_never_goes_out_twice() {
    let (meta, mut api) = start().await;
    let send = json!({ "to": FRIEND, "text": "Hello", "wait_seconds": 5 });
    for (status, code, ours) in
        [(400, 131047, "CLOUD_WINDOW_CLOSED"), (400, 131026, "NOT_ON_WHATSAPP"), (500, 0, "CLOUD_NO_ANSWER")]
    {
        *meta.refuse.lock() = vec![(status, json!({ "message": "No.", "code": code }))];
        let before = meta.messages().len();
        let sent = api.call("messages.send_text", send.clone()).await;
        assert_eq!((&sent["state"], &sent["error_code"]), (&json!("failed"), &json!(ours)), "{sent}");
        assert_eq!(meta.messages().len(), before + 1, "it was tried once");
    }
    // A successful HTTP exchange without an id leaves the outcome uncertain until Meta confirms it.
    *meta.refuse.lock() = vec![(200, json!({ "messages": [] }))];
    let before = meta.messages().len();
    let uncertain = api.call("messages.send_text", send.clone()).await;
    assert_eq!(uncertain["error_code"], "CLOUD_NO_ANSWER", "{uncertain}");
    let late = json!({ "statuses": [{
        "id": "wamid.late", "status": "delivered", "recipient_id": FRIEND, "biz_opaque_callback_data": uncertain["id"]
    }] });
    assert_eq!(knock(&api, SECRET, "messages", late).await, 200);
    state_of(&mut api, &uncertain["id"], "delivered").await;
    assert_eq!(meta.messages().len(), before + 1);

    // Busy is no refusal: the same message goes out again.
    *meta.refuse.lock() = vec![(429, json!({ "message": "Slow down.", "code": 130429 }))];
    let sent = api.call("messages.send_text", send.clone()).await;
    state_of(&mut api, &sent["id"], "accepted").await;

    // Meta can take a message and say later that it did not arrive.
    let failed = json!({ "statuses": [{
        "id": "wamid.X", "status": "failed", "timestamp": "1798361201", "recipient_id": FRIEND, "biz_opaque_callback_data": sent["id"],
        "errors": [{ "code": 131049, "title": "Not delivered", "message": "Not delivered", "error_data": { "details": "Meta chose not to deliver it." } }],
    }] });
    assert_eq!(knock(&api, SECRET, "messages", failed).await, 200);
    let m = state_of(&mut api, &sent["id"], "failed").await;
    assert_eq!(m["error_code"], "CLOUD_HELD_BY_META");
    assert!(m["error"].as_str().unwrap().contains("131049"));

    // What this API cannot do is refused before anything is stored, and so is a template on a linked phone.
    let poll = json!({ "to": FRIEND, "question": "Tea?", "options": ["Yes", "No"] });
    let (status, no) = api.ask("owner", "POST", "/v1/devices/shop/messages/poll", poll).await;
    assert_eq!((status, &no["error"]["code"]), (422, &json!("NOT_ON_CLOUD_API")));
    let (status, no) = api.ask("owner", "GET", "/v1/devices/shop/groups", Value::Null).await;
    assert_eq!((status, &no["error"]["code"]), (422, &json!("NOT_ON_CLOUD_API")), "{no}");
    let linked = Api::linked().await;
    let template = json!({ "to": FRIEND, "name": "order_ready", "language": "id" });
    let (status, no) = linked.ask("owner", "POST", "/v1/devices/shop/messages/template", template).await;
    assert_eq!((status, &no["error"]["code"]), (422, &json!("ONLY_ON_CLOUD_API")));
}

#[tokio::test]
async fn every_kind_has_the_form_that_meta_wants() {
    let (meta, mut api) = start().await;
    let file = json!({ "base64": crate::ops::PNG });
    let reply = json!({ "type": "reply", "id": "y", "text": "Yes" });
    for (kind, mut body, at, wanted) in [
        ("send_image", json!({ "file": file, "caption": "Cup" }), "/image", json!({ "id": "9001", "caption": "Cup" })),
        ("send_location", json!({ "latitude": -6.2, "longitude": 106.8 }), "/location/latitude", json!(-6.2)),
        (
            "send_buttons",
            json!({ "text": "Tea?", "buttons": [reply] }),
            "/interactive/action/buttons/0/reply",
            json!({ "id": "y", "title": "Yes" }),
        ),
        (
            "send_list",
            json!({ "text": "Menu", "button": "Open", "sections": [{ "title": "", "rows": [{ "id": "1", "title": "Tea" }] }] }),
            "/interactive/action/sections/0/rows/0/title",
            json!("Tea"),
        ),
        (
            "send_template",
            json!({ "name": "order_ready", "language": "id", "components": [{ "type": "body", "parameters": [{ "type": "text", "text": "Budi" }] }] }),
            "/template",
            json!({ "name": "order_ready", "language": { "code": "id" }, "components": [{ "type": "body", "parameters": [{ "type": "text", "text": "Budi" }] }] }),
        ),
        (
            "send_flow",
            json!({ "text": "Book", "button": "Choose", "flow": "601", "screen": "DAY", "token": "t1", "draft": true }),
            "/interactive/action/parameters",
            json!({
                "flow_message_version": "3", "flow_cta": "Choose", "flow_token": "t1", "flow_id": "601", "mode": "draft",
                "flow_action": "navigate", "flow_action_payload": { "screen": "DAY" },
            }),
        ),
    ] {
        body["to"] = json!(FRIEND);
        body["wait_seconds"] = json!(5);
        let sent = api.call(&format!("messages.{kind}"), body).await;
        assert_eq!(sent["state"], "accepted", "{kind}: {sent}");
        let out = meta.messages().pop().unwrap();
        assert_eq!(out.pointer(at), Some(&wanted), "{kind}: {out}");
    }

    // The same kinds as they come in.
    for (id, kind, what, field, wanted) in [
        (
            "I1",
            "image",
            json!({ "id": "9001", "mime_type": "image/jpeg", "sha256": "aa", "caption": "See" }),
            "/content/caption",
            json!("See"),
        ),
        (
            "I2",
            "interactive",
            json!({ "type": "button_reply", "button_reply": { "id": "y", "title": "Yes" } }),
            "/content/id",
            json!("y"),
        ),
        (
            "I3",
            "interactive",
            json!({ "type": "nfm_reply", "nfm_reply": { "response_json": "{\"day\":1}", "body": "Sent", "name": "flow" } }),
            "/content/from",
            json!("flow"),
        ),
        ("I4", "button", json!({ "payload": "p", "text": "Stop" }), "/content/from", json!("template")),
        (
            "I5",
            "order",
            json!({ "catalog_id": "1", "product_items": [{ "product_retailer_id": "a", "quantity": 2, "item_price": 15, "currency": "IDR" }] }),
            "/content/total_1000",
            json!(30000),
        ),
    ] {
        assert_eq!(knock(&api, SECRET, "messages", from_friend(id, kind, what)).await, 200);
        let m = api.call("messages.get", json!({ "id": id })).await;
        assert_eq!(m.pointer(field), Some(&wanted), "{id}: {m}");
    }
    let (_, bytes) = api.file("messages.file", "/messages/I1/file", Value::Null).await;
    assert_eq!(bytes, crate::content::sample("photo.jpg"));
    knock(&api, SECRET, "messages", from_friend("R1", "reaction", json!({ "message_id": "I1", "emoji": "👍" }))).await;
    assert_eq!(api.call("messages.get", json!({ "id": "I1" })).await["reactions"][0]["emoji"], "👍");
}

#[tokio::test]
async fn an_official_number_is_a_device_like_any_other() {
    let (meta, mut api) = start().await;
    // More people than a linked number may write to on its first day.
    for n in 0..25 {
        let to = format!("62812000{n:04}");
        api.call("messages.send_text", json!({ "to": to, "text": "Hello", "any_hour": true })).await;
    }
    until("all went out at once", async || meta.messages().len() == 25).await;

    // Another device cannot have the same number, and a linked one is not taken away from its phone.
    let home = meta.home.lock().clone();
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "two" })).await;
    let (status, no) = api.ask("owner", "PUT", "/v1/devices/two/cloud", account(&home)).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("CLOUD_NUMBER_TAKEN")));
    let mut wrong = account(&home);
    wrong["token"] = json!("old");
    let (status, no) = api.ask("owner", "PUT", "/v1/devices/shop/cloud", wrong).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("CLOUD_TOKEN_REFUSED")), "{no}");
    let linked = Api::linked().await;
    let (status, no) = linked.ask("owner", "PUT", "/v1/devices/shop/cloud", account(&home)).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("DEVICE_LINKED")));

    // The self test asks Meta, because nobody can write to themselves here.
    let before = meta.messages().len();
    assert_eq!(api.call("devices.test", json!({})).await["ok"], true);
    assert_eq!(meta.messages().len(), before);

    // News that is no message reaches the webhooks.
    let (heard, url) = receiver().await;
    api.call("webhooks.create", json!({ "url": url, "events": ["cloud.news"] })).await;
    let news = json!({ "event": "APPROVED", "message_template_id": 501, "message_template_name": "order_ready" });
    assert_eq!(knock(&api, SECRET, "message_template_status_update", news).await, 200);
    until("the news came", async || !heard.lock().is_empty()).await;
    assert_eq!(heard.lock()[0]["payload"]["about"], "message_template_status_update");

    // What was written in the app on the phone is in the chat too.
    let echo = json!({ "message_echoes": [{ "from": "628111111111", "to": FRIEND, "id": "E1", "timestamp": "1798361200", "type": "text", "text": { "body": "From the app" } }] });
    assert_eq!(knock(&api, SECRET, "smb_message_echoes", echo).await, 200);
    let m = api.call("messages.get", json!({ "id": "E1" })).await;
    assert_eq!((&m["from_me"], &m["text"]), (&json!(true), &json!("From the app")));

    api.call("cloud.disconnect", json!({})).await;
    assert_eq!(meta.asked("POST", NUMBER).last().unwrap()["webhook_configuration"]["override_callback_uri"], "");
    assert_eq!(api.call("devices.get", json!({})).await["state"], "disconnected");
    let (status, no) = api.ask("owner", "GET", "/v1/devices/shop/cloud", Value::Null).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("NOT_ON_CLOUD_API")));
}

#[tokio::test]
async fn a_number_that_meta_cannot_reach_says_so_until_a_message_comes_in() {
    let (_meta, home) = meta().await;
    let mut api = Api::start().await;
    api.call("devices.create", json!({ "id": "shop" })).await;
    let mut wish = account(&home);
    wish.as_object_mut().unwrap().remove("gateway");
    let made = api.call("cloud.connect", wish).await;
    assert!(made["todo"].as_str().unwrap().contains("verify_token"), "{made}");
    assert_eq!((&made["server"], &made["webhook"]), (&json!(home), &json!("/cloud/webhook")));
    online(&mut api).await;
    assert_eq!(api.call("devices.get", json!({})).await["connection"], "cloud");
    let incoming = |health: &Value| health["facts"].as_array().unwrap().iter().any(|f| f["about"] == "incoming");
    let health = api.call("devices.health", json!({})).await;
    assert!(incoming(&health), "{health}");
    assert!(health["facts"].as_array().unwrap().iter().any(|f| f["text"] == "Connected to Meta."), "{health}");

    let hello = json!({ "messages": [{ "from": FRIEND, "id": "H1", "timestamp": wavepost::core::now().to_string(), "type": "text", "text": { "body": "Hello" } }] });
    assert_eq!(knock(&api, SECRET, "messages", hello).await, 200);
    assert!(!incoming(&api.call("devices.health", json!({})).await));
    assert_eq!(api.call("cloud.get", json!({})).await["todo"], Value::Null);
}

#[tokio::test]
async fn one_knock_with_many_people_keeps_each_apart() {
    let (_, mut api) = start().await;
    let one =
        api.call("messages.send_text", json!({ "to": FRIEND, "text": "One", "wait_seconds": 5 })).await["id"].clone();
    let two = api.call("messages.send_text", json!({ "to": "6289000000002", "text": "Two", "wait_seconds": 5 })).await
        ["id"]
        .clone();
    // No names, one kind nobody knows yet, and three statuses of which one is about a message of somebody else's program.
    let all = json!({
        "messages": [
            { "from": FRIEND, "id": "M1", "timestamp": "1798361200", "type": "text", "text": { "body": "from the first" } },
            { "from": "6289000000002", "id": "M2", "timestamp": "1798361200", "type": "text", "text": { "body": "from the second" } },
            { "from": "6289000000002", "id": "M3", "timestamp": "1798361201", "type": "hologram", "hologram": { "x": 1 } },
            { "from_user_id": "ID.77", "id": "M4", "timestamp": "1798361202", "type": "text", "text": { "body": "no number" } },
        ],
        "statuses": [
            { "id": "wamid.1", "status": "delivered", "timestamp": "1798361203", "recipient_id": FRIEND },
            { "id": "wamid.nobody", "status": "read", "timestamp": "1798361203", "recipient_id": FRIEND },
            { "id": "wamid.2", "status": "read", "timestamp": "1798361203", "recipient_id": "6289000000002" },
        ],
    });
    assert_eq!(knock(&api, SECRET, "messages", all).await, 200);
    for (id, chat) in
        [("M1", "6281234567890@s.whatsapp.net"), ("M2", "6289000000002@s.whatsapp.net"), ("M4", "ID.77@lid")]
    {
        assert_eq!(api.call("messages.get", json!({ "id": id })).await["chat"], chat);
    }
    assert_eq!(api.call("messages.get", json!({ "id": "M3" })).await["kind"], "hologram");
    state_of(&mut api, &one, "delivered").await;
    state_of(&mut api, &two, "read").await;
}

#[tokio::test]
async fn a_voice_note_and_a_file_go_out_in_a_form_meta_takes() {
    let (meta, mut api) = start().await;
    let sound = json!({ "base64": base64::Engine::encode(&base64::prelude::BASE64_STANDARD, crate::speech::sound()) });
    let sent = api.call("messages.send_voice", json!({ "to": FRIEND, "file": sound, "wait_seconds": 20 })).await;
    assert_eq!(sent["state"], "accepted", "{sent}");
    assert_eq!(meta.messages()[0]["audio"], json!({ "id": "9001", "voice": true }));
    let form = meta.asked("POST", &format!("{NUMBER}/media"))[0].to_string();
    assert!(form.contains("OggS") && form.contains("audio/ogg"), "a voice note is OGG with Opus");
    let paper = json!({ "base64": "JVBERi0xLjQK", "name": "invoice.pdf", "mime": "application/pdf" });
    api.call("messages.send_document", json!({ "to": FRIEND, "file": paper, "wait_seconds": 5 })).await;
    assert_eq!(meta.messages()[1]["document"], json!({ "id": "9001", "filename": "invoice.pdf" }));
}

#[tokio::test]
async fn a_phone_and_the_official_api_share_one_number() {
    let (_, mut api) = start().await;
    let old = json!({ "history": [{ "metadata": { "phase": 0, "chunk_order": 1, "progress": 100 }, "threads": [{
        "id": FRIEND,
        "messages": [
            { "from": FRIEND, "id": "H1", "timestamp": "1798300000", "type": "text", "text": { "body": "Last week" } },
            { "from": "628111111111", "id": "H2", "timestamp": "1798300060", "type": "text", "text": { "body": "Our answer" } },
        ],
    }] }] });
    assert_eq!(knock(&api, SECRET, "history", old).await, 200);
    let people = json!({ "state_sync": [{ "type": "contact", "action": "add", "contact": { "full_name": "Budi Santoso", "phone_number": FRIEND } }] });
    assert_eq!(knock(&api, SECRET, "smb_app_state_sync", people).await, 200);
    until("the old messages are in the chat", async || {
        let (_, found) = api.ask("owner", "GET", "/v1/devices/shop/messages?chat=6281234567890", Value::Null).await;
        found["messages"].as_array().is_some_and(|all| all.len() == 2)
    })
    .await;
    assert_eq!(api.call("messages.get", json!({ "id": "H2" })).await["from_me"], true);
    let found = api.call("contacts.list", json!({ "query": "Santoso" })).await;
    assert!(found.to_string().contains("6281234567890"), "{found}");
}

#[tokio::test]
async fn chatwoot_works_for_an_official_number_with_its_files() {
    let (_, mut api) = start().await;
    let there = crate::chatwoot::Chatwoot::start().await;
    api.call("chatwoot.connect", there.wish(&api)).await;
    let picture = json!({ "id": "9001", "mime_type": "image/jpeg", "sha256": "aa", "caption": "our roof" });
    assert_eq!(knock(&api, SECRET, "messages", from_friend("C1", "image", picture)).await, 200);
    there.wait("the picture in the conversation", |t| t.said().len() == 1).await;
    let said = there.said();
    assert_eq!((&said[0]["content"], &said[0]["file"]), (&json!("our roof"), &json!("image.jpg")));
}

#[tokio::test]
async fn an_important_message_goes_through_the_official_api_while_the_number_may_not() {
    let (meta, home) = meta().await;
    let mut api = Api::linked().await;
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "official" })).await;
    assert_eq!(api.ask("owner", "PUT", "/v1/devices/official/cloud", account(&home)).await.0, 200);
    until("the official number is ready", async || api.core.is_online("official")).await;
    api.call("devices.change_settings", json!({ "important_via": "official" })).await;
    // This restricts the number.
    let refused = json!({ "to": "6281200000463", "text": "Hello", "wait_seconds": 5 });
    assert_eq!(api.call("messages.send_text", refused).await["state"], "failed");

    // Meta takes only a template for somebody who did not write.
    let code = json!({ "to": FRIEND, "text": "Your code:\n1234", "important": true, "wait_seconds": 5 });
    let sent = api.call("messages.send_text", code.clone()).await;
    assert_eq!((&sent["state"], &sent["error_code"]), (&json!("failed"), &json!("NEEDS_TEMPLATE")), "{sent}");
    let template = json!({ "name": "notice", "language": "en" });
    api.call("devices.change_settings", json!({ "important_template": template })).await;
    let sent = api.call("messages.send_text", code.clone()).await;
    assert_eq!((&sent["state"], &sent["via"]), (&json!("accepted"), &json!("official")), "{sent}");
    let out = &meta.messages()[0];
    assert_eq!((&out["type"], &out["template"]["name"]), (&json!("template"), &json!("notice")), "{out}");
    assert_eq!(out["template"]["components"][0]["parameters"][0]["text"], "Your code: 1234");
    // Here it still says what was sent.
    assert_eq!(sent["text"], "Your code:\n1234");
    let read = json!({ "statuses": [{ "id": "wamid.1", "status": "read", "timestamp": "1798361201", "recipient_id": FRIEND }] });
    assert_eq!(knock(&api, SECRET, "messages", read).await, 200);
    state_of(&mut api, &sent["id"], "read").await;

    // Somebody who just wrote to the official number gets the text itself.
    let mut said = from_friend("wamid.IN", "text", json!({ "body": "Thanks" }));
    said["messages"][0]["timestamp"] = json!(wavepost::core::now().to_string());
    assert_eq!(knock(&api, SECRET, "messages", said).await, 200);
    assert_eq!(api.call("messages.send_text", code).await["state"], "accepted");
    assert_eq!(meta.messages()[1]["text"]["body"], "Your code:\n1234");
}

#[tokio::test]
async fn a_login_code_leaves_an_official_number_in_the_template_for_codes() {
    let (meta, mut api) = start().await;
    let ask = json!({ "to": FRIEND, "app": "Bakery" });
    let (status, no) = api.ask("owner", "POST", "/v1/devices/shop/codes", ask.clone()).await;
    assert_eq!((status, &no["error"]["code"]), (422, &json!("NEEDS_TEMPLATE")), "{no}");
    let template = json!({ "name": " login_code ", "language": "id" });
    api.call("devices.change_settings", json!({ "code_template": template })).await;

    // Meta wants the code in the text and behind the button that copies it.
    let in_template = |out: &Value, code: &str| {
        let code = json!([{ "type": "text", "text": code }]);
        let components = json!([
            { "type": "body", "parameters": code },
            { "type": "button", "sub_type": "url", "index": "0", "parameters": code },
        ]);
        let wanted = json!({ "name": "login_code", "language": { "code": "id" }, "components": components });
        assert_eq!((&out["type"], &out["template"]), (&json!("template"), &wanted), "{out}");
    };
    let made = api.call("codes.send", ask).await;
    let sent = state_of(&mut api, &made["message_id"], "accepted").await;
    let text = sent["text"].as_str().unwrap();
    assert!(text.contains("is your code for Bakery"), "here it still says what it was about: {text}");
    let code = text.split(' ').next().unwrap();
    in_template(&meta.messages()[0], code);
    assert_eq!(api.call("codes.check", json!({ "to": FRIEND, "code": code })).await["ok"], true);

    // Somebody who just wrote gets the same, because Meta takes a code in nothing else.
    let other = "6281234567891";
    let made = api.call("codes.send", json!({ "to": other, "text": "Kode: {{code}}" })).await;
    let sent = state_of(&mut api, &made["message_id"], "accepted").await;
    in_template(&meta.messages()[1], sent["text"].as_str().unwrap().trim_start_matches("Kode: "));

    // A service that makes its own codes, such as Supabase, fills the same template.
    let place = json!([{ "type": "text", "text": "{{sms.otp}}" }]);
    let components = json!([
        { "type": "body", "parameters": place },
        { "type": "button", "sub_type": "url", "index": "0", "parameters": place },
    ]);
    let content = json!({ "type": "template", "name": "login_code", "language": "id", "components": components });
    let hook =
        api.call("incoming.create", json!({ "to": "{{user.phone}}", "important": true, "content": content })).await;
    let body = json!({ "user": { "phone": FRIEND }, "sms": { "otp": "561166" } });
    let called =
        api.http.post(format!("{}{}", api.base, hook["path"].as_str().unwrap())).json(&body).send().await.unwrap();
    assert_eq!(called.status(), 200);
    until("Meta has the third code", async || meta.messages().len() == 3).await;
    in_template(&meta.messages()[2], "561166");
}

#[tokio::test]
async fn a_login_code_of_a_restricted_phone_goes_in_the_template_of_the_official_number() {
    let (meta, home) = meta().await;
    let mut api = Api::linked().await;
    let template = json!({ "code_template": { "name": "login_code", "language": "en" } });
    let (status, no) = api.ask("owner", "PATCH", "/v1/devices/shop/settings", template.clone()).await;
    assert_eq!((status, &no["error"]["code"]), (422, &json!("ONLY_ON_CLOUD_API")), "{no}");
    api.ask("owner", "POST", "/v1/devices", json!({ "id": "official" })).await;
    assert_eq!(api.ask("owner", "PUT", "/v1/devices/official/cloud", account(&home)).await.0, 200);
    until("the official number is ready", async || api.core.is_online("official")).await;
    let notice = json!({ "name": "notice", "language": "en" });
    api.call("devices.change_settings", json!({ "important_via": "official", "important_template": notice })).await;
    let refused = json!({ "to": "6281200000463", "text": "Hello", "wait_seconds": 5 });
    assert_eq!(api.call("messages.send_text", refused).await["state"], "failed");

    // Without a template for codes nothing goes to Meta, also not in the one for important messages.
    let made = api.call("codes.send", json!({ "to": "6281234567891" })).await;
    let failed = state_of(&mut api, &made["message_id"], "failed").await;
    assert_eq!(failed["error_code"], "NEEDS_TEMPLATE", "{failed}");
    assert_eq!(meta.messages().len(), 0);
    assert_eq!(api.ask("owner", "PATCH", "/v1/devices/official/settings", template).await.0, 200);

    let made = api.call("codes.send", json!({ "to": FRIEND })).await;
    let sent = state_of(&mut api, &made["message_id"], "accepted").await;
    assert_eq!(sent["via"], "official", "{sent}");
    let out = &meta.messages()[0]["template"];
    let code = sent["text"].as_str().unwrap().split(' ').next().unwrap();
    assert_eq!((&out["name"], &out["components"][0]["parameters"][0]["text"]), (&json!("login_code"), &json!(code)));
    assert_eq!(api.call("codes.check", json!({ "to": FRIEND, "code": code })).await["ok"], true);
}

/// Calls every operation about the official API once.
pub async fn every_operation() -> BTreeSet<String> {
    let (meta, mut api) = start().await;
    let home = meta.home.lock().clone();
    assert_eq!(api.call("cloud.get", json!({})).await["number"]["quality_rating"], "GREEN");
    let template = json!({ "to": FRIEND, "name": "order_ready", "language": "id" });
    api.call("messages.send_template", template).await;
    api.call("messages.send_flow", json!({ "to": FRIEND, "text": "Book", "button": "Choose", "flow": "601" })).await;
    let signed = json!({ "code": "c", "app_id": "77", "app_secret": SECRET, "server": home });
    assert_eq!(api.call("cloud.sign_up", signed).await["token"], "meta-token");
    assert_eq!(api.call("cloud.token", json!({})).await["is_valid"], true);
    assert_eq!(api.call("cloud.numbers", json!({})).await["items"][0]["id"], NUMBER);
    api.call("cloud.request_code", json!({ "by": "sms", "language": "id" })).await;
    api.call("cloud.verify_code", json!({ "code": "123-456" })).await;
    assert_eq!(meta.asked("POST", &format!("{NUMBER}/verify_code"))[0]["code"], "123456");
    for name in ["register", "set_pin"] {
        api.call(&format!("cloud.{name}"), json!({ "pin": "123456" })).await;
    }
    api.call("cloud.deregister", json!({})).await;
    assert_eq!(api.call("cloud.shop", json!({})).await["is_catalog_visible"], true);
    api.call("cloud.change_shop", json!({ "is_cart_enabled": true })).await;
    let counted = api.call("cloud.analytics", json!({ "about": "messages", "start": 1, "end": 2 })).await;
    assert_eq!(counted["data_points"][0]["sent"], 3);
    let anything = json!({ "method": "GET", "path": "{account}/assigned_users", "query": { "business": "1" } });
    assert_eq!(api.call("cloud.graph", anything).await["data"][0]["name"], "Ana");
    let (status, _) =
        api.ask("owner", "POST", "/v1/devices/shop/cloud/graph", json!({ "method": "GET", "path": "../x" })).await;
    assert_eq!(status, 400);

    let found = api.call("cloud.templates", json!({ "status": "APPROVED" })).await;
    assert_eq!((&found["items"][0]["name"], &found["after"]), (&json!("order_ready"), &json!("NEXT")));
    assert_eq!(api.call("cloud.template", json!({ "template": "501" })).await["name"], "order_ready");
    let parts = json!([{ "type": "BODY", "text": "Ready" }]);
    let new = json!({ "name": "ready", "language": "id", "category": "UTILITY", "components": parts });
    assert_eq!(api.call("cloud.create_template", new).await["status"], "PENDING");
    api.call("cloud.change_template", json!({ "template": "501", "components": parts })).await;
    let (status, _) = api.ask("owner", "DELETE", "/v1/devices/shop/cloud/templates?name=ready", Value::Null).await;
    assert_eq!(status, 200);
    api.called.insert("cloud.delete_template".into());

    assert_eq!(api.call("cloud.qr_codes", json!({})).await["items"][0]["code"], "ABC");
    assert_eq!(api.call("cloud.qr_code", json!({ "code": "ABC" })).await["prefilled_message"], "Hi");
    api.call("cloud.create_qr_code", json!({ "text": "Order" })).await;
    let changed = api.call("cloud.change_qr_code", json!({ "code": "ABC", "text": "Menu" })).await;
    assert_eq!(changed["prefilled_message"], "Menu");
    api.call("cloud.delete_qr_code", json!({ "code": "ABC" })).await;

    let file = json!({ "file": { "base64": crate::ops::PNG } });
    assert_eq!(api.call("cloud.upload_media", file).await["id"], "9001");
    assert_eq!(api.call("cloud.media", json!({ "media": "9001" })).await["mime_type"], "image/png");
    let (_, bytes) = api.file("cloud.media_file", "/cloud/media/9001/file", Value::Null).await;
    assert_eq!(bytes, crate::content::sample("photo.jpg"));
    api.call("cloud.delete_media", json!({ "media": "9001" })).await;

    assert_eq!(api.call("cloud.flows", json!({})).await["items"][0]["name"], "booking");
    assert_eq!(api.call("cloud.flow", json!({ "flow": "601" })).await["status"], "DRAFT");
    api.call("cloud.create_flow", json!({ "name": "survey", "categories": ["SURVEY"] })).await;
    api.call("cloud.change_flow", json!({ "flow": "601", "name": "bookings" })).await;
    assert_eq!(api.call("cloud.flow_json", json!({ "flow": "601" })).await["version"], "7.0");
    let checked = api.call("cloud.set_flow_json", json!({ "flow": "601", "json": { "version": "7.0" } })).await;
    assert_eq!(checked["validation_errors"][0]["error"], "INVALID_PROPERTY");
    for name in ["publish_flow", "retire_flow", "delete_flow"] {
        api.call(&format!("cloud.{name}"), json!({ "flow": "601" })).await;
    }
    api.call("cloud.copy_flows", json!({ "from_account": "1" })).await;
    let days = json!({ "flow": "601", "metric": "availability", "since": "2026-12-01", "until": "2026-12-02" });
    assert_eq!(api.call("cloud.flow_metrics", days).await["name"], "ENDPOINT_AVAILABILITY");
    let made = api.call("cloud.set_flow_endpoint", json!({ "forward_url": "http://127.0.0.1:9/" })).await;
    assert!(made["public_key"].as_str().unwrap().starts_with("-----BEGIN PUBLIC KEY-----"));
    assert_eq!(made["address"], "https://wa.localhost/cloud/flow/shop");
    assert_eq!(api.call("cloud.flow_endpoint", json!({})).await["at_meta"], "VALID");

    // What every number has goes through the same operations as before.
    api.call("contacts.block", json!({ "contact": FRIEND })).await;
    assert_eq!(meta.asked("POST", &format!("{NUMBER}/block_users"))[0]["block_users"][0]["user"], format!("+{FRIEND}"));
    api.call("profile.set_about", json!({ "about": "Closed" })).await;
    api.call("cloud.disconnect", json!({})).await;
    api.called
}

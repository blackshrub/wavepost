//! Every path of WAHA's contract, called the way its clients do, with the answer compared to the contract.
//! waha/contract.json and events.json were made from the source of WAHA 2026.11.1, see NOTES.md there.

use std::collections::BTreeSet;

use hmac::{Hmac, KeyInit, Mac};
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

struct Client {
    api: Api,
    contract: Vec<Value>,
    called: BTreeSet<String>,
    wrong: Vec<String>,
}

impl Client {
    async fn new() -> Self {
        let contract = serde_json::from_str(include_str!("waha/contract.json")).unwrap();
        Self { api: Api::linked().await, contract, called: BTreeSet::new(), wrong: Vec::new() }
    }

    async fn raw(&self, method: &str, path: &str, body: &Value) -> (u16, Value) {
        let url = format!("{}{path}", self.api.base);
        let mut request = self.api.http.request(method.parse().unwrap(), url).header("X-Api-Key", "owner");
        request = request.header("Accept", "application/json");
        if !body.is_null() {
            request = request.json(body);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap_or_default())
    }

    /// `at` is a path of the contract, and `fill` what stands in its braces, in their order. The session is `shop`.
    async fn call(&mut self, method: &str, at: &str, fill: &[&str], body: Value) -> Value {
        let (path, query) = at.split_once('?').map_or((at, String::new()), |(p, q)| (p, format!("?{q}")));
        let bare = |r: &Value| r["path"].as_str().unwrap().trim_end_matches('/') == path;
        let row = self.contract.iter().find(|r| r["method"] == method && bare(r));
        let row = row.unwrap_or_else(|| panic!("no {method} {path}")).clone();
        let mut fill = fill.iter();
        let part = |p: &str| match p {
            "{session}" => "shop".to_owned(),
            p if p.starts_with('{') => (*fill.next().unwrap()).to_owned(),
            p => p.to_owned(),
        };
        let real = path.split('/').map(part).collect::<Vec<_>>().join("/");
        let (status, answer) = self.raw(method, &format!("{real}{query}"), &body).await;
        let at = format!("{method} {}", row["path"].as_str().unwrap());
        assert_eq!(json!(status), row["status"], "{at}: {answer}");
        if row["answer"].is_null() {
            assert!(answer.is_null(), "{at} answers {answer}");
        }
        compare(&row["answer"], &answer, &at, &mut self.wrong);
        self.called.insert(at);
        answer
    }

    async fn send(&mut self, at: &str, mut body: Value) -> Value {
        body["session"] = "shop".into();
        body["chatId"] = FRIEND.into();
        self.call("POST", at, &[], body).await
    }
}

#[tokio::test]
async fn every_path_answers_as_in_the_contract() {
    let mut c = Client::new().await;
    sending(&mut c).await;
    chats(&mut c).await;
    people(&mut c).await;
    groups(&mut c).await;
    sessions(&mut c).await;
    assert!(c.wrong.is_empty(), "answers that differ:\n{}", c.wrong.join("\n"));
    let path = |r: &Value| format!("{} {}", r["method"].as_str().unwrap(), r["path"].as_str().unwrap());
    let all: BTreeSet<String> = c.contract.iter().map(path).collect();
    let missing: Vec<_> = all.difference(&c.called).collect();
    assert!(missing.is_empty(), "never called: {missing:#?}");

    // docs/waha.md says the same as this test.
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/waha.md")).unwrap();
    let ticked = page.lines().filter_map(|l| l.strip_prefix("- [x] `")?.split('`').next().map(str::to_owned));
    let ticked: BTreeSet<String> = ticked.collect();
    let differ: Vec<_> = ticked.symmetric_difference(&all).collect();
    assert!(differ.is_empty(), "docs/waha.md is not up to date about {differ:#?}");
}

async fn sending(c: &mut Client) {
    let sent = c.send("/api/sendText", json!({ "text": "Hi" })).await;
    let (id, bare) = (sent["id"].as_str().unwrap().to_owned(), sent["key"]["id"].as_str().unwrap().to_owned());
    assert_eq!(id, format!("true_{FRIEND}_{bare}"));
    assert_eq!((&sent["key"]["remoteJid"], &sent["message"]["conversation"]), (&json!(FRIEND_JID), &json!("Hi")));
    let answer = c.send("/api/reply", json!({ "text": "Yes", "reply_to": id })).await;
    assert_eq!(answer["contextInfo"]["stanzaId"], json!(bare), "{answer}");
    c.call("GET", "/api/sendText?session=shop&phone=6281234567890&text=Hi", &[], Value::Null).await;
    c.send("/api/sendLinkPreview", json!({ "url": "https://example.com", "title": "Look" })).await;

    use base64::Engine;
    let data = |name: &str| base64::prelude::BASE64_STANDARD.encode(sample(name));
    let photo = json!({ "mimetype": "image/jpeg", "filename": "photo.jpg", "data": data("photo.jpg") });
    let sent = c.send("/api/sendImage", json!({ "file": photo, "caption": "Look" })).await;
    assert_eq!(sent["message"]["imageMessage"]["caption"], "Look", "{sent}");
    c.send("/api/sendFile", json!({ "file": photo, "caption": "Look" })).await;
    c.send("/api/sendSticker", json!({ "file": photo })).await;
    let note = json!({ "mimetype": "audio/ogg; codecs=opus", "data": data("note.ogg") });
    let sent = c.send("/api/sendVoice", json!({ "file": note })).await;
    assert_eq!(sent["message"]["audioMessage"]["ptt"], true, "{sent}");
    let film = json!({ "mimetype": "video/mp4", "data": data("clip.mp4") });
    c.send("/api/sendVideo", json!({ "file": film, "caption": "Look" })).await;
    c.send("/api/sendLocation", json!({ "latitude": 51.5, "longitude": -0.12, "title": "Shop" })).await;
    let card = json!([{ "vcard": "BEGIN:VCARD\nVERSION:3.0\nFN:Ana\nTEL;type=CELL;waid=447700900123:+44 7700 900123\nEND:VCARD" }]);
    c.send("/api/sendContactVcard", json!({ "contacts": card })).await;
    let poll = json!({ "name": "Tea?", "options": ["Yes", "No"], "multipleAnswers": false });
    c.send("/api/sendPoll", json!({ "poll": poll })).await;
    let rows = json!([{ "title": "Small", "rowId": "s", "description": "One cup" }]);
    let list = json!({ "title": "Menu", "description": "Pick", "footer": "Shop", "button": "Open",
                       "sections": [{ "title": "Tea", "rows": rows }] });
    c.send("/api/sendList", json!({ "message": list })).await;
    let buttons = json!([{ "type": "reply", "text": "Yes", "id": "y" }, { "type": "url", "text": "See", "url": "https://example.com" }]);
    c.send("/api/sendButtons", json!({ "header": "Sure?", "body": "Say so", "buttons": buttons })).await;
    c.send("/api/forwardMessage", json!({ "messageId": id })).await;

    let reaction = json!({ "session": "shop", "messageId": id, "reaction": "👍" });
    let sent = c.call("PUT", "/api/reaction", &[], reaction).await;
    assert_eq!(sent["_data"]["message"]["reactionMessage"]["text"], "👍");
    for on in [true, false] {
        let star = json!({ "session": "shop", "chatId": FRIEND, "messageId": id, "star": on });
        c.call("PUT", "/api/star", &[], star).await;
    }
    c.send("/api/startTyping", json!({})).await;
    c.send("/api/stopTyping", json!({})).await;

    let one = "/api/{session}/chats/{chatId}/messages/{messageId}";
    let found = c.call("GET", one, &[FRIEND, &id], Value::Null).await;
    assert_eq!((&found["id"], &found["from"], &found["fromMe"]), (&json!(id), &json!(FRIEND), &json!(true)));
    let edited = c.call("PUT", one, &[FRIEND, &id], json!({ "text": "Hello" })).await;
    assert_eq!(edited["id"], json!(id));
    c.call("DELETE", one, &[FRIEND, &id], Value::Null).await;

    let nothing = json!({ "session": "shop", "text": "Hi" });
    let (status, answer) = c.raw("POST", "/api/sendText", &nothing).await;
    assert_eq!((status, &answer["statusCode"]), (400, &json!(400)), "{answer}");
    let gone = json!({ "session": "gone", "chatId": FRIEND, "text": "Hi" });
    let told = json!({ "error": "Session \"gone\" does not exist", "session": "gone" });
    assert_eq!(c.raw("POST", "/api/sendText", &gone).await, (422, told));
}

async fn chats(c: &mut Client) {
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("IN1", words("Morning"), None)).await.unwrap();
    let all = c.call("GET", "/api/{session}/chats?limit=100", &[], Value::Null).await;
    assert!(all.as_array().unwrap().iter().any(|c| c["id"] == FRIEND), "{all}");
    let all = c.call("GET", "/api/{session}/chats/overview?limit=20", &[], Value::Null).await;
    let chat = all.as_array().unwrap().iter().find(|c| c["id"] == FRIEND).unwrap();
    assert_eq!((&chat["lastMessage"]["body"], &chat["lastMessage"]["fromMe"]), (&json!("Morning"), &json!(false)));
    let which = json!({ "pagination": { "limit": 5 }, "filter": { "ids": [FRIEND] } });
    let some = c.call("POST", "/api/{session}/chats/overview", &[], which).await;
    assert_eq!(some.as_array().unwrap().len(), 1, "{some}");

    let at = "/api/{session}/chats/{chatId}/messages";
    let found = c.call("GET", &format!("{at}?limit=3"), &[FRIEND], Value::Null).await;
    assert_eq!((found.as_array().unwrap().len(), &found[0]["id"]), (3, &json!(format!("false_{FRIEND}_IN1"))));
    let own = c.call("GET", &format!("{at}?limit=3&filter.fromMe=true"), &[FRIEND], Value::Null).await;
    assert!(own.as_array().unwrap().iter().all(|m| m["fromMe"] == true), "{own}");
    let photo = c.call("GET", &format!("/api/messages?session=shop&chatId={FRIEND}&limit=100"), &[], Value::Null).await;
    let photo = photo.as_array().unwrap().iter().find(|m| m["media"]["mimetype"] == "image/jpeg").unwrap().clone();
    let url = photo["media"]["url"].as_str().unwrap();
    let file = c.api.http.get(url).header("X-Api-Key", "owner").send().await.unwrap();
    assert_eq!((file.status().as_u16(), file.headers()["content-type"].to_str().unwrap()), (200, "image/jpeg"));

    let read = c.call("POST", &format!("{at}/read"), &[FRIEND], Value::Null).await;
    assert_eq!(read["ids"], json!(["IN1"]));
    c.send("/api/sendSeen", json!({ "messageIds": [format!("false_{FRIEND}_IN1")] })).await;
    for what in ["archive", "unarchive", "unread"] {
        c.call("POST", &format!("/api/{{session}}/chats/{{chatId}}/{what}"), &[FRIEND], Value::Null).await;
    }
    c.call("GET", "/api/{session}/chats/{chatId}/picture", &[FRIEND], Value::Null).await;
    c.call("DELETE", "/api/{session}/chats/{chatId}", &["447700900123@c.us"], Value::Null).await;
}

async fn people(c: &mut Client) {
    let all = c.call("GET", "/api/contacts/all?session=shop", &[], Value::Null).await;
    assert!(all.as_array().unwrap().iter().any(|c| c["id"] == FRIEND), "{all}");
    let of = format!("?session=shop&contactId={FRIEND}");
    let one = c.call("GET", &format!("/api/contacts{of}"), &[], Value::Null).await;
    assert_eq!((&one["id"], &one["pushname"]), (&json!(FRIEND), &json!("Ana")));
    c.call("GET", &format!("/api/contacts/about{of}"), &[], Value::Null).await;
    c.call("GET", &format!("/api/contacts/profile-picture{of}"), &[], Value::Null).await;
    for what in ["block", "unblock"] {
        let who = json!({ "session": "shop", "contactId": FRIEND });
        c.call("POST", &format!("/api/contacts/{what}"), &[], who).await;
    }
    for path in ["/api/contacts/check-exists", "/api/checkNumberStatus"] {
        let found = c.call("GET", &format!("{path}?session=shop&phone=6281234567890"), &[], Value::Null).await;
        assert_eq!(found, json!({ "numberExists": true, "chatId": FRIEND }));
    }
    let nobody = c.raw("GET", "/api/contacts/check-exists?session=shop&phone=447700900404", &Value::Null).await;
    assert_eq!(nobody, (200, json!({ "numberExists": false })));
    c.call("GET", "/api/{session}/lids/{lid}", &["100000012345678@lid"], Value::Null).await;
    let found = c.call("GET", "/api/{session}/lids/pn/{phoneNumber}", &["6281234567890"], Value::Null).await;
    assert_eq!(found["pn"], FRIEND);
    c.call("POST", "/api/{session}/presence", &[], json!({ "presence": "online" })).await;
    let typing = json!({ "chatId": FRIEND, "presence": "typing" });
    assert_eq!(c.raw("POST", "/api/shop/presence", &typing).await.0, 201);
    c.call("POST", "/api/{session}/presence/{chatId}/subscribe", &[FRIEND], Value::Null).await;
}

async fn groups(c: &mut Client) {
    let who = json!([{ "id": FRIEND }]);
    let made = c.call("POST", "/api/{session}/groups", &[], json!({ "name": "Team", "participants": who })).await;
    let id = made["id"].as_str().unwrap().to_owned();
    let all = c.call("GET", "/api/{session}/groups", &[], Value::Null).await;
    assert_eq!(all[&id]["subject"], "Team", "{all}");
    let one = "/api/{session}/groups/{id}";
    assert_eq!(c.call("GET", one, &[&id], Value::Null).await["subject"], "Team");
    c.call("PUT", &format!("{one}/subject"), &[&id], json!({ "subject": "Us" })).await;
    c.call("PUT", &format!("{one}/description"), &[&id], json!({ "description": "All of us" })).await;
    let code = c.call("GET", &format!("{one}/invite-code"), &[&id], Value::Null).await;
    assert!(!code.as_str().unwrap().contains('/') && !code.as_str().unwrap().is_empty(), "{code}");
    c.call("GET", &format!("{one}/participants"), &[&id], Value::Null).await;
    let people = c.call("GET", &format!("{one}/participants/v2"), &[&id], Value::Null).await;
    assert!(people.as_array().unwrap().iter().any(|p| p["pn"] == FRIEND), "{people}");
    for what in ["admin/promote", "admin/demote", "participants/remove", "participants/add"] {
        let done = c.call("POST", &format!("{one}/{what}"), &[&id], json!({ "participants": who })).await;
        assert_eq!(done[0]["status"], "200", "{what}: {done}");
    }
    c.call("POST", &format!("{one}/leave"), &[&id], Value::Null).await;
}

async fn sessions(c: &mut Client) {
    // Nobody scans a code here, so a new number stays unlinked however long the test takes.
    c.api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    c.call("GET", "/ping", &[], Value::Null).await;
    c.call("GET", "/api/version", &[], Value::Null).await;
    c.call("GET", "/api/server/version", &[], Value::Null).await;
    let one = "/api/sessions/{session}";
    let shop = c.call("GET", one, &[], Value::Null).await;
    assert_eq!((&shop["name"], &shop["status"]), (&json!("shop"), &json!("WORKING")));
    let me = c.call("GET", &format!("{one}/me"), &[], Value::Null).await;
    assert_eq!(me, shop["me"]);
    c.call("GET", "/api/{session}/profile", &[], Value::Null).await;
    assert_eq!(c.raw("GET", "/api/shop/auth/qr", &Value::Null).await.0, 422, "it is linked already");
    let gone = json!({ "message": "Session not found", "error": "Not Found", "statusCode": 404 });
    assert_eq!(c.raw("GET", "/api/sessions/gone", &Value::Null).await, (404, gone));

    let hook = |url: &str| {
        json!({ "url": url, "events": ["message", "session.status"], "hmac": { "key": "secret" },
        "retries": { "attempts": 3, "delaySeconds": 5, "policy": "constant" }, "customHeaders": [{ "name": "X-Team", "value": "a" }] })
    };
    let config = json!({ "metadata": { "user.id": "7" }, "webhooks": [hook("http://127.0.0.1:9/a"), hook("http://127.0.0.1:9/b")] });
    let set = c.call("PUT", one, &[], json!({ "config": config })).await["config"].clone();
    assert_eq!((&set["metadata"], set["webhooks"].as_array().unwrap().len()), (&json!({ "user.id": "7" }), 2), "{set}");
    assert_eq!(
        (&set["webhooks"][0]["events"], &set["webhooks"][0]["retries"]["attempts"]),
        (&json!(["message", "session.status"]), &json!(3))
    );
    // A webhook that is not in the list any more is gone.
    let less = json!({ "config": { "webhooks": [hook("http://127.0.0.1:9/b")] } });
    let set = c.call("PUT", one, &[], less).await["config"]["webhooks"].clone();
    assert_eq!((set.as_array().unwrap().len(), &set[0]["url"]), (1, &json!("http://127.0.0.1:9/b")));
    // A client that writes back what it read loses neither the key nor its own headers.
    assert_eq!((&set[0]["hmac"], &set[0]["customHeaders"][0]["value"]), (&Value::Null, &json!("hidden")));
    c.call("PUT", one, &[], json!({ "config": { "webhooks": set } })).await;
    let id = c.api.core.list_webhooks(Some("shop")).await.unwrap()[0].id.clone();
    let kept = c.api.core.webhook_wish(&id).unwrap();
    assert_eq!((kept.secret.as_deref(), kept.headers["X-Team"].as_str()), (Some("secret"), "a"));

    let new = json!({ "name": "second", "config": { "webhooks": [hook("http://127.0.0.1:9/a")] } });
    let made = c.call("POST", "/api/sessions", &[], new.clone()).await;
    assert_eq!((&made["name"], &made["status"]), (&json!("second"), &json!("SCAN_QR_CODE")), "{made}");
    let there = c.raw("POST", "/api/sessions", &new).await;
    assert_eq!(there.0, 422);
    assert_eq!(there.1["message"], "Session 'second' already exists. Use PUT to update it.");
    let all = c.call("GET", "/api/sessions?all=true", &[], Value::Null).await;
    assert_eq!(all.as_array().unwrap().len(), 2, "{all}");
    c.call("GET", "/api/screenshot?session=second", &[], Value::Null).await;
    let raw = c.raw("GET", "/api/second/auth/qr?format=raw", &Value::Null).await;
    assert!(raw.0 == 200 && raw.1["value"].is_string(), "{raw:?}");
    let picture = c.api.http.get(format!("{}/api/second/auth/qr", c.api.base)).header("X-Api-Key", "owner");
    assert_eq!(picture.send().await.unwrap().headers()["content-type"], "image/png");
    let early = json!({ "session": "second", "chatId": FRIEND, "text": "Hi" });
    let (status, answer) = c.raw("POST", "/api/sendText", &early).await;
    assert_eq!((status, &answer["status"]), (422, &json!("SCAN_QR_CODE")), "{answer}");

    // One that was made without a start shows a code as soon as somebody starts it.
    let later = json!({ "name": "later", "start": false });
    assert_eq!(c.raw("POST", "/api/sessions", &later).await.1["status"], "STOPPED");
    let (status, answer) = c.raw("GET", "/api/later/auth/qr", &Value::Null).await;
    let wanted = (422, &json!("STOPPED"), &json!(["SCAN_QR_CODE"]));
    assert_eq!((status, &answer["status"], &answer["expected"]), wanted, "{answer}");
    assert_eq!(c.raw("POST", "/api/sessions/later/start", &Value::Null).await.1["status"], "SCAN_QR_CODE");
    assert_eq!(c.raw("GET", "/api/later/auth/qr?format=raw", &Value::Null).await.0, 200);
    c.raw("DELETE", "/api/sessions/later", &Value::Null).await;

    c.call("POST", &format!("{one}/restart"), &[], Value::Null).await;
    assert_eq!(c.call("POST", &format!("{one}/stop"), &[], Value::Null).await["status"], "STOPPED");
    let seen = c.raw("GET", "/api/sessions/", &Value::Null).await.1;
    assert_eq!(seen.as_array().unwrap().len(), 1, "a stopped one is left out: {seen}");
    c.call("POST", &format!("{one}/start"), &[], Value::Null).await;
    c.call("POST", "/api/sessions/start", &[], json!({ "name": "third" })).await;
    c.call("POST", "/api/sessions/stop", &[], json!({ "name": "third" })).await;
    c.call("POST", "/api/sessions/logout", &[], json!({ "name": "third" })).await;
    assert_eq!(c.raw("GET", "/api/sessions/third", &Value::Null).await.0, 404);
    c.call("POST", &format!("{one}/logout"), &[], Value::Null).await;
    c.call("GET", "/api/{session}/auth/qr", &[], Value::Null).await;
    c.call("POST", "/api/{session}/auth/request-code", &[], json!({ "phoneNumber": "447700900100" })).await;
    c.call("DELETE", one, &[], Value::Null).await;
    assert_eq!(c.raw("DELETE", "/api/sessions/shop", &Value::Null).await.0, 200, "it is gone already");

    let url = format!("{}/api/sessions", c.api.base);
    let refused = c.api.http.get(url).header("X-Api-Key", "wrong").send().await.unwrap();
    assert_eq!(refused.status().as_u16(), 401);
    assert_eq!(refused.json::<Value>().await.unwrap(), json!({ "message": "Unauthorized", "statusCode": 401 }));
}

/// What a receiver got: the headers, the body as it came and what it says.
type Heard = std::sync::Arc<Mutex<Vec<(axum::http::HeaderMap, String, Value)>>>;

#[tokio::test]
async fn a_receiver_hears_what_waha_would_say() {
    let c = Client::new().await;
    let heard = Heard::default();
    let record = heard.clone();
    let hear = async move |headers: axum::http::HeaderMap, body: String| {
        let told = serde_json::from_str(&body).unwrap();
        record.lock().push((headers, body, told));
    };
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/waha", socket.local_addr().unwrap());
    let app = axum::Router::new().route("/waha", axum::routing::post(hear));
    tokio::spawn(async { axum::serve(socket, app).await });

    let hook = json!({ "url": url, "events": ["*"], "hmac": { "key": "secret" } });
    let config = json!({ "config": { "webhooks": [hook], "metadata": { "user.id": "7" } } });
    assert_eq!(c.raw("PUT", "/api/sessions/shop", &config).await.0, 200);
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    let photo =
        Content::Image { file: media("image/jpeg"), caption: Some("Here".into()), view_once: false, compress: false };
    link.deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("P1", photo, None) }).await.unwrap();
    let gone = Change::Revoke { target: "T1".into(), by_admin: false };
    link.deliver("shop", received("R1", words(""), Some(gone))).await.unwrap();
    let text = json!({ "session": "shop", "chatId": FRIEND, "text": "Yes" });
    let id = c.raw("POST", "/api/sendText", &text).await.1["id"].as_str().unwrap().to_owned();
    let read = LinkEvent::Receipt {
        ids: vec![id.rsplit('_').next().unwrap().to_owned()],
        chat: FRIEND_JID.into(),
        from: FRIEND_JID.into(),
        lid: None,
        mark: Mark::Read,
        at: wavepost::core::now(),
    };
    link.tell("shop", read).await;
    let of = |event: &str| heard.lock().iter().filter(|h| h.2["event"] == event).cloned().collect::<Vec<_>>();
    until("the receiver hears all of it", async || {
        of("message").len() >= 2
            && of("message.any").len() >= 3
            && !of("message.revoked").is_empty()
            && !of("message.ack").is_empty()
    })
    .await;

    let shapes: Value = serde_json::from_str(include_str!("waha/events.json")).unwrap();
    let mut wrong = Vec::new();
    for (headers, body, told) in heard.lock().iter() {
        let event = told["event"].as_str().unwrap();
        compare(&shapes["envelope"], told, event, &mut wrong);
        compare(&shapes["events"][event], &told["payload"], event, &mut wrong);
        assert_eq!((&told["session"], &told["metadata"]), (&json!("shop"), &json!({ "user.id": "7" })));
        let mut mac = Hmac::<sha2::Sha512>::new_from_slice(b"secret").unwrap();
        mac.update(body.as_bytes());
        assert_eq!(headers["x-webhook-hmac"].to_str().unwrap(), hex::encode(mac.finalize().into_bytes()));
        assert_eq!(headers["x-webhook-hmac-algorithm"], "sha512");
        assert_eq!(headers["x-webhook-timestamp"].len(), 13, "it counts in milliseconds");
    }
    assert!(wrong.is_empty(), "events that differ:\n{}", wrong.join("\n"));
    let first = &of("message")[0].2["payload"];
    assert_eq!((&first["id"], &first["body"]), (&json!(format!("false_{FRIEND}_T1")), &json!("Hello")));
    assert!(of("message").iter().all(|h| h.2["payload"]["fromMe"] == false));
    assert!(of("message.any").iter().any(|h| h.2["payload"]["id"] == json!(id) && h.2["payload"]["source"] == "api"));
    assert_eq!(of("message.revoked")[0].2["payload"]["revokedMessageId"], "T1");
    assert!(of("message.ack").iter().any(|h| h.2["payload"]["ackName"] == "READ" && h.2["payload"]["id"] == json!(id)));
}

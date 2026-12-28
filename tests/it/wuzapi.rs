//! Every path of WuzAPI's contract that answers here, called the way its clients do, with the answer compared to it.
//! wuzapi/contract.json was made from the source of WuzAPI, see NOTES.md there.

use std::collections::BTreeSet;
use std::sync::Arc;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::{Change, Inbound, LinkEvent, Mark};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, sample, words};
use crate::evolution_api::compare;
use crate::payloads::media;
use crate::people::ring;

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const KEY: &str = "0123456789abcdef0123456789abcdef";

struct Client {
    api: Api,
    contract: Vec<Value>,
    called: BTreeSet<String>,
    wrong: Vec<String>,
}

impl Client {
    async fn new() -> Self {
        let contract = serde_json::from_str(include_str!("wuzapi/contract.json")).unwrap();
        Self { api: Api::linked().await, contract, called: BTreeSet::new(), wrong: Vec::new() }
    }

    /// The admin sends his token bare, and a user in the header `token`.
    async fn raw(&self, token: &str, method: &str, path: &str, body: &Value) -> (u16, Value) {
        let request = self.api.http.request(method.parse().unwrap(), format!("{}{path}", self.api.base));
        let name = if path.starts_with("/admin/") { "Authorization" } else { "token" };
        let mut request = request.header(name, token);
        if !body.is_null() {
            request = request.json(body);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap_or_default())
    }

    /// `at` is a path of the contract, and `fill` what stands in its braces.
    async fn by(&mut self, token: &str, method: &str, at: &str, fill: &str, body: Value) -> Value {
        let (path, query) = at.split_once('?').map_or((at, String::new()), |(p, q)| (p, format!("?{q}")));
        let row = self.contract.iter().find(|r| r["method"] == method && r["path"] == path);
        let row = row.unwrap_or_else(|| panic!("no {method} {path}")).clone();
        let real = path.split('/').map(|p| if p.starts_with('{') { fill } else { p }).collect::<Vec<_>>().join("/");
        let (status, answer) = self.raw(token, method, &format!("{real}{query}"), &body).await;
        let at = format!("{method} {path}");
        assert_eq!(json!(status), row["status"], "{at}: {answer}");
        compare(&row["answer"], &answer, &at, &mut self.wrong);
        self.called.insert(at);
        answer["data"].clone()
    }

    async fn call(&mut self, method: &str, at: &str, body: Value) -> Value {
        self.by("owner", method, at, "", body).await
    }

    async fn send(&mut self, what: &str, mut body: Value) -> String {
        body["Phone"] = FRIEND.into();
        let sent = self.call("POST", &format!("/chat/send/{what}"), body).await;
        sent["Id"].as_str().unwrap().to_owned()
    }
}

fn data(name: &str, kind: &str) -> String {
    format!("data:{kind};base64,{}", BASE64_STANDARD.encode(sample(name)))
}

#[tokio::test]
async fn every_path_answers_as_in_the_contract() {
    let mut c = Client::new().await;
    sending(&mut c).await;
    chats(&mut c).await;
    people(&mut c).await;
    groups(&mut c).await;
    webhooks(&mut c).await;
    sessions(&mut c).await;
    assert!(c.wrong.is_empty(), "answers that differ:\n{}", c.wrong.join("\n"));
    let path = |r: &Value| format!("{} {}", r["method"].as_str().unwrap(), r["path"].as_str().unwrap());
    let all: BTreeSet<String> = c.contract.iter().map(path).collect();
    let missing: Vec<_> = all.difference(&c.called).collect();
    assert!(missing.is_empty(), "never called: {missing:#?}");

    // docs/wuzapi.md says the same as this test.
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/wuzapi.md")).unwrap();
    let ticked = page.lines().filter_map(|l| l.strip_prefix("- [x] `")?.split('`').next().map(str::to_owned));
    let ticked: BTreeSet<String> = ticked.collect();
    let differ: Vec<_> = ticked.symmetric_difference(&all).collect();
    assert!(differ.is_empty(), "docs/wuzapi.md is not up to date about {differ:#?}");
}

async fn sending(c: &mut Client) {
    let id = c.send("text", json!({ "Body": "Hi", "Id": "3EB0A1B2C3D4E5F6A7B8C9", "LinkPreview": false })).await;
    assert_eq!(id, "3EB0A1B2C3D4E5F6A7B8C9", "a client may choose the id");
    // WhatsApp's own program never makes this one. The message gets another, and goes out once however often it is asked.
    let first = c.send("text", json!({ "Body": "Hi", "Id": "order-17" })).await;
    assert_eq!(
        (first.starts_with("3EB0"), c.send("text", json!({ "Body": "Hi", "Id": "order-17" })).await),
        (true, first)
    );
    // Its programs read a field without regard to capitals.
    let (status, answer) = c
        .raw(
            "owner",
            "POST",
            "/chat/send/text",
            &json!({ "phone": FRIEND, "body": "Hi", "contextinfo": { "stanzaid": id } }),
        )
        .await;
    assert_eq!((status, &answer["success"]), (200, &json!(true)), "{answer}");
    c.send("image", json!({ "Image": data("photo.jpg", "image/jpeg"), "Caption": "Look" })).await;
    c.send("document", json!({ "Document": data("photo.jpg", "application/octet-stream"), "FileName": "photo.jpg" }))
        .await;
    c.send("sticker", json!({ "Sticker": data("photo.jpg", "image/jpeg") })).await;
    c.send("video", json!({ "Video": data("clip.mp4", "video/mp4") })).await;
    c.send("audio", json!({ "Audio": data("note.ogg", "audio/ogg") })).await;
    c.send("voice", json!({ "Audio": data("note.ogg", "audio/ogg") })).await;
    c.send("location", json!({ "Latitude": 51.5, "Longitude": -0.12, "Name": "Shop" })).await;
    let card = "BEGIN:VCARD\nVERSION:3.0\nFN:Ana\nTEL;waid=447700900123:+447700900123\nEND:VCARD";
    c.send("contact", json!({ "Name": "Ana", "Vcard": card })).await;
    c.send("poll", json!({ "Group": FRIEND_JID, "Header": "Tea?", "Options": ["Yes", "No"], "SelectableCount": 1 }))
        .await;
    let rows = json!([{ "title": "Drinks", "rows": [{ "title": "Tea", "desc": "Hot", "RowId": "tea" }] }]);
    c.send("list", json!({ "ButtonText": "Menu", "Desc": "Choose", "TopText": "Shop", "Sections": rows })).await;
    let two = json!([{ "type": "reply", "title": "Yes", "id": "y" }, { "type": "reply", "title": "No", "id": "n" }]);
    c.send("buttons", json!({ "Title": "Tea?", "Body": "Choose", "Buttons": two })).await;
    c.send("edit", json!({ "Id": id, "Body": "Hello" })).await;
    c.call("POST", "/chat/react", json!({ "Phone": FRIEND, "Id": format!("me:{id}"), "Body": "👍" })).await;
    c.call("POST", "/chat/delete", json!({ "Phone": FRIEND, "Id": id })).await;

    let (status, answer) = c.raw("owner", "POST", "/chat/send/text", &json!({ "Phone": FRIEND })).await;
    assert_eq!(status, 400);
    assert_eq!(answer, json!({ "code": 400, "error": "missing Body in Payload", "success": false }));
}

async fn chats(c: &mut Client) {
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("IN1", words("Morning"), None)).await.unwrap();
    until("the message is there", async || {
        let (_, all) = c.raw("owner", "GET", &format!("/chat/history?chat_jid={FRIEND_JID}"), &Value::Null).await;
        all["data"].as_array().is_some_and(|all| all.iter().any(|m| m["message_id"] == "IN1"))
    })
    .await;
    let found = c.call("GET", &format!("/chat/history?chat_jid={FRIEND_JID}&limit=1"), Value::Null).await;
    assert_eq!((&found[0]["message_id"], &found[0]["text_content"]), (&json!("IN1"), &json!("Morning")), "{found}");
    let (_, index) = c.raw("owner", "GET", "/chat/history?chat_jid=index", &Value::Null).await;
    assert_eq!(index["data"]["shop"][0]["chat_jid"], FRIEND_JID, "{index}");
    let mark = json!({ "Id": ["IN1"], "ChatPhone": FRIEND, "SenderPhone": FRIEND });
    c.call("POST", "/chat/markread", mark.clone()).await;
    c.call("POST", "/chat/markplayed", mark).await;
    c.call("POST", "/chat/presence", json!({ "Phone": FRIEND, "State": "composing", "Media": "audio" })).await;
    c.call("POST", "/chat/archive", json!({ "jid": FRIEND_JID, "archive": true })).await;
    // The engine of the tests hands back the message it was asked with, so its keys have to stand in the answer.
    let keys = json!({ "Url": "https://mmg.whatsapp.net/v/file", "DirectPath": "/v/file", "Mimetype": "image/jpeg",
                       "MediaKey": "AAAA", "FileEncSHA256": "AAAA", "FileSHA256": "AAAA", "FileLength": 3 });
    for kind in ["image", "video", "audio", "document", "sticker"] {
        let file = c.call("POST", &format!("/chat/download{kind}"), keys.clone()).await;
        assert_eq!(file["Mimetype"], "image/jpeg");
        let bytes = file["Data"].as_str().unwrap().strip_prefix("data:image/jpeg;base64,").unwrap();
        let bytes = BASE64_STANDARD.decode(bytes).unwrap();
        assert!(bytes.windows(7).any(|part| part == b"/v/file"), "{kind}");
    }
    link.tell("shop", LinkEvent::Call(ring("C1", "offer"))).await;
    let call = json!({ "call_from": FRIEND_JID, "call_id": "C1" });
    c.call("POST", "/call/reject", call).await;
}

async fn people(c: &mut Client) {
    let found = c.call("POST", "/user/check", json!({ "Phone": [FRIEND] })).await;
    let one = &found["Users"][0];
    assert_eq!((&one["Query"], &one["IsInWhatsapp"], &one["JID"]), (&json!(FRIEND), &json!(true), &json!(FRIEND_JID)));
    let found = c.call("POST", "/user/info", json!({ "Phone": [FRIEND] })).await;
    assert!(found["Users"][FRIEND_JID]["Devices"].is_array(), "{found}");
    let none = c.raw("owner", "POST", "/user/avatar", &json!({ "Phone": FRIEND })).await;
    assert_eq!(none, (500, json!({ "code": 500, "error": "no avatar found", "success": false })));
    let all = c.call("GET", "/user/contacts", Value::Null).await;
    assert_eq!(all[FRIEND_JID]["Found"], true, "{all}");
    c.by("owner", "GET", "/user/lid/{jid}", FRIEND, Value::Null).await;
    c.call("POST", "/user/presence", json!({ "type": "available" })).await;
    let blocked = c.call("POST", "/user/block", json!({ "Phone": FRIEND })).await;
    assert_eq!(blocked["Details"], "User blocked");
    c.call("GET", "/user/blocklist", Value::Null).await;
    c.call("POST", "/user/unblock", json!({ "Phone": FRIEND })).await;
    c.call("POST", "/status/set/text", json!({ "Body": "Open until five" })).await;
}

async fn groups(c: &mut Client) {
    let made = c.call("POST", "/group/create", json!({ "name": "Team", "participants": [FRIEND] })).await;
    let id = made["JID"].as_str().unwrap().to_owned();
    let all = c.call("GET", "/group/list", Value::Null).await;
    assert!(all["Groups"].as_array().unwrap().iter().any(|g| g["JID"] == *id && g["Name"] == "Team"), "{all}");
    let one = c.call("GET", &format!("/group/info?groupJID={id}"), Value::Null).await;
    assert!(one["Participants"].as_array().unwrap().iter().any(|p| p["JID"] == FRIEND_JID), "{one}");
    for (what, field, value) in [
        ("name", "Name", json!("Crew")),
        ("topic", "Topic", json!("Who comes")),
        ("announce", "Announce", json!(true)),
        ("locked", "Locked", json!(true)),
        ("ephemeral", "Duration", json!("7d")),
        ("photo", "Image", json!(data("photo.jpg", "image/jpeg"))),
        ("photo/remove", "GroupJID", json!(id)),
    ] {
        let mut wish = json!({ "GroupJID": id });
        wish[field] = value;
        c.call("POST", &format!("/group/{what}"), wish).await;
        if what == "photo" {
            let shown = c.call("POST", "/user/avatar", json!({ "Phone": id, "Preview": true })).await;
            assert!(shown["url"].as_str().unwrap().starts_with("https://"), "{shown}");
        }
    }
    for action in ["promote", "demote", "remove", "add"] {
        let wish = json!({ "GroupJID": id, "Phone": [FRIEND], "Action": action });
        c.call("POST", "/group/updateparticipants", wish).await;
    }
    let link = c.call("GET", &format!("/group/invitelink?groupJID={id}"), Value::Null).await["InviteLink"].clone();
    c.call("POST", "/group/inviteinfo", json!({ "Code": link })).await;
    c.call("POST", "/group/join", json!({ "Code": link })).await;
    c.call("POST", "/group/leave", json!({ "GroupJID": id })).await;
}

async fn webhooks(c: &mut Client) {
    let nothing = c.call("GET", "/webhook", Value::Null).await;
    assert_eq!(nothing, json!({ "webhook": "", "subscribe": [] }));
    let url = "http://127.0.0.1:9/a";
    c.call("POST", "/webhook", json!({ "webhookurl": url, "events": ["Message", "ReadReceipt"] })).await;
    let set = c.call("GET", "/webhook", Value::Null).await;
    assert_eq!(set, json!({ "webhook": url, "subscribe": ["Message", "ReadReceipt"] }));
    let changed = c.call("PUT", "/webhook", json!({ "webhook": url, "events": ["All"], "active": true })).await;
    assert_eq!((&changed["events"], &changed["active"]), (&json!(["All"]), &json!(true)));
    let short = c.raw("owner", "POST", "/session/hmac/config", &json!({ "hmac_key": "short" })).await;
    assert_eq!(short.0, 400);
    c.call("POST", "/session/hmac/config", json!({ "hmac_key": KEY })).await;
    assert_eq!(c.call("GET", "/session/hmac/config", Value::Null).await["hmac_key"], "***");
    c.call("DELETE", "/session/hmac/config", Value::Null).await;
    c.call("DELETE", "/webhook", Value::Null).await;
    assert_eq!(c.call("GET", "/webhook", Value::Null).await["webhook"], "");
}

async fn sessions(c: &mut Client) {
    // Nobody scans a code here, so a new number stays unlinked however long the test takes.
    c.api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    let status = c.call("GET", "/session/status", Value::Null).await;
    assert_eq!((&status["connected"], &status["loggedIn"]), (&json!(true), &json!(true)), "{status}");
    let again = c.raw("owner", "POST", "/session/connect", &json!({})).await;
    assert_eq!((again.0, &again.1["error"]), (409, &json!("already connected")));

    let new = json!({ "name": "Second shop", "token": "second-token", "webhook": "http://127.0.0.1:9/b", "events": "Message" });
    let made = c.call("POST", "/admin/users", new.clone()).await;
    let id = made["id"].as_str().unwrap().to_owned();
    assert_eq!((id.as_str(), &made["token"]), ("Second-shop", &json!("second-token")), "{made}");
    assert_eq!(c.raw("owner", "POST", "/admin/users", &new).await.0, 409);
    assert_eq!(c.call("GET", "/admin/users", Value::Null).await.as_array().unwrap().len(), 2);
    c.by("owner", "GET", "/admin/users/{id}", &id, Value::Null).await;
    c.by("owner", "PUT", "/admin/users/{id}", &id, json!({ "events": "Message,ReadReceipt" })).await;

    // The token of a user reaches its own number and nothing of the admin's.
    let user = "second-token";
    assert_eq!(c.raw(user, "GET", "/admin/users", &Value::Null).await.0, 403);
    let text = json!({ "Phone": FRIEND, "Body": "Hi" });
    let early = c.raw(user, "POST", "/chat/send/text", &text).await;
    assert_eq!(early, (500, json!({ "code": 500, "error": "no session", "success": false })));
    c.by(user, "POST", "/session/connect", "", json!({ "Subscribe": ["Message"], "Immediate": true })).await;
    let qr = c.by(user, "GET", "/session/qr", "", Value::Null).await;
    assert!(qr["QRCode"].as_str().unwrap().starts_with("data:image/png;base64,"));
    let status = c.by(user, "GET", "/session/status", "", Value::Null).await;
    assert_eq!((&status["name"], &status["loggedIn"]), (&json!("Second-shop"), &json!(false)), "{status}");
    assert!(status["qrcode"].as_str().unwrap().starts_with("data:image/png;base64,"), "{status}");
    c.by(user, "POST", "/session/pairphone", "", json!({ "Phone": "447700900100" })).await;
    c.by(user, "POST", "/session/disconnect", "", Value::Null).await;
    c.by(user, "POST", "/session/proxy", "", json!({ "enable": false })).await;

    // The token in the address does the same.
    let url = format!("{}/session/status?token={user}", c.api.base);
    let told: Value = c.api.http.get(url).send().await.unwrap().json().await.unwrap();
    assert_eq!(told["data"]["name"], "Second-shop", "{told}");

    let wrong = c.raw("nobody", "GET", "/session/status", &Value::Null).await;
    assert_eq!(wrong, (401, json!({ "code": 401, "error": "unauthorized", "success": false })));
    c.by("owner", "DELETE", "/admin/users/{id}", &id, Value::Null).await;
    for (name, rest) in [("third", "/full"), ("fourth", "/preserve-devices")] {
        c.call("POST", "/admin/users", json!({ "name": name, "token": format!("{name}-token") })).await;
        c.by("owner", "DELETE", &format!("/admin/users/{{id}}{rest}"), name, Value::Null).await;
    }
    c.call("POST", "/session/logout", Value::Null).await;
}

#[tokio::test]
async fn a_receiver_hears_what_wuzapi_would_say() {
    let mut c = Client::new().await;
    type Heard = Arc<Mutex<Vec<(axum::http::HeaderMap, String)>>>;
    let heard = Heard::default();
    let record = heard.clone();
    let hear = async move |headers: axum::http::HeaderMap, body: String| record.lock().push((headers, body));
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/wuzapi", socket.local_addr().unwrap());
    let app = axum::Router::new().route("/wuzapi", axum::routing::post(hear));
    let app = app.layer(axum::extract::DefaultBodyLimit::disable());
    tokio::spawn(async { axum::serve(socket, app).await });

    c.call("POST", "/webhook", json!({ "webhookurl": url, "events": ["All"] })).await;
    c.call("POST", "/session/hmac/config", json!({ "hmac_key": KEY })).await;
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("T1", words("Hello & <welcome>"), None)).await.unwrap();
    let photo =
        Content::Image { file: media("image/jpeg"), caption: Some("Here".into()), view_once: false, compress: false };
    link.deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("P1", photo, None) }).await.unwrap();
    let gone = Change::Revoke { target: "T1".into(), by_admin: false };
    link.deliver("shop", received("R1", words(""), Some(gone))).await.unwrap();
    let id = c.send("text", json!({ "Body": "Yes" })).await;
    let read = LinkEvent::Receipt {
        ids: vec![id.clone()],
        chat: FRIEND_JID.into(),
        from: FRIEND_JID.into(),
        lid: None,
        mark: Mark::Read,
        at: wavepost::core::now(),
    };
    link.tell("shop", read).await;

    // A form with the news as text in `jsonData`, which is what WuzAPI sends unless it is told otherwise.
    let fields = |body: &str| serde_urlencoded::from_str::<Vec<(String, String)>>(body).unwrap();
    let news = |body: &str| {
        let all = fields(body);
        let json = &all.iter().find(|(name, _)| name == "jsonData").unwrap().1;
        serde_json::from_str::<Value>(json).unwrap()
    };
    let of = |kind: &str| {
        let all = heard.lock();
        all.iter().map(|h| news(&h.1)).filter(|n| n["type"] == kind).collect::<Vec<_>>()
    };
    until("the receiver hears all of it", async || {
        of("Message").len() >= 3
            && !of("SendMessage").is_empty()
            && of("ReadReceipt").iter().any(|n| n["state"] == "Read")
    })
    .await;

    for (headers, body) in heard.lock().iter() {
        assert_eq!(headers["content-type"], "application/x-www-form-urlencoded");
        let names: Vec<String> = fields(body).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["instanceName", "jsonData", "userID"]);
        use hmac::{Hmac, KeyInit, Mac};
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(KEY.as_bytes()).unwrap();
        mac.update(body.as_bytes());
        assert_eq!(headers["x-hmac-signature"].to_str().unwrap(), hex::encode(mac.finalize().into_bytes()));
    }
    let all = of("Message");
    let by = |id: &str| all.iter().find(|n| n["event"]["Info"]["ID"] == id).unwrap_or_else(|| panic!("no {id}"));
    let first = &by("T1")["event"];
    assert_eq!(first["Info"]["Sender"], FRIEND_JID, "{first}");
    assert_eq!(first["Info"]["IsFromMe"], false);
    let text = first["Message"]["conversation"].as_str().or(first["Message"]["extendedTextMessage"]["text"].as_str());
    assert_eq!(text, Some("Hello & <welcome>"), "{first}");
    let photo = by("P1");
    assert_eq!((&photo["mimeType"], photo["base64"].is_string()), (&json!("image/jpeg"), true), "{photo}");
    assert_eq!(BASE64_STANDARD.decode(photo["base64"].as_str().unwrap()).unwrap(), sample("photo.jpg"));
    assert!(photo["event"]["Message"]["imageMessage"].is_object(), "{photo}");
    assert_eq!(of("ReadReceipt")[0]["event"]["MessageIDs"][0], id.as_str());
    assert_eq!(of("SendMessage")[0]["source"], "api");
}

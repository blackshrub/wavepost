//! Every path of Evolution API's contract, called the way its clients do, with the answer compared to the contract.
//! evolution_api/contract.json and events.json were made from the source of Evolution API 2.3.8, see NOTES.md there.

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::extract::Path;
use axum::routing::post;
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::{Change, Inbound, LinkEvent, Mark};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, sample, words};
use crate::payloads::media;

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";

/// Fields that are null when there is nothing to say, as its own answers have them.
const NULL: [&str; 24] = [
    "contextInfo",
    "webhookWaBusiness",
    "accessTokenWaBusiness",
    "pairingCode",
    "whatsappWebVersion",
    "ownerJid",
    "profileName",
    "profilePicUrl",
    "profilePictureUrl",
    "pictureUrl",
    "businessId",
    "token",
    "number",
    "clientName",
    "disconnectionReasonCode",
    "disconnectionObject",
    "disconnectionAt",
    "windowStart",
    "windowExpires",
    "buffer",
    "pushName",
    "participant",
    "imgUrl",
    "subject",
];
/// Parts of the server that Evolution API lists and WavePost does not have as such.
const PARTS: [&str; 6] = ["Chatwoot", "Proxy", "Rabbitmq", "Nats", "Sqs", "Websocket"];

/// Compares an answer with its shape. `name?` is a field that can be left out.
pub fn compare(shape: &Value, value: &Value, at: &str, wrong: &mut Vec<String>) {
    let mut must = |fits: bool| {
        if !fits {
            wrong.push(format!("{at} is {value}, expected {shape}"));
        }
    };
    match shape {
        Value::Object(fields) => {
            must(value.is_object());
            for (name, shape) in fields {
                let (bare, needed) = (name.trim_end_matches('?'), !name.ends_with('?'));
                let at = format!("{at}.{bare}");
                match value.get(bare) {
                    Some(Value::Null) if !needed || NULL.contains(&bare) || PARTS.contains(&bare) => {}
                    Some(value) => compare(shape, value, &at, wrong),
                    None if needed => wrong.push(format!("{at} is missing")),
                    None => {}
                }
            }
        }
        Value::Array(item) => {
            must(value.is_array());
            for value in value.as_array().into_iter().flatten() {
                compare(&item[0], value, at, wrong);
            }
        }
        Value::String(kind) => match kind.split_once(':') {
            Some((_, words)) => must(value.as_str().is_some_and(|v| words.split('|').any(|w| w == v))),
            None => must(match kind.as_str() {
                "s" => value.is_string(),
                "i" => value.is_i64() || value.is_u64(),
                "n" => value.is_number(),
                "b" => value.is_boolean(),
                _ => value.is_object(),
            }),
        },
        _ => {}
    }
}

struct Client {
    api: Api,
    key: String,
    contract: Vec<Value>,
    called: BTreeSet<String>,
    wrong: Vec<String>,
}

impl Client {
    async fn new(api: Api) -> Self {
        let contract = serde_json::from_str(include_str!("evolution_api/contract.json")).unwrap();
        Self { api, key: "owner".into(), contract, called: BTreeSet::new(), wrong: Vec::new() }
    }

    async fn raw(&self, method: &str, path: &str, body: &Value) -> (u16, Value) {
        let url = format!("{}{path}", self.api.base);
        let mut request = self.api.http.request(method.parse().unwrap(), url).header("apikey", &self.key);
        if !body.is_null() {
            request = request.json(body);
        }
        let answer = request.send().await.unwrap();
        (answer.status().as_u16(), answer.json().await.unwrap_or_default())
    }

    /// `path` is one of the contract without the name of the instance, with a query behind it when it has one.
    async fn call(&mut self, method: &str, path: &str, body: Value) -> Value {
        let (bare, query) = path.split_once('?').map_or((path, String::new()), |(p, q)| (p, format!("?{q}")));
        let named = format!("{bare}/{{instanceName}}");
        let fits = |r: &&Value| r["method"] == method && (r["path"] == bare || r["path"] == named);
        let row = self.contract.iter().find(fits).unwrap_or_else(|| panic!("no {method} {path}")).clone();
        let real = row["path"].as_str().unwrap().replace("{instanceName}", "shop");
        let (status, answer) = self.raw(method, &format!("{real}{query}"), &body).await;
        let at = format!("{method} {}", row["path"].as_str().unwrap());
        assert_eq!(json!(status), row["status"], "{at}: {answer}");
        compare(&row["answer"]["application/json"], &answer, &at, &mut self.wrong);
        self.called.insert(at);
        answer
    }
}

#[tokio::test]
async fn every_path_answers_as_in_the_contract() {
    let mut c = Client::new(Api::linked().await).await;
    sending(&mut c).await;
    chats(&mut c).await;
    groups(&mut c).await;
    instances(&mut c).await;
    assert!(c.wrong.is_empty(), "answers that differ:\n{}", c.wrong.join("\n"));
    let path = |r: &Value| format!("{} {}", r["method"].as_str().unwrap(), r["path"].as_str().unwrap());
    let all: BTreeSet<String> = c.contract.iter().map(path).collect();
    let missing: Vec<_> = all.difference(&c.called).collect();
    assert!(missing.is_empty(), "never called: {missing:#?}");

    // docs/evolution-api.md says the same as this test.
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/evolution-api.md")).unwrap();
    let ticked = page.lines().filter_map(|l| l.strip_prefix("- [x] `")?.split('`').next().map(str::to_owned));
    let ticked: BTreeSet<String> = ticked.collect();
    let differ: Vec<_> = ticked.symmetric_difference(&all).collect();
    assert!(differ.is_empty(), "docs/evolution-api.md is not up to date about {differ:#?}");
}

async fn sending(c: &mut Client) {
    let sent =
        c.call("POST", "/message/sendText", json!({ "number": "+62 812-3456-7890", "text": "Hi", "delay": 10 })).await;
    assert_eq!((&sent["key"]["remoteJid"], &sent["message"]["conversation"]), (&json!(FRIEND_JID), &json!("Hi")));
    assert_eq!((&sent["messageType"], &sent["key"]["fromMe"]), (&json!("conversation"), &json!(true)));
    // One it does not know goes out without the quote.
    let quoted = json!({ "key": { "id": "gone" } });
    c.call("POST", "/message/sendText", json!({ "number": FRIEND, "text": "Yes", "quoted": quoted })).await;
    let quoted = json!({ "key": { "id": sent["key"]["id"] } });
    let answer =
        c.call("POST", "/message/sendText", json!({ "number": FRIEND, "text": "Yes", "quoted": quoted })).await;
    assert_eq!(answer["contextInfo"]["stanzaId"], sent["key"]["id"], "{answer}");

    use base64::Engine;
    let base64 = |name: &str| base64::prelude::BASE64_STANDARD.encode(sample(name));
    let photo = json!({
        "number": FRIEND, "mediatype": "image", "mimetype": "image/jpeg", "caption": "Look", "media": base64("photo.jpg"),
        "fileName": "photo.jpg",
    });
    let photo = c.call("POST", "/message/sendMedia", photo).await;
    assert_eq!(
        (&photo["messageType"], &photo["message"]["imageMessage"]["caption"]),
        (&json!("imageMessage"), &json!("Look"))
    );
    let file = c.call("POST", "/chat/getBase64FromMediaMessage", json!({ "message": { "key": photo["key"] } })).await;
    assert_eq!((&file["mediaType"], &file["mimetype"]), (&json!("imageMessage"), &json!("image/jpeg")));
    let voice = json!({ "number": FRIEND, "audio": format!("data:audio/ogg;base64,{}", base64("note.ogg")) });
    let voice = c.call("POST", "/message/sendWhatsAppAudio", voice).await;
    assert_eq!(voice["message"]["audioMessage"]["ptt"], true, "{voice}");
    c.call("POST", "/message/sendSticker", json!({ "number": FRIEND, "sticker": base64("photo.jpg") })).await;
    let place =
        json!({ "number": FRIEND, "latitude": 51.5, "longitude": -0.12, "name": "Shop", "address": "Main Street 1" });
    c.call("POST", "/message/sendLocation", place).await;
    let card = json!([{ "fullName": "Ana", "phoneNumber": "+44 7700 900123", "organization": "Shop" }]);
    let card = c.call("POST", "/message/sendContact", json!({ "number": FRIEND, "contact": card })).await;
    assert!(card["message"]["contactMessage"]["vcard"].as_str().unwrap().contains("Ana"), "{card}");
    let poll = json!({ "number": FRIEND, "name": "Tea?", "selectableCount": 0, "values": ["Yes", "No"] });
    c.call("POST", "/message/sendPoll", poll).await;
    let rows = json!([{ "title": "Small", "rowId": "s", "description": "One cup" }]);
    let list = json!({ "number": FRIEND, "title": "Menu", "description": "Pick", "footerText": "Shop", "buttonText": "Open",
                       "sections": [{ "title": "Tea", "rows": rows }] });
    c.call("POST", "/message/sendList", list).await;
    let buttons = json!([{ "type": "reply", "displayText": "Yes", "id": "y" }]);
    c.call(
        "POST",
        "/message/sendButtons",
        json!({ "number": FRIEND, "title": "Sure?", "description": "Say so", "buttons": buttons }),
    )
    .await;
    let reaction = json!({ "key": sent["key"], "reaction": "👍" });
    let reaction = c.call("POST", "/message/sendReaction", reaction).await;
    assert_eq!(reaction["message"]["reactionMessage"]["text"], "👍");

    let new = json!({ "number": FRIEND, "text": "Hello", "key": sent["key"] });
    // The answers of these two are a message of Baileys, whose fields the contract does not know for sure.
    c.call("POST", "/chat/updateMessage", new).await;
    let gone = json!({ "id": sent["key"]["id"], "fromMe": true, "remoteJid": FRIEND_JID });
    c.call("DELETE", "/chat/deleteMessageForEveryone", gone).await;

    let nobody = json!({ "number": "447700900404", "text": "Hi" });
    let (status, answer) = c.raw("POST", "/message/sendText/shop", &nobody).await;
    let told = json!([{ "jid": "447700900404@s.whatsapp.net", "exists": false, "number": "447700900404" }]);
    assert_eq!((status, &answer["response"]["message"]), (400, &told), "{answer}");
    let (status, answer) = c.raw("POST", "/message/sendText/shop", &json!({ "number": FRIEND })).await;
    assert_eq!((status, &answer["error"]), (400, &json!("Bad Request")), "{answer}");
}

async fn chats(c: &mut Client) {
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("IN1", words("Morning"), None)).await.unwrap();
    let found = c.call("POST", "/chat/whatsappNumbers", json!({ "numbers": [FRIEND, "447700900404"] })).await;
    let there: Vec<_> = found.as_array().unwrap().iter().map(|n| (n["number"].clone(), n["exists"].clone())).collect();
    assert_eq!(there, [(json!(FRIEND), json!(true)), (json!("447700900404"), json!(false))]);
    let all = c.call("POST", "/chat/findChats", json!({})).await;
    let chat = all.as_array().unwrap().iter().find(|c| c["remoteJid"] == FRIEND_JID).unwrap();
    assert_eq!(
        (&chat["lastMessage"]["message"]["conversation"], &chat["windowActive"]),
        (&json!("Morning"), &json!(true))
    );
    let of = json!({ "where": { "key": { "remoteJid": FRIEND_JID } }, "offset": 2, "page": 1 });
    let page = &c.call("POST", "/chat/findMessages", of).await["messages"];
    assert_eq!((page["records"].as_array().unwrap().len(), &page["records"][0]["key"]["id"]), (2, &json!("IN1")));
    assert!(page["total"].as_i64().unwrap() > 9 && page["pages"].as_i64().unwrap() > 4, "{page}");
    let one = c.call("POST", "/chat/findMessages", json!({ "where": { "key": { "id": "IN1" } } })).await;
    assert_eq!((&one["messages"]["total"], &one["messages"]["records"][0]["pushName"]), (&json!(1), &json!("Ana")));
    let who = json!({ "where": { "remoteJid": FRIEND_JID } });
    assert_eq!(c.call("POST", "/chat/findContacts", who).await[0]["remoteJid"], FRIEND_JID);
    let read = json!([{ "id": "IN1", "fromMe": false, "remoteJid": FRIEND_JID }, { "id": "gone", "fromMe": false }]);
    c.call("POST", "/chat/markMessageAsRead", json!({ "readMessages": read })).await;
    c.call("POST", "/chat/sendPresence", json!({ "number": FRIEND, "delay": 20, "presence": "composing" })).await;
    c.call("POST", "/chat/fetchProfilePictureUrl", json!({ "number": FRIEND })).await;
}

async fn groups(c: &mut Client) {
    let made = json!({ "subject": "Team", "description": "Us", "participants": [FRIEND, "+44 7700 900123"], "promoteParticipants": true });
    let group = c.call("POST", "/group/create", made).await;
    let id = group["id"].as_str().unwrap().to_owned();
    let all = c.call("GET", "/group/fetchAllGroups?getParticipants=false", Value::Null).await;
    assert!(all.as_array().unwrap().iter().any(|g| g["id"] == *id && g.get("participants").is_none()), "{all}");
    let info = c.call("GET", &format!("/group/findGroupInfos?groupJid={id}"), Value::Null).await;
    assert_eq!((&info["subject"], &info["desc"]), (&json!("Team"), &json!("Us")));
    let people = c.call("GET", &format!("/group/participants?groupJid={id}"), Value::Null).await;
    assert!(people["participants"].as_array().unwrap().iter().any(|p| p["id"] == FRIEND_JID), "{people}");
    let change = json!({ "action": "remove", "participants": [FRIEND] });
    let done = c.call("POST", &format!("/group/updateParticipant?groupJid={id}"), change).await;
    assert_eq!(done["updateParticipants"][0]["status"], "200");
}

async fn instances(c: &mut Client) {
    let welcome = c.call("GET", "/", Value::Null).await;
    assert_eq!(welcome["status"], 200);
    let state = c.call("GET", "/instance/connectionState", Value::Null).await;
    assert_eq!(state["instance"], json!({ "instanceName": "shop", "state": "open" }));
    // One that is open answers with its state.
    let open = c.raw("GET", "/instance/connect/shop", &Value::Null).await.1;
    assert_eq!(open["instance"]["state"], "open", "{open}");
    c.call("POST", "/instance/setPresence", json!({ "presence": "available" })).await;
    assert!(c.raw("GET", "/webhook/find/shop", &Value::Null).await.1.is_null(), "nothing was set");
    let hook = json!({ "enabled": true, "url": "http://127.0.0.1:9/evo", "byEvents": true, "base64": true,
                       "headers": { "x-team": "a" }, "events": ["MESSAGES_UPSERT", "APPLICATION_STARTUP"] });
    c.call("POST", "/webhook/set", json!({ "webhook": hook })).await;
    let hook = c.call("GET", "/webhook/find", Value::Null).await;
    assert_eq!((&hook["events"], &hook["webhookByEvents"]), (&json!(["MESSAGES_UPSERT"]), &json!(true)));
    let habits = json!({ "rejectCall": true, "msgCall": "Write to us", "groupsIgnore": true, "alwaysOnline": false,
                         "readMessages": true, "readStatus": false, "syncFullHistory": true });
    let kept = c.call("POST", "/settings/set", habits.clone()).await["settings"]["settings"].clone();
    let found = c.call("GET", "/settings/find", Value::Null).await;
    assert_eq!(kept, found);
    assert!(habits.as_object().unwrap().iter().all(|(name, value)| found[name] == *value), "{found}");
    c.call("POST", "/instance/restart", json!({})).await;

    // Nobody scans the code of this one, so it stays unlinked however long the test takes.
    c.api.whatsapp.no_hands.store(true, std::sync::atomic::Ordering::Relaxed);
    let new = json!({ "instanceName": "second", "integration": "WHATSAPP-BAILEYS", "qrcode": true, "token": "SECOND-1",
                      "webhook": { "url": "http://127.0.0.1:9/evo", "events": ["CALL"] }, "groupsIgnore": true });
    let made = c.call("POST", "/instance/create", new.clone()).await;
    assert_eq!((&made["hash"], &made["settings"]["groupsIgnore"]), (&json!("SECOND-1"), &json!(true)));
    assert!(made["qrcode"]["base64"].as_str().unwrap().starts_with("data:image/png;base64,"));
    let (status, answer) = c.raw("POST", "/instance/create", &new).await;
    assert_eq!((status, &answer["response"]["message"][0]), (403, &json!("This name \"second\" is already in use.")));
    let all = c.call("GET", "/instance/fetchInstances", Value::Null).await;
    let named: Vec<_> = all.as_array().unwrap().iter().map(|i| (i["name"].clone(), i["token"].clone())).collect();
    assert_eq!(named, [(json!("shop"), Value::Null), (json!("second"), json!("SECOND-1"))]);

    // The token of an instance opens that one only, and tells nobody the tokens of others.
    let owner = std::mem::replace(&mut c.key, "SECOND-1".into());
    let own = c.raw("GET", "/instance/fetchInstances", &Value::Null).await.1;
    assert_eq!((own.as_array().unwrap().len(), &own[0]["token"]), (1, &Value::Null));
    assert_eq!(c.raw("GET", "/instance/connectionState/shop", &Value::Null).await.0, 403);
    let code = c.raw("GET", "/instance/connect/second", &Value::Null).await;
    assert!(code.0 == 200 && code.1["code"].is_string(), "{}", code.1);
    let hook = json!({ "webhook": { "enabled": true, "url": "http://127.0.0.1:9/evo2", "events": [] } });
    assert_eq!(c.raw("POST", "/webhook/set/second", &hook).await.0, 201);
    c.key = "wrong".into();
    let refused = json!({ "status": 401, "error": "Unauthorized", "response": { "message": "Unauthorized" } });
    assert_eq!(c.raw("GET", "/instance/connectionState/shop", &Value::Null).await, (401, refused));
    c.key = owner;

    let (status, answer) = c.raw("GET", "/instance/connectionState/gone", &Value::Null).await;
    assert_eq!((status, &answer["response"]["message"][0]), (404, &json!("The \"gone\" instance does not exist")));
    let (status, answer) = c.raw("DELETE", "/instance/logout/second", &Value::Null).await;
    assert_eq!((status, &answer["response"]["message"][0]), (400, &json!("The \"second\" instance is not connected")));
    c.call("DELETE", "/instance/logout", Value::Null).await;
    c.call("GET", "/instance/connect", Value::Null).await;
    c.call("DELETE", "/instance/delete", Value::Null).await;
}

pub type Heard = Arc<Mutex<Vec<(String, Value)>>>;

/// A receiver that was written for Evolution API, with the path of each request.
pub async fn receiver() -> (Heard, String) {
    let heard = Heard::default();
    let record = heard.clone();
    let hear = async move |Path(at): Path<String>, body: axum::Json<Value>| record.lock().push((at, body.0));
    let app = axum::Router::new().route("/{*at}", post(hear)).layer(axum::extract::DefaultBodyLimit::disable());
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/evo", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, app).await });
    (heard, url)
}

#[tokio::test]
async fn a_receiver_hears_what_evolution_api_would_say() {
    let c = Client::new(Api::linked().await).await;
    let (heard, url) = receiver().await;
    let hook = json!({ "enabled": true, "url": url, "byEvents": true, "base64": true, "events": [] });
    assert_eq!(c.raw("POST", "/webhook/set/shop", &json!({ "webhook": hook })).await.0, 201);
    let link = c.api.whatsapp.clone();
    link.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();
    let photo =
        Content::Image { file: media("image/jpeg"), caption: Some("Here".into()), view_once: false, compress: false };
    link.deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("P1", photo, None) }).await.unwrap();
    let gone = Change::Revoke { target: "T1".into(), by_admin: false };
    link.deliver("shop", received("R1", words(""), Some(gone))).await.unwrap();
    let sent = c.raw("POST", "/message/sendText/shop", &json!({ "number": FRIEND, "text": "Yes" })).await.1;
    let id = sent["key"]["id"].as_str().unwrap().to_owned();
    let read = LinkEvent::Receipt {
        ids: vec![id.clone()],
        chat: FRIEND_JID.into(),
        from: FRIEND_JID.into(),
        lid: None,
        mark: Mark::Read,
        at: wavepost::core::now(),
    };
    link.tell("shop", read).await;
    let of = |event: &str| heard.lock().iter().filter(|h| h.1["event"] == event).cloned().collect::<Vec<_>>();
    until("the receiver hears all of it", async || {
        of("messages.upsert").len() >= 2 && !of("messages.delete").is_empty() && !of("messages.update").is_empty()
    })
    .await;

    let events: Vec<Value> = serde_json::from_str(include_str!("evolution_api/events.json")).unwrap();
    let mut wrong = Vec::new();
    for (at, body) in heard.lock().iter() {
        let row = events.iter().find(|e| e["event"] == body["event"]);
        let Some(row) = row else { continue };
        assert_eq!(at, &format!("evo/{}", row["address"].as_str().unwrap()), "{body}");
        compare(&row["data"], &body["data"], at, &mut wrong);
        assert_eq!((&body["instance"], &body["destination"]), (&json!("shop"), &json!(url)));
        assert!(body["server_url"].as_str().unwrap().starts_with("http://"), "{body}");
    }
    wrong.retain(|w| !w.contains("... is missing"));
    assert!(wrong.is_empty(), "events that differ:\n{}", wrong.join("\n"));
    let told = of("messages.upsert");
    let one = |id: &str| told.iter().find(|h| h.1["data"]["key"]["id"] == id).unwrap().1["data"].clone();
    assert_eq!((&one("T1")["message"]["conversation"], &one("T1")["pushName"]), (&json!("Hello"), &json!("Ana")));
    assert!(one("P1")["message"]["base64"].is_string(), "{}", one("P1"));
    assert_eq!(of("messages.delete")[0].1["data"]["id"], "T1");
    let read = of("messages.update").into_iter().find(|h| h.1["data"]["status"] == "READ").unwrap().1;
    assert_eq!(read["data"]["keyId"], json!(id));
    assert!(!of("send.message").is_empty());
}

//! Who got a message, and what happens to it afterwards: edits, posts in channels and the address of a community.

use std::sync::atomic::Ordering::Relaxed;

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::{Change, ChatChange, Inbound, LinkEvent, Mark};
use wavepost::ops::types::Origin;
use wavepost::ops::whatsapp::Action;

use crate::common::Api;
use crate::content::{received, words};
use crate::people::told;

const FRIEND: &str = "6281234567890";
const GROUP: &str = "120363000000000009@g.us";

fn member(n: u32) -> String {
    format!("62812000000{n:02}@s.whatsapp.net")
}

/// Sends and waits until "WhatsApp" has it.
async fn sent(api: &mut Api, to: &str, text: &str) -> String {
    let m = api.call("messages.send_text", json!({ "to": to, "text": text, "wait_seconds": 5 })).await;
    m["id"].as_str().unwrap().to_owned()
}

async fn receipt(api: &Api, id: &str, chat: &str, from: String, mark: Mark, at: i64) {
    let event = LinkEvent::Receipt { ids: vec![id.into()], chat: chat.into(), from, lid: None, mark, at };
    api.whatsapp.tell("shop", event).await;
}

#[tokio::test]
async fn every_member_of_a_group_has_an_own_receipt() {
    let mut api = Api::linked().await;
    api.whatsapp.no_eyes.store(true, Relaxed);
    let id = sent(&mut api, GROUP, "Meeting at nine").await;
    for n in 1..=3 {
        receipt(&api, &id, GROUP, member(n), Mark::Delivered, 1_700_000_000 + i64::from(n)).await;
    }
    for n in 1..=2 {
        receipt(&api, &id, GROUP, member(n), Mark::Read, 1_700_000_100 + i64::from(n)).await;
    }
    // WhatsApp says some things twice, and a delivery can come after the reading.
    receipt(&api, &id, GROUP, member(1), Mark::Read, 1_700_000_500).await;
    receipt(&api, &id, GROUP, member(2), Mark::Delivered, 1_700_000_600).await;

    let news = told(&mut api, "message.ack").await;
    let kinds: Vec<&str> = news.iter().map(|n| n["receipt_type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["delivered", "delivered", "delivered", "read", "read"], "{news:#?}");
    assert!(news.iter().all(|n| n["ids"] == json!([id]) && n["is_group"] == true && n["chat_id"] == GROUP));
    assert_eq!(news[4]["from"], member(2));

    let readers = api.call("messages.receipts", json!({ "id": id })).await;
    assert_eq!((&readers["delivered"], &readers["read"], &readers["played"]), (&json!(3), &json!(2), &json!(0)));
    let first = readers["people"].as_array().unwrap().iter().find(|p| p["id"] == member(1)).unwrap();
    assert_eq!((&first["delivered_at"], &first["read_at"]), (&json!(1_700_000_001), &json!(1_700_000_101)));
    let last = readers["people"].as_array().unwrap().last().unwrap();
    assert_eq!((&last["id"], &last["read_at"]), (&json!(member(3)), &Value::Null));
    assert_eq!(api.call("messages.get", json!({ "id": id })).await["state"], "read");

    // Whoever is erased here is gone from the lists too.
    api.call("contacts.erase", json!({ "contact": member(1) })).await;
    assert_eq!(api.call("messages.receipts", json!({ "id": id })).await["delivered"], 2);
}

#[tokio::test]
async fn a_status_lists_its_viewers_and_a_voice_note_who_played_it() {
    let mut api = Api::linked().await;
    api.whatsapp.no_eyes.store(true, Relaxed);
    let status = json!({ "text": "Open today", "audience": [FRIEND] });
    let id = api.call("status.post_text", status).await["id"].as_str().unwrap().to_owned();
    for n in 1..=2 {
        receipt(&api, &id, "status@broadcast", member(n), Mark::Read, now()).await;
    }
    receipt(&api, &id, "status@broadcast", member(2), Mark::Played, now() + 5).await;
    let seen = api.call("messages.receipts", json!({ "id": id })).await;
    assert_eq!((&seen["delivered"], &seen["read"], &seen["played"]), (&json!(2), &json!(2), &json!(1)), "{seen}");
    assert!(seen["people"][0]["played_at"].is_i64(), "{seen}");
    let kinds: Vec<Value> = told(&mut api, "message.ack").await.iter().map(|n| n["receipt_type"].clone()).collect();
    assert_eq!(kinds, ["read", "read", "played"]);

    api.whatsapp.deliver("shop", received("IN1", words("Hi"), None)).await.unwrap();
    assert_eq!(api.ask("owner", "GET", "/v1/devices/shop/messages/IN1/receipts", Value::Null).await.0, 400);
}

#[tokio::test]
async fn reading_on_the_phone_marks_the_chat_and_not_our_messages() {
    let mut api = Api::linked().await;
    api.whatsapp.no_eyes.store(true, Relaxed);
    let own = sent(&mut api, FRIEND, "Hello").await;
    let chat = format!("{FRIEND}@s.whatsapp.net");
    api.whatsapp.deliver("shop", received("IN1", words("Hi"), None)).await.unwrap();
    assert_eq!(api.call("chats.get", json!({ "chat": chat })).await["unread"], 1);
    // The receipt of the phone and its change of the chat say the same thing.
    api.whatsapp.tell("shop", LinkEvent::ReadElsewhere { chat: chat.clone() }).await;
    let again = LinkEvent::Chat { chat: chat.clone(), change: ChatChange::Read(true), old: false };
    api.whatsapp.tell("shop", again).await;
    assert_eq!(api.call("chats.get", json!({ "chat": chat })).await["unread"], 0);
    let news = told(&mut api, "chat.changed").await;
    assert_eq!((news.len(), &news[0]["read"]), (1, &json!(true)), "{news:?}");
    assert_eq!(api.call("messages.get", json!({ "id": own })).await["state"], "accepted");
    assert!(told(&mut api, "message.ack").await.is_empty());
}

#[tokio::test]
async fn an_encrypted_edit_changes_the_message() {
    let mut api = Api::linked().await;
    let whatsapp = api.whatsapp.clone();
    let deliver = async |m: Inbound| whatsapp.deliver("shop", m).await.unwrap();
    let raw = |id: &str, text: &str| Inbound { raw: Some(b"raw".to_vec()), ..received(id, words(text), None) };
    let edit = |id: &str, target: &str, text: &str| {
        let sealed = Change::SealedEdit { target: target.into(), sealed: text.into(), nonce: vec![0] };
        received(id, words(""), Some(sealed))
    };
    deliver(raw("A1", "Two boxes")).await;
    deliver(edit("E1", "A1", "Three boxes")).await;
    let after = api.call("messages.get", json!({ "id": "A1" })).await;
    assert_eq!(after["text"], "Three boxes");
    assert!(after["edited_at"].is_i64());

    // Written before this number was linked. A plain edit still brings its new text.
    let content = Box::new(words("Four boxes"));
    let plain = Change::Edit { target: "OLD".into(), content };
    deliver(received("E2", words(""), Some(plain))).await;
    deliver(edit("E3", "OLDER", "Nobody can open this")).await;
    let news = told(&mut api, "message.edited").await;
    assert_eq!(news.len(), 3, "{news:#?}");
    let of = |n: usize| (news[n]["original_message_id"].clone(), news[n]["body"].clone(), news[n]["known"].clone());
    assert_eq!(of(0), (json!("A1"), json!("Three boxes"), Value::Null));
    assert_eq!(of(1), (json!("OLD"), json!("Four boxes"), json!(false)));
    assert_eq!(of(2), (json!("OLDER"), Value::Null, json!(false)));
    assert_eq!(news[2]["content"]["type"], "unreadable");
}

#[tokio::test]
async fn an_edit_after_fifteen_minutes_is_refused() {
    let mut api = Api::linked().await;
    let id = sent(&mut api, FRIEND, "Open until five").await;
    let store = api.core.clone();
    let age = async |minutes: i64| {
        let sql = "UPDATE steps SET at_ms = (unixepoch() - ?1 * 60) * 1000";
        assert!(store.store.write(move |c| c.execute(sql, [minutes])).await.unwrap() > 0);
    };
    let path = format!("/v1/devices/shop/messages/{id}");
    age(14).await;
    let (status, answer) = api.ask("owner", "PUT", &path, json!({ "text": "Open until six" })).await;
    assert_eq!(status, 200, "{answer}");
    age(16).await;
    let (status, answer) = api.ask("owner", "PUT", &path, json!({ "text": "Open until seven" })).await;
    assert_eq!((status, &answer["error"]["code"]), (409, &json!("TOO_LATE_TO_EDIT")), "{answer}");
    assert_eq!(api.call("messages.get", json!({ "id": id })).await["text"], "Open until six");
}

#[tokio::test]
async fn a_post_in_a_channel_keeps_its_number() {
    let mut api = Api::linked().await;
    let channel = "120363000000000001@newsletter";
    let origin = Some(Origin { server_id: Some(117), ..Origin::default() });
    let post = Inbound { chat: channel.into(), sender: channel.into(), origin, ..received("P1", words("News"), None) };
    api.whatsapp.deliver("shop", post).await.unwrap();
    assert_eq!(api.call("messages.get", json!({ "id": "P1" })).await["origin"]["server_id"], 117);
    api.call("messages.react", json!({ "id": "P1", "emoji": "👍" })).await;
    // The gateway asks for the live updates of a channel by itself, at any moment.
    let asked = api.whatsapp.asked.lock().clone();
    let reactions: Vec<_> =
        asked.iter().filter_map(|a| if let Action::React(r) = a { Some(r) } else { None }).collect();
    assert!(matches!(reactions[..], [r] if r.server_id == Some(117) && r.key.chat == channel));
}

#[tokio::test]
async fn a_community_has_no_chat_and_names_its_announcement_group() {
    let mut api = Api::linked().await;
    let community = api.call("communities.create", json!({ "name": "School" })).await["id"].clone();
    let groups = api.call("communities.groups", json!({ "community": community })).await;
    let place = groups.as_array().unwrap().iter().find(|g| g["is_announcement_group"] == true).unwrap()["id"].clone();
    let send = async |api: &Api, to: &Value| {
        api.ask("owner", "POST", "/v1/devices/shop/messages/text", json!({ "to": to, "text": "Hello" })).await
    };
    let (status, answer) = send(&api, &community).await;
    assert_eq!((status, &answer["error"]["code"]), (422, &json!("COMMUNITY_ADDRESS")), "{answer}");
    assert!(answer["error"]["message"].as_str().unwrap().contains(place.as_str().unwrap()), "{answer}");
    let (status, answer) = send(&api, &place).await;
    assert!(status < 300, "{answer}");

    let people = json!({ "community": community, "participants": [member(1), member(2)] });
    let added = api.call("communities.add", people).await;
    assert_eq!(added.as_array().unwrap().iter().filter(|p| p["ok"] == true).count(), 2, "{added}");
}

#[tokio::test]
async fn presence_under_a_hidden_id_names_the_number() {
    let mut api = Api::linked().await;
    let known = Inbound { sender_lid: Some("77@lid".into()), ..received("IN1", words("Hi"), None) };
    api.whatsapp.deliver("shop", known).await.unwrap();
    let event = LinkEvent::Presence { who: "77@lid".into(), online: true, last_seen: None };
    api.whatsapp.tell("shop", event).await;
    let news = told(&mut api, "presence").await;
    let friend = json!(format!("{FRIEND}@s.whatsapp.net"));
    assert_eq!((&news[0]["from"], &news[0]["from_lid"]), (&friend, &json!("77@lid")), "{news:?}");
}

/// Keeps the compiler honest about what an edit that nobody can open looks like.
#[test]
fn an_edit_nobody_can_open_has_no_words() {
    assert!(Content::Unreadable { reason: "edit".into() }.text().is_none());
}

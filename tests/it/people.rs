//! What a device remembers: contacts, chats, history, calls and status updates.

use std::time::Duration;

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::{CallNews, Change, ChatChange, Inbound, Known, LinkEvent, Passkey, Past, PastChat};

use wavepost::ops::types::Origin;
use wavepost::ops::whatsapp::Action;

use crate::common::Api;
use crate::content::{received, words};

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

pub fn ring(id: &str, step: &'static str) -> CallNews {
    CallNews {
        id: id.into(),
        from: FRIEND_JID.into(),
        creator: FRIEND_JID.into(),
        by: FRIEND_JID.into(),
        group: None,
        step,
        video: false,
        reason: None,
        platform: Some("android".into()),
        version: Some("2.26".into()),
        at: now(),
        missed: false,
    }
}

/// The payloads of one kind of event, oldest first.
pub async fn told(api: &mut Api, event: &str) -> Vec<Value> {
    let log = api.call("events.list", json!({ "after": 0, "limit": 500 })).await;
    let fits = |e: &&Value| e["event"] == event;
    log.as_array().unwrap().iter().filter(fits).map(|e| e["data"].clone()).collect()
}

async fn online(api: &mut Api) {
    for _ in 0..500 {
        if api.call("devices.get", json!({})).await["state"] == "logged_in" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the device did not come online");
}

/// One call to every operation about how a device connects.
pub async fn connection(api: &mut Api) {
    assert_eq!(api.call("server.info", json!({})).await["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(api.call("server.metrics", json!({})).await["devices"][0]["online"], true);
    let about = |facts: &Value| facts.as_array().unwrap().iter().map(|f| f["about"].clone()).collect::<Vec<_>>();
    assert_eq!(
        about(&api.call("server.health", json!({})).await["facts"]),
        ["disk", "memory", "numbers", "faults", "version"]
    );
    assert!(
        api.call("server.settings", json!({})).await.is_array() && api.call("server.log", json!({})).await.is_array()
    );
    api.call("devices.reconnect", json!({})).await;
    online(api).await;
    api.call("devices.stop", json!({})).await;
    api.call("devices.start", json!({})).await;
    online(api).await;
    let one = api.call("devices.stop_many", json!({ "devices": ["shop", "nobody"] })).await;
    assert_eq!((&one[0]["ok"], &one[1]["ok"]), (&json!(true), &json!(false)), "{one}");
    assert_eq!(api.call("devices.start_many", json!({})).await, json!([{ "id": "shop", "ok": true }]));
    online(api).await;
    let set = api.call("devices.set_proxy", json!({ "proxy": "socks5://me:pass@10.0.0.1:1080" })).await;
    assert_eq!((&set["reconnected"], &set["proxy"], &set["in_use"]), (&json!(true), &set["in_use"], &set["proxy"]));
    assert!(!api.call("devices.proxy", json!({})).await.to_string().contains("pass"));
    online(api).await;
    let bad = json!({ "proxy": "ftp://10.0.0.1" });
    assert_eq!(api.ask("owner", "PUT", "/v1/devices/shop/proxy", bad).await.0, 400);
    assert_eq!(api.call("devices.check_proxy", json!({ "proxy": "http://unreachable:1" })).await["reachable"], false);
    assert_eq!(api.call("devices.set_proxy", json!({ "proxy": null })).await["in_use"], Value::Null);
    online(api).await;

    let answer = json!({
        "id": "BBBB", "rawId": "BBBB", "type": "public-key",
        "response": { "clientDataJSON": "AAAA", "authenticatorData": "AAAA", "signature": "AAAA" },
    });
    let early = api.ask("owner", "POST", "/v1/devices/shop/passkey", answer.clone()).await;
    assert_eq!(early.0, 409, "nothing asked for a passkey: {}", early.1);
    let asked = Passkey::Asked(json!({ "challenge": "AAAA" }).to_string());
    api.whatsapp.tell("shop", LinkEvent::Passkey(asked)).await;
    assert_eq!(api.call("devices.passkey", json!({})).await["status"], "awaiting_response");
    api.call("devices.answer_passkey", answer).await;
    while api.call("devices.passkey", json!({})).await["status"] != "awaiting_confirmation" {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    api.call("devices.confirm_passkey", json!({})).await;
    while api.call("devices.passkey", json!({})).await["status"] != "none" {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    // The state changes a moment before the event about it is written.
    crate::automation::until("both events", async || told(api, "device.passkey").await.len() == 2).await;

    let own = json!({ "url": "http://127.0.0.1:9/own", "events": ["message"], "secret": "s" });
    assert_eq!(api.call("devices.set_webhook", own).await["has_secret"], true);
    let changed = api.call("devices.set_webhook", json!({ "events": [] })).await;
    assert_eq!((&changed["url"], &changed["events"]), (&json!("http://127.0.0.1:9/own"), &json!([])));
    // The secret for the old address does not go to a new one.
    let moved = api.call("devices.set_webhook", json!({ "url": "http://127.0.0.1:9/new" })).await;
    assert_eq!((&moved["url"], &moved["has_secret"]), (&json!("http://127.0.0.1:9/new"), &json!(false)));
    assert_eq!(api.call("devices.set_webhook", json!({ "url": "" })).await["url"], "");
    assert_eq!(api.call("devices.webhook", json!({})).await["has_secret"], false);
}

/// One call to every operation of this area.
pub async fn every_operation(api: &mut Api) {
    api.call("contacts.save", json!({ "contact": FRIEND, "name": "Rina" })).await;
    api.call("contacts.set_note", json!({ "contact": FRIEND, "note": "Pays on Fridays" })).await;
    let read = api.call("contacts.get", json!({ "contact": FRIEND })).await;
    assert_eq!((&read["name"], &read["note"]), (&json!("Rina"), &json!("Pays on Fridays")));
    let own = json!({ "contact": FRIEND, "fields": { "customer": 4711, "city": "Bandung" } });
    assert_eq!(api.call("contacts.set_fields", own).await["fields"]["customer"], 4711);
    assert_eq!(api.call("contacts.presence", json!({ "contact": FRIEND })).await["state"], "online");
    let all = api.call("contacts.export", json!({ "contact": FRIEND })).await;
    assert_eq!((&all["contact"]["name"], &all["opted_out"]), (&json!("Rina"), &json!(false)));
    api.call("contacts.erase", json!({ "contact": "6281200000099" })).await;
    let list = api.call("contacts.list", json!({ "query": "rin" })).await;
    assert_eq!((&list["total"], &list["contacts"][0]["id"]), (&json!(1), &json!(FRIEND_JID)));
    api.whatsapp.deliver("shop", received("P1", words("the blue bicycle"), None)).await.unwrap();
    let unknown = api.ask("owner", "POST", "/v1/devices/shop/contacts/6281200000098/report", Value::Null).await;
    assert_eq!((unknown.0, &unknown.1["error"]["code"]), (409, &json!("NO_KNOWN_MESSAGE")));
    // One with a message is in tests/reach.rs.
    api.called.insert("contacts.report".into());
    let chats = api.call("chats.list", json!({ "unread": true })).await;
    let friend = chats["chats"].as_array().unwrap().iter().find(|c| c["id"] == FRIEND_JID).unwrap();
    assert_eq!(friend["last_text"], "the blue bicycle", "{chats}");
    assert_eq!(friend["last_state"], Value::Null, "only an own message is on its way");
    let chat = friend["id"].clone();
    assert_eq!(api.call("chats.get", json!({ "chat": chat })).await["unread"], 1);
    assert_eq!(api.call("messages.search", json!({ "query": "bicy" })).await["messages"][0]["id"], "P1");
    api.call("chats.load_history", json!({ "chat": chat })).await;

    api.whatsapp.tell("shop", LinkEvent::Call(ring("C1", "offer"))).await;
    assert_eq!(api.call("calls.list", json!({})).await["calls"][0]["state"], "ringing");
    assert_eq!(api.call("calls.reject", json!({ "call": "C1" })).await["state"], "declined");
    assert_eq!(api.call("calls.get", json!({ "call": "C1" })).await["state"], "declined");
    assert!(api.call("calls.link", json!({ "video": true })).await["link"].as_str().unwrap().contains("/video/"));

    let text = json!({ "text": "Open", "background": "#112233", "font": "bold", "audience": [FRIEND] });
    let id = api.call("status.post_text", text).await["id"].clone();
    api.call("status.post_image", json!({ "file": { "base64": PNG }, "caption": "New" })).await;
    for kind in ["video", "voice"] {
        // Real sound and video are in tests/content.rs.
        let path = format!("/v1/devices/shop/status/{kind}");
        let (status, answer) = api.ask("owner", "POST", &path, json!({ "file": { "base64": "JVBERi0=" } })).await;
        assert_eq!((status, &answer["error"]["code"]), (415, &json!("MEDIA_UNSUPPORTED")), "{answer}");
        api.called.insert(format!("status.post_{kind}"));
    }
    assert_eq!(api.call("status.list", json!({})).await.as_array().unwrap().len(), 2);
    api.call("status.delete", json!({ "id": id })).await;
    assert_eq!(api.call("status.list", json!({})).await.as_array().unwrap().len(), 1);

    api.call("privacy.change", json!({ "setting": "last_seen", "value": "nobody" })).await;
    assert_eq!(api.call("privacy.get", json!({})).await["last_seen"], "nobody");
    assert_eq!(api.call("devices.new_chat_limit", json!({})).await["held_back"], false);
    api.call("business.change", json!({ "email": "hi@example.com" })).await;
    let me = api.call("devices.get", json!({})).await["jid"].clone();
    assert_eq!(api.call("business.get", json!({ "business": me })).await["email"], "hi@example.com");
    assert_eq!(api.call("business.products", json!({ "business": me })).await["products"][0]["name"], "Mug");
    api.call("business.collections", json!({ "business": me })).await;
    let order = api.call("business.order", json!({ "business": me, "order": "9", "token": "t" })).await;
    assert_eq!(order["total"]["amount_1000"], 12_500);
}

#[tokio::test]
async fn late_messages_do_not_hide_a_newer_unanswered_chat() {
    let mut api = Api::linked().await;
    let latest = received("LATEST", words("Any news?"), None);
    let mut late = received("LATE", words("See you later"), None);
    late.name = "Former name".into();
    late.at = latest.at - 7200;
    let mut own = received("EARLIER", words("Please wait"), None);
    own.from_me = true;
    own.at = latest.at - 3600;
    for m in [latest, late, own] {
        api.whatsapp.deliver("shop", m).await.unwrap();
    }
    let chats = api.call("chats.list", json!({ "unanswered": true })).await;
    let chat = &chats["chats"][0];
    assert_eq!(chat["name"], "Ana", "{chats}");
    assert_eq!(chat["last_text"], "Any news?");
    assert!(chat["unread"].as_i64().unwrap() > 0);
    assert_eq!(api.call("contacts.get", json!({ "contact": FRIEND })).await["own_name"], "Ana");
}

#[tokio::test]
async fn what_the_phone_remembers_is_older_than_what_came_since() {
    let mut api = Api::linked().await;
    let past = |id: &str, text: &str, ago: i64| {
        let mut m = received(id, words(text), None);
        (m.chat, m.sender, m.at) = (FRIEND_JID.into(), FRIEND_JID.into(), now() - ago);
        m
    };
    api.whatsapp.deliver("shop", past("NOW", "fresh bread", 0)).await.unwrap();
    let history = Past {
        messages: vec![past("OLD1", "first loaf", 900), past("OLD2", "second loaf", 600)],
        chats: vec![
            PastChat { id: FRIEND_JID.into(), last_at: Some(now() - 600), ..PastChat::default() },
            PastChat {
                id: "120363001@g.us".into(),
                name: Some("Bakers".into()),
                last_at: Some(now() - 50_000),
                unread: 4,
                archived: true,
                pinned_at: Some(1),
                ..PastChat::default()
            },
        ],
        people: vec![
            Known { id: FRIEND_JID.into(), own_name: Some("Her old name".into()), ..Known::default() },
            Known { id: "6281200000033@s.whatsapp.net".into(), own_name: Some("Budi".into()), ..Known::default() },
        ],
        ..Past::default()
    };
    api.whatsapp.tell("shop", LinkEvent::Past(history.clone())).await;
    // The same history again changes nothing.
    api.whatsapp.tell("shop", LinkEvent::Past(history)).await;

    let ids = async |api: &mut Api| {
        let list = api.call("messages.list", json!({ "chat": FRIEND })).await;
        list["messages"].as_array().unwrap().iter().map(|m| m["id"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(ids(&mut api).await, ["NOW", "OLD2", "OLD1"]);
    let chats = api.call("chats.list", json!({})).await;
    let names: Vec<_> = chats["chats"].as_array().unwrap().iter().map(|c| c["name"].clone()).collect();
    assert_eq!(names, ["Bakers", "Ana"], "pinned chats come first");
    assert_eq!(api.call("contacts.get", json!({ "contact": FRIEND })).await["own_name"], "Ana", "not her old name");
    assert_eq!(api.call("contacts.get", json!({ "contact": "6281200000033" })).await["name"], "Budi");
    assert_eq!((&chats["chats"][0]["unread"], &chats["chats"][1]["last_text"]), (&json!(4), &json!("fresh bread")));
    let open = api.call("chats.list", json!({ "archived": false })).await;
    assert_eq!((&open["total"], &open["chats"][0]["id"]), (&json!(1), &json!(FRIEND_JID)));
    // Old messages are found, but nobody is told about them as if they were new.
    assert_eq!(api.call("messages.search", json!({ "query": "loaf" })).await["messages"].as_array().unwrap().len(), 2);
    assert_eq!(told(&mut api, "message").await.len(), 1);

    api.call("chats.load_history", json!({ "chat": FRIEND })).await;
    for _ in 0..200 {
        if ids(&mut api).await.len() == 4 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(ids(&mut api).await, ["NOW", "OLD2", "OLD1", "BEFORE-OLD1"]);
    let (status, refused) = api.ask("owner", "POST", "/v1/devices/shop/chats/6281200000077/history", json!({})).await;
    assert_eq!((status, &refused["error"]["code"]), (409, &json!("NO_KNOWN_MESSAGE")));
}

#[tokio::test]
async fn search_follows_edits_and_deletions() {
    let mut api = Api::linked().await;
    let sent = json!({ "to": FRIEND, "text": "Price of the Café table", "wait_seconds": 5 });
    let id = api.call("messages.send_text", sent).await["id"].clone();
    let count = async |api: &mut Api, query: &str| {
        api.call("messages.search", json!({ "query": query })).await["messages"].as_array().unwrap().len()
    };
    assert_eq!(count(&mut api, "cafe tab").await, 1, "accents and word ends do not matter");
    assert_eq!(count(&mut api, "\"table OR").await, 0, "signs are not commands");
    api.call("messages.edit", json!({ "id": id, "text": "Price of the chair" })).await;
    assert_eq!((count(&mut api, "table").await, count(&mut api, "chair").await), (0, 1));
    api.call("messages.revoke", json!({ "id": id })).await;
    assert_eq!(count(&mut api, "chair").await, 0);
    let (status, _) = api.ask("owner", "GET", "/v1/devices/shop/messages/search?query=%20", Value::Null).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn chats_follow_the_phone_and_our_own_changes() {
    let mut api = Api::linked().await;
    let mut m = received("A", words("hi"), None);
    (m.chat, m.sender) = (FRIEND_JID.into(), FRIEND_JID.into());
    api.whatsapp.deliver("shop", m).await.unwrap();
    let phone = async |api: &Api, change| {
        api.whatsapp.tell("shop", LinkEvent::Chat { chat: FRIEND_JID.into(), change, old: false }).await;
    };
    phone(&api, ChatChange::Archived(true)).await;
    phone(&api, ChatChange::Muted(-1)).await;
    phone(&api, ChatChange::Read(true)).await;
    let chat = api.call("chats.get", json!({ "chat": FRIEND })).await;
    assert_eq!((&chat["archived"], &chat["muted_until"], &chat["unread"]), (&json!(true), &json!(-1), &json!(0)));
    api.call("chats.unarchive", json!({ "chat": FRIEND })).await;
    api.call("chats.unmute", json!({ "chat": FRIEND })).await;
    api.call("chats.pin", json!({ "chat": FRIEND })).await;
    api.call("chats.disappearing", json!({ "chat": FRIEND, "seconds": 86400 })).await;
    let chat = api.call("chats.get", json!({ "chat": FRIEND })).await;
    assert_eq!((&chat["archived"], &chat["muted_until"], &chat["pinned"]), (&json!(false), &Value::Null, &json!(true)));
    assert_eq!(chat["disappearing_seconds"], 86400);
    phone(&api, ChatChange::Deleted).await;
    assert_eq!(api.call("chats.list", json!({})).await["total"], 0);
    assert_eq!(api.call("messages.list", json!({ "chat": FRIEND })).await["messages"], json!([]));

    let gone = Known { id: FRIEND_JID.into(), removed: true, ..Known::default() };
    let saved = Known { id: FRIEND_JID.into(), saved_name: Some("Rina".into()), ..Known::default() };
    api.whatsapp.tell("shop", LinkEvent::People(vec![saved])).await;
    assert_eq!(api.call("contacts.get", json!({ "contact": FRIEND })).await["saved_name"], "Rina");
    api.whatsapp.tell("shop", LinkEvent::People(vec![gone])).await;
    assert_eq!(api.call("contacts.get", json!({ "contact": FRIEND })).await["saved_name"], Value::Null);
}

#[tokio::test]
async fn calls_are_kept_and_declined_when_asked() {
    let mut api = Api::linked().await;
    let state = async |api: &mut Api, id: &str| api.call("calls.get", json!({ "call": id })).await["state"].clone();
    for step in ["offer", "terminate"] {
        api.whatsapp.tell("shop", LinkEvent::Call(ring("RANG", step))).await;
    }
    assert_eq!(state(&mut api, "RANG").await, "missed");
    for step in ["offer", "accept", "terminate"] {
        api.whatsapp.tell("shop", LinkEvent::Call(ring("TALK", step))).await;
    }
    assert_eq!(state(&mut api, "TALK").await, "ended");
    let (status, over) = api.ask("owner", "POST", "/v1/devices/shop/calls/TALK/reject", json!({})).await;
    assert_eq!((status, &over["error"]["code"]), (409, &json!("CALL_OVER")));

    api.call("devices.change_settings", json!({ "reject_calls": true, "reject_call_reply": "Please write." })).await;
    for step in ["offer", "terminate"] {
        api.whatsapp.tell("shop", LinkEvent::Call(ring("AUTO", step))).await;
    }
    api.whatsapp.tell("shop", LinkEvent::Call(CallNews { missed: true, ..ring("AWAY", "offer") })).await;
    let auto = api.call("calls.get", json!({ "call": "AUTO" })).await;
    assert_eq!((&auto["state"], &auto["auto_rejected"]), (&json!("declined"), &json!(true)));
    assert_eq!(state(&mut api, "AWAY").await, "missed");
    assert_eq!(api.whatsapp.world.lock().declined, ["AUTO"], "a call that is over is not declined");
    let replies = api.call("messages.list", json!({ "chat": FRIEND })).await;
    assert_eq!(replies["messages"].as_array().unwrap().len(), 1);
    assert_eq!(replies["messages"][0]["text"], "Please write.");
    let offers = told(&mut api, "call.offer").await;
    assert_eq!((offers.len(), &offers[2]["auto_rejected"]), (4, &json!(true)));
    assert_eq!((&offers[0]["call_id"], &offers[0]["remote_platform"]), (&json!("RANG"), &json!("android")));
    assert_eq!(told(&mut api, "call.terminate").await.len(), 3);

    // A long reply, and a caller whose number WhatsApp hides.
    let long = "Please write. ".repeat(215);
    api.call("devices.change_settings", json!({ "reject_calls": true, "reject_call_reply": long.trim() })).await;
    let hidden =
        CallNews { from: "555@lid".into(), creator: "555@lid".into(), by: "555@lid".into(), ..ring("LID", "offer") };
    api.whatsapp.tell("shop", LinkEvent::Call(hidden)).await;
    assert_eq!(state(&mut api, "LID").await, "declined");
    let replies = api.call("messages.list", json!({ "chat": "555@lid" })).await;
    assert_eq!(replies["messages"][0]["text"], long.trim());
    let told_last = told(&mut api, "call.offer").await.pop().unwrap();
    assert_eq!((&told_last["call_id"], &told_last["auto_rejected"]), (&json!("LID"), &json!(true)));

    // When WhatsApp does not take the refusal the phone rings on, and nobody is told anything else.
    api.whatsapp.refuses.lock().insert("decline");
    api.whatsapp.tell("shop", LinkEvent::Call(ring("LOUD", "offer"))).await;
    let loud = api.call("calls.get", json!({ "call": "LOUD" })).await;
    assert_eq!((&loud["state"], &loud["auto_rejected"]), (&json!("ringing"), &json!(false)));
    let replies = api.call("messages.list", json!({ "chat": FRIEND })).await;
    assert_eq!(replies["messages"].as_array().unwrap().len(), 1, "no reply to a call that still rings");
}

#[tokio::test]
async fn presence_typing_and_groups_are_told() {
    let mut api = Api::linked().await;
    let mut m = received("A", words("hi"), None);
    (m.chat, m.sender, m.name) = (FRIEND_JID.into(), FRIEND_JID.into(), "Rina".into());
    api.whatsapp.deliver("shop", m).await.unwrap();
    let who = || FRIEND_JID.to_owned();
    api.whatsapp.tell("shop", LinkEvent::Presence { who: who(), online: false, last_seen: Some(1_700_000_000) }).await;
    api.whatsapp.tell("shop", LinkEvent::Typing { chat: who(), who: who(), lid: None, state: "recording" }).await;
    let data = json!({ "chat_id": "1@g.us", "type": "join", "jids": [FRIEND_JID] });
    api.whatsapp.tell("shop", LinkEvent::Group { event: "group.participants", data: data.clone() }).await;
    let seen = told(&mut api, "presence").await;
    assert_eq!(seen[0], json!({ "from": FRIEND_JID, "state": "unavailable", "last_seen": "2023-11-14T22:13:20Z" }));
    let typing = json!({
        "from": FRIEND_JID, "sender_display_name": "Rina", "chat_id": FRIEND_JID, "state": "composing",
        "media": "audio", "is_group": false,
    });
    assert_eq!(told(&mut api, "chat_presence").await, [typing]);
    assert_eq!(told(&mut api, "group.participants").await, [data]);
}

#[tokio::test]
async fn a_status_goes_to_its_audience() {
    let mut api = Api::linked().await;
    let post = "/v1/devices/shop/status/text";
    let (status, refused) = api.ask("owner", "POST", post, json!({ "text": "Hi" })).await;
    assert_eq!((status, &refused["error"]["code"]), (422, &json!("NO_AUDIENCE")));
    api.call("contacts.save", json!({ "contact": FRIEND, "name": "Rina" })).await;
    let everyone = json!({ "text": "Open", "background": "#112233", "font": "heavy", "wait_seconds": 5 });
    let posted = api.call("status.post_text", everyone).await;
    assert_eq!(posted["audience"], 1, "it says how many people get it");
    let id = posted["id"].clone();
    let one = json!({ "text": "Only you", "audience": ["6281200000005"], "wait_seconds": 5 });
    api.call("status.post_text", one).await;
    {
        let sent = api.whatsapp.sent.lock();
        let audience: Vec<_> = sent.iter().map(|m| m.extras.audience[0].0.clone()).collect();
        assert_eq!(audience, [FRIEND_JID, "6281200000005@s.whatsapp.net"]);
        assert!(sent.iter().all(|m| m.chat == "status@broadcast" && matches!(m.content, Content::Text { .. })));
        assert_eq!(sent[0].extras.style.unwrap().background, 0xFF11_2233);
    }
    assert_eq!(api.call("chats.list", json!({})).await["total"], 0, "a status is not a chat");
    api.call("messages.revoke", json!({ "id": id })).await;
    assert_eq!(api.call("status.list", json!({})).await[0]["text"], "Only you");
    // Somebody whose number is hidden is in the address book too.
    api.call("contacts.save", json!({ "contact": "123456789@lid", "name": "Hidden" })).await;
    assert_eq!(api.call("status.post_text", json!({ "text": "All" })).await["audience"], 2);
    let (status, _) = api.ask("owner", "POST", post, json!({ "text": "Hi", "background": "red" })).await;
    assert_eq!(status, 400);
    let place = json!({ "to": "status@broadcast", "latitude": 1, "longitude": 2 });
    let (status, refused) = api.ask("owner", "POST", "/v1/devices/shop/messages/location", place).await;
    assert_eq!((status, &refused["error"]["code"]), (422, &json!("NOT_FOR_STATUS")));
}

#[tokio::test]
async fn a_status_can_go_to_a_group() {
    let mut api = Api::linked().await;
    let made = json!({ "name": "Team", "participants": [FRIEND] });
    let group = api.call("groups.create", made).await["id"].as_str().unwrap().to_owned();
    let text = json!({ "text": "Closed on Monday", "group": group, "wait_seconds": 5 });
    let sent = api.call("status.post_text", text).await;
    assert_eq!((&sent["chat"], &sent["state"]), (&json!(group), &json!("accepted")), "{sent}");
    let picture = json!({ "file": { "base64": PNG }, "group": group, "wait_seconds": 5 });
    api.call("status.post_image", picture).await;
    assert!(api.whatsapp.sent.lock().iter().all(|m| m.extras.group_status && m.extras.secret.is_some()));

    let post = "/v1/devices/shop/status/text";
    for wrong in
        [json!({ "text": "Hi", "group": group, "audience": [FRIEND] }), json!({ "text": "Hi", "group": FRIEND })]
    {
        let (status, refused) = api.ask("owner", "POST", post, wrong).await;
        assert_eq!((status, &refused["error"]["code"]), (400, &json!("VALIDATION_ERROR")), "{refused}");
    }
    // One that a member posts says what it is, and a device can leave them out.
    let posted = |id: &str| Inbound {
        chat: group.clone(),
        sender: FRIEND_JID.into(),
        origin: Some(Origin { group_status: true, ..Origin::default() }),
        ..received(id, words("New stock"), None)
    };
    api.whatsapp.deliver("shop", posted("G1")).await.unwrap();
    let told = told(&mut api, "message").await;
    assert_eq!(told.last().unwrap()["group_status"], true, "{told:?}");
    api.call("devices.change_settings", json!({ "ignore_statuses": true })).await;
    api.whatsapp.deliver("shop", posted("G2")).await.unwrap();
    assert_eq!(told_count(&mut api).await, told.len());
}

async fn told_count(api: &mut Api) -> usize {
    told(api, "message").await.len()
}

#[tokio::test]
async fn a_channel_takes_files() {
    let mut api = Api::linked().await;
    let file = json!({ "to": "120363111@newsletter", "file": { "base64": PNG }, "wait_seconds": 5 });
    let sent = api.call("messages.send_image", file).await;
    assert_ne!(sent["state"], "failed", "{sent}");
}

#[tokio::test]
async fn what_goes_out_follows_the_timer_of_the_chat() {
    let mut api = Api::linked().await;
    let timer = async |api: &Api, id: &str, seconds| {
        let mut m = received(id, words(""), Some(Change::Timer { seconds }));
        (m.chat, m.sender) = (FRIEND_JID.into(), FRIEND_JID.into());
        api.whatsapp.deliver("shop", m).await.unwrap();
    };
    let sent = async |api: &mut Api, to: &str, more: Value| {
        let mut body = json!({ "to": to, "text": "Hello", "wait_seconds": 5 });
        body.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let id = api.call("messages.send_text", body).await["id"].clone();
        let all = api.whatsapp.sent.lock();
        all.iter().find(|m| id == m.id.as_str()).expect("it went out").extras.disappearing_seconds
    };
    // The phone turned it on, and says so in an event.
    timer(&api, "T1", 604_800).await;
    let news = told(&mut api, "chat.changed").await;
    assert_eq!((&news[0]["chat_id"], &news[0]["disappearing_seconds"]), (&json!(FRIEND_JID), &json!(604_800)));
    assert_eq!(sent(&mut api, FRIEND, json!({})).await, Some(604_800));
    // One message may differ.
    assert_eq!(sent(&mut api, FRIEND, json!({ "disappearing_seconds": 86_400 })).await, Some(86_400));
    assert_eq!(sent(&mut api, FRIEND, json!({ "disappearing_seconds": 0 })).await, Some(0));
    timer(&api, "T2", 0).await;
    assert_eq!(sent(&mut api, FRIEND, json!({})).await, None);

    // A timer from before the number was linked comes with the messages of the chat.
    let mut m = received("A", words("hi"), None);
    (m.chat, m.sender) = ("6281200000011@s.whatsapp.net".into(), "6281200000011@s.whatsapp.net".into());
    m.origin = Some(Origin { expiration: Some(86_400), ..Origin::default() });
    api.whatsapp.deliver("shop", m).await.unwrap();
    assert_eq!(sent(&mut api, "6281200000011", json!({})).await, Some(86_400));

    // A group has its timer from its start, or from a change.
    let made = json!({ "name": "Crew", "participants": [FRIEND], "disappearing_seconds": 86_400 });
    let group = api.call("groups.create", made).await["id"].as_str().unwrap().to_owned();
    assert_eq!(sent(&mut api, &group, json!({})).await, Some(86_400));
    api.call("groups.settings", json!({ "group": group, "disappearing_seconds": 0 })).await;
    assert_eq!(sent(&mut api, &group, json!({})).await, None);
}

/// The phone keeps a list of its calls. Those that WavePost had no part in stand there too.
#[tokio::test]
async fn calls_made_on_the_phone_are_listed() {
    use wavepost::engine::PastCall;
    let mut api = Api::linked().await;
    let own = api.call("devices.get", json!({})).await["jid"].as_str().unwrap().to_owned();
    let at = now() - 600;
    let made = PastCall {
        id: "MADE".into(),
        creator: own.clone(),
        others: vec![own.clone(), FRIEND_JID.into()],
        from_me: true,
        group: None,
        video: true,
        state: "ended",
        at,
        seconds: 95,
        news: true,
    };
    let taken = PastCall {
        id: "OLD".into(),
        creator: FRIEND_JID.into(),
        others: vec![FRIEND_JID.into()],
        from_me: false,
        state: "missed",
        at: at - 86_400,
        seconds: 0,
        news: false,
        ..made.clone()
    };
    // The phone tells some of them twice, and also one that rang here.
    api.whatsapp.tell("shop", LinkEvent::Call(CallNews { missed: true, ..ring("RANG", "offer") })).await;
    let rang = PastCall { id: "RANG".into(), state: "ended", news: true, ..taken.clone() };
    for call in [&made, &taken, &made, &rang] {
        api.whatsapp.tell("shop", LinkEvent::PastCall(call.clone())).await;
    }
    let list = api.call("calls.list", json!({ "chat": FRIEND })).await["calls"].clone();
    let ids: Vec<&str> = list.as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["RANG", "MADE", "OLD"]);
    let (mine, old) = (&list[1], &list[2]);
    assert_eq!((&mine["from"], &mine["direction"]), (&json!(FRIEND_JID), &json!("outgoing")));
    assert_eq!((&mine["state"], &mine["video"]), (&json!("ended"), &json!(true)));
    assert_eq!((&mine["answered_at"], &mine["ended_at"]), (&json!(at), &json!(at + 95)));
    assert_eq!((&old["state"], &old["direction"]), (&json!("missed"), &json!("incoming")));
    assert_eq!(list[0]["state"], "missed", "what was seen here stays");
    let news = told(&mut api, "call.logged").await;
    assert_eq!((news.len(), &news[0]["call_id"], &news[0]["seconds"]), (1, &json!("MADE"), &json!(95)));
}

/// On a phone nobody writes in a chat without reading it.
#[tokio::test]
async fn an_answer_marks_the_chat_as_read_when_asked() {
    let mut api = Api::linked().await;
    let unread = async |api: &mut Api| {
        let list = api.call("chats.list", json!({})).await;
        let chats = list["chats"].as_array().unwrap().clone();
        chats.iter().find(|c| c["id"] == FRIEND_JID).unwrap()["unread"].as_i64().unwrap()
    };
    let read = |api: &Api| -> Vec<String> {
        let asked = api.whatsapp.asked.lock();
        asked
            .iter()
            .filter_map(|a| if let Action::MarkRead(m) = a { Some(m.ids.clone()) } else { None })
            .flatten()
            .collect()
    };
    for id in ["A1", "A2"] {
        api.whatsapp.deliver("shop", received(id, words("Hello?"), None)).await.unwrap();
    }
    let hello = json!({ "to": FRIEND, "text": "Here I am", "wait_seconds": 5 });
    api.call("messages.send_text", hello.clone()).await;
    assert_eq!((unread(&mut api).await, read(&api).len()), (2, 0), "nobody asked for it");

    api.call("devices.change_settings", json!({ "read_on_answer": true })).await;
    api.call("messages.send_text", hello).await;
    for _ in 0..200 {
        if unread(&mut api).await == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let mut seen = read(&api);
    seen.sort();
    assert_eq!((unread(&mut api).await, seen), (0, vec!["A1".to_owned(), "A2".into()]));
}

#[tokio::test]
async fn a_device_carries_your_own_notes_and_its_picture() {
    let mut api = Api::linked().await;
    let notes = json!({ "branch": "Bandung", "customer": 4711 });
    let new = api.call("devices.change_settings", json!({ "fields": notes, "icon_on_phone": "safari" })).await;
    assert_eq!((&new["fields"], &new["icon_on_phone"]), (&notes, &json!("safari")));
    api.call("devices.change_settings", json!({ "mark_read": true })).await;
    assert_eq!(api.call("devices.settings", json!({})).await["fields"], notes);
    for wrong in
        [json!({ "fields": { "a": [1] } }), json!({ "icon_on_phone": "phone" }), json!({ "fields": { "": 1 } })]
    {
        let (status, answer) = api.ask("owner", "PATCH", "/v1/devices/shop/settings", wrong).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")), "{answer}");
    }
}

//! What can be done with one message: press it, call it off, comment on it, report it, read it as it really is.

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::engine::Change;
use wavepost::form;
use wavepost::ops::types::Reported;

use crate::common::Api;
use crate::content::{received, words};

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const GROUP: &str = "120363000000000009@g.us";
const CHANNEL: &str = "120363000000000001@newsletter";

fn content(value: Value) -> Content {
    serde_json::from_value(value).unwrap()
}

#[tokio::test]
async fn a_button_that_came_in_can_be_pressed() {
    let mut api = Api::linked().await;
    let buttons = json!([{ "type": "reply", "id": "yes", "text": "Yes, please" }, { "type": "url", "text": "Open", "url": "https://example.com" }]);
    let asks = content(json!({ "type": "buttons", "text": "Tea?", "buttons": buttons }));
    let rows = json!([{ "title": "Drinks", "rows": [{ "id": "t", "title": "Tea", "description": "Hot" }] }]);
    let list = content(json!({ "type": "list", "text": "Choose", "button": "Open", "sections": rows }));
    api.whatsapp.deliver("shop", received("B1", asks, None)).await.unwrap();
    api.whatsapp.deliver("shop", received("L1", list, None)).await.unwrap();
    api.whatsapp.deliver("shop", received("T1", words("Hello"), None)).await.unwrap();

    let ask = json!({ "id": "B1", "option": "yes, please ", "wait_seconds": 5 });
    let pressed = api.call("messages.press", ask).await;
    assert_eq!((&pressed["kind"], &pressed["reply_to"]), (&json!("choice"), &json!("B1")), "{pressed}");
    assert_eq!((&pressed["content"]["id"], &pressed["content"]["from"]), (&json!("yes"), &json!("buttons")));
    let chosen = api.call("messages.press", json!({ "id": "L1", "option": "t", "wait_seconds": 5 })).await;
    assert_eq!((&chosen["text"], &chosen["content"]["description"]), (&json!("Tea"), &json!("Hot")), "{chosen}");
    assert_eq!(api.whatsapp.sent.lock().len(), 2);

    let press = |id: &str| format!("/v1/devices/shop/messages/{id}/press");
    let (status, no) = api.ask("owner", "POST", &press("B1"), json!({ "option": "Open" })).await;
    assert_eq!(status, 400);
    assert_eq!(no["error"]["message"], "option: choose one of \"Yes, please\".");
    let (_, no) = api.ask("owner", "POST", &press("T1"), json!({ "option": "x" })).await;
    assert_eq!(no["error"]["code"], "NOTHING_TO_PRESS");
}

#[tokio::test]
async fn a_plan_can_be_called_off_once() {
    let mut api = Api::linked().await;
    let at = wavepost::core::now() + 3600;
    let event = json!({ "to": FRIEND, "name": "Tasting", "starts_at": at, "wait_seconds": 5 });
    let event = api.call("messages.send_event", event).await["id"].clone();
    let call = json!({ "to": FRIEND, "title": "Review", "starts_at": at, "wait_seconds": 5 });
    let call = api.call("messages.plan_call", call).await["id"].clone();
    for id in [&event, &call] {
        api.call("messages.call_off", json!({ "id": id })).await;
        let after = api.call("messages.get", json!({ "id": id })).await;
        assert_eq!(after["content"]["canceled"], true, "{after}");
        let path = format!("/v1/devices/shop/messages/{}/call-off", id.as_str().unwrap());
        let (status, no) = api.ask("owner", "POST", &path, json!({})).await;
        assert_eq!((status, &no["error"]["code"]), (409, &json!("ALREADY_CALLED_OFF")));
    }

    // The other side calls off its own plan. Nobody else can.
    let plan = content(json!({ "type": "scheduled_call", "title": "Demo", "starts_at": at }));
    api.whatsapp.deliver("shop", received("P1", plan, None)).await.unwrap();
    let (status, _) = api.ask("owner", "POST", "/v1/devices/shop/messages/P1/call-off", json!({})).await;
    assert_eq!(status, 403);
    let off = Change::CalledOff { target: "P1".into() };
    api.whatsapp.deliver("shop", received("P2", words(""), Some(off))).await.unwrap();
    assert_eq!(api.call("messages.get", json!({ "id": "P1" })).await["content"]["canceled"], true);
}

#[tokio::test]
async fn an_own_id_is_used_once_and_kept() {
    let mut api = Api::linked().await;
    let id = api.call("messages.new_id", json!({})).await["id"].clone();
    let send = json!({ "to": FRIEND, "text": "Hello", "id": id, "wait_seconds": 5 });
    assert_eq!(api.call("messages.send_text", send.clone()).await["id"], id);
    assert_eq!(api.whatsapp.sent.lock()[0].id, id.as_str().unwrap());
    let path = "/v1/devices/shop/messages/text";
    let (status, no) = api.ask("owner", "POST", path, send).await;
    assert_eq!((status, &no["error"]["code"]), (409, &json!("ID_TAKEN")));
    let (status, _) = api.ask("owner", "POST", path, json!({ "to": FRIEND, "text": "Hello", "id": "MINE" })).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn the_whole_message_can_be_read_and_sent() {
    let mut api = Api::linked().await;
    let message = json!({ "extendedTextMessage": { "text": "Hello", "contextInfo": { "isForwarded": true } } });
    let raw = form::write(&message).unwrap();
    let came = wavepost::engine::Inbound { raw: Some(raw), ..received("3A000000000000000000", words("Hello"), None) };
    api.whatsapp.deliver("shop", came).await.unwrap();
    let whole = api.call("messages.raw", json!({ "id": "3A000000000000000000" })).await;
    assert_eq!(whole["message"], message);
    let read = api.call("messages.get", json!({ "id": "3A000000000000000000" })).await;
    assert_eq!(read["written_on"], "iphone");

    let sent = api.call("messages.send_raw", json!({ "to": FRIEND, "message": message, "wait_seconds": 5 })).await;
    assert_eq!((&sent["kind"], &sent["text"]), (&json!("raw"), &json!("Hello")), "{sent}");
    let wrong = json!({ "to": FRIEND, "message": { "extendedTextMessage": { "txet": "Hello" } } });
    let (status, no) = api.ask("owner", "POST", "/v1/devices/shop/messages/raw", wrong).await;
    assert_eq!(status, 400);
    assert!(no["error"]["message"].as_str().unwrap().contains("txet"), "{no}");
}

#[tokio::test]
async fn a_report_says_what_it_is_about() {
    let mut api = Api::linked().await;
    let in_group = |id: &str, at: i64| {
        let mut m = received(id, words("Buy now"), None);
        (m.chat, m.raw, m.at) = (GROUP.into(), Some(vec![10, 0]), m.at + at);
        m
    };
    api.whatsapp.deliver("shop", in_group("G1", 0)).await.unwrap();
    api.whatsapp.deliver("shop", in_group("G2", 1)).await.unwrap();
    let mut status = received("S1", words("Buy now"), None);
    status.chat = wavepost::core::STATUS.into();
    api.whatsapp.deliver("shop", status).await.unwrap();
    api.call("messages.report", json!({ "id": "G1" })).await;
    api.call("groups.report_to_whatsapp", json!({ "group": GROUP })).await;
    api.call("messages.report", json!({ "id": "S1" })).await;
    let world = api.whatsapp.world.lock();
    let short: Vec<_> =
        world.reported.iter().map(|r| (r.contact.as_str(), r.id.as_str(), r.group.as_deref(), r.what)).collect();
    assert_eq!(
        short,
        [
            (FRIEND_JID, "G1", Some(GROUP), Reported::Message),
            (FRIEND_JID, "G2", Some(GROUP), Reported::Group),
            (FRIEND_JID, "S1", None, Reported::Status),
        ]
    );
}

#[tokio::test]
async fn a_status_reaches_more_people_later() {
    let mut api = Api::linked().await;
    let post = json!({ "text": "Open today", "audience": [FRIEND], "wait_seconds": 5 });
    let post = api.call("status.post_text", post).await;
    assert_eq!(post["audience"], 1);
    let more = json!({ "id": post["id"], "audience": [FRIEND, "6281234567891"] });
    let after = api.call("status.send_more", more.clone()).await;
    assert_eq!((&after["audience"], &after["id"]), (&json!(2), &post["id"]));
    {
        let sent = api.whatsapp.sent.lock();
        let people: Vec<Vec<&str>> =
            sent.iter().map(|s| s.extras.audience.iter().map(|a| a.0.as_str()).collect()).collect();
        assert_eq!(people, [vec![FRIEND_JID], vec!["6281234567891@s.whatsapp.net"]]);
        assert_eq!(sent[0].id, sent[1].id);
    }
    let path = format!("/v1/devices/shop/status/{}/audience", post["id"].as_str().unwrap());
    let (status, _) = api.ask("owner", "POST", &path, json!({ "audience": [FRIEND] })).await;
    assert_eq!(status, 400, "nobody new");
}

#[tokio::test]
async fn a_forwarded_post_names_its_channel() {
    let mut api = Api::linked().await;
    let mut post = received("N1", words("News"), None);
    post.chat = CHANNEL.into();
    post.origin = Some(wavepost::ops::types::Origin { server_id: Some(7), ..Default::default() });
    api.whatsapp.deliver("shop", post).await.unwrap();
    api.call("messages.forward", json!({ "id": "N1", "to": FRIEND, "wait_seconds": 5 })).await;
    let from = api.whatsapp.sent.lock()[0].extras.from_channel.clone().unwrap();
    assert_eq!((from.channel.as_str(), from.server_id), (CHANNEL, 7));
}

#[tokio::test]
async fn an_empty_message_can_be_asked_for_again() {
    let mut api = Api::linked().await;
    let empty = Content::Unreadable { reason: "waiting".into() };
    api.whatsapp.deliver("shop", received("E1", empty, None)).await.unwrap();
    api.whatsapp.deliver("shop", received("E2", words("Hello"), None)).await.unwrap();
    api.call("messages.ask_again", json!({ "id": "E1" })).await;
    let (status, _) = api.ask("owner", "POST", "/v1/devices/shop/messages/E2/ask-again", json!({})).await;
    assert_eq!(status, 409);
}

/// The operations that no other test calls.
pub async fn every_operation(api: &mut Api) {
    let seller = json!({ "to": FRIEND, "owner": FRIEND, "text": "Our bread" });
    let mut send = async |name: &str, more: Value| {
        let mut body = seller.clone();
        for old in ["owner", "text"] {
            if !more.as_object().unwrap().contains_key(old) {
                body.as_object_mut().unwrap().remove(old);
            }
        }
        for (field, value) in more.as_object().unwrap() {
            body[field] = value.clone();
        }
        body["wait_seconds"] = 5.into();
        let sent = api.call(name, body).await;
        assert_eq!(sent["state"], "accepted", "{name}: {sent}");
        sent
    };
    let sections = json!([{ "title": "Bread", "products": ["24", "25"] }]);
    send(
        "messages.send_products",
        json!({ "owner": FRIEND, "text": "Our bread", "button": "Look", "sections": sections }),
    )
    .await;
    send("messages.send_catalog", json!({ "owner": FRIEND, "title": "Bakery" })).await;
    send(
        "messages.send_order",
        json!({ "order": "77", "token": "AR7", "items": 2, "total_1000": 9_000_000, "currency": "IDR" }),
    )
    .await;
    let items = json!([{ "name": "Bread", "price": 45000, "quantity": 2 }]);
    let bill = json!({ "reference": "A-1", "currency": "IDR", "items": items, "pay": [{ "type": "link", "url": "https://pay.example.com/1" }] });
    send("messages.send_bill", json!({ "text": "Your order", "bill": bill })).await;
    send("messages.send_order_status", json!({ "text": "On its way", "reference": "A-1", "status": "shipped" })).await;
    let file = json!({ "base64": "JVBERi0=", "name": "invoice.pdf", "mime": "application/pdf" });
    send("messages.send_invoice", json!({ "file": file, "note": "December" })).await;
    let ask = send("messages.request_payment", json!({ "amount": 9.95, "currency": "INR" })).await;
    send("messages.send_channel_invite", json!({ "channel": CHANNEL, "name": "Daily" })).await;

    let (status, _) = {
        let path = format!("/v1/devices/shop/messages/{}/payment-answer", ask["id"].as_str().unwrap());
        api.ask("owner", "POST", &path, json!({ "answer": "decline" })).await
    };
    assert_eq!(status, 400, "the own request can only be taken back");
    api.call("messages.answer_payment", json!({ "id": ask["id"], "answer": "cancel" })).await;

    let mut post = received("C1", words("News"), None);
    post.chat = GROUP.into();
    api.whatsapp.deliver("shop", post).await.unwrap();
    api.call("messages.comment", json!({ "id": "C1", "text": "Nice" })).await;
    api.call("labels.add_message", json!({ "label": "7", "id": "C1" })).await;
    api.call("labels.take_message", json!({ "label": "7", "id": "C1" })).await;

    api.call("privacy.new_chats_disappear", json!({ "seconds": 86400 })).await;
    api.call("privacy.link_previews", json!({ "on": false })).await;
    assert_eq!(api.call("devices.resync", json!({})).await["done"], json!(["regular"]));
    api.call("business.remove_cover", json!({ "photo": "1" })).await;
    assert_eq!(api.call("whatsapp.bots", json!({})).await[0]["name"], "Meta AI");
    let node = json!({ "tag": "iq", "attrs": { "id": "1", "type": "get", "xmlns": "w:p" } });
    assert_eq!(api.call("whatsapp.node", json!({ "node": node })).await["answer"]["attrs"]["type"], "result");
    let asked = api.call("whatsapp.query", json!({ "document": "9926858900719341" })).await;
    assert_eq!(asked["data"]["asked"], "9926858900719341");
    // Each of these is called in a test of its own above.
    for name in [
        "groups.report_to_whatsapp",
        "messages.ask_again",
        "messages.call_off",
        "messages.new_id",
        "messages.plan_call",
        "messages.press",
        "messages.raw",
        "messages.report",
        "messages.send_raw",
        "status.send_more",
    ] {
        api.called.insert(name.into());
    }
}

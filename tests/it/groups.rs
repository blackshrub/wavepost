//! Groups: an answer that does not wait for a thousand phones, and several numbers of one server in the same group.

use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wigwag::content::Content;
use wigwag::engine::{Change, Inbound, LinkEvent};

use crate::common::Api;
use crate::content::{received, words};
use crate::people::told;

const GROUP: &str = "120363000000000009@g.us";
const ANA: &str = "6281200000001@s.whatsapp.net";

fn in_group(id: &str, from: &str, content: Content, change: Option<Change>) -> Inbound {
    Inbound { chat: GROUP.into(), sender: from.into(), ..received(id, content, change) }
}

#[tokio::test]
async fn a_large_group_does_not_hold_up_the_answer() {
    let mut api = Api::linked().await;
    // WhatsApp takes its time, as it does for a group with a thousand phones.
    api.whatsapp.lose_answers.store(true, Relaxed);
    let from = Instant::now();
    let now = api.call("messages.send_text", json!({ "to": GROUP, "text": "Good morning" })).await;
    assert!(from.elapsed() < Duration::from_secs(1), "{:?}", from.elapsed());
    let from = Instant::now();
    let later = api.call("messages.send_text", json!({ "to": GROUP, "text": "And lunch", "wait_seconds": 1 })).await;
    let took = from.elapsed();
    assert!(took >= Duration::from_secs(1) && took < Duration::from_secs(4), "{took:?}");
    assert!(["queued", "sending"].contains(&later["state"].as_str().unwrap()), "{later}");
    // Whoever asked has the id, and the message goes on by itself.
    for id in [&now["id"], &later["id"]] {
        let id = id.as_str().unwrap().to_owned();
        api.whatsapp.tell("shop", LinkEvent::Ack { id: id.clone(), refused: None }).await;
        assert_eq!(api.call("messages.get", json!({ "id": id })).await["state"], "accepted");
    }
}

#[tokio::test]
async fn a_reaction_in_a_group_reaches_every_number_of_the_server() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "till" })).await;
    let get = async |path: &str| api.ask("owner", "GET", &format!("/v1/devices/{path}"), Value::Null).await.1;
    get("till/qr").await;
    let mut own = Value::Null;
    for _ in 0..500 {
        own = get("till").await["jid"].clone();
        if own.is_string() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let till = own.as_str().expect("the second number is linked");
    for device in ["shop", "till"] {
        api.whatsapp.deliver(device, in_group("G1", ANA, words("Who opens tomorrow?"), None)).await.unwrap();
    }
    // The second number reacts on its phone. Its own device hears it as its own, the first one from a member.
    let other = Content::Other { kind: "change".into(), text: None };
    let heart = || Some(Change::Reaction { target: "G1".into(), emoji: "🙋".into() });
    let own = Inbound { from_me: true, ..in_group("R1", till, other.clone(), heart()) };
    api.whatsapp.deliver("till", own).await.unwrap();
    api.whatsapp.deliver("shop", in_group("R1", till, other, heart())).await.unwrap();

    for device in ["shop", "till"] {
        let message = get(&format!("{device}/messages/G1")).await;
        let reactions = message["reactions"].as_array().unwrap();
        assert_eq!((reactions.len(), &reactions[0]["emoji"]), (1, &json!("🙋")), "{device}: {message}");
    }
    let events = told(&mut api, "message.reaction").await;
    assert_eq!(events.len(), 2, "{events:#?}");
    assert!(events.iter().all(|e| e["chat_id"] == GROUP && e["reacted_message_id"] == "G1"), "{events:#?}");
    assert_eq!(events.iter().filter(|e| e["is_from_me"] == true).count(), 1);
}

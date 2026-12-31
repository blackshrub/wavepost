//! What WhatsApp is asked to do for a request, and what is left after a restart.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::Core;
use wavepost::engine::fake::Fake;
use wavepost::engine::{Change, Inbound, LinkEvent, Mark};
use wavepost::ops::whatsapp::Action;

use crate::common::{Api, settings};
use crate::content::{received, sample, words};
use crate::people::told;

const FRIEND: &str = "6281234567890@s.whatsapp.net";
const TEAM: &str = "120363000000000001@g.us";
const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";

fn in_team(id: &str, who: &str, content: Content, change: Option<Change>) -> Inbound {
    Inbound { chat: TEAM.into(), sender: who.into(), ..received(id, content, change) }
}

/// The receipts that WhatsApp was asked to send: the chat, the writer and the messages.
fn read_orders(api: &Api) -> Vec<(String, Option<String>, Vec<String>)> {
    let mut asked = api.whatsapp.asked.lock();
    let read = |a: Action| match a {
        Action::MarkRead(m) => Some((m.chat, m.sender, m.ids)),
        _ => None,
    };
    asked.drain(..).filter_map(read).collect()
}

#[tokio::test]
async fn a_message_of_a_member_is_read_and_deleted_under_the_name_of_the_writer() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", in_team("G1", ANA, words("Buy now"), None)).await.unwrap();
    api.whatsapp.deliver("shop", received("P1", words("Hello"), None)).await.unwrap();
    let mine = Inbound {
        from_me: true,
        sender: "6281234567890@s.whatsapp.net".into(),
        ..in_team("G2", ANA, words("Hi"), None)
    };
    api.whatsapp.deliver("shop", mine).await.unwrap();
    let news = told(&mut api, "message").await;
    let who: Vec<_> = news.iter().map(|n| (&n["chat_id"], &n["from"], &n["is_from_me"])).collect();
    assert_eq!(who[0], (&json!(TEAM), &json!(ANA), &json!(false)));
    assert_eq!((who[2].0, who[2].2), (&json!(TEAM), &json!(true)));

    for id in ["G1", "P1"] {
        api.call("messages.read", json!({ "id": id })).await;
    }
    let group = (TEAM.to_owned(), Some(ANA.to_owned()), vec!["G1".to_owned()]);
    assert_eq!(read_orders(&api), [group, (FRIEND.to_owned(), None, vec!["P1".to_owned()])]);

    api.call("messages.revoke", json!({ "id": "G1" })).await;
    let asked = api.whatsapp.asked.lock().clone();
    let order =
        asked.iter().find_map(|a| if let Action::Revoke(order) = a { Some(order) } else { None }).expect("asked");
    assert_eq!((order.key.chat.as_str(), order.key.sender.as_deref()), (TEAM, Some(ANA)));
    assert!(!order.key.from_me && order.key.id == "G1");
    assert!(api.call("messages.get", json!({ "id": "G1" })).await["deleted_at"].is_i64());
}

/// A reaction to a status goes to whoever posted it, so WhatsApp has to be told who that was.
#[tokio::test]
async fn a_status_takes_a_reaction() {
    let mut api = Api::linked().await;
    let status = Inbound { chat: "status@broadcast".into(), ..received("S1", words("My day"), None) };
    api.whatsapp.deliver("shop", status).await.unwrap();
    api.call("messages.react", json!({ "id": "S1", "emoji": "💚" })).await;
    let asked = api.whatsapp.asked.lock().clone();
    let one = asked.iter().find_map(|a| if let Action::React(one) = a { Some(one) } else { None }).expect("asked");
    assert_eq!((one.key.chat.as_str(), one.key.sender.as_deref()), ("status@broadcast", Some(FRIEND)));
    assert_eq!((one.key.id.as_str(), one.emoji.as_str(), one.key.from_me), ("S1", "💚", false));
}

#[tokio::test]
async fn a_message_is_marked_as_read_only_when_the_number_is_set_to_it() {
    let mut api = Api::linked().await;
    let status = Inbound { chat: "status@broadcast".into(), ..received("S1", words("My day"), None) };
    let all = |n: u8| {
        let status = Inbound { id: format!("S{n}"), ..status.clone() };
        [in_team(&format!("G{n}"), ANA, words("Hi"), None), received(&format!("P{n}"), words("Hi"), None), status]
    };
    for message in all(1) {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(read_orders(&api), []);
    api.call("devices.change_settings", json!({ "mark_read": true })).await;
    for message in all(2) {
        api.whatsapp.deliver("shop", message).await.unwrap();
    }
    let mut orders = Vec::new();
    for _ in 0..200 {
        orders.extend(read_orders(&api));
        if orders.len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    orders.extend(read_orders(&api));
    orders.sort();
    let group = (TEAM.to_owned(), Some(ANA.to_owned()), vec!["G2".to_owned()]);
    assert_eq!(orders, [group, (FRIEND.to_owned(), None, vec!["P2".to_owned()])]);
}

#[tokio::test]
async fn a_poll_in_a_group_still_counts_after_a_restart() {
    let mut api = Api::linked().await;
    let ask = json!({ "to": TEAM, "question": "Lunch?", "options": ["Rice", "Noodles"], "wait_seconds": 10 });
    let poll = api.call("messages.send_poll", ask).await["id"].as_str().unwrap().to_owned();
    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    for _ in 0..500 {
        if core.is_online("shop") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let vote = Change::Vote { target: poll.clone(), sealed: vec![1], nonce: Vec::new() };
    let vote = Inbound { name: "Budi".into(), ..in_team("V1", BUDI, words(""), Some(vote)) };
    after.deliver("shop", vote).await.unwrap();
    let news = core.events_after(0, 1000).unwrap().into_iter().find(|e| e.event == "message.poll_vote").unwrap().data;
    assert_eq!((&news["poll_message_id"], &news["options"]), (&json!(poll), &json!(["Noodles"])), "{news:#}");
    assert_eq!((&news["chat_id"], &news["from"]), (&json!(TEAM), &json!(BUDI)));
    assert_eq!((&news["sender_display_name"], &news["poll"]["question"]), (&json!("Budi"), &json!("Lunch?")));
}

#[tokio::test]
async fn messages_from_before_can_be_answered_after_a_new_link() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("OLD", words("Are you open?"), None)).await.unwrap();
    api.call("devices.logout", json!({})).await;
    api.call("devices.qr", json!({})).await;
    for _ in 0..500 {
        if api.core.is_online("shop") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let list = api.call("messages.list", json!({ "chat": FRIEND })).await;
    assert_eq!(list["messages"][0]["text"], "Are you open?");
    for body in [json!({ "text": "Yes", "reply_to": "OLD" }), json!({ "text": "Until nine" })] {
        let mut body = body;
        (body["to"], body["wait_seconds"]) = (FRIEND.into(), 10.into());
        let sent = api.call("messages.send_text", body).await;
        assert!(["accepted", "delivered", "read"].contains(&sent["state"].as_str().unwrap()), "{sent}");
    }
    let quote = api.whatsapp.sent.lock()[0].reply.clone().unwrap();
    assert_eq!((quote.id.as_str(), quote.author.as_str()), ("OLD", FRIEND));
}

#[tokio::test]
async fn an_early_read_confirms_once_and_late_news_cannot_revive_a_cancelled_message() {
    let mut api = Api::linked().await;
    api.whatsapp.lose_answers.store(true, std::sync::atomic::Ordering::Relaxed);
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Open?" })).await;
    let id = sent["id"].as_str().unwrap().to_owned();
    let future = json!({ "to": FRIEND, "text": "Later", "send_at": wavepost::core::now() + 3600 });
    let later = api.call("messages.send_text", future).await["id"].as_str().unwrap().to_owned();
    api.call("messages.cancel", json!({ "id": later })).await;
    for _ in 0..500 {
        if api.whatsapp.seen.lock().contains_key(&id) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(api.whatsapp.seen.lock().contains_key(&id));
    for mark in [Mark::Read, Mark::Delivered, Mark::Read] {
        let event = LinkEvent::Receipt {
            ids: vec![id.clone(), later.clone()],
            chat: FRIEND.into(),
            from: FRIEND.into(),
            lid: None,
            mark,
            at: wavepost::core::now(),
        };
        api.whatsapp.tell("shop", event).await;
    }
    for id in [id.clone(), later.clone()] {
        api.whatsapp.tell("shop", LinkEvent::Ack { id, refused: None }).await;
    }
    let step = api.call("messages.story", json!({ "id": id })).await;
    let states: Vec<_> = step["steps"].as_array().unwrap().iter().map(|v| v["state"].as_str().unwrap()).collect();
    assert_eq!(states, ["queued", "sending", "accepted", "read"]);
    assert_eq!(api.call("messages.get", json!({ "id": later })).await["error_code"], "CANCELLED");
    let sent = told(&mut api, "message.sent").await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["id"], id);
    let read = told(&mut api, "message.ack").await;
    assert_eq!(read.len(), 1);
    assert_eq!(read[0]["ids"], json!([id]));
}

#[tokio::test]
async fn one_unreadable_message_cannot_block_the_queue_or_go_out_with_defaults() {
    let mut api = Api::linked().await;
    api.call("devices.stop", json!({})).await;
    let mut ids = Vec::new();
    for text in ["Missing options", "Wrong type", "Missing content", "Still good"] {
        let answer = api.call("messages.send_text", json!({ "to": FRIEND, "text": text })).await;
        ids.push(answer["id"].as_str().unwrap().to_owned());
    }
    let rows = ids.clone();
    api.core
        .store
        .write(move |c| {
            c.execute("UPDATE messages SET extras = '{' WHERE id = ?1", [&rows[0]])?;
            c.execute(r#"UPDATE messages SET extras = '{"mentions":false}' WHERE id = ?1"#, [&rows[1]])?;
            c.execute("UPDATE messages SET content = '{' WHERE id = ?1", [&rows[2]])
        })
        .await
        .unwrap();
    api.call("devices.start", json!({})).await;
    let last = api.core.settle("shop", &ids[3], Duration::from_secs(5)).await.unwrap();
    assert!(matches!(last.state, "accepted" | "delivered" | "read"), "{last:?}");
    for id in &ids[..3] {
        let broken = api.core.message("shop", id).await.unwrap();
        assert_eq!((broken.state, broken.error_code.as_deref()), ("failed", Some("UNREADABLE_MESSAGE")));
    }
    assert_eq!(api.whatsapp.sent.lock().iter().map(|m| &m.id).collect::<Vec<_>>(), [&ids[3]]);
}

#[tokio::test]
async fn an_unresponsive_send_releases_the_chat_and_reuses_the_message_id() {
    let mut api = Api::set(Arc::default(), |s| s.answer_within = 1).await.link().await;
    api.whatsapp.silent.lock().insert("send");
    let sent = api.call("messages.send_text", json!({ "to": FRIEND, "text": "Open?" })).await;
    let id = sent["id"].as_str().unwrap();
    for _ in 0..500 {
        if api.whatsapp.seen.lock().contains_key(id) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(api.whatsapp.seen.lock().contains_key(id));
    api.whatsapp.silent.lock().remove("send");
    let after = api.core.settle("shop", id, Duration::from_secs(8)).await.unwrap();
    assert!(matches!(after.state, "accepted" | "delivered" | "read"), "{after:?}");
    assert_eq!(api.whatsapp.seen.lock()[id], 2);
    assert_eq!(api.whatsapp.sent.lock().len(), 1);
    let story = api.call("messages.story", json!({ "id": id })).await;
    let queued = story["steps"].as_array().unwrap().iter().filter(|s| s["state"] == "queued").count();
    assert_eq!(queued, 1, "{story}");
}

#[tokio::test]
async fn a_lookup_ends_when_whatsapp_stays_silent() {
    let mut api = Api::set(Arc::default(), |s| s.answer_within = 2).await.link().await;
    let picture = "/v1/devices/shop/contacts/6281200000002/picture";
    api.call("contacts.check", json!({ "phones": ["6281200000002"] })).await;
    api.whatsapp.silent.lock().insert("act");
    let start = Instant::now();
    let (status, late) = api.ask("owner", "GET", picture, Value::Null).await;
    assert_eq!((status, &late["error"]["code"]), (504, &json!("WA_NO_ANSWER")), "{late}");
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn a_name_in_the_list_is_the_one_you_saved() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("M1", words("Hi"), None)).await.unwrap();
    let name = async |api: &mut Api| api.call("chats.get", json!({ "chat": FRIEND })).await["name"].clone();
    assert_eq!(name(&mut api).await, "Ana");
    api.call("contacts.save", json!({ "contact": FRIEND, "name": "Ana Bakery" })).await;
    assert_eq!(name(&mut api).await, "Ana Bakery");
    api.call("chats.read", json!({ "chat": FRIEND })).await;
    // What we write from the phone carries our own name, which is not the name of the chat.
    let mine = Inbound { from_me: true, name: "Our shop".into(), ..received("M2", words("Hello"), None) };
    api.whatsapp.deliver("shop", mine).await.unwrap();
    assert_eq!(name(&mut api).await, "Ana Bakery");

    let photo =
        json!({ "to": FRIEND, "file": { "base64": crate::files::text(&sample("photo.jpg")) }, "wait_seconds": 20 });
    api.call("messages.send_image", photo).await;
    let chat = api.call("chats.get", json!({ "chat": FRIEND })).await;
    assert_eq!((&chat["last_kind"], &chat["last_from_me"]), (&json!("image"), &json!(true)));
}

#[tokio::test]
async fn the_story_names_who_read_a_group_message() {
    let mut api = Api::linked().await;
    api.whatsapp.no_eyes.store(true, std::sync::atomic::Ordering::Relaxed);
    let sent = api.call("messages.send_text", json!({ "to": TEAM, "text": "Nine", "wait_seconds": 5 })).await;
    let id = sent["id"].as_str().unwrap().to_owned();
    for (who, mark) in [(ANA, Mark::Read), (BUDI, Mark::Read), (FRIEND, Mark::Delivered)] {
        let (ids, from) = (vec![id.clone()], who.to_owned());
        let event = LinkEvent::Receipt { ids, chat: TEAM.into(), from, lid: None, mark, at: wavepost::core::now() };
        api.whatsapp.tell("shop", event).await;
    }
    let people = api.call("messages.receipts", json!({ "id": id })).await["people"].clone();
    let read: Vec<&Value> =
        people.as_array().unwrap().iter().filter(|p| p["read_at"].is_i64()).map(|p| &p["id"]).collect();
    assert!(read.len() == 2 && read.contains(&&json!(ANA)) && read.contains(&&json!(BUDI)), "{people}");
}

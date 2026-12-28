//! A few messages one after the other, until the person answers.

use serde_json::{Value, json};
use wavepost::core::now;
use wavepost::engine::{Change, Inbound, Known, LinkEvent};

use crate::automation::until;
use crate::common::Api;
use crate::content::{received, words};

fn text(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

fn jid(n: u8) -> String {
    format!("628120000000{n}@s.whatsapp.net")
}

fn from(n: u8, message: Inbound) -> Inbound {
    Inbound { chat: jid(n), sender: jid(n), at: now(), ..message }
}

fn sent(api: &Api) -> Vec<(String, String)> {
    let sent = api.whatsapp.sent.lock();
    sent.iter().map(|o| (o.chat.clone(), o.content.text().unwrap_or_default().to_owned())).collect()
}

async fn state(api: &mut Api, id: &Value, n: u8) -> Value {
    let all = api.call("follow_ups.people", json!({ "id": id })).await;
    all.as_array().unwrap().iter().find(|p| p["chat"] == jid(n)).cloned().unwrap_or_default()
}

#[tokio::test]
async fn a_follow_up_ends_when_the_person_answers() {
    let mut api = Api::linked().await;
    api.call("opt_outs.add", json!({ "contact": "6281200000004" })).await;
    api.whatsapp.deliver("shop", from(1, received("H1", words("Hello"), None))).await.unwrap();
    let wish = json!({ "name": "Quote", "steps": [
        { "after_seconds": 0, "content": text("Hi {{name|there}}, here is your quote.") },
        { "after_seconds": 86400, "content": text("Any questions, {{name|friend}}?") },
    ]});
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    let people =
        |all: &[u8]| json!({ "id": id, "people": all.iter().map(|n| json!({ "to": jid(*n) })).collect::<Vec<_>>() });
    let started = api.call("follow_ups.start", people(&[1, 2, 4])).await;
    assert_eq!((&started["started"], &started["opted_out"]), (&json!(2), &json!(1)), "{started}");
    until("the first message for both", async || sent(&api).len() == 2).await;
    assert_eq!(sent(&api)[0], (jid(1), "Hi Ana, here is your quote.".into()), "the name is filled in by itself");
    assert_eq!(sent(&api)[1], (jid(2), "Hi there, here is your quote.".into()));
    let again = api.call("follow_ups.start", people(&[1])).await;
    assert_eq!((&again["started"], &again["already"]), (&json!(0), &json!(1)));
    let waits = state(&mut api, &id, 1).await;
    assert!(waits["next_at"].as_i64().unwrap() > now() + 86_000, "{waits}");

    // One answers with a thumbs-up, the other one is told once more a day later.
    let like = Change::Reaction { target: waits["message_id"].as_str().unwrap().into(), emoji: "👍".into() };
    api.whatsapp.deliver("shop", from(1, received("R1", words(""), Some(like)))).await.unwrap();
    until("the answer", async || state(&mut api, &id, 1).await["status"] == "answered").await;
    let db = rusqlite::Connection::open(api.folder().join("wavepost.db")).unwrap();
    db.execute("UPDATE follow_up_people SET next_at = 1 WHERE next_at IS NOT NULL", []).unwrap();
    api.call("follow_ups.start", people(&[3])).await;
    until("the last message", async || state(&mut api, &id, 2).await["status"] == "completed").await;
    let all = sent(&api);
    assert!(all.contains(&(jid(2), "Any questions, friend?".into())), "{all:?}");
    assert!(!all.contains(&(jid(1), "Any questions, Ana?".into())), "somebody who answered hears no more: {all:?}");

    // An answer after the last message counts as well.
    api.whatsapp.deliver("shop", from(2, received("H2", words("Yes please"), None))).await.unwrap();
    until("the late answer", async || state(&mut api, &id, 2).await["status"] == "answered").await;
    assert_eq!(api.call("follow_ups.stop", json!({ "id": id })).await["ended"], 1);
    let counts = api.call("follow_ups.get", json!({ "id": id })).await["counts"].clone();
    let of = |name: &str| counts[name].as_i64().unwrap();
    assert_eq!((of("total"), of("answered"), of("stopped"), of("waiting")), (3, 2, 1, 0), "{counts}");
}

#[tokio::test]
async fn a_blast_to_a_label_starts_a_follow_up() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", from(1, received("H1", words("Hello"), None))).await.unwrap();
    api.call("labels.save", json!({ "label": "21", "name": "Paid", "color": 3 })).await;
    for n in [1, 2] {
        api.call("labels.add", json!({ "label": "21", "chat": jid(n) })).await;
    }
    let later = json!({ "name": "Later", "steps": [{ "after_seconds": 172800, "content": text("Still there, {{name|friend}}?") }] });
    let follow_up = api.call("follow_ups.create", later).await["id"].clone();
    let mut news = json!({
        "name": "News", "content": text("Hi {{name}}"), "interval_seconds": 1, "labels": ["paid"], "follow_up": follow_up,
        "recipients": [{ "to": "6281200000003", "variables": { "name": "Cici" } }, { "to": "6281200000001", "variables": { "name": "Ana P" } }],
    });
    let seen = api.call("blasts.preview", news.clone()).await;
    assert_eq!((&seen["total"], &seen["valid"], &seen["invalid"]), (&json!(3), &json!(2), &json!(1)), "{seen}");
    news["content"] = text("Hi {{name|friend}}");
    let id = api.call("blasts.create", news).await["id"].clone();
    until("the end of the blast", async || api.call("blasts.get", json!({ "id": id })).await["counts"]["sent"] == 3)
        .await;
    let mut all = sent(&api);
    all.sort();
    assert_eq!(all, [(jid(1), "Hi Ana P".into()), (jid(2), "Hi friend".into()), (jid(3), "Hi Cici".into())]);
    let waits = state(&mut api, &follow_up, 3).await;
    assert_eq!((&waits["status"], &waits["sent"]), (&json!("waiting"), &json!(0)), "{waits}");
    assert!(waits["next_at"].as_i64().unwrap() > now() + 172_000);
}

#[tokio::test]
async fn a_rule_starts_a_follow_up() {
    let mut api = Api::linked().await;
    let wish =
        json!({ "name": "Price", "steps": [{ "after_seconds": 0, "content": text("Did you see our prices?") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    api.call("rules.create", json!({ "name": "Price", "words": ["price"], "follow_up": id })).await;
    api.whatsapp.deliver("shop", from(5, received("P1", words("The price please"), None))).await.unwrap();
    until("the message", async || sent(&api).len() == 1).await;
    until("its end", async || state(&mut api, &id, 5).await["status"] == "completed").await;
}

#[tokio::test]
async fn an_answer_counts_also_when_the_number_only_sends() {
    let mut api = Api::linked().await;
    api.call("devices.change_settings", json!({ "only_send": true })).await;
    let steps = json!([{ "after_seconds": 0, "content": text("Hello") }, { "after_seconds": 86400, "content": text("Still there?") }]);
    let id = api.call("follow_ups.create", json!({ "name": "Quote", "steps": steps })).await["id"].clone();
    api.call("follow_ups.start", json!({ "id": id, "people": [{ "to": jid(1) }] })).await;
    until("the first message", async || sent(&api).len() == 1).await;
    api.whatsapp.deliver("shop", from(1, received("H1", words("Yes"), None))).await.unwrap();
    until("the answer", async || state(&mut api, &id, 1).await["status"] == "answered").await;
}

pub async fn every_operation(api: &mut Api) {
    let wish = json!({ "name": "Quote", "steps": [{ "after_seconds": 86400, "content": text("Any questions?") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    assert_eq!(api.call("follow_ups.update", json!({ "id": id, "name": "Offer" })).await["name"], "Offer");
    assert_eq!(api.call("follow_ups.get", json!({ "id": id })).await["name"], "Offer");
    assert_eq!(api.call("follow_ups.list", json!({})).await.as_array().unwrap().len(), 1);
    api.call("follow_ups.start", json!({ "id": id, "people": [{ "to": jid(6) }] })).await;
    assert_eq!(state(api, &id, 6).await["chat"], jid(6));
    assert_eq!(api.call("follow_ups.stop", json!({ "id": id })).await["ended"], 1);
    api.call("follow_ups.delete", json!({ "id": id })).await;
}

/// WhatsApp hides the number of some people behind an id, and a program may know a person by either of them.
#[tokio::test]
async fn a_hidden_id_and_the_number_are_one_person_for_follow_ups_and_blasts() {
    const HIDDEN: [&str; 2] = ["99887766554431@lid", "99887766554432@lid"];
    let mut api = Api::linked().await;
    let known = |n: u8| Known { id: jid(n), lid: Some(HIDDEN[usize::from(n) - 1].into()), ..Known::default() };
    api.whatsapp.tell("shop", LinkEvent::People(vec![known(1), known(2)])).await;
    api.call("opt_outs.add", json!({ "contact": jid(2) })).await;
    let wish = json!({ "name": "Quote", "steps": [
        { "after_seconds": 0, "content": text("Here is your quote.") },
        { "after_seconds": 86400, "content": text("Any questions?") },
    ]});
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    let both = HIDDEN.map(|to| json!({ "to": to }));
    let started = api.call("follow_ups.start", json!({ "id": id, "people": both })).await;
    assert_eq!((&started["started"], &started["opted_out"]), (&json!(1), &json!(1)), "{started}");
    until("the first message", async || sent(&api).len() == 1).await;
    api.whatsapp.deliver("shop", from(1, received("H1", words("Yes please"), None))).await.unwrap();
    until("the answer", async || state(&mut api, &id, 1).await["status"] == "answered").await;

    let phones = |to: &str| json!({ "id": id, "people": [{ "to": to }] });
    api.call("follow_ups.start", phones(&jid(1))).await;
    assert_eq!(api.call("follow_ups.stop", json!({ "id": id, "to": [HIDDEN[0]] })).await["ended"], 1);

    let list = [HIDDEN[0], &jid(1), HIDDEN[1]].map(|to| json!({ "to": to }));
    let blast = json!({ "name": "News", "content": text("News"), "recipients": list });
    let seen = api.call("blasts.preview", blast).await;
    assert_eq!((&seen["valid"], &seen["invalid"], &seen["opted_out"]), (&json!(1), &json!(1), &json!(1)), "{seen}");
}

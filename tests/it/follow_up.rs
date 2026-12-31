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
async fn an_unreadable_follow_up_is_not_started_and_does_not_hold_up_the_next_one() {
    let mut api = Api::linked().await;
    let wish = json!({ "name": "Quote", "steps": [{ "after_seconds": 600, "content": text("Your quote") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    api.call("follow_ups.start", json!({ "id": id, "people": [{ "to": jid(1) }] })).await;
    api.core
        .store
        .write(|c| c.execute_batch("UPDATE follow_ups SET wish = '{}'; UPDATE follow_up_people SET next_at = 1;"))
        .await
        .unwrap();
    let path = format!("/v1/devices/shop/follow-ups/{}/start", id.as_str().unwrap());
    let (status, _) = api.ask("owner", "POST", &path, json!({ "people": [{ "to": jid(2) }] })).await;
    assert_eq!(status, 400);
    let good = json!({ "name": "Reminder", "steps": [{ "after_seconds": 0, "content": text("Hello") }] });
    let next = api.call("follow_ups.create", good).await["id"].clone();
    api.call("follow_ups.start", json!({ "id": next, "people": [{ "to": jid(2) }] })).await;
    until("the broken one stopped", async || state(&mut api, &id, 1).await["status"] == "failed").await;
    until("the next one ran", async || state(&mut api, &next, 2).await["status"] == "completed").await;
    assert_eq!(sent(&api).len(), 1);
}

#[tokio::test]
async fn the_last_step_waits_for_whatsapp_and_a_refusal_never_counts_as_sent() {
    let mut api = Api::linked().await;
    api.whatsapp.lose_answers.store(true, std::sync::atomic::Ordering::Relaxed);
    let wish = json!({ "name": "Quote", "steps": [{ "after_seconds": 0, "content": text("Your quote") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    for n in [1, 2] {
        api.call("follow_ups.start", json!({ "id": id, "people": [{ "to": jid(n) }] })).await;
        until("WhatsApp has the message", async || {
            let waiting = state(&mut api, &id, n).await;
            waiting["message_id"].as_str().is_some_and(|m| api.whatsapp.seen.lock().contains_key(m))
        })
        .await;
        let waiting = state(&mut api, &id, n).await;
        assert_eq!(waiting["status"], "waiting", "{waiting}");
        assert_eq!(waiting["sent"], 0);
        assert!(waiting["ended_at"].is_null() && waiting["next_at"].is_null());
        let message = waiting["message_id"].as_str().unwrap().to_owned();
        let failed = n == 1;
        let event = LinkEvent::Ack { id: message, refused: failed.then(|| "403".to_owned()) };
        api.whatsapp.tell("shop", event).await;
        let expected = if failed { "failed" } else { "completed" };
        until("WhatsApp's answer", async || state(&mut api, &id, n).await["status"] == expected).await;
        let ended = state(&mut api, &id, n).await;
        assert_eq!(ended["sent"], i64::from(!failed));
        assert!(ended["ended_at"].is_number());
        if failed {
            assert!(ended["error"].as_str().unwrap().contains("403"));
        }
        let events = crate::people::told(&mut api, "follow_up.ended").await;
        assert_eq!(events.len(), usize::from(n));
        let event = events.iter().find(|e| e["chat_id"] == jid(n)).unwrap();
        assert_eq!(event["status"], expected);
        assert_eq!(event["sent"], ended["sent"]);
    }
}

#[tokio::test]
async fn a_new_follow_up_never_reuses_the_previous_run_in_the_same_second() {
    let mut api = Api::linked().await;
    let wish = json!({ "name": "Quote", "steps": [{ "after_seconds": 0, "content": text("Your quote") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    let who = json!({ "id": id, "people": [{ "to": jid(1) }] });
    api.call("follow_ups.start", who.clone()).await;
    until("the first run", async || state(&mut api, &id, 1).await["status"] == "completed").await;
    let before = state(&mut api, &id, 1).await;
    let at = before["started_at"].as_i64().unwrap();
    // Give both starts the same timestamp regardless of the clock on the test machine.
    let trigger = format!(
        "CREATE TRIGGER same_second AFTER UPDATE OF started_at ON follow_up_people WHEN new.started_at <> {at}
        BEGIN UPDATE follow_up_people SET started_at = {at} WHERE rowid = new.rowid; END"
    );
    api.core.store.write(move |c| c.execute_batch(&trigger)).await.unwrap();
    api.call("follow_ups.start", who).await;
    until("the next run", async || state(&mut api, &id, 1).await["status"] == "completed").await;
    let after = state(&mut api, &id, 1).await;
    assert_eq!(before["started_at"], after["started_at"]);
    assert_ne!(before["message_id"], after["message_id"]);
    until("a new message", async || sent(&api).len() == 2).await;
}

#[tokio::test]
async fn a_replayed_message_cannot_end_a_follow_up_started_in_the_same_second() {
    let mut api = Api::linked().await;
    let first = from(1, received("original", words("Can you send me a quote?"), None));
    api.whatsapp.deliver("shop", first.clone()).await.unwrap();
    let wish = json!({ "name": "Quote", "steps": [{ "after_seconds": 86400, "content": text("Any questions?") }] });
    let id = api.call("follow_ups.create", wish).await["id"].clone();
    api.call("follow_ups.start", json!({ "id": id, "people": [{ "to": jid(1) }] })).await;
    let start = first.at;
    api.core.store.write(move |c| c.execute("UPDATE follow_up_people SET started_at = ?1", [start])).await.unwrap();
    api.whatsapp.deliver("shop", first).await.unwrap();
    assert_eq!(state(&mut api, &id, 1).await["status"], "waiting");
    let next = Inbound { at: start, ..from(1, received("answer", words("Thank you."), None)) };
    api.whatsapp.deliver("shop", next).await.unwrap();
    assert_eq!(state(&mut api, &id, 1).await["status"], "answered");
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
    until("the first message was accepted", async || state(&mut api, &id, 1).await["sent"] == 1).await;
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
async fn a_blast_waits_for_the_last_answer_and_keeps_its_result_when_history_expires() {
    let keep = wavepost::keep::Keep::days(30, 90, None, false);
    let mut api = Api::set(Default::default(), |s| s.keep = keep).await.link().await;
    api.whatsapp.lose_answers.store(true, std::sync::atomic::Ordering::Relaxed);
    let wish = json!({
        "name": "Quote", "content": text("Your quote"), "recipients": [{ "to": jid(1) }], "interval_seconds": 1,
    });
    let blast = api.call("blasts.create", wish).await;
    let id = blast["id"].as_str().unwrap();
    until("the clock checked the last recipient", async || {
        !api.whatsapp.seen.lock().is_empty()
            && api
                .core
                .store
                .read_now(|c| {
                    c.prepare("SELECT 1 FROM blasts WHERE status = 'completed' OR next_at >= unixepoch() + 3")?
                        .exists([])
                })
                .unwrap()
    })
    .await;
    let waiting = api.core.blast("shop", id).unwrap();
    assert_eq!(waiting.status, "running");
    assert_eq!((waiting.counts.sent, waiting.counts.sending), (0, 1));
    assert!(crate::people::told(&mut api, "blast.completed").await.is_empty());
    let message = api.whatsapp.seen.lock().keys().next().unwrap().clone();
    api.whatsapp.tell("shop", LinkEvent::Ack { id: message, refused: None }).await;
    until("all the answers", async || api.core.blast("shop", id).unwrap().status == "completed").await;
    assert_eq!(crate::people::told(&mut api, "blast.completed").await, [json!({ "id": id })]);
    assert_eq!(api.core.sweep(now() + 91 * 86_400).await.unwrap().messages, 1);
    let counts = api.core.blast("shop", id).unwrap().counts;
    assert_eq!((counts.sent, counts.sending), (1, 0));
}

#[tokio::test]
async fn combining_a_number_and_a_hidden_id_keeps_the_last_request_to_stop() {
    let mut api = Api::linked().await;
    let hidden = "99887766554431@lid";
    let at = now();
    let stop = Inbound { at: at - 60, ..from(1, received("S1", words("stop"), None)) };
    api.whatsapp.deliver("shop", stop).await.unwrap();
    let recent = Inbound { at, chat: hidden.into(), sender: hidden.into(), ..received("S2", words("stop"), None) };
    api.whatsapp.deliver("shop", recent).await.unwrap();
    let person = Known { id: jid(1), lid: Some(hidden.into()), ..Known::default() };
    api.whatsapp.tell("shop", LinkEvent::People(vec![person])).await;
    let delayed = Inbound { at: at - 30, ..from(1, received("S3", words("start"), None)) };
    api.whatsapp.deliver("shop", delayed).await.unwrap();
    let stopped = api.call("opt_outs.list", json!({})).await;
    assert_eq!(stopped, json!([{ "chat": jid(1), "source": "message", "at": at }]));
}

#[tokio::test]
async fn a_blast_sends_once_when_two_recipients_turn_out_to_be_the_same_person() {
    const HIDDEN: &str = "99887766554431@lid";
    let mut api = Api::linked().await;
    let wish = json!({
        "name": "News", "content": text("News"), "recipients": [{ "to": HIDDEN }, { "to": jid(1) }],
        "starts_at": now() + 3600, "interval_seconds": 1,
    });
    let blast = api.call("blasts.create", wish).await;
    let id = blast["id"].as_str().unwrap();
    assert_eq!(blast["counts"]["pending"], 2);
    api.call("blasts.pause", json!({ "id": id })).await;
    let person = Known { id: jid(1), lid: Some(HIDDEN.into()), ..Known::default() };
    api.whatsapp.tell("shop", LinkEvent::People(vec![person])).await;
    until("the two addresses became one", async || api.core.blast("shop", id).unwrap().counts.skipped == 1).await;
    api.core.store.write(|c| c.execute("UPDATE blasts SET starts_at = 1", [])).await.unwrap();
    api.call("blasts.resume", json!({ "id": id })).await;
    until("the blast ended", async || api.core.blast("shop", id).unwrap().status == "completed").await;
    assert_eq!(api.core.blast("shop", id).unwrap().counts.sent, 1);
    assert_eq!(sent(&api), [(jid(1), "News".to_owned())]);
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

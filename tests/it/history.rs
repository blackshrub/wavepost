//! What a phone hands over when a number is linked, and votes that come before their poll.

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::{Change, Inbound, LinkEvent, Past, PastChat};

use crate::common::Api;
use crate::content::{received, words};
use crate::people::told;

const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";
const DAY: i64 = 86_400;

fn past(id: &str, chat: &str, days: i64) -> Inbound {
    Inbound { chat: chat.into(), sender: chat.into(), at: now() - days * DAY, ..received(id, words(id), None) }
}

fn chat(id: &str, days: i64) -> PastChat {
    PastChat { id: id.into(), name: Some(id[..5].into()), last_at: Some(now() - days * DAY), ..PastChat::default() }
}

async fn ids(api: &mut Api) -> Vec<String> {
    let all = api.call("messages.list", json!({})).await;
    all["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

#[tokio::test]
async fn only_as_many_days_as_you_want_come_from_the_phone() {
    let mut api = Api::linked().await;
    api.call("devices.change_settings", json!({ "history_days": 30 })).await;
    let old = |progress| Past {
        messages: vec![past("NEW", ANA, 2), past("OLD", ANA, 40)],
        chats: vec![chat(ANA, 2), chat(BUDI, 40)],
        progress,
        ..Past::default()
    };
    api.whatsapp.tell("shop", LinkEvent::Past(old(Some(50)))).await;
    assert_eq!(ids(&mut api).await, ["NEW"]);
    // Somebody who wrote long ago is no stranger for the limit on new chats.
    let sql = "SELECT last_in_at IS NOT NULL FROM chats WHERE device_id = 'shop' AND chat = ?1";
    let known: bool = api.core.store.read_now(|c| c.query_row(sql, [BUDI], |r| r.get(0))).unwrap();
    assert!(known);
    // Earlier messages that somebody asks for come whole.
    api.whatsapp.tell("shop", LinkEvent::Past(old(None))).await;
    assert_eq!(ids(&mut api).await, ["NEW", "OLD"]);
    assert_eq!(api.call("devices.change_settings", json!({ "history_mb": 500 })).await["history_mb"], 500);
    let none = json!({ "history_mb": 0 });
    assert_eq!(api.ask("owner", "PATCH", "/v1/devices/shop/settings", none).await.0, 400);
    let settings = json!({ "history_days": 2000 });
    let (status, answer) = api.ask("owner", "PATCH", "/v1/devices/shop/settings", settings).await;
    assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")));
}

/// A number that is years old hands over thousands of messages, while new ones go on coming in.
#[tokio::test]
async fn a_long_history_comes_whole_while_people_write() {
    let mut api = Api::linked().await;
    let long =
        |n: usize| format!("{n} Selamat pagi, apakah pesanan nomor {} sudah dikirim? 🙏 ", n * 7919).repeat(1 + n % 40);
    let old = |n: usize| Inbound {
        raw: Some(vec![(n % 251) as u8; 200 + n % 6000]),
        from_me: n.is_multiple_of(3),
        ..received(&format!("OLD{n}"), Content::Text { text: long(n), link_preview: false }, None)
    };
    let from = |n: usize| {
        let chat = format!("62812{:08}@s.whatsapp.net", n % 300);
        Inbound { sender: chat.clone(), chat, at: now() - 60 * n as i64, ..old(n) }
    };
    let (parts, size) = (6, 1500);
    for part in 0..parts {
        let messages: Vec<Inbound> = (part * size..(part + 1) * size).map(from).collect();
        let chats = (0..300).map(|n| chat(&format!("62812{n:08}@s.whatsapp.net"), 1)).collect();
        let progress = Some(100 * (part as u32 + 1) / parts as u32);
        let past = LinkEvent::Past(Past { messages, chats, progress, ..Past::default() });
        let live =
            (0..20).map(|n| api.whatsapp.deliver("shop", received(&format!("NEW{part}-{n}"), words("now"), None)));
        let (_, live) = tokio::join!(api.whatsapp.tell("shop", past), futures_util::future::join_all(live));
        live.into_iter().for_each(|done| done.unwrap());
    }
    let count = "SELECT count(*) FROM messages";
    let all: i64 = api.core.store.read_now(|c| c.query_row(count, [], |r| r.get(0))).unwrap();
    assert_eq!(all, (parts * (size + 20)) as i64);
    let found = api.call("messages.search", json!({ "query": "pesanan 7919" })).await;
    assert_eq!(found["messages"][0]["id"], "OLD1", "{found}");
}

/// A number was away for a while, or was linked again. The phone hands over what happened in between.
#[tokio::test]
async fn the_broadcast_lists_of_the_phone_come_with_its_history() {
    let mut api = Api::linked().await;
    let list = PastChat { name: Some("Regulars".into()), last_at: None, ..chat("1700000000@broadcast", 3) };
    let chats = vec![chat(ANA, 1), list, chat("status@broadcast", 1)];
    api.whatsapp.tell("shop", LinkEvent::Past(Past { chats, ..Past::default() })).await;
    let ids = |found: &Value| -> Vec<String> {
        found["chats"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap().to_owned()).collect()
    };
    let lists = api.call("chats.list", json!({ "kind": "list" })).await;
    assert_eq!(ids(&lists), ["1700000000@broadcast"]);
    assert_eq!((&lists["chats"][0]["name"], &lists["chats"][0]["kind"]), (&json!("Regulars"), &json!("list")));
    assert_eq!(ids(&api.call("chats.list", json!({})).await), [ANA], "nobody answers in a list");
}

#[tokio::test]
async fn messages_from_days_without_a_link_stand_where_they_belong() {
    let mut api = Api::linked().await;
    for (id, chat, days) in [("A1", ANA, 10), ("B1", BUDI, 9), ("A4", ANA, 1)] {
        api.whatsapp.deliver("shop", past(id, chat, days)).await.unwrap();
    }
    let messages = vec![past("A3", ANA, 4), past("A2", ANA, 6), past("A0", ANA, 20), past("B2", BUDI, 5)];
    let chats = vec![chat(ANA, 1), chat(BUDI, 5)];
    api.whatsapp.tell("shop", LinkEvent::Past(Past { messages, chats, ..Past::default() })).await;
    let all = ["A4", "A3", "B2", "A2", "B1", "A1", "A0"];
    assert_eq!(ids(&mut api).await, all);

    // Page by page nothing is left out and nothing comes twice, also when the message a page ended with goes away.
    for (ask, wanted) in
        [(json!({ "limit": 2 }), &all[..]), (json!({ "limit": 1, "chat": ANA }), &["A4", "A3", "A2", "A1", "A0"])]
    {
        let (mut seen, mut ask) = (Vec::new(), ask);
        loop {
            let page = api.call("messages.list", ask.clone()).await;
            seen.extend(page["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()));
            if page["next_before"].is_null() {
                break;
            }
            ask["before"] = page["next_before"].clone();
        }
        assert_eq!(seen, wanted);
    }
    let page = api.call("messages.list", json!({ "chat": ANA, "limit": 2 })).await;
    api.core.store.write(|c| c.execute("DELETE FROM messages WHERE id = 'A3'", [])).await.unwrap();
    let rest = api.call("messages.list", json!({ "chat": ANA, "before": page["next_before"] })).await;
    let rest: Vec<&str> = rest["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert!(!rest.contains(&"A4") && rest.contains(&"A1") && rest.contains(&"A0"), "{rest:?}");

    // The list of chats shows the newest one, not the one that came last.
    for (who, text) in [(ANA, "A4"), (BUDI, "B2")] {
        let chat = api.call("chats.get", json!({ "chat": who })).await;
        assert_eq!(chat["last_text"], text, "{chat}");
    }
}

/// The phone hands over its newest messages first, so a change comes before what it changes.
#[tokio::test]
async fn old_reactions_edits_and_deletions_find_their_message() {
    let mut api = Api::linked().await;
    let change = |id: &str, days: i64, change: Change| Inbound { change: Some(change), ..past(id, ANA, days) };
    let react = |target: &str| Change::Reaction { target: target.into(), emoji: "👍".into() };
    let edit = |target: &str, text: &str| Change::Edit { target: target.into(), content: Box::new(words(text)) };
    let revoke = |target: &str| Change::Revoke { target: target.into(), by_admin: false };
    let stranger = Inbound { sender: BUDI.into(), ..change("X1", 1, revoke("M1")) };
    let own = Inbound { from_me: true, sender: String::new(), ..change("R2", 1, react("M1")) };
    let newer = vec![
        change("E2", 2, edit("M1", "Eleven")),
        change("E1", 3, edit("M1", "Ten")),
        change("D1", 2, revoke("M2")),
        change("R1", 2, react("M1")),
        own,
        stranger,
    ];
    let part = |messages, progress| LinkEvent::Past(Past { messages, progress: Some(progress), ..Past::default() });
    api.whatsapp.tell("shop", part(newer, 50)).await;
    let old = past("M1", ANA, 5);
    let written = old.at;
    api.whatsapp.tell("shop", part(vec![old, past("M2", ANA, 5), past("M3", ANA, 5)], 100)).await;
    // The same part once more changes nothing.
    api.whatsapp.tell("shop", part(vec![past("M1", ANA, 5), past("M2", ANA, 5)], 100)).await;

    let first = api.call("messages.get", json!({ "id": "M1" })).await;
    assert_eq!((&first["text"], &first["deleted_at"]), (&json!("Eleven"), &Value::Null), "{first}");
    assert_eq!(first["created_at"], written, "an edit keeps the time of the message");
    assert!(first["edited_at"].is_i64());
    let by: Vec<&str> = first["reactions"].as_array().unwrap().iter().map(|r| r["sender"].as_str().unwrap()).collect();
    let own = api.call("devices.get", json!({})).await["jid"].as_str().unwrap().to_owned();
    assert_eq!(by.len(), 2, "{first}");
    assert!(by.contains(&ANA) && by.contains(&own.as_str()), "{by:?} {own}");
    let second = api.call("messages.get", json!({ "id": "M2" })).await;
    assert!(second["deleted_at"].is_i64() && second["text"].is_null(), "{second}");
    assert_eq!(api.call("messages.get", json!({ "id": "M3" })).await["text"], "M3");
    let left = "SELECT count(*) FROM late_changes";
    assert_eq!(api.core.store.read_now(|c| c.query_row(left, [], |r| r.get::<_, i64>(0))).unwrap(), 0);
}

#[tokio::test]
async fn one_broken_row_does_not_cost_the_whole_history() {
    let mut api = Api::linked().await;
    let refuse = "CREATE TRIGGER refuse BEFORE INSERT ON messages WHEN new.id = 'BAD'
                  BEGIN SELECT raise(ABORT, 'refused'); END";
    api.core.store.write(move |c| c.execute_batch(refuse)).await.unwrap();
    let messages = vec![past("M1", ANA, 3), past("BAD", ANA, 2), past("M2", ANA, 1)];
    let history = Past { messages, chats: vec![chat(ANA, 1)], progress: Some(100), ..Past::default() };
    api.whatsapp.tell("shop", LinkEvent::Past(history)).await;
    assert_eq!(ids(&mut api).await, ["M2", "M1"]);
    let news = told(&mut api, "history.received").await;
    assert_eq!((&news[0]["messages"], &news[0]["left_out"]), (&json!(3), &json!(1)), "{news:?}");
    // A part that nobody can read is told too.
    api.whatsapp.tell("shop", LinkEvent::PastLost).await;
    assert_eq!(told(&mut api, "history.failed").await.len(), 1);
}

#[tokio::test]
async fn a_vote_that_comes_before_its_poll_counts_once_the_poll_is_here() {
    let mut api = Api::linked().await;
    let poll: wavepost::content::Content = serde_json::from_value(json!({
        "type": "poll", "question": "Lunch?", "options": ["Rice", "Noodles"], "choices": 1,
    }))
    .unwrap();
    let vote = |id: &str, target: &str, nonce: &[u8]| {
        let change = Change::Vote { target: target.into(), sealed: vec![1], nonce: nonce.into() };
        Inbound { chat: ANA.into(), sender: ANA.into(), ..received(id, words(""), Some(change)) }
    };
    let asked = |id: &str| Inbound { content: poll.clone(), ..past(id, ANA, 0) };
    api.whatsapp.deliver("shop", vote("V1", "P1", b"")).await.unwrap();
    api.whatsapp.deliver("shop", vote("V2", "P2", b"")).await.unwrap();
    assert!(told(&mut api, "message.poll_vote").await.is_empty());
    // One poll arrives as a message, the other one with the history.
    api.whatsapp.deliver("shop", asked("P1")).await.unwrap();
    api.whatsapp.tell("shop", LinkEvent::Past(Past { messages: vec![asked("P2")], ..Past::default() })).await;
    let news = told(&mut api, "message.poll_vote").await;
    assert_eq!(news.len(), 2, "{news:?}");
    for (one, target) in news.iter().zip(["P1", "P2"]) {
        assert_eq!((&one["poll_message_id"], &one["options"]), (&json!(target), &json!(["Noodles"])));
    }
    let left = "SELECT count(*) FROM late_votes";
    assert_eq!(api.core.store.read_now(|c| c.query_row(left, [], |r| r.get::<_, i64>(0))).unwrap(), 0);

    // A vote that does not open is told as one, and does not count.
    api.whatsapp.deliver("shop", vote("V3", "P1", b"another key")).await.unwrap();
    let news = told(&mut api, "message.poll_vote").await;
    let last = news.last().unwrap();
    assert_eq!((&last["poll_message_id"], &last["options"]), (&json!("P1"), &Value::Null), "{last}");
    assert!(last["reason"].is_string() && last["from"] == ANA);
}

#[tokio::test]
async fn reconnect_finishes_a_vote_interrupted_after_the_poll_reached_disk() {
    let mut api = Api::linked().await;
    let change = Change::Vote { target: "P1".into(), sealed: vec![1], nonce: vec![] };
    let vote = Inbound { change: Some(change), ..past("V1", ANA, 0) };
    api.whatsapp.deliver("shop", vote).await.unwrap();
    let fail = "CREATE TRIGGER stop_count BEFORE INSERT ON votes BEGIN SELECT raise(ABORT, 'interrupted'); END";
    api.core.store.write(move |c| c.execute_batch(fail)).await.unwrap();
    let content = serde_json::from_value(json!({
        "type": "poll", "question": "Lunch?", "options": ["Rice", "Noodles"], "choices": 1,
    }))
    .unwrap();
    let poll = Inbound { content, ..past("P1", ANA, 0) };
    assert!(api.whatsapp.deliver("shop", poll).await.is_err());
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER stop_count")).await.unwrap();
    assert_eq!(api.core.message("shop", "P1").await.unwrap().id, "P1");
    let pending = || {
        api.core.store.read_now(|c| c.query_row("SELECT count(*) FROM late_votes", [], |r| r.get::<_, i64>(0))).unwrap()
    };
    assert_eq!(pending(), 1);
    api.core.reconnect("shop").await.unwrap();
    crate::automation::until("the waiting vote is counted", async || pending() == 0).await;
    let news = told(&mut api, "message.poll_vote").await;
    assert_eq!(news.len(), 1);
    assert_eq!(news[0]["options"], json!(["Noodles"]));
}

#[tokio::test]
async fn a_vote_after_the_end_of_a_poll_does_not_count() {
    let mut api = Api::linked().await;
    let end = now() - 60;
    let ask = json!({ "question": "Lunch?", "options": ["Rice", "Noodles"], "ends_at": end, "hidden_voters": true });
    let mut poll = ask.clone();
    poll["type"] = "poll".into();
    let poll: wavepost::content::Content = serde_json::from_value(poll).unwrap();
    api.whatsapp.deliver("shop", Inbound { content: poll, ..past("P1", ANA, 0) }).await.unwrap();
    let vote = |id: &str, at: i64| {
        let change = Change::Vote { target: "P1".into(), sealed: vec![1], nonce: Vec::new() };
        Inbound { chat: ANA.into(), sender: ANA.into(), at, ..received(id, words(""), Some(change)) }
    };
    api.whatsapp.deliver("shop", vote("V1", end + 1)).await.unwrap();
    assert!(told(&mut api, "message.poll_vote").await.is_empty());
    api.whatsapp.deliver("shop", vote("V2", end)).await.unwrap();
    let news = told(&mut api, "message.poll_vote").await;
    assert_eq!((news.len(), &news[0]["options"]), (1, &json!(["Noodles"])));

    // One of our own goes out with both, and milliseconds are refused.
    let mut mine = ask;
    (mine["to"], mine["ends_at"]) = (ANA.into(), (now() + 3600).into());
    let sent = api.call("messages.send_poll", mine.clone()).await;
    let kept = api.call("messages.get", json!({ "id": sent["id"] })).await;
    assert_eq!((&kept["content"]["ends_at"], &kept["content"]["hidden_voters"]), (&mine["ends_at"], &json!(true)));
    mine["ends_at"] = ((now() + 3600) * 1000).into();
    let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/messages/poll", mine).await;
    assert!(status == 400 && answer.to_string().contains("not milliseconds"), "{status} {answer}");
}

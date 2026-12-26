//! What a phone hands over when a number is linked, and votes that come before their poll.

use serde_json::{Value, json};
use wigwag::core::now;
use wigwag::engine::{Change, Inbound, LinkEvent, Past, PastChat};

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
    let settings = json!({ "history_days": 2000 });
    let (status, answer) = api.ask("owner", "PATCH", "/v1/devices/shop/settings", settings).await;
    assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")));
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
    let poll: wigwag::content::Content = serde_json::from_value(json!({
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

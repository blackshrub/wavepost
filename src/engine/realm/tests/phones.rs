//! What the phones show, and what the gateway hears of them.

use super::*;

/// The phone of the other side and the own phone both have what the gateway sends, and the gateway has what is typed on them.
#[tokio::test(flavor = "multi_thread")]
async fn the_phones_and_the_gateway_have_the_same_messages() {
    let town = two().await;
    let id = town.send("ana", BUDI, "From the gateway").await;
    let (his, own) = tokio::join!(town.shows(BUDI, "From the gateway"), town.shows(ANA, "From the gateway"));
    assert_eq!((&his.id, &his.from, &own.id), (&id, &ANA.to_owned(), &id));
    assert!(town.realm.closed(BUDI).is_empty() && town.realm.closed(ANA).is_empty());
    let typed = town.realm.types(ANA, &format!("{BUDI}@{SERVER}"), &text("From my phone"));
    let (own, got) = tokio::join!(town.reads("ana", BUDI, "From my phone"), town.reads("budi", ANA, "From my phone"));
    assert_eq!((&own["from_me"], &own["id"], &got["from_me"]), (&json!(true), &json!(typed), &json!(false)));
    town.realm.types(BUDI, &format!("{ANA}@{SERVER}"), &text("Seen"));
    town.reads("ana", BUDI, "Seen").await;
}

/// One tick, two ticks, blue ticks: what the phone of the other side does is what the state of the message says.
#[tokio::test(flavor = "multi_thread")]
async fn the_ticks_follow_the_phone_of_the_other_side() {
    let town = Town::new().await;
    town.realm.person(ANA, "Ana");
    town.realm.person(BUDI, "Budi");
    town.link("ana", ANA).await;
    town.realm.power(BUDI, false);
    let id = town.send("ana", BUDI, "Are you there?").await;
    town.stands("ana", &id, "accepted").await;
    town.realm.power(BUDI, true);
    town.stands("ana", &id, "delivered").await;
    town.shows(BUDI, "Are you there?").await;
    town.realm.looks_at(BUDI, &id);
    town.stands("ana", &id, "read").await;
}

/// The sender gets the second tick from the gateway alone, while the phone is off, and only once per message.
#[tokio::test(flavor = "multi_thread")]
async fn the_gateway_confirms_what_it_has_stored() {
    let town = two().await;
    town.realm.power(BUDI, false);
    town.call("budi", "devices.stop", json!({})).await;
    let id = town.send("ana", BUDI, "Order 7").await;
    town.stands("ana", &id, "accepted").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let state = town.call("ana", "messages.get", json!({ "id": id })).await;
    assert_eq!(state["state"], "accepted", "nobody has it yet");
    let before = town.realm.sent(BUDI, "receipt").len();
    town.call("budi", "devices.start", json!({})).await;
    town.reads("budi", ANA, "Order 7").await;
    let confirmed = || -> Vec<Node> {
        town.realm.sent(BUDI, "receipt").split_off(before).into_iter().filter(|n| attr(n, "id") == id).collect()
    };
    for _ in 0..500 {
        if !confirmed().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(confirmed().len(), 1, "{:?}", confirmed());
}

/// What is read through the API is read on the own phone too, in a chat and in a group, and the writer hears of it.
#[tokio::test(flavor = "multi_thread")]
async fn what_the_api_reads_is_read_on_the_phone() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let group = made["id"].as_str().unwrap();
    for (chat, words) in [(BUDI, "In the chat"), (group, "In the group")] {
        let id = town.send("ana", chat, words).await;
        town.reads("budi", if chat == BUDI { ANA } else { chat }, words).await;
        assert!(!town.realm.read(BUDI).contains(&id));
        town.call("budi", "messages.read", json!({ "id": id })).await;
        for _ in 0..500 {
            if town.realm.read(BUDI).contains(&id) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(town.realm.read(BUDI).contains(&id), "{words}: still unread on the phone");
        let who = |a: &Value| a["read"] == 1;
        if chat == group {
            town.until("ana", "messages.receipts", json!({ "id": id }), who).await;
        } else {
            town.stands("ana", &id, "read").await;
        }
    }
}

/// A phone that lost its keys cannot open a message. It asks again, gets it once, and shows it.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_cannot_open_a_message_gets_it_again() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let group = made["id"].as_str().unwrap();
    // Until the other side has written once, every message can start the talk anew.
    town.realm.types(BUDI, &format!("{ANA}@{SERVER}"), &text("Hi"));
    town.reads("ana", BUDI, "Hi").await;
    for chat in [BUDI, group] {
        for words in ["one", "two"] {
            town.send("ana", chat, &format!("{words} {chat}")).await;
            town.shows(BUDI, &format!("{words} {chat}")).await;
        }
        town.realm.forgets(BUDI);
        let (words, before) = (format!("three {chat}"), town.realm.closed(BUDI).len());
        let id = town.send("ana", chat, &words).await;
        town.shows(BUDI, &words).await;
        assert!(town.realm.closed(BUDI).len() > before, "the phone had its keys still");
        town.send("ana", chat, &format!("four {chat}")).await;
        town.shows(BUDI, &format!("four {chat}")).await;
        assert_eq!(town.realm.shows(BUDI).iter().filter(|s| s.id == id).count(), 1);
    }
}

/// With groups left out of the store, members still get a message again when they could not open it.
#[tokio::test(flavor = "multi_thread")]
async fn groups_that_are_ignored_still_send_again() {
    let town = two().await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI] })).await;
    let group = made["id"].as_str().unwrap();
    town.call("ana", "devices.change_settings", json!({ "ignore_groups": true })).await;
    town.send("ana", group, "first").await;
    assert_eq!(town.shows(BUDI, "first").await.sealed, "skmsg");
    town.realm.forgets(BUDI);
    town.send("ana", group, "second").await;
    town.shows(BUDI, "second").await;
}

/// One phone asks for the same message a thousand times. It gets a handful of answers, and the number works on.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_never_stops_asking_is_answered_a_few_times() {
    let town = two().await;
    let id = town.send("ana", BUDI, "Hello").await;
    town.shows(BUDI, "Hello").await;
    let before = town.realm.sent(ANA, "message").len();
    town.realm.nags(BUDI, ANA, &id, 1000);
    tokio::time::sleep(Duration::from_secs(2)).await;
    let again = town.realm.sent(ANA, "message").len() - before;
    assert!(again <= 10, "sent {again} times more");
    town.send("ana", BUDI, "Still here").await;
    town.shows(BUDI, "Still here").await;
}

/// Files come out on the other side as they went in, byte by byte.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_is_the_same_on_the_other_side() {
    let town = two().await;
    let body: Vec<u8> = (0..200_000_u32).map(|n| (n * 31 % 251) as u8).collect();
    let file = json!({ "base64": BASE64_STANDARD.encode(&body), "name": "price list.pdf", "mime": "application/pdf" });
    town.call("ana", "messages.send", json!({ "type": "document", "to": BUDI, "file": file, "caption": "Prices" }))
        .await;
    let found = |a: &Value| a["messages"].as_array().is_some_and(|all| all.iter().any(|m| m["kind"] == "document"));
    let all = town.until("budi", "messages.list", json!({ "chat": ANA }), found).await;
    let got = all["messages"].as_array().unwrap().iter().find(|m| m["kind"] == "document").unwrap();
    let media = town.core.message_file("budi", got["id"].as_str().unwrap()).await.unwrap();
    assert_eq!(media.name.as_deref(), Some("price list.pdf"));
    let here = town.core.media.here(media.id.as_deref().unwrap()).await.unwrap().unwrap();
    assert!(std::fs::read(here).unwrap() == body, "another file came out");
}

/// A message is damaged on its way to the gateway, and the writer does not send it again. The own phone has it, and hands
/// it over: the words take the place of the closed message, under the same id.
#[tokio::test(flavor = "multi_thread")]
async fn what_the_gateway_cannot_open_comes_from_the_own_phone() {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    town.realm.damages_next(BUDI);
    let id = town.realm.types(CITRA, &format!("{BUDI}@{SERVER}"), &text("Can you read this?"));
    let got = town.reads("budi", CITRA, "Can you read this?").await;
    assert_eq!((&got["id"], &got["kind"]), (&json!(id), &json!("text")), "{got:#}");
    let all = town.call("budi", "messages.list", json!({ "chat": CITRA })).await;
    assert_eq!(all["messages"].as_array().unwrap().len(), 1, "{all:#}");
}

/// The phone says twice that it has read a message, as phones do after a bad connection. It is told once.
#[tokio::test(flavor = "multi_thread")]
async fn a_receipt_that_comes_twice_is_told_once() {
    let town = two().await;
    let id = town.send("ana", BUDI, "Read me").await;
    town.shows(BUDI, "Read me").await;
    let mut notices = town.core.subscribe();
    for _ in 0..3 {
        town.realm.looks_at(BUDI, &id);
    }
    town.stands("ana", &id, "read").await;
    // Something that comes later has arrived, so the repeats have too.
    town.send("budi", ANA, "Done").await;
    town.reads("ana", BUDI, "Done").await;
    let mut told = 0;
    while let Ok(notice) = notices.try_recv() {
        let about = notice.device_id == "ana" && notice.ids.contains(&id);
        told += usize::from(about && notice.data.to_string().contains("\"read\""));
    }
    assert_eq!(told, 1);
}

/// A new text, a reaction and a deletion reach the phone as what they are, and name the message they are about.
#[tokio::test(flavor = "multi_thread")]
async fn edits_reactions_and_deletions_reach_the_phone() {
    use wa::message::protocol_message::Type;
    let town = two().await;
    let id = town.send("ana", BUDI, "See https://example.com").await;
    town.reads("budi", ANA, "See https://example.com").await;
    town.call("budi", "messages.react", json!({ "id": id, "emoji": "👍" })).await;
    town.call("ana", "messages.edit", json!({ "id": id, "text": "See https://example.com/new" })).await;
    let new = town.reads("budi", ANA, "See https://example.com/new").await;
    assert_eq!(new["id"], json!(id));
    town.call("ana", "messages.revoke", json!({ "id": id })).await;
    town.until("budi", "messages.get", json!({ "id": id }), |m| m["deleted_at"].is_i64()).await;
    let shows = town.realm.shows(BUDI);
    let change = |kind: Type| {
        let all = shows.iter().filter_map(|s| s.message.protocol_message.as_option());
        all.into_iter().find(|p| p.r#type == Some(kind)).unwrap_or_else(|| panic!("no {kind:?}")).clone()
    };
    let about = |p: &wa::message::ProtocolMessage| p.key.as_option().and_then(|k| k.id.clone());
    let (edit, gone) = (change(Type::MESSAGE_EDIT), change(Type::REVOKE));
    assert_eq!((about(&edit), about(&gone)), (Some(id.clone()), Some(id.clone())));
    let text = edit.edited_message.as_option().unwrap().clone();
    let long = text.extended_text_message.as_option();
    assert!(long.is_none_or(|t| t.title.is_none() && t.jpeg_thumbnail.is_none()), "an edit adds no preview");
    let own = town.realm.shows(ANA);
    assert!(
        own.iter().any(|s| s.message.reaction_message.as_option().is_some_and(|r| r.text.as_deref() == Some("👍")))
    );
}

/// A status goes to the people it is for, by number or by hidden ID, and to nobody else. They can list it.
#[tokio::test(flavor = "multi_thread")]
async fn a_status_reaches_its_audience() {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    let hidden = town.call("ana", "contacts.check", json!({ "phones": [BUDI] })).await[0]["lid"].clone();
    for (audience, words) in [(json!([BUDI]), "Open today"), (json!([hidden]), "Open tomorrow")] {
        town.call("ana", "status.post_text", json!({ "text": words, "audience": audience })).await;
        let shown = town.shows(BUDI, words).await;
        assert_eq!((shown.chat.as_str(), shown.from.as_str()), ("status@broadcast", ANA));
        let there = |a: &Value| a.as_array().is_some_and(|all| all.iter().any(|m| m["text"] == words));
        town.until("budi", "status.list", json!({ "contact": ANA }), there).await;
    }
    town.shows(ANA, "Open tomorrow").await;
    assert!(town.realm.shows(CITRA).is_empty());
}

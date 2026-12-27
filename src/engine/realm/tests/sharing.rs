//! What the devices of one number share: pins, archived and muted chats, and what was cleared.

use super::*;

/// What one device changes, the other one has a moment later. The change travels encrypted through the server.
#[tokio::test(flavor = "multi_thread")]
async fn what_one_device_changes_the_other_one_follows() {
    let town = two().await;
    town.link("office", ANA).await;
    town.send("ana", BUDI, "Hello").await;
    town.reads("office", BUDI, "Hello").await;
    let chat = json!({ "chat": BUDI });
    for (on, off, field) in [
        ("chats.pin", "chats.unpin", "pinned"),
        ("chats.archive", "chats.unarchive", "archived"),
        ("chats.mute", "chats.unmute", "muted_until"),
    ] {
        let set = |a: &Value| a[field] == true || a[field].is_i64();
        town.call("ana", on, chat.clone()).await;
        town.until("office", "chats.get", chat.clone(), set).await;
        town.call("office", off, chat.clone()).await;
        town.until("ana", "chats.get", chat.clone(), |a| !set(a)).await;
    }
    town.call("office", "chats.clear", chat.clone()).await;
    let empty = |a: &Value| a["messages"].as_array().is_some_and(Vec::is_empty);
    town.until("ana", "messages.list", chat.clone(), empty).await;
}

/// WhatsApp says no. The answer says so, and nothing here claims the change.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_change_is_told_and_not_kept() {
    let town = two().await;
    town.send("ana", BUDI, "Hello").await;
    town.reads("budi", ANA, "Hello").await;
    let chat = json!({ "chat": BUDI });
    town.realm.refuses_changes(ANA, true);
    let refused = town.ask("ana", "chats.archive", chat.clone()).await;
    assert!(refused.is_err(), "{refused:?}");
    let seen = town.call("ana", "chats.get", chat.clone()).await;
    assert_eq!(seen["archived"], false, "{seen:#}");
    town.realm.refuses_changes(ANA, false);
    town.call("ana", "chats.archive", chat.clone()).await;
    town.until("ana", "chats.get", chat, |a| a["archived"] == true).await;
}

/// Unread, read and gone: the other device follows, also when the chat is named by its hidden id.
#[tokio::test(flavor = "multi_thread")]
async fn a_chat_is_marked_and_deleted_on_every_device() {
    let town = two().await;
    town.link("office", ANA).await;
    let hidden = town.call("ana", "contacts.check", json!({ "phones": [BUDI] })).await[0]["lid"].clone();
    for chat in [json!({ "chat": BUDI }), json!({ "chat": hidden })] {
        town.send("budi", ANA, "Are you there?").await;
        tokio::join!(town.reads("ana", BUDI, "Are you there?"), town.reads("office", BUDI, "Are you there?"));
        for (what, unread) in [("chats.read", false), ("chats.unread", true), ("chats.read", false)] {
            town.call("ana", what, chat.clone()).await;
            for device in ["ana", "office"] {
                town.until(device, "chats.get", chat.clone(), |a| (a["unread"] != 0) == unread).await;
            }
        }
        town.call("ana", "chats.delete", chat.clone()).await;
        for device in ["ana", "office"] {
            let gone = |a: &Value| {
                a["chats"].as_array().is_some_and(|all| all.iter().all(|c| c["id"] != format!("{BUDI}@{SERVER}")))
            };
            town.until(device, "chats.list", json!({}), gone).await;
        }
    }
}

/// A label, its name, and who carries it. A second device reads it from what the first one sent, as a phone would.
#[tokio::test(flavor = "multi_thread")]
async fn a_label_set_here_stands_on_every_device() {
    let town = two().await;
    town.link("office", ANA).await;
    town.send("ana", BUDI, "Hello").await;
    town.reads("office", BUDI, "Hello").await;
    town.call("ana", "labels.save", json!({ "label": "7", "name": "Pays on Friday", "color": 3 })).await;
    let of = |a: &Value| a.as_array().into_iter().flatten().find(|l| l["id"] == "7").cloned().unwrap_or_default();
    let carries = |a: &Value| of(a)["chats"].to_string().contains(BUDI);
    let named = |a: &Value| of(a)["name"] == "Pays on Friday" && of(a)["color"] == 3;
    town.until("office", "labels.list", json!({}), named).await;
    town.call("ana", "labels.add", json!({ "label": "7", "chat": BUDI })).await;
    town.until("office", "labels.list", json!({}), carries).await;
    town.call("office", "labels.take", json!({ "label": "7", "chat": BUDI })).await;
    town.until("ana", "labels.list", json!({}), |a| !carries(a)).await;
    town.call("office", "labels.delete", json!({ "label": "7" })).await;
    town.until("ana", "labels.list", json!({}), |a| of(a).is_null()).await;
}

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

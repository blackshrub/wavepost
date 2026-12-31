//! Lists and numbers about what was written, and who did what.

use std::time::Duration;

use serde_json::{Value, json};
use wavepost::core::now;
use wavepost::engine::{Inbound, LinkEvent};

use crate::common::Api;
use crate::content::{received, words};

const ANA: &str = "6281200000001@s.whatsapp.net";
const BUDI: &str = "6281200000002@s.whatsapp.net";
const TEAM: &str = "120363000000000001@g.us";

fn ids(found: &Value) -> Vec<&str> {
    found["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect()
}

async fn some(api: &Api) {
    let team = |id: &str, who: &str, text: &str| Inbound {
        chat: TEAM.into(),
        sender: who.into(),
        ..received(id, words(text), None)
    };
    let all = [
        team("T1", ANA, "The list is at https://example.com/list"),
        team("T2", BUDI, "Thank you"),
        team("T3", ANA, "See www.example.com too"),
        Inbound { chat: ANA.into(), sender: ANA.into(), ..received("A1", words("Is the list ready?"), None) },
    ];
    for one in all {
        api.whatsapp.deliver("shop", one).await.unwrap();
    }
}

#[tokio::test]
async fn messages_are_found_by_writer_kind_link_and_star() {
    let mut api = Api::linked().await;
    some(&api).await;
    let list = async |api: &mut Api, which: Value| api.call("messages.list", which).await;
    assert_eq!(ids(&list(&mut api, json!({ "chat": TEAM, "sender": ANA })).await), ["T3", "T1"]);
    assert_eq!(ids(&list(&mut api, json!({ "with_links": true })).await), ["T3", "T1"]);
    assert_eq!(ids(&list(&mut api, json!({ "with_links": true, "query": "list" })).await), ["T1"]);
    assert_eq!(ids(&list(&mut api, json!({ "query": "list" })).await), ["A1", "T1"]);
    assert_eq!(ids(&list(&mut api, json!({ "kinds": "image,poll" })).await), [""; 0]);
    assert_eq!(ids(&list(&mut api, json!({ "kinds": "text", "count": true, "limit": 2 })).await).len(), 2);

    // Starred here, on the phone, and long ago: WhatsApp tells the last one without any news in it.
    api.call("messages.star", json!({ "id": "T2" })).await;
    let star = |id: &str, on, news| LinkEvent::Starred { chat: TEAM.into(), id: id.into(), on, news };
    api.whatsapp.tell("shop", star("T1", true, true)).await;
    api.whatsapp.tell("shop", star("A1", true, false)).await;
    assert_eq!(ids(&list(&mut api, json!({ "starred": true })).await), ["A1", "T2", "T1"]);
    api.call("messages.unstar", json!({ "id": "T2" })).await;
    api.whatsapp.tell("shop", star("T1", false, true)).await;
    assert_eq!(ids(&list(&mut api, json!({ "starred": true })).await), ["A1"]);
    let told = crate::people::told(&mut api, "message.starred").await;
    assert_eq!(
        told.iter().map(|d| (&d["id"], &d["starred"])).collect::<Vec<_>>(),
        [(&json!("T1"), &json!(true)), (&json!("T1"), &json!(false))]
    );
}

#[tokio::test]
async fn messages_of_all_devices_come_as_one_list() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "office" })).await;
    some(&api).await;
    let pair = json!({ "phone": "6281234567891" });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/office/pair-code", pair.clone()).await.0 / 100, 2, "{pair}");
    for _ in 0..500 {
        if api.ask("owner", "GET", "/v1/devices/office", Value::Null).await.1["state"] == "logged_in" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    api.whatsapp.deliver("office", received("O1", words("The list of the office"), None)).await.unwrap();
    let all = api.call("messages.everywhere", json!({ "limit": 3 })).await;
    assert_eq!(ids(&all), ["O1", "A1", "T3"]);
    let more = api.call("messages.everywhere", json!({ "limit": 3, "before": all["next_before"] })).await;
    assert_eq!((ids(&more), &more["next_before"]), (vec!["T2", "T1"], &Value::Null));
    let found = api.call("messages.everywhere", json!({ "query": "list", "count": true })).await;
    assert_eq!((ids(&found), &found["total"]), (vec!["O1", "A1", "T1"], &json!(3)));
    assert_eq!(found["messages"][0]["device_id"], "office");

    // A key for one device finds nothing of the others.
    let key = json!({ "name": "office", "permissions": ["read"], "devices": ["office"] });
    let key = api.call("keys.create", key).await["secret"].as_str().unwrap().to_owned();
    let (_, found) = api.ask(&key, "GET", "/v1/messages?query=list", Value::Null).await;
    assert_eq!(ids(&found), ["O1"]);
    let (_, counted) = api.ask(&key, "GET", "/v1/server/stats", Value::Null).await;
    assert_eq!(counted["received"], 1);
}

#[tokio::test]
async fn messages_are_counted_by_day_kind_and_writer() {
    let mut api = Api::linked().await;
    some(&api).await;
    api.call("messages.send_text", json!({ "to": ANA, "text": "Yes", "wait_seconds": 5 })).await;
    api.call("contacts.save", json!({ "contact": ANA, "name": "Ana of the bakery" })).await;
    let all = api.call("devices.stats", json!({ "days": 7, "time_zone": "Asia/Jakarta" })).await;
    assert_eq!(
        (&all["sent"], &all["received"], &all["failed"], &all["chats"]),
        (&json!(1), &json!(4), &json!(0), &json!(2))
    );
    assert_eq!(all["kinds"], json!({ "text": 5 }));
    let days = all["times"].as_array().unwrap();
    assert_eq!((days.len(), &days[6]["received"], &days[0]["received"]), (7, &json!(4), &json!(0)));
    // Jakarta is seven hours ahead of UTC all year.
    assert!(days.iter().all(|d| (d["at"].as_i64().unwrap() + 7 * 3600) % 86_400 == 0), "{all}");
    assert_eq!(all["hours"].as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).sum::<i64>(), 5);
    let busiest = |all: &Value| all["busiest"].as_array().unwrap().iter().map(|b| b["id"].clone()).collect::<Vec<_>>();
    assert_eq!(busiest(&all), [TEAM, ANA]);
    assert_eq!(all["busiest"][1]["name"], "Ana of the bakery");

    let team = api.call("devices.stats", json!({ "days": 1, "each": "hour", "chat": TEAM })).await;
    let writers = team["writers"].as_array().unwrap();
    assert_eq!((&writers[0]["id"], &writers[0]["messages"], &writers[1]["id"]), (&json!(ANA), &json!(2), &json!(BUDI)));
    assert_eq!((&team["received"], &team["sent"]), (&json!(3), &json!(0)));
    assert_eq!(api.call("server.stats", json!({})).await["times"].as_array().unwrap().len(), 30);

    for wrong in ["days=0", "days=367", "days=32&each=hour", "time_zone=Mars/Base"] {
        let (status, answer) = api.ask("owner", "GET", &format!("/v1/server/stats?{wrong}"), Value::Null).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")), "{wrong}");
    }
}

#[tokio::test]
async fn the_log_says_which_key_did_what() {
    let mut api = Api::linked().await;
    let started = now();
    let made = api.call("keys.create", json!({ "name": "Till", "permissions": ["read", "send"] })).await;
    let key = made["secret"].as_str().unwrap().to_owned();
    let text = json!({ "to": ANA, "text": "Your order is ready" });
    let (_, sent) = api.ask(&key, "POST", "/v1/devices/shop/messages/text", text).await;
    let (status, _) = api.ask(&key, "DELETE", "/v1/devices/shop", Value::Null).await;
    assert_eq!(status, 403);
    api.ask(&key, "GET", "/v1/devices/shop/messages", Value::Null).await;

    let log = api.call("server.audit", json!({ "key": made["id"], "since": started })).await;
    let entries = log["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2, "reading leaves no entry: {log}");
    let told = |e: &Value| (e["who"].clone(), e["operation"].clone(), e["device"].clone(), e["error"].clone());
    assert_eq!(told(&entries[0]), (json!("Till"), json!("devices.delete"), json!("shop"), json!("MISSING_PERMISSION")));
    assert_eq!(told(&entries[1]), (json!("Till"), json!("messages.send_text"), json!("shop"), Value::Null));
    assert_eq!(entries[1]["about"], sent["id"]);
    assert!(!log.to_string().contains("order is ready"), "what was written stands in the messages alone");

    // The page of the server reads all the time, and that would bury what somebody did.
    api.call("server.metrics", json!({})).await;
    api.call("proxies.list", json!({})).await;
    let mine = api.call("server.audit", json!({ "key": "owner" })).await;
    let names: Vec<_> = mine["entries"].as_array().unwrap().iter().map(|e| e["operation"].as_str().unwrap()).collect();
    assert!(
        names.contains(&"keys.create")
            && !names.iter().any(|n| ["server.metrics", "proxies.list", "server.audit"].contains(n)),
        "{names:?}"
    );
    let failed = api.call("server.audit", json!({ "failed": true })).await;
    assert_eq!(failed["entries"].as_array().unwrap().len(), 1);
    let keys = api.call("server.audit", json!({ "operation": "keys", "key": "owner" })).await;
    assert_eq!(keys["entries"][0]["operation"], "keys.create");
    assert_eq!(api.ask(&key, "GET", "/v1/server/audit", Value::Null).await.0, 403);
    let first = api.call("server.audit", json!({ "limit": 1, "key": made["id"] })).await;
    let more = json!({ "limit": 1, "key": made["id"], "before": first["next_before"] });
    let next = api.call("server.audit", more).await;
    assert_ne!(first["entries"], next["entries"]);
}

#[tokio::test]
async fn the_log_retries_a_failed_write_before_later_entries() {
    let mut api = Api::linked().await;
    api.core.write_audit().await.unwrap();
    api.core
        .store
        .write(|c| {
            c.execute_batch(
                "CREATE TRIGGER no_log BEFORE INSERT ON audit BEGIN SELECT RAISE(ABORT, 'temporary error'); END;",
            )
        })
        .await
        .unwrap();
    let first = api.call("keys.create", json!({ "name": "One", "permissions": ["read"] })).await;
    assert!(api.core.write_audit().await.is_err());
    api.core.store.write(|c| c.execute_batch("DROP TRIGGER no_log")).await.unwrap();
    let second = api.call("keys.create", json!({ "name": "Two", "permissions": ["read"] })).await;
    let log = api.call("server.audit", json!({ "operation": "keys.create" })).await;
    let entries = log["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["about"], second["id"]);
    assert_eq!(entries[1]["about"], first["id"]);
}

#[tokio::test]
async fn the_log_has_lines_that_are_still_being_written() {
    let mut api = Api::linked().await;
    api.call("keys.create", json!({ "name": "Till", "permissions": ["read"] })).await;
    let core = api.core.clone();
    // The database is busy while the lines are on their way to it.
    let busy = tokio::spawn(async move {
        let wait = core.store.write(|_| {
            std::thread::sleep(Duration::from_millis(300));
            Ok(())
        });
        let (waited, written) = tokio::join!(wait, core.write_audit());
        waited.unwrap();
        written.unwrap();
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let log = api.call("server.audit", json!({ "operation": "keys" })).await;
    assert_eq!(log["entries"][0]["operation"], "keys.create", "{log}");
    busy.await.unwrap();
}

#[tokio::test]
async fn a_key_gets_other_settings_and_keeps_its_secret() {
    let mut api = Api::linked().await;
    let made = api.call("keys.create", json!({ "name": "Till", "permissions": ["read"] })).await;
    let (id, key) = (made["id"].clone(), made["secret"].as_str().unwrap().to_owned());
    let text = json!({ "to": ANA, "text": "Hello" });
    assert_eq!(api.ask(&key, "POST", "/v1/devices/shop/messages/text", text.clone()).await.0, 403);
    let change =
        json!({ "id": id, "name": "Shop", "permissions": ["read", "send"], "limits": { "messages_per_day": 1 } });
    let changed = api.call("keys.change", change).await;
    assert_eq!((&changed["name"], &changed["limits"]["messages_per_day"]), (&json!("Shop"), &json!(1)));
    assert_eq!(api.ask(&key, "POST", "/v1/devices/shop/messages/text", text.clone()).await.0, 202);
    assert_ne!(api.ask(&key, "POST", "/v1/devices/shop/messages/text", text.clone()).await.0, 202, "one a day");
    let free = api.call("keys.change", json!({ "id": id, "limits": {}, "expires_at": now() + 60 })).await;
    assert_eq!((&free["limits"], free["expires_at"].is_i64()), (&Value::Null, true));
    assert_eq!(api.call("keys.change", json!({ "id": id, "expires_at": 0 })).await["expires_at"], Value::Null);
    assert_eq!(api.call("keys.list", json!({})).await[0]["name"], "Shop");

    // Only from one network. This test does not say where it asks from, so it is refused with the reason.
    api.call("keys.change", json!({ "id": id, "addresses": ["10.0.0.0/8", "2001:db8::1"] })).await;
    let (status, refused) = api.ask(&key, "GET", "/v1/devices", Value::Null).await;
    assert_eq!((status, &refused["error"]["code"]), (403, &json!("ADDRESS_NOT_ALLOWED")));
    api.call("keys.change", json!({ "id": id, "addresses": [] })).await;
    assert_eq!(api.ask(&key, "GET", "/v1/devices", Value::Null).await.0, 200);

    let wrong = [
        json!({ "addresses": ["10.0.0.0/33"] }),
        json!({ "permissions": [] }),
        json!({ "permissions": ["admin"], "limits": { "approval": true } }),
    ];
    for change in wrong {
        let (status, _) = api.ask("owner", "PATCH", &format!("/v1/keys/{}", id.as_str().unwrap()), change).await;
        assert_eq!(status, 400);
    }
    assert_eq!(api.ask("owner", "PATCH", "/v1/keys/key_none", json!({ "name": "x" })).await.0, 404);
}

#[tokio::test]
async fn a_key_for_files_opens_files_and_nothing_else() {
    let mut api = Api::linked().await;
    let file = api.call("media.upload", json!({ "file": { "base64": crate::ops::PNG } })).await["id"].clone();
    let made = api.call("keys.create", json!({ "name": "Page", "permissions": ["files"] })).await;
    let key = made["secret"].as_str().unwrap();
    let at = format!("{}/v1/media/{}", api.base, file.as_str().unwrap());
    assert_eq!(api.http.get(at).bearer_auth(key).send().await.unwrap().status(), 200);
    for path in ["/v1/devices", "/v1/devices/shop/messages", "/v1/messages", "/v1/server/stats"] {
        assert_eq!(api.ask(key, "GET", path, Value::Null).await.0, 403, "{path}");
    }
}

#[tokio::test]
async fn a_group_says_who_writes_and_who_is_silent() {
    let mut api = Api::linked().await;
    let group = json!({ "name": "Team", "participants": [ANA, BUDI] });
    let group = api.call("groups.create", group).await["id"].as_str().unwrap().to_owned();
    let from = |id: &str, who: &str| Inbound {
        chat: group.clone(),
        sender: who.into(),
        ..received(id, words("Good morning"), None)
    };
    for one in [from("G1", ANA), from("G2", ANA), from("G3", "6281200000009@s.whatsapp.net")] {
        api.whatsapp.deliver("shop", one).await.unwrap();
    }
    api.call("contacts.save", json!({ "contact": ANA, "name": "Ana of the bakery" })).await;
    let stats = api.call("groups.stats", json!({ "group": group, "days": 7 })).await;
    let members = stats["members"].as_array().unwrap();
    assert_eq!((&members[0]["id"], &members[0]["messages"]), (&json!(ANA), &json!(2)), "{stats}");
    assert_eq!(members[0]["name"], "Ana of the bakery");
    assert!(members[0]["last_at"].as_i64().unwrap() >= now() - 60);
    let budi = members.iter().find(|m| m["id"] == BUDI).unwrap();
    assert_eq!((&budi["messages"], &budi["last_at"]), (&json!(0), &Value::Null));
    assert_eq!((&stats["from_former"], &stats["silent"]), (&json!(1), &json!(members.len() - 1)));
    let path = format!("/v1/devices/shop/groups/{group}/stats?days=0");
    assert_eq!(api.ask("owner", "GET", &path, Value::Null).await.0, 400);
}

#[tokio::test]
async fn all_chats_are_changed_in_one_call() {
    let mut api = Api::linked().await;
    some(&api).await;
    let to = |id: &str| Inbound { chat: BUDI.into(), sender: BUDI.into(), ..received(id, words("Hello"), None) };
    api.whatsapp.deliver("shop", to("B1")).await.unwrap();
    let chats = async |api: &mut Api, which: Value| {
        let all = api.call("chats.list", which).await;
        all["chats"].as_array().unwrap_or_else(|| panic!("{all}")).len()
    };
    assert_eq!(chats(&mut api, json!({})).await, 3);
    let done = api.call("chats.change_all", json!({ "change": "archive", "kind": "person" })).await;
    assert_eq!((&done["changed"], &done["failed"], &done["next"]), (&json!(2), &json!([]), &Value::Null));
    assert_eq!(chats(&mut api, json!({ "archived": true })).await, 2);
    // Those in the archive are left out, so a second call has only the group.
    assert_eq!(api.call("chats.change_all", json!({ "change": "archive" })).await["changed"], 1);
    let old = json!({ "change": "delete", "before": now() - 3600 });
    assert_eq!(api.call("chats.change_all", old).await["changed"], 0);
    assert_eq!(api.call("chats.change_all", json!({ "change": "clear", "after": ANA })).await["changed"], 1);
    assert_eq!(api.call("chats.change_all", json!({ "change": "delete" })).await["changed"], 3);
    assert_eq!(chats(&mut api, json!({})).await, 0);
    let wrong = json!({ "change": "delete", "kind": "channel" });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/shop/chats/all", wrong).await.0, 400);
}

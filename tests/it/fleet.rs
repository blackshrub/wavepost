//! Many numbers at once: tags, keys for a part of them, shared proxies, and numbers nobody uses.

use std::time::Duration;

use serde_json::{Value, json};
use wavepost::core::now;
use wavepost::engine::LinkEvent;

use crate::common::Api;
use crate::content::{received, words};

fn names(devices: &Value) -> Vec<&str> {
    devices.as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap()).collect()
}

async fn settings(api: &mut Api, change: Value) -> Value {
    api.call("devices.change_settings", change).await
}

#[tokio::test]
async fn devices_are_found_by_their_tags() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "office" })).await;
    let set = settings(&mut api, json!({ "tags": [" north ", "test", "north", ""] })).await;
    assert_eq!(set["tags"], json!(["north", "test"]));
    let other = json!({ "tags": ["north"] });
    assert_eq!(api.ask("owner", "PATCH", "/v1/devices/office/settings", other).await.0, 200);
    let tags = api.call("devices.tags", json!({})).await;
    assert_eq!(
        tags,
        json!([{ "tag": "north", "devices": ["office", "shop"] }, { "tag": "test", "devices": ["shop"] }])
    );
    assert_eq!(names(&api.call("devices.list", json!({ "tag": "test" })).await), ["shop"]);
    assert_eq!(names(&api.call("devices.list", json!({ "tag": "south" })).await), [""; 0]);
    let long = json!({ "tags": ["x".repeat(51)] });
    assert_eq!(api.ask("owner", "PATCH", "/v1/devices/office/settings", long).await.0, 400);
}

#[tokio::test]
async fn a_key_can_be_for_every_device_whose_id_begins_so() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "office" })).await;
    let new = json!({ "name": "Shops", "permissions": ["read", "send"], "devices": ["shop*"] });
    let key = api.call("keys.create", new).await["secret"].as_str().unwrap().to_owned();
    api.whatsapp.deliver("shop", received("M1", words("Hello"), None)).await.unwrap();
    assert_eq!(names(&api.ask(&key, "GET", "/v1/devices", Value::Null).await.1), ["shop"]);
    // One that is added later belongs to it as well, and the others stay out of reach.
    api.call("devices.create", json!({ "id": "shop-2" })).await;
    assert_eq!(names(&api.ask(&key, "GET", "/v1/devices", Value::Null).await.1), ["shop", "shop-2"]);
    assert_eq!(api.ask(&key, "GET", "/v1/devices/shop/chats", Value::Null).await.0, 200);
    let (status, no) = api.ask(&key, "GET", "/v1/devices/office/chats", Value::Null).await;
    assert_eq!(status, 403, "{no}");
    let all = api.ask(&key, "GET", "/v1/messages", Value::Null).await.1;
    assert_eq!(all["messages"].as_array().unwrap().len(), 1, "{all}");
}

#[tokio::test]
async fn numbers_nobody_uses_are_listed_before_they_are_deleted() {
    let mut api = Api::linked().await;
    for id in ["old", "older"] {
        api.call("devices.create", json!({ "id": id })).await;
    }
    let past = now() - 40 * 86_400;
    let age =
        move |c: &rusqlite::Connection| c.execute("UPDATE devices SET created_at = ?1 WHERE id <> 'shop'", [past]);
    api.core.store.write(move |c| age(c)).await.unwrap();
    let found = api.call("devices.purge", json!({ "unused_days": 30 })).await;
    assert_eq!((&found["dry_run"], names(&found["devices"])), (&json!(true), vec!["old", "older"]), "{found}");
    assert_eq!(found["devices"][0]["last_used_at"], past);
    assert_eq!(api.call("devices.list", json!({})).await.as_array().unwrap().len(), 3);
    assert!(names(&api.call("devices.purge", json!({ "unused_days": 50 })).await["devices"]).is_empty());
    api.call("devices.purge", json!({ "unused_days": 30, "dry_run": false })).await;
    assert_eq!(names(&api.call("devices.list", json!({})).await), ["shop"]);
}

#[tokio::test]
async fn a_device_can_be_deleted_without_a_word_to_whatsapp() {
    let mut api = Api::linked().await;
    let gone = api.call("devices.delete", json!({ "keep_link": true })).await;
    assert_eq!((&gone["ok"], &gone["still_on_phone"]), (&json!(true), &json!(true)));
    assert!(names(&api.call("devices.list", json!({})).await).is_empty());
}

#[tokio::test]
async fn the_proxy_list_and_connection_follow_the_committed_change_when_the_caller_leaves() {
    let api = Api::linked().await;
    let opened = api.whatsapp.opened.lock()["shop"];
    let mut request = Box::pin(api.core.keep_proxy(None, "http://10.0.0.1:3128", None));
    assert!(futures_util::poll!(&mut request).is_pending());
    drop(request);
    crate::automation::until("the number took the saved route", async || {
        api.whatsapp.opened.lock()["shop"] > opened && api.core.is_online("shop")
    })
    .await;
    let list = api.core.proxy_list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].devices, ["shop"]);
    assert_eq!(api.whatsapp.routes.lock()["shop"], list[0].address);

    let id = &list[0].id;
    let (a, b) = tokio::join!(
        api.core.keep_proxy(Some(id), "http://10.0.0.2:3128", None),
        api.core.keep_proxy(Some(id), "http://10.0.0.3:3128", None)
    );
    let chosen = match (a, b) {
        (Ok(saved), Err(old)) | (Err(old), Ok(saved)) if old.status == 404 => saved,
        _ => panic!("only one edit can replace the original address"),
    };
    let list = api.core.proxy_list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, chosen.id);
    crate::automation::until("the connection follows the last edit", async || {
        api.whatsapp.routes.lock()["shop"] == chosen.address && api.core.is_online("shop")
    })
    .await;
    let saved: String =
        api.core.store.read_now(|c| c.query_row("SELECT group_concat(id) FROM proxies", [], |r| r.get(0))).unwrap();
    assert_eq!(saved, chosen.id);
}

#[tokio::test]
async fn freeing_a_limited_proxy_also_moves_the_other_number_that_can_use_it() {
    use wavepost::engine::Proxy;
    let mut api = Api::linked().await;
    let choices = ["http://10.0.0.1:3128", "http://10.0.0.2:3128"].map(|s| Proxy::parse(s).unwrap());
    let preferred = |id: &str| Proxy::of(&choices, id).unwrap().shown();
    let first = preferred("shop");
    let other = (1..100).map(|n| format!("office{n}")).find(|id| preferred(id) == first).unwrap();
    for proxy in &choices {
        api.core.keep_proxy(None, proxy.whole(), Some(1)).await.unwrap();
    }
    api.call("devices.create", json!({ "id": other })).await;
    api.core.login(&other).await.unwrap();
    crate::automation::until("both numbers online", async || {
        api.core.is_online(&other) && api.core.is_online("shop") && api.whatsapp.routes.lock()["shop"] == first
    })
    .await;
    assert_ne!(api.whatsapp.routes.lock()[&other], first);
    api.call("devices.set_proxy", json!({ "proxy": "direct" })).await;
    crate::automation::until("the second number uses the free place", async || {
        api.whatsapp.routes.lock()[&other] == first && api.core.is_online(&other)
    })
    .await;
}

#[tokio::test]
async fn proxies_are_shared_through_the_api() {
    let mut api = Api::linked().await;
    let added = api.call("proxies.add", json!({ "address": "socks5://me:pass@10.0.0.1:1080" })).await;
    assert_eq!(added["address"], "socks5://***@10.0.0.1:1080");
    assert_eq!((&added["devices"], &added["from_environment"]), (&json!(["shop"]), &json!(false)));
    let used = api.call("devices.proxy", json!({})).await;
    assert_eq!((&used["proxy"], &used["in_use"]), (&Value::Null, &added["address"]));
    let again = json!({ "address": "socks5://me:pass@10.0.0.1:1080" });
    assert_eq!(api.ask("owner", "POST", "/v1/proxies", again).await.0, 409);

    let tried = api.call("proxies.test", json!({ "proxy": added["id"] })).await;
    assert_eq!((&tried["reachable"], &tried["exit"]["country"]), (&json!(true), &json!("ID")), "{tried}");
    let moved = json!({ "proxy": added["id"], "address": "http://10.0.0.2:3128" });
    let changed = api.call("proxies.change", moved).await;
    assert_eq!(api.call("devices.proxy", json!({})).await["in_use"], changed["address"]);

    // A device that wants none of them, and then the list is empty again.
    let own = api.call("devices.set_proxy", json!({ "proxy": "direct" })).await;
    assert_eq!((&own["proxy"], &own["in_use"], &own["direct"]), (&Value::Null, &Value::Null, &json!(true)));
    assert_eq!(api.call("proxies.list", json!({})).await[0]["devices"], json!([]));
    api.call("devices.set_proxy", json!({ "proxy": null })).await;
    assert_eq!(api.call("proxies.list", json!({})).await[0]["devices"], json!(["shop"]));
    api.call("proxies.remove", json!({ "proxy": changed["id"] })).await;
    assert_eq!(api.call("proxies.list", json!({})).await, json!([]));
    assert_eq!(api.call("devices.proxy", json!({})).await["in_use"], Value::Null);
}

#[tokio::test]
async fn a_device_that_may_not_try_again_stays_stopped() {
    let mut api = Api::linked().await;
    settings(&mut api, json!({ "reconnect_tries": 0 })).await;
    api.whatsapp.tell("shop", LinkEvent::Offline { reason: "lost".into() }).await;
    for _ in 0..200 {
        if api.call("devices.get", json!({})).await["state"] == "stopped" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(api.call("devices.get", json!({})).await["state"], "stopped");
    let told = crate::people::told(&mut api, "device.disconnected").await;
    assert_eq!(told[0]["auto_reconnect"], false, "{told:?}");
    let log = api.call("devices.log", json!({})).await;
    assert!(log.is_array(), "{log}");
}

#[tokio::test]
async fn a_chat_keeps_only_its_newest_messages() {
    let mut api = Api::linked().await;
    for n in 1..=5 {
        api.whatsapp.deliver("shop", received(&format!("M{n}"), words("Hello"), None)).await.unwrap();
    }
    settings(&mut api, json!({ "keep_per_chat": 2 })).await;
    assert_eq!(api.core.sweep(now()).await.unwrap().messages, 3);
    let left = api.call("messages.list", json!({})).await;
    let left: Vec<_> = left["messages"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(left, ["M5", "M4"]);
    assert_eq!(api.ask("owner", "PATCH", "/v1/devices/shop/settings", json!({ "keep_per_chat": 0 })).await.0, 400);
}

pub async fn every_operation(api: &mut Api) {
    assert_eq!(api.call("devices.tags", json!({})).await, json!([]));
    assert_eq!(api.call("devices.purge", json!({ "unused_days": 1 })).await["devices"], json!([]));
    api.call("devices.new_chats", json!({})).await;
    let ask = json!({ "password": "correct horse battery", "with_files": false });
    let (_, sealed) = api.file("devices.export", "/export", ask).await;
    let file = api.call("media.upload", json!({ "file": { "base64": base64(&sealed) } })).await;
    let back = json!({ "file": file["id"], "password": "correct horse battery", "id": "copy" });
    assert_eq!(api.ask("owner", "POST", "/v1/devices/import", back).await.0, 409, "the number is here");
    api.called.insert("devices.import".into());
    api.call("devices.log", json!({})).await;
    let added = api.call("proxies.add", json!({ "address": "http://10.0.0.1:3128" })).await;
    let changed = json!({ "proxy": added["id"], "address": "http://10.0.0.2:3128" });
    let changed = api.call("proxies.change", changed).await;
    assert_eq!(api.call("proxies.list", json!({})).await, json!([changed]));
    api.call("proxies.test", json!({ "proxy": changed["id"] })).await;
    api.call("proxies.remove", json!({ "proxy": changed["id"] })).await;
}

#[tokio::test]
async fn one_number_moves_to_another_gateway_in_one_file() {
    let mut old = Api::linked().await;
    old.whatsapp.deliver("shop", received("M1", words("Is it open?"), None)).await.unwrap();
    let picture = json!({ "to": "6281234567890", "file": { "base64": crate::ops::PNG }, "wait_seconds": 5 });
    let picture = old.call("messages.send_image", picture).await;
    settings(&mut old, json!({ "tags": ["north"] })).await;
    old.call("rules.create", json!({ "name": "All", "reply": { "type": "text", "text": "Until nine" } })).await;
    old.call("devices.set_webhook", json!({ "url": "http://127.0.0.1:9/hook" })).await;

    let short = json!({ "password": "too short" });
    assert_eq!(old.ask("owner", "POST", "/v1/devices/shop/export", short).await.0, 400);
    old.call("devices.stop", json!({})).await;
    let (name, bytes) = old.file("devices.export", "/export", json!({ "password": "correct horse battery" })).await;
    assert!(name.contains("shop.tar.gz.age"), "{name}");
    assert!(bytes.starts_with(b"age-encryption.org/v1"));

    let mut new = Api::start().await;
    let upload = json!({ "file": { "base64": base64(&bytes) } });
    let there = new.call("media.upload", upload).await["id"].clone();
    let wrong = json!({ "file": there, "password": "another password" });
    let (status, no) = new.ask("owner", "POST", "/v1/devices/import", wrong).await;
    assert_eq!((status, &no["error"]["code"]), (400, &json!("NOT_A_NUMBER_FILE")), "{no}");
    let ask = json!({ "file": there, "password": "correct horse battery", "id": "shop-2", "start": true });
    let moved = new.call("devices.import", ask.clone()).await;
    assert_eq!(
        (&moved["id"], &moved["messages"], &moved["files"]),
        (&json!("shop-2"), &json!(2), &json!(1)),
        "{moved}"
    );
    assert_eq!(new.ask("owner", "POST", "/v1/devices/import", ask).await.0, 409);

    // It has a new name here, so each question names it.
    let of = async |path: &str| {
        let (status, answer) = new.ask("owner", "GET", &format!("/v1/devices/shop-2{path}"), Value::Null).await;
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    };
    let messages = of("/messages").await;
    let messages = messages["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    let sent = messages.iter().find(|m| m["id"] == picture["id"]).unwrap();
    let there = new.core.media.here(sent["content"]["file"]["id"].as_str().unwrap()).await.unwrap();
    assert!(there.is_some(), "the picture came along: {sent}");
    let steps = of(&format!("/messages/{}/story", picture["id"].as_str().unwrap())).await;
    assert!(!steps["steps"].as_array().unwrap().is_empty(), "{steps}");
    assert_eq!(of("/messages?query=open").await["messages"].as_array().unwrap().len(), 1);
    assert_eq!(of("/settings").await["tags"], json!(["north"]));
    assert_eq!(of("/rules").await[0]["name"], "All");
    assert_eq!(of("/webhook").await["url"], "http://127.0.0.1:9/hook");
    let sql = "SELECT count(*) FROM stopped WHERE device_id = 'shop-2'";
    assert_eq!(new.core.store.read(|c| c.query_row(sql, [], |r| r.get::<_, i64>(0))).await.unwrap(), 0);
    for _ in 0..200 {
        if of("").await["state"] == "logged_in" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the imported device did not start");
}

#[tokio::test]
async fn new_chats_are_counted_by_day_with_what_whatsapp_did() {
    let mut api = Api::linked().await;
    api.whatsapp.deliver("shop", received("M1", words("Hello"), None)).await.unwrap();
    let first = api.call("messages.get", json!({ "id": "M1" })).await["chat"].clone();
    for to in ["6281200000011", "6281200000012", first.as_str().unwrap()] {
        api.call("messages.send_text", json!({ "to": to, "text": "Hello", "wait_seconds": 5 })).await;
    }
    api.whatsapp.tell("shop", LinkEvent::Restricted { until: Some(now() + 600), reason: Some("463".into()) }).await;
    let counted = api.call("devices.new_chats", json!({ "days": 7 })).await;
    assert_eq!((&counted["days"][0]["started"], &counted["days"][0]["answered"]), (&json!(2), &json!(0)), "{counted}");
    assert_eq!(counted["unanswered_today"], 2);
    assert_eq!(
        (&counted["incidents"][0]["held_back"], &counted["incidents"][0]["reason"]),
        (&json!(true), &json!("463"))
    );
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes)
}

/// A provider lets only some numbers through one address, and the others still never go out without a proxy.
#[tokio::test]
async fn a_proxy_takes_only_as_many_numbers_as_it_may() {
    let mut api = Api::linked().await;
    for id in ["two", "three", "four"] {
        api.call("devices.create", json!({ "id": id })).await;
    }
    let first = api.call("proxies.add", json!({ "address": "http://10.0.0.1:3128", "most": 1 })).await;
    assert_eq!((&first["most"], first["devices"].as_array().unwrap().len()), (&json!(1), 4), "nowhere else to go");
    api.call("proxies.add", json!({ "address": "http://10.0.0.2:3128", "most": 2 })).await;
    api.call("proxies.add", json!({ "address": "http://10.0.0.3:3128" })).await;
    let list = api.call("proxies.list", json!({})).await;
    let on = |i: usize| list[i]["devices"].as_array().unwrap().len();
    assert!(on(0) <= 1 && on(1) <= 2 && on(0) + on(1) + on(2) == 4, "{list}");
    // The number that uses it says the same as the list.
    let used = api.call("devices.proxy", json!({ "device": "shop" })).await["in_use"].clone();
    let holds = |p: &&Value| p["devices"].as_array().unwrap().contains(&json!("shop"));
    assert_eq!(list.as_array().unwrap().iter().find(holds).unwrap()["address"], used);
    let none = json!({ "address": "http://10.0.0.4:3128", "most": 0 });
    assert_eq!(api.ask("owner", "POST", "/v1/proxies", none).await.0, 400);
}

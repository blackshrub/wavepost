//! The playground: visitors of one server, each alone with their own device.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use wavepost::core::now;
use wavepost::engine::fake::Fake;

use crate::common::Api;

async fn enter(api: &Api) -> (String, String) {
    let (status, guest) = api.ask("", "POST", "/v1/guests", Value::Null).await;
    assert_eq!(status, 201, "{guest}");
    assert_eq!(guest["people"].as_array().unwrap().len(), 6);
    (guest["device"].as_str().unwrap().into(), guest["key"].as_str().unwrap().into())
}

/// Sends a message to a test number and waits until it is in this state.
async fn becomes(api: &Api, (device, key): &(String, String), to: &str, state: &str) -> Value {
    let body = json!({ "to": to, "text": "hello" });
    let (_, sent) = api.ask(key, "POST", &format!("/v1/devices/{device}/messages/text"), body).await;
    let path = format!("/v1/devices/{device}/messages/{}", sent["id"].as_str().unwrap());
    let mut last = Value::Null;
    for _ in 0..400 {
        last = api.ask(key, "GET", &path, Value::Null).await.1;
        if last["state"] == state {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("{to} did not become {state}: {last}");
}

#[tokio::test]
async fn the_people_of_the_playground_have_habits() {
    let api = Api::with(Arc::new(Fake::lively()), 9).await;
    let (a, b, c) = tokio::join!(enter(&api), enter(&api), enter(&api));
    tokio::join!(
        async {
            becomes(&api, &a, "6281200000001", "read").await;
            let path = format!("/v1/devices/{}/messages?chat=6281200000001", a.0);
            for _ in 0..400 {
                let (status, talk) = api.ask(&a.1, "GET", &path, Value::Null).await;
                assert_eq!(status, 200, "{talk}");
                if talk.to_string().contains("I read: hello") {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("no answer came");
        },
        async {
            becomes(&api, &b, "6281200000404", "failed").await;
            becomes(&api, &b, "6281200000100", "delivered").await;
            let off = becomes(&api, &b, "6281200000200", "accepted").await;
            tokio::time::sleep(Duration::from_millis(900)).await;
            let path = format!("/v1/devices/{}/messages/{}", b.0, off["id"].as_str().unwrap());
            assert_eq!(api.ask(&b.1, "GET", &path, Value::Null).await.1["state"], "accepted");
        },
        async {
            becomes(&api, &c, "6281200000463", "failed").await;
            // The number may start no new chats then. Here that ends by itself, so nobody is stuck.
            let path = format!("/v1/devices/{}", c.0);
            let held = async || !api.ask(&c.1, "GET", &path, Value::Null).await.1["restricted_until"].is_null();
            assert!(held().await);
            for _ in 0..200 {
                if !held().await {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            becomes(&api, &c, "6281200000100", "delivered").await;
        },
    );
}

/// So a webhook or a bot can be tried without a phone. While the number is cut off nobody reaches it.
#[tokio::test]
async fn a_practice_person_writes_first() {
    let api = Api::with(Arc::new(Fake::lively()), 1).await;
    let (device, key) = enter(&api).await;
    let write = async |id: &str| {
        let content = json!({ "type": "text", "text": "Is my cake ready?" });
        let body = json!({ "id": id, "from": "6281200000001", "name": "Ana", "content": content });
        api.ask(&key, "POST", &format!("/v1/devices/{device}/messages/practice"), body).await
    };
    let (status, taken) = write("ANA1").await;
    assert_eq!((status, taken["id"].as_str()), (200, Some("ANA1")), "{taken}");
    let path = format!("/v1/devices/{device}/messages/ANA1");
    let mut there = Value::Null;
    for _ in 0..200 {
        there = api.ask(&key, "GET", &path, Value::Null).await.1;
        if there["text"] == "Is my cake ready?" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!((&there["text"], &there["from_me"]), (&json!("Is my cake ready?"), &json!(false)), "{there}");
    let (status, _) = api.ask(&key, "POST", &format!("/v1/devices/{device}/stop"), Value::Null).await;
    assert!(status < 300);
    let (status, refused) = write("ANA2").await;
    assert_eq!((status, &refused["error"]["code"]), (409, &json!("DEVICE_NOT_READY")), "{refused}");
}

/// A bot that repeats what it hears, and somebody who repeats it too, would talk for ever.
#[tokio::test]
async fn nobody_answers_a_bot_that_repeats_their_words() {
    let api = Api::with(Arc::new(Fake::lively()), 1).await;
    let (device, key) = enter(&api).await;
    let path = format!("/v1/devices/{device}/messages");
    for text in ["You wrote: I read: hello", "Something else"] {
        let body = json!({ "to": "6281200000001", "text": text });
        let (status, said) = api.ask(&key, "POST", &format!("{path}/text"), body).await;
        assert!(status < 300, "{said}");
    }
    for _ in 0..500 {
        let talk = api.ask(&key, "GET", &format!("{path}?chat=6281200000001"), Value::Null).await.1.to_string();
        if talk.contains("I read: Something else") {
            // The first one was read before it, so its answer would be here.
            assert!(!talk.contains("I read: You wrote"), "{talk}");
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no answer came");
}

#[tokio::test]
async fn a_delivery_is_told_at_once() {
    let api = Api::with(Arc::new(Fake::lively()), 1).await;
    let (device, key) = enter(&api).await;
    let ask = api.http.get(format!("{}/v1/events?events=message.ack", api.base)).bearer_auth(&key);
    let mut live = ask.send().await.unwrap();
    let hello = tokio::time::timeout(Duration::from_secs(2), live.chunk()).await.expect("no first bytes");
    assert_eq!(hello.unwrap().unwrap(), ": ready\n\n");
    // This person does not open the message, so nothing else happens after the delivery.
    becomes(&api, &(device, key), "6281200000100", "delivered").await;
    let told = tokio::time::timeout(Duration::from_secs(2), async {
        let mut told = String::new();
        while !told.contains("message.ack") {
            told += std::str::from_utf8(&live.chunk().await.unwrap().unwrap()).unwrap();
        }
    });
    told.await.expect("the delivery was stored, and nobody was told");
}

#[tokio::test]
async fn a_guest_sees_nothing_of_another() {
    let api = Api::with(Arc::new(Fake::lively()), 2).await;
    let (ana, ben) = tokio::join!(enter(&api), enter(&api));
    let sent = becomes(&api, &ana, "6281200000002", "accepted").await;
    let id = sent["id"].as_str().unwrap();
    let group = json!({ "name": "Ana's secret", "participants": ["6281200000002"] });
    let (status, group) = api.ask(&ana.1, "POST", &format!("/v1/devices/{}/groups", ana.0), group).await;
    assert!(status < 300, "{group}");

    // Every operation that names a device, with the key of the one and the device of the other.
    let registry = wavepost::ops::all();
    for op in registry.ops().iter().filter(|op| op.takes_device()) {
        let path = op.path.replace("{device}", &ana.0).replace("{id}", id);
        let path: String =
            path.split('/').map(|p| if p.starts_with('{') { "1" } else { p }).collect::<Vec<_>>().join("/");
        let (status, said) = api.ask(&ben.1, &op.verb.name().to_uppercase(), &format!("/v1{path}"), json!({})).await;
        assert_eq!(status, 403, "{}: {said}", op.name);
    }
    // The doors without a device in their name, GOWA's own, and the tools of an agent.
    let looks = [
        "/v1/devices",
        "/v1/events/log",
        "/v1/webhooks",
        "/v1/templates",
        "/v1/server",
        "/devices",
        "/chats",
        "/user/my/groups",
    ];
    for path in looks {
        let (_, said) = api.ask(&ben.1, "GET", path, Value::Null).await;
        let said = said.to_string();
        assert!(!said.contains(&ana.0) && !said.contains("secret") && !said.contains(id), "{path}: {said}");
    }
    let named = [("X-Device-Id", ana.0.as_str())];
    for path in ["/chats", "/user/my/groups", &format!("/message/{id}/download?phone=6281200000002")] {
        let ask = api.http.get(format!("{}{path}", api.base)).bearer_auth(&ben.1).header(named[0].0, named[0].1);
        assert_eq!(ask.send().await.unwrap().status(), 403, "{path}");
    }
    for tool in ["messages_get", "chats_list", "groups_list"] {
        let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": tool, "arguments": { "device": ana.0, "id": id } } });
        let ask = api.http.post(format!("{}/mcp", api.base)).bearer_auth(&ben.1).json(&call);
        let said =
            ask.header("accept", "application/json, text/event-stream").send().await.unwrap().text().await.unwrap();
        assert!(said.contains("may not use the device"), "{tool}: {said}");
    }
    let follow = api.http.get(format!("{}/v1/events?device={}", api.base, ana.0)).bearer_auth(&ben.1);
    assert_eq!(follow.send().await.unwrap().status(), 403);
    // What belongs to everyone is out of reach, and so are the keys.
    for (method, path) in
        [("PUT", "/v1/templates/x"), ("GET", "/v1/keys"), ("GET", "/v1/server/metrics"), ("POST", "/v1/devices")]
    {
        let body = if method == "PUT" { json!({ "content": { "type": "text", "text": "x" } }) } else { json!({}) };
        let (status, said) = api.ask(&ben.1, method, path, body).await;
        assert_eq!(status, 403, "{path}: {said}");
    }
}

#[tokio::test]
async fn guests_leave_after_an_hour_and_make_room() {
    let api = Api::with(Arc::new(Fake::lively()), 1).await;
    let ana = enter(&api).await;
    let (status, full) = api.ask("", "POST", "/v1/guests", Value::Null).await;
    assert_eq!((status, &full["code"]), (503, &json!("PLAYGROUND_FULL")));
    assert_eq!(api.core.see_off(now()).await.unwrap(), 0);
    assert_eq!(api.core.see_off(now() + 3601).await.unwrap(), 1);
    assert_eq!(api.ask(&ana.1, "GET", "/v1/devices", Value::Null).await.0, 401);
    assert_eq!(api.ask("owner", "GET", "/v1/devices", Value::Null).await.1, json!([]));
    let (_, log) = api.ask("owner", "GET", "/v1/events/log", Value::Null).await;
    assert!(!log.to_string().contains(&ana.0), "{log}");
    enter(&api).await;
}

/// A visitor who presses a button at once finds the phone connected.
#[tokio::test]
async fn the_first_call_of_a_visitor_is_not_too_early() {
    let api = Api::with(Arc::new(Fake::lively()), 9).await;
    let (device, key) = enter(&api).await;
    let (status, groups) = api.ask(&key, "GET", &format!("/v1/devices/{device}/groups"), Value::Null).await;
    assert_eq!(status, 200, "{groups}");
}

/// The door of the dashboard offers a number only where one is to be had.
#[tokio::test]
async fn a_refusal_says_whether_there_is_a_playground() {
    for (guests, open) in [(1, true), (0, false)] {
        let api = Api::with(Arc::new(Fake::lively()), guests).await;
        let answer = api.http.get(format!("{}/v1/session", api.base)).send().await.unwrap();
        assert_eq!((answer.status().as_u16(), answer.headers().contains_key("x-wavepost-playground")), (401, open));
    }
}

#[tokio::test]
async fn a_normal_server_gives_no_keys_away() {
    let api = Api::start().await;
    assert_eq!(api.ask("", "POST", "/v1/guests", Value::Null).await.0, 404);
}

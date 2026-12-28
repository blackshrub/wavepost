//! Small programs of the owner that run inside the gateway, and what they cannot do to it.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use wavepost::core::Core;
use wavepost::engine::fake::Fake;

use crate::common::{Api, settings};
use crate::content::{received, words};

const GROUP: &str = "120363000000000001@g.us";

/// A plugin that hears messages and does this with them.
fn plugin(id: &str, fields: &str, does: &str) -> String {
    format!(
        "export const plugin = {{ id: '{id}', name: 'Test', about: 'A test.', version: '1', events: ['message'],
            fields: [{fields}] }};
        export async function on(event, wavepost) {{
            const data = event.data;
            if (data.is_from_me) return;
            const say = (text) => wavepost.call('messages.send_text', {{ to: data.chat_id, text }});
            {does}
        }}"
    )
}

async fn install(api: &mut Api, id: &str, does: &str) -> Value {
    api.call("plugins.install", json!({ "source": plugin(id, "", does) })).await
}

async fn say(api: &Api, id: &str, text: &str) {
    api.whatsapp.deliver("shop", received(id, words(text), None)).await.unwrap();
}

/// Waits long: a plugin that is stopped had 5 seconds of a processor, and here many tests share it.
async fn soon(what: &str, mut fits: impl AsyncFnMut() -> bool) {
    for _ in 0..1800 {
        if fits().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("this did not happen: {what}");
}

async fn sends(whatsapp: &Fake, text: &str) {
    let there = async || whatsapp.sent.lock().iter().any(|m| m.content.text().is_some_and(|t| t == text));
    soon(text, there).await;
}

/// Until the log of this plugin has these words.
async fn logs(api: &mut Api, id: &str, text: &str) {
    soon(text, async || api.call("plugins.log", json!({ "id": id })).await["lines"].to_string().contains(text)).await;
}

#[tokio::test]
async fn one_from_the_catalog_copies_messages_to_a_group() {
    let mut api = Api::linked().await;
    let catalog = api.call("plugins.catalog", json!({})).await;
    assert_eq!(catalog.as_array().unwrap().len(), 3, "{catalog}");
    let made = api.call("plugins.install", json!({ "from": "forward-to-group" })).await;
    assert_eq!((&made["waits_for"], &made["permissions"]), (&json!(["words", "group"]), &json!(["read", "send"])));
    let fill = json!({ "id": "forward-to-group", "settings": { "words": "refund, broken", "group": GROUP } });
    assert_eq!(api.call("plugins.update", fill).await["waits_for"], json!([]));

    say(&api, "F1", "Good morning").await;
    say(&api, "F2", "It came BROKEN").await;
    let copied = async || {
        let all = api.whatsapp.sent.lock();
        all.iter().any(|m| m.content.text().is_some_and(|t| t.ends_with("(6281234567890):\nIt came BROKEN")))
    };
    soon("a copy in the group", copied).await;
    let all = api.call("messages.list", json!({ "chat": GROUP })).await;
    assert_eq!(all["messages"].as_array().unwrap().len(), 1, "{all}");
}

#[tokio::test]
async fn one_asks_a_shop_and_its_secret_is_never_told() {
    let mut api = Api::linked().await;
    let shop = axum::Router::new().fallback(async |uri: axum::http::Uri, headers: axum::http::HeaderMap| {
        let token = headers.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
        format!("{} for {token}", uri.path())
    });
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/{{number}}", socket.local_addr().unwrap());
    tokio::spawn(async { axum::serve(socket, shop).await });

    let wish = json!({ "from": "order-status", "settings": { "address": address, "token": "hush-hush" } });
    let made = api.call("plugins.install", wish).await;
    say(&api, "O1", "Where is my order #123?").await;
    sends(&api.whatsapp, "/123 for Bearer hush-hush").await;

    let one = api.call("plugins.get", json!({ "id": "order-status" })).await;
    let changed = api.call("plugins.update", json!({ "id": "order-status", "settings": { "word": "parcel" } })).await;
    let list = api.call("plugins.list", json!({})).await;
    for answer in [&made, &one, &changed, &list] {
        assert!(!answer.to_string().contains("hush-hush"), "{answer}");
    }
    assert_eq!((&changed["secrets"], &changed["settings"]["word"]), (&json!(["token"]), &json!("parcel")));
    say(&api, "O2", "parcel 7").await;
    sends(&api.whatsapp, "/7 for Bearer hush-hush").await;
}

#[tokio::test]
async fn settings_have_a_kind() {
    let mut api = Api::linked().await;
    let fields = "{ name: 'times', label: 'Times', kind: 'number' }, { name: 'loud', label: 'Loud', kind: 'yes_no' },
        { name: 'word', label: 'Word', kind: 'choice', choices: ['Hi', 'Hello'], must: true }";
    let does = "const { times, loud, word } = wavepost.settings; await say(word.repeat(times) + (loud ? '!' : ''));";
    let source = plugin("greeter", fields, does);
    for bad in [json!({ "times": "2" }), json!({ "word": "Bye" }), json!({ "loud": 1 }), json!({ "other": "x" })] {
        let wish = json!({ "source": source, "settings": bad });
        let (status, answer) = api.ask("owner", "POST", "/v1/plugins", wish).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")), "{answer}");
    }
    let given = json!({ "times": 2, "loud": true, "word": "Hi" });
    api.call("plugins.install", json!({ "source": source, "settings": given })).await;
    say(&api, "S1", "x").await;
    sends(&api.whatsapp, "HiHi!").await;
    // A newer source keeps what was filled in.
    let newer = api.call("plugins.install", json!({ "source": source.replace("'!'", "'?'") })).await;
    assert_eq!(newer["settings"], given);
    say(&api, "S2", "x").await;
    sends(&api.whatsapp, "HiHi?").await;

    let (status, answer) = api.ask("owner", "POST", "/v1/plugins", json!({ "source": "export const x = ;" })).await;
    assert_eq!((status, &answer["error"]["code"]), (422, &json!("PLUGIN_BROKEN")), "{answer}");
}

#[tokio::test]
async fn what_it_keeps_is_there_after_a_restart() {
    let mut api = Api::linked().await;
    let does = "const count = ((await wavepost.kept('count')) ?? 0) + 1; await wavepost.keep('count', count);
        try { await wavepost.keep('big', 'x'.repeat(2 << 20)); } catch (e) { await say(`${count} ${e.code}`); }";
    install(&mut api, "counter", does).await;
    say(&api, "K1", "one").await;
    sends(&api.whatsapp, "1 KEPT_TOO_MUCH").await;

    let after = Arc::new(Fake::remembering(&api.whatsapp));
    let core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    soon("the number is online again", async || core.is_online("shop")).await;
    after.deliver("shop", received("K2", words("two"), None)).await.unwrap();
    // The first gateway still runs here and shares the store, so either of them may take the answer to send.
    let there =
        |whatsapp: &Fake| whatsapp.sent.lock().iter().any(|m| m.content.text().is_some_and(|t| t == "2 KEPT_TOO_MUCH"));
    soon("the second answer", async || there(&after) || there(&api.whatsapp)).await;
}

#[tokio::test]
async fn an_endless_loop_is_cut_and_hurts_nobody() {
    let mut api = Api::linked().await;
    install(&mut api, "loop", "try { while (true) {} } catch { await say('caught'); }").await;
    install(&mut api, "echo", "await say(`echo ${data.body}`);").await;
    say(&api, "L1", "hello").await;
    // The gateway and the other plugin go on meanwhile.
    sends(&api.whatsapp, "echo hello").await;
    logs(&mut api, "loop", "so it was stopped").await;
    // The line in its log comes first, the error beside its name a moment later.
    soon("the error", async || api.call("plugins.get", json!({ "id": "loop" })).await["last_error"].is_string()).await;
    assert_eq!(api.call("plugins.get", json!({ "id": "loop" })).await["paused"], false);
    assert!(!api.whatsapp.sent.lock().iter().any(|m| m.content.text().is_some_and(|t| t == "caught")));
}

#[tokio::test]
async fn too_much_memory_is_cut() {
    let mut api = Api::linked().await;
    let does = "if (data.body === 'eat') { const all = []; while (true) all.push('x'.repeat(100000) + all.length); }
        await say('still here');";
    install(&mut api, "eater", does).await;
    say(&api, "M1", "eat").await;
    logs(&mut api, "eater", "Failed").await;
    say(&api, "M2", "hello").await;
    sends(&api.whatsapp, "still here").await;
}

#[tokio::test]
async fn it_does_only_what_its_owner_allows() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "office" })).await;
    let does = "for (const [name, input] of [['contacts.list', { device: 'office' }], ['messages.send_text', { to: '6281234567890', text: 'x' }],
            ['keys.list', {}], ['nothing.here', {}]]) {
            try { await wavepost.call(name, input); } catch (e) { console.log(name, e.code); }
        }
        console.log('all tried');";
    let wish = json!({ "source": plugin("curious", "", does), "permissions": ["read"], "device": "shop" });
    api.call("plugins.install", wish).await;
    say(&api, "C1", "x").await;
    logs(&mut api, "curious", "all tried").await;
    let log = api.call("plugins.log", json!({ "id": "curious" })).await["lines"].to_string();
    for line in [
        "contacts.list DEVICE_NOT_ALLOWED",
        "messages.send_text MISSING_PERMISSION",
        "keys.list MISSING_PERMISSION",
        "nothing.here ROUTE_NOT_FOUND",
    ] {
        assert!(log.contains(line), "{line}: {log}");
    }

    // A key gives a plugin no more than it has itself.
    let key = json!({ "name": "Office", "permissions": ["read", "admin"], "devices": ["office"] });
    let key = api.call("keys.create", key).await["secret"].as_str().unwrap().to_owned();
    let mut wish = json!({ "source": plugin("other", "", ""), "permissions": ["read"] });
    let (status, answer) = api.ask(&key, "POST", "/v1/plugins", wish.clone()).await;
    assert_eq!((status, &answer["error"]["code"]), (403, &json!("KEY_FOR_SOME_DEVICES")));
    wish["device"] = json!("office");
    wish["permissions"] = json!(["send"]);
    let (status, answer) = api.ask(&key, "POST", "/v1/plugins", wish).await;
    assert_eq!((status, &answer["error"]["code"]), (403, &json!("MISSING_PERMISSION")));
    assert_eq!(api.ask(&key, "GET", "/v1/plugins", Value::Null).await.1, json!([]));
    assert_eq!(api.ask(&key, "DELETE", "/v1/plugins/curious", Value::Null).await.0, 403);
}

#[tokio::test]
async fn it_stays_out_of_your_own_network() {
    let careful = |s: &mut wavepost::core::Settings| {
        s.stay_outside = true;
        s.media_hosts = Vec::new();
    };
    let mut api = Api::set(Arc::default(), careful).await.link().await;
    let does = "try { await wavepost.fetch('http://127.0.0.1:9/'); } catch (e) { console.log('refused', e.code); }";
    install(&mut api, "inside", does).await;
    say(&api, "N1", "x").await;
    logs(&mut api, "inside", "refused ADDRESS_NOT_ALLOWED").await;
}

#[tokio::test]
async fn after_twenty_failures_it_pauses() {
    let mut api = Api::linked().await;
    install(&mut api, "faulty", "if (data.body !== 'works') throw new Error('no idea'); await say('better');").await;
    for n in 0..20 {
        say(&api, &format!("P{n}"), "x").await;
    }
    let paused = async || api.call("plugins.get", json!({ "id": "faulty" })).await["paused"] == true;
    soon("a pause", paused).await;
    let one = api.call("plugins.get", json!({ "id": "faulty" })).await;
    let why = one["paused_because"].as_str().unwrap();
    assert!(why.contains("20 times") && why.contains("no idea"), "{why}");

    let goes_on = api.call("plugins.update", json!({ "id": "faulty", "paused": false })).await;
    assert_eq!((&goes_on["paused"], &goes_on["paused_because"]), (&json!(false), &Value::Null));
    say(&api, "P20", "works").await;
    sends(&api.whatsapp, "better").await;
}

#[tokio::test]
async fn a_value_it_cannot_use_is_refused_at_its_field() {
    let mut api = Api::linked().await;
    let good =
        json!({ "open": "mon, tue", "closed": "2027-01-01, 2027-03-10", "zone": "Asia/Jakarta", "text": "Closed" });
    let with = |name: &str, value: &str| {
        let mut all = good.clone();
        all[name] = json!(value);
        all
    };
    let bad = [("zone", "Jakarta"), ("open", "monday to friday"), ("open", ", "), ("closed", "1 Jan 2027")];
    for (name, value) in bad {
        let wish = json!({ "from": "away-calendar", "settings": with(name, value) });
        let (status, answer) = api.ask("owner", "POST", "/v1/plugins", wish).await;
        assert_eq!((status, &answer["error"]["code"]), (400, &json!("VALIDATION_ERROR")), "{answer}");
        let said = answer["error"]["message"].as_str().unwrap();
        assert!(said.starts_with(&format!("settings.{name}: ")), "{said}");
    }
    assert_eq!(api.call("plugins.list", json!({})).await, json!([]));
    let made = api.call("plugins.install", json!({ "from": "away-calendar", "settings": good })).await;
    assert_eq!(made["settings"], good);
    let (status, answer) =
        api.ask("owner", "PATCH", "/v1/plugins/away-calendar", json!({ "settings": { "zone": "Mars/Base" } })).await;
    assert_eq!(status, 400, "{answer}");

    let fields = "{ name: 'at', label: 'At', kind: 'time' }, { name: 'group', label: 'Group', kind: 'group' },
        { name: 'url', label: 'Address', kind: 'url' }";
    let source = plugin("kinds", fields, "");
    for bad in [json!({ "at": "8:30" }), json!({ "at": "25:00" }), json!({ "group": "Team" }), json!({ "url": "shop" })]
    {
        let wish = json!({ "source": source, "settings": bad });
        let (status, answer) = api.ask("owner", "POST", "/v1/plugins", wish).await;
        assert_eq!(status, 400, "{answer}");
    }
    let given = json!({ "at": "08:30", "group": GROUP, "url": "https://shop.example/{number}" });
    let made = api.call("plugins.install", json!({ "source": source, "settings": given })).await;
    assert_eq!(made["settings"], given);
}

/// From before there were kinds for a zone and for days.
#[tokio::test]
async fn an_older_plugin_with_texts_only_goes_on() {
    let mut api = Api::linked().await;
    let fields = "{ name: 'zone', label: 'Time zone', kind: 'text', must: true }";
    let source =
        plugin("older", fields, "await say('It is ' + (await wavepost.time(wavepost.settings.zone)).slice(0, 2));");
    let wish = json!({ "source": source, "settings": { "zone": "Jakarta" } });
    assert_eq!(api.call("plugins.install", wish).await["waits_for"], json!([]));
    let fill = json!({ "id": "older", "settings": { "zone": "Asia/Jakarta" } });
    api.call("plugins.update", fill).await;
    say(&api, "O1", "x").await;
    sends(&api.whatsapp, "It is 20").await;
}

#[tokio::test]
async fn it_says_that_it_fails_until_it_works_again() {
    let mut api = Api::linked().await;
    let fields = "{ name: 'zone', label: 'Time zone', kind: 'text' }";
    let does = "if (data.body === 'skip') return console.log('skipped');
        await wavepost.time(data.body === 'bad' ? 'Nowhere' : wavepost.settings.zone); await say('Yes');";
    api.call("plugins.install", json!({ "source": plugin("shaky", fields, does) })).await;
    let get = json!({ "id": "shaky" });
    say(&api, "W1", "bad").await;
    let fails = async || api.call("plugins.get", get.clone()).await["last_error"].is_string();
    soon("a failure", fails).await;
    // Only passed over, which proves nothing.
    say(&api, "W2", "skip").await;
    logs(&mut api, "shaky", "skipped").await;
    let one = api.call("plugins.get", get.clone()).await;
    assert_eq!((one["last_error"].is_string(), &one["sent"], &one["last_sent_at"]), (true, &json!(0), &Value::Null));

    say(&api, "W3", "good").await;
    let answered = async || api.call("plugins.get", get.clone()).await["sent"] == 1;
    soon("an answer that is counted", answered).await;
    let one = api.call("plugins.get", get.clone()).await;
    assert_eq!((&one["last_error"], one["last_sent_at"].is_i64()), (&Value::Null, true), "{one}");

    say(&api, "W4", "bad").await;
    let fails = async || api.call("plugins.get", get.clone()).await["last_error"].is_string();
    soon("a second failure", fails).await;
    let fill = json!({ "id": "shaky", "settings": { "zone": "Asia/Jakarta" } });
    let one = api.call("plugins.update", fill).await;
    assert_eq!((&one["last_error"], &one["last_error_at"], &one["sent"]), (&Value::Null, &Value::Null, &json!(1)));
}

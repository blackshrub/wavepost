//! What an AI agent sees: tools it may use, times it can read, files it can look at, and answers that fit.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::now;
use wavepost::engine::Inbound;
use wavepost::ops::Scope;

use crate::common::Api;
use crate::content::{received, words};
use crate::payloads::media;
use crate::start::{free_port, started};

const ANA: &str = "6281200000001";

fn asked(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

async fn tool(api: &Api, key: &str, place: &str, name: &str, input: Value) -> Value {
    let request = asked("tools/call", json!({ "name": name, "arguments": input }));
    let (status, answer) = api.ask(key, "POST", place, request).await;
    assert_eq!(status, 200, "{answer}");
    answer["result"].clone()
}

async fn tools(api: &Api, key: &str) -> Vec<Value> {
    let (_, list) = api.ask(key, "POST", "/mcp", asked("tools/list", json!({}))).await;
    list["result"]["tools"].as_array().unwrap().clone()
}

async fn key(api: &Api, about: Value) -> String {
    let (status, made) = api.ask("owner", "POST", "/v1/keys", about).await;
    assert_eq!(status, 201, "{made}");
    made["secret"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn an_agent_is_told_which_devices_there_are() {
    let mut api = Api::linked().await;
    api.call("devices.create", json!({ "id": "office" })).await;
    let send = json!({ "to": ANA, "text": "Hello" });
    let refused = tool(&api, "owner", "/mcp", "messages_send_text", send.clone()).await;
    assert_eq!(refused["isError"], true);
    let said = refused["content"][0]["text"].as_str().unwrap();
    assert_eq!(said, "DEVICE_ID_REQUIRED: Name one of these in the field `device`: office, shop.");
    let wrong = tool(&api, "owner", "/mcp", "chats_list", json!({ "device": "ofice" })).await;
    assert!(wrong["content"][0]["text"].as_str().unwrap().ends_with("office, shop."), "{wrong}");

    // A key for one device means that one, and never learns of the others.
    let own = key(&api, json!({ "name": "Agent", "permissions": ["read", "send"], "devices": ["shop"] })).await;
    let sent = tool(&api, &own, "/mcp", "messages_send_text", send.clone()).await;
    assert_eq!(sent["structuredContent"]["device_id"], "shop", "{sent}");
    let other = tool(&api, &own, "/mcp", "chats_list", json!({ "device": "nowhere" })).await;
    assert!(!other.to_string().contains("office"), "{other}");
    let (status, _) = api.ask(&own, "POST", "/v1/devices/default/messages/text", send).await;
    assert_eq!(status, 202, "the API knows it too");
}

#[tokio::test]
async fn an_agent_reads_and_writes_times_in_its_zone() {
    let api = Api::linked().await;
    let place = "/mcp?timezone=Asia/Jakarta";
    let at = jiff::Timestamp::from_second(now() + 30 * 86_400).unwrap();
    let there = at.to_zoned_datetime(jiff::tz::TimeZone::get("Asia/Jakarta").unwrap());
    let written = there.strftime("%Y-%m-%dT%H:%M:%S").to_string();
    let later = json!({ "to": ANA, "text": "Next month", "send_at": written });
    let planned = tool(&api, "owner", place, "messages_send_text", later).await;
    let sent = &planned["structuredContent"];
    assert_eq!(sent["send_at"], format!("{written}+07:00"), "{planned}");
    assert!(sent["created_at"].as_str().unwrap().ends_with("+07:00"));
    let id = sent["id"].as_str().unwrap();
    let (_, kept) = api.ask("owner", "GET", &format!("/v1/devices/shop/messages/{id}"), Value::Null).await;
    assert_eq!(kept["send_at"], at.as_second(), "the API counts seconds as before");
    let there = tool(&api, "owner", "/mcp", "messages_get", json!({ "id": id })).await;
    assert_eq!(there["structuredContent"]["send_at"], at.to_string());

    let list = tools(&api, "owner").await;
    let send = list.iter().find(|t| t["name"] == "messages_send_text").unwrap();
    let field = &send["inputSchema"]["properties"]["send_at"];
    assert_eq!(field["type"], json!(["string", "null"]));
    assert!(field["description"].as_str().unwrap().contains("2026-12-27T09:00:00+07:00"), "{field}");
    let unknown = asked("tools/call", json!({ "name": "devices_list" }));
    let (status, answer) = api.ask("owner", "POST", "/mcp?timezone=Mars", unknown).await;
    assert_eq!((status, &answer["error"]["code"]), (400, &json!(-32602)));
}

#[tokio::test]
async fn an_agent_looks_at_the_picture_and_reads_the_text() {
    let api = Api::linked().await;
    let bytes = |id: &str, content: Content, raw: Vec<u8>| Inbound { raw: Some(raw), ..received(id, content, None) };
    let photo = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
    let list = Content::Document { file: media("text/csv"), caption: None };
    let paper = Content::Document { file: media("application/pdf"), caption: None };
    api.whatsapp.deliver("shop", bytes("PHOTO", photo, vec![7; 300])).await.unwrap();
    api.whatsapp.deliver("shop", bytes("LIST", list, b"name,price\ntea,3".to_vec())).await.unwrap();
    api.whatsapp.deliver("shop", bytes("PAPER", paper, vec![8; 300])).await.unwrap();

    let look =
        async |id: &str| tool(&api, "owner", "/mcp", "messages_file", json!({ "id": id })).await["content"].clone();
    let seen = look("PHOTO").await;
    assert_eq!((&seen[1]["type"], &seen[1]["mimeType"]), (&json!("image"), &json!("image/jpeg")), "{seen}");
    assert_eq!(seen[1]["data"].as_str().unwrap().len(), 400);
    assert_eq!(look("LIST").await[1]["text"], "name,price\ntea,3");
    let paper = look("PAPER").await;
    assert_eq!(paper[1]["type"], "resource_link", "{paper}");
    // Whoever reads the link needs no key.
    let there = reqwest::get(paper[1]["uri"].as_str().unwrap()).await.unwrap();
    assert_eq!(there.bytes().await.unwrap().len(), 300);
    let gone = tool(&api, "owner", "/mcp", "messages_file", json!({ "id": "NONE" })).await;
    assert_eq!(gone["isError"], true);
}

#[tokio::test]
async fn an_agent_waits_for_an_answer() {
    let api = Arc::new(Api::linked().await);
    let other = key(&api, json!({ "name": "Else", "permissions": ["read"], "devices": ["shop"] })).await;
    let wait = json!({ "events": "message", "wait_seconds": 20, "device": "shop" });
    let (from, asking) = (Instant::now(), api.clone());
    let waiting = tokio::spawn(async move { tool(&asking, "owner", "/mcp", "events_list", wait).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    api.whatsapp.deliver("shop", received("YES", words("Yes, please"), None)).await.unwrap();
    let heard = waiting.await.unwrap()["structuredContent"]["result"].clone();
    assert!(from.elapsed() < Duration::from_secs(10), "it did not wait to the end");
    assert_eq!((heard.as_array().unwrap().len(), &heard[0]["event"]), (1, &json!("message")), "{heard}");
    assert!(heard[0]["data"].to_string().contains("Yes, please"));

    // What came meanwhile is not lost: the number of the last event leads on.
    api.whatsapp.deliver("shop", received("ALSO", words("And tea"), None)).await.unwrap();
    let ask = async |query: &str| api.ask(&other, "GET", &format!("/v1/events/log?{query}"), Value::Null).await;
    let (_, next) = ask(&format!("events=message&wait_seconds=20&after={}", heard[0]["id"])).await;
    assert!(next[0]["data"].to_string().contains("And tea"), "{next}");
    let (_, one) = ask("events=message.*,message&limit=1").await;
    assert_eq!(one.as_array().unwrap().len(), 1, "without waiting it starts at the oldest");
    let from = Instant::now();
    let (status, none) = ask("events=call&wait_seconds=1").await;
    assert_eq!((status, none), (200, json!([])));
    assert!(from.elapsed() >= Duration::from_secs(1));
    assert_eq!(ask("wait_seconds=51").await.0, 400);
    assert_eq!(ask("device=nowhere").await.0, 403);
}

#[tokio::test]
async fn an_agent_sees_what_its_key_may_do_and_no_secrets() {
    let mut api = Api::linked().await;
    let all = tools(&api, "owner").await;
    let named = |list: &[Value], name: &str| list.iter().find(|t| t["name"] == name).cloned();
    assert!(named(&all, "keys_create").is_none(), "its answer has the secret of a new key");
    for (name, reads, deletes) in
        [("chats_list", true, false), ("messages_send_text", false, false), ("chats_delete", false, true)]
    {
        let marks = named(&all, name).unwrap_or_else(|| panic!("{name}"))["annotations"].clone();
        assert_eq!((&marks["readOnlyHint"], &marks["destructiveHint"]), (&json!(reads), &json!(deletes)), "{name}");
    }
    // Every list says how long it may be. A model that has to guess asks for ten thousand.
    let ranges = all.iter().filter(|tool| {
        let limit = tool["inputSchema"]["properties"].get("limit");
        limit.is_some_and(|l| !l["description"].as_str().unwrap_or_default().contains(|c: char| c.is_ascii_digit()))
    });
    let silent: Vec<_> = ranges.map(|tool| tool["name"].clone()).collect();
    assert!(silent.is_empty(), "these say no range: {silent:?}");

    let reading = key(&api, json!({ "name": "Look", "permissions": ["read"] })).await;
    let few = tools(&api, &reading).await;
    assert!(few.len() > 40 && few.len() < all.len());
    let registry = wavepost::ops::all();
    for tool in &few {
        let name = tool["name"].as_str().unwrap();
        let op = registry.ops().iter().find(|op| op.name.replace('.', "_") == name).unwrap();
        assert_eq!(op.scope, Scope::Read, "{name}");
        assert_eq!(tool["annotations"]["destructiveHint"], false, "{name}");
    }
    let refused = tool(&api, &reading, "/mcp", "messages_send_text", json!({ "to": ANA, "text": "x" })).await;
    assert!(refused["content"][0]["text"].as_str().unwrap().starts_with("MISSING_PERMISSION"), "{refused}");

    let hook = json!({ "url": "https://example.com/hook", "secret": "a-long-secret-of-mine" });
    let made = tool(&api, "owner", "/mcp", "webhooks_create", hook).await;
    assert!(made["isError"].is_null() && !made.to_string().contains("a-long-secret-of-mine"), "{made}");
    api.call("webhooks.list", json!({})).await;
}

#[tokio::test]
async fn an_answer_is_never_longer_than_a_model_reads() {
    let api = Api::linked().await;
    for n in 0..60 {
        api.whatsapp.deliver("shop", received(&format!("LONG{n}"), words(&"word ".repeat(600)), None)).await.unwrap();
    }
    let answer = tool(&api, "owner", "/mcp", "messages_list", json!({ "limit": 60 })).await;
    let text = answer["content"][0]["text"].as_str().unwrap();
    assert!(text.len() <= 60_000, "{}", text.len());
    let some = answer["structuredContent"]["result"].as_array().map_or(0, Vec::len);
    assert!(some > 3 || answer["structuredContent"].is_object(), "{some}");
    let note = answer["content"][1]["text"].as_str().unwrap();
    assert!(note.contains("of 60 are here"), "{note}");
}

/// Clients that only know programs start one, and speak to it line by line.
#[test]
fn a_program_that_starts_others_gets_the_tools() {
    let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
    let (_running, _) = started(dir.path(), &[("PORT", &port)]);
    let speak = |settings: &[(&str, &str)], args: &[&str], lines: &[Value]| {
        let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
        program.env_clear().env("WAVEPOST_DATA", dir.path()).env("PORT", &port).envs(settings.iter().copied());
        program.arg("mcp").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = program.spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        for line in lines {
            writeln!(input, "{line}").unwrap();
        }
        drop(input);
        let done = child.wait_with_output().unwrap();
        let text = String::from_utf8(done.stdout).unwrap();
        let mut said: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        said.sort_by_key(|answer| answer["id"].as_i64());
        (said, String::from_utf8(done.stderr).unwrap())
    };
    let ask = |id: i64, method: &str, params: Value| json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let now_version = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28" });
    let (said, faults) = speak(
        &[],
        &[],
        &[
            ask(1, "initialize", json!({ "protocolVersion": "2025-06-18" })),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            ask(2, "tools/list", json!({})),
            ask(3, "tools/call", json!({ "name": "devices_list", "arguments": {}, "_meta": now_version })),
        ],
    );
    assert_eq!(said.len(), 3, "{said:?} {faults}");
    assert_eq!(said[0]["result"]["protocolVersion"], "2025-06-18");
    assert!(said[1]["result"]["tools"].as_array().unwrap().len() > 100);
    assert_eq!(said[2]["result"]["resultType"], "complete", "{}", said[2]);

    let whole = format!("http://127.0.0.1:{port}/mcp?areas=devices");
    let (few, _) = speak(&[], &[&whole], &[ask(1, "tools/list", json!({}))]);
    assert!(few[0]["result"]["tools"].as_array().unwrap().len() < 60);
    let (wrong, _) = speak(&[("WAVEPOST_KEY", "wavepost_wrong")], &[], &[ask(1, "tools/list", json!({})), json!("x")]);
    assert!(wrong.iter().any(|a| a["error"]["message"].as_str().is_some_and(|m| m.contains("key"))), "{wrong:?}");
    let nobody = format!("http://127.0.0.1:{}", free_port());
    let (away, _) = speak(&[], &[&nobody], &[ask(1, "tools/list", json!({}))]);
    assert!(away[0]["error"]["message"].as_str().unwrap().contains("does not answer"), "{away:?}");
}

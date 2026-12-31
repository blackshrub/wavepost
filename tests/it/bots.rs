//! Bots, against a small server that answers the way each of their programs does.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use parking_lot::Mutex;
use serde_json::{Value, json};
use wavepost::content::Content;
use wavepost::core::{Core, now};
use wavepost::engine::{Change, Inbound};
use wavepost::ops::types::{Address, Typing};

use crate::automation::until;
use crate::common::{Api, settings};
use crate::content::{received, sample, words};
use crate::payloads::media;
use crate::people::told;

const FRIEND: &str = "6281234567890";
const FRIEND_JID: &str = "6281234567890@s.whatsapp.net";
const GROUP: &str = "120363000000000001@g.us";

/// One request a program got.
#[derive(Clone, Debug)]
struct Asked {
    path: String,
    headers: HeaderMap,
    body: Value,
    raw: Vec<u8>,
}

impl Asked {
    fn header(&self, name: &str) -> &str {
        self.headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default()
    }
}

pub struct Program {
    pub url: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Program {
    /// Text goes out as it is, everything else as JSON. `{"status": 404, "says": …}` is an answer with that status.
    async fn new(mind: impl Fn(&Asked) -> Value + Send + Sync + 'static) -> Self {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (record, mind) = (asked.clone(), Arc::new(mind));
        let app =
            Router::new().fallback(async move |uri: Uri, headers: HeaderMap, raw: axum::body::Bytes| -> Response {
                let body = serde_json::from_slice(&raw).unwrap_or_default();
                let one = Asked { path: uri.to_string(), headers, body, raw: raw.to_vec() };
                // Some servers have a program that knocks at every open port. It is not the bot.
                if one.header("user-agent").starts_with("Go-http-client") {
                    return StatusCode::NOT_FOUND.into_response();
                }
                record.lock().push(one.clone());
                let mut says = mind(&one);
                if let Some(wait) = says["wait_ms"].as_u64() {
                    tokio::time::sleep(Duration::from_millis(wait)).await;
                }
                let status = says["status"].as_u64().map_or(200, |s| s as u16);
                if says.get("says").is_some() {
                    says = says["says"].take();
                }
                let text = says.as_str().map_or_else(|| says.to_string(), str::to_owned);
                (StatusCode::from_u16(status).unwrap(), text).into_response()
            });
        let app = app.layer(axum::extract::DefaultBodyLimit::disable());
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", socket.local_addr().unwrap());
        tokio::spawn(async { axum::serve(socket, app).await });
        Self { url, asked }
    }

    fn all(&self) -> Vec<Asked> {
        self.asked.lock().clone()
    }

    fn last(&self) -> Asked {
        self.asked.lock().last().cloned().expect("nobody asked")
    }

    fn count(&self) -> usize {
        self.asked.lock().len()
    }
}

/// Answers with the words it got, so a test sees what arrived.
pub async fn echo() -> Program {
    Program::new(|a| json!({ "text": format!("You said: {}", a.body["text"].as_str().unwrap_or_default()) })).await
}

pub async fn bot(api: &mut Api, service: Value, more: Value) -> String {
    let mut wish = json!({ "name": "Helper", "service": service });
    wish.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    api.call("bots.create", wish).await["id"].as_str().unwrap().to_owned()
}

fn sent(api: &Api) -> Vec<String> {
    let all = api.whatsapp.sent.lock();
    all.iter().map(|m| m.content.text().map_or_else(|| format!("({})", m.content.kind()), str::to_owned)).collect()
}

async fn say(api: &Api, id: &str, text: &str) {
    api.whatsapp.deliver("shop", received(id, words(text), None)).await.unwrap();
    // On a full machine it comes in later than anybody would guess.
    let there = |c: &rusqlite::Connection| {
        c.query_row("SELECT count(*) FROM messages WHERE id = ?1", [id], |r| r.get::<_, i64>(0))
    };
    for _ in 0..500 {
        if api.core.store.read_now(there).unwrap() > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn answers(api: &Api, count: usize) -> Vec<String> {
    for _ in 0..800 {
        if sent(api).len() >= count {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let all = sent(api);
    assert_eq!(all.len(), count, "{all:?}");
    all
}

/// Long enough for an answer that must not come.
async fn quiet(api: &Api, count: usize) {
    tokio::time::sleep(Duration::from_millis(750)).await;
    until("the bots are done", async || api.core.bots_at_rest()).await;
    let all = sent(api);
    assert_eq!(all.len(), count, "{all:?}");
}

/// Moves the clock of every conversation back.
async fn later(api: &Api, minutes: i64) {
    let sql = "UPDATE bot_talks SET last_at = last_at - ?1, nudge_at = nudge_at - ?1, ends_at = ends_at - ?1,
        quiet_until = max(0, quiet_until - ?1), counted_from = counted_from - ?1";
    api.core.store.write(move |c| c.execute(sql, [minutes * 60])).await.unwrap();
}

/// The clock of the bots sleeps until the next thing it knows of. Something new makes it look again.
async fn wake(api: &mut Api) {
    api.call("bots.pause", json!({ "chat": "6281200000099", "minutes": 60 })).await;
}

/// Every operation once, for the test that none is forgotten.
pub async fn every_operation(api: &mut Api) {
    let program = echo().await;
    let id = bot(api, json!({ "type": "http", "url": program.url }), json!({ "only": [FRIEND] })).await;
    let tried = api.call("bots.test", json!({ "id": id, "text": "Hi" })).await;
    assert_eq!(tried["steps"][0]["content"]["text"], "You said: Hi");
    let talk = api.call("bots.start", json!({ "id": id, "chat": FRIEND, "text": "Hi" })).await;
    assert_eq!(talk["bot"], json!(id));
    assert_eq!(api.call("bots.pause", json!({ "chat": FRIEND })).await["paused"], true);
    api.call("bots.resume", json!({ "chat": FRIEND })).await;
    assert_eq!(api.call("bots.conversations", json!({ "bot": id })).await[0]["chat"], FRIEND_JID);
    assert_eq!(api.call("bots.conversation", json!({ "chat": FRIEND })).await["bot"], json!(id));
    assert_eq!(api.call("bots.conversations", json!({ "paused": true })).await, json!([]));
    api.call("bots.end", json!({ "chat": FRIEND })).await;
    api.call("bots.update", json!({ "id": id, "name": "Other" })).await;
    assert_eq!(api.call("bots.get", json!({ "id": id })).await["name"], "Other");
    assert_eq!(api.call("bots.list", json!({})).await.as_array().unwrap().len(), 1);
    api.call("bots.delete", json!({ "id": id })).await;
    let models = Program::new(|_| json!({ "data": [{ "id": "small" }] })).await;
    let service = json!({ "type": "openai", "url": models.url });
    assert_eq!(api.call("bots.models", json!({ "service": service })).await, json!(["small"]));
}

#[tokio::test]
async fn a_program_answers_the_first_message_and_every_one_after() {
    let mut api = Api::linked().await;
    let program = echo().await;
    let service = json!({ "type": "http", "url": program.url, "key": "k1", "headers": { "x-team": "blue" } });
    let id = bot(&mut api, service, json!({ "variables": { "shop": "Jakarta" } })).await;
    api.call("contacts.set_fields", json!({ "contact": FRIEND, "fields": { "tier": "gold" } })).await;
    say(&api, "M1", "Hello, *you*").await;
    assert_eq!(answers(&api, 1).await, ["You said: Hello, *you*"]);
    let first = program.last();
    assert_eq!((first.header("authorization"), first.header("x-team")), ("Bearer k1", "blue"));
    for (name, value) in [
        ("phone", json!(FRIEND)),
        ("name", json!("Ana")),
        ("chat", json!(FRIEND_JID)),
        ("device", json!("shop")),
        ("message_id", json!("M1")),
        ("message_type", json!("text")),
        ("first", json!(true)),
        ("group", json!(false)),
        ("shop", json!("Jakarta")),
        ("remoteJid", json!(FRIEND_JID)),
        ("pushName", json!("Ana")),
        ("fields", json!({ "tier": "gold" })),
    ] {
        assert_eq!(first.body[name], value, "{name}");
    }
    assert!(!String::from_utf8_lossy(&first.raw).contains("owner"), "our own key stays here");
    say(&api, "M2", "Again").await;
    answers(&api, 2).await;
    let second = program.last();
    assert_eq!((&second.body["conversation"], &second.body["first"]), (&first.body["conversation"], &json!(false)));
    // It shows that it is writing, and one message never gets two answers.
    assert!(api.whatsapp.world.lock().typing.contains(&(FRIEND_JID.into(), Typing::Typing)));
    say(&api, "M2", "Again").await;
    quiet(&api, 2).await;
    let shown = api.call("bots.get", json!({ "id": id })).await;
    assert_eq!(
        (&shown["answers"], &shown["has_key"], &shown["service"]["key"]),
        (&json!(2), &json!(true), &Value::Null)
    );
    assert_eq!(shown["service"]["headers"]["x-team"], "hidden");

    // A change of another field keeps the key and the header, and a switched off bot asks nobody.
    api.call("bots.update", json!({ "id": id, "split": true })).await;
    say(&api, "M3", "Third").await;
    answers(&api, 3).await;
    assert_eq!((program.last().header("authorization"), program.last().header("x-team")), ("Bearer k1", "blue"));
    api.call("bots.update", json!({ "id": id, "paused": true })).await;
    say(&api, "M4", "Fourth").await;
    quiet(&api, 3).await;
    assert_eq!(program.count(), 3);
    // Whoever asks to be forgotten is forgotten here as well.
    api.call("contacts.erase", json!({ "contact": FRIEND })).await;
    assert_eq!(api.call("bots.conversations", json!({})).await, json!([]));
    api.call("bots.delete", json!({ "id": id })).await;
    assert_eq!(api.call("bots.list", json!({})).await, json!([]));
}

#[tokio::test]
async fn an_answer_may_hold_every_kind_of_message() {
    let mut api = Api::linked().await;
    let picture = sample("photo.jpg");
    let program = Program::new(move |a| {
        if a.path.starts_with("/files/") {
            return json!("a file");
        }
        let home = format!("http://{}", a.header("host"));
        json!([
            { "output": "**Bold** and [a link](https://a.id)" },
            { "type": "wait", "seconds": 0.1 },
            { "type": "location", "latitude": -6.2, "longitude": 106.8, "name": "Shop" },
            { "image": format!("data:image/jpeg;base64,{}", base64_of(&picture)), "caption": "Look" },
            { "document": format!("{home}/files/price%20list.csv") },
            { "text": "Which one?", "options": ["Red", { "label": "Blue", "value": "b-1" }] },
        ])
    })
    .await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({})).await;
    say(&api, "M1", "Show me").await;
    let all = answers(&api, 5).await;
    assert_eq!(all[0], "*Bold* and a link (https://a.id)");
    assert_eq!(all[1..], ["Shop", "Look", "(document)", "Which one?\n\n1. Red\n2. Blue"], "in the order it said them");
    let name = match &api.whatsapp.sent.lock()[3].content {
        Content::Document { file, .. } => file.name.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(name.as_deref(), Some("price list.csv"));
    assert_eq!(api.call("bots.conversation", json!({ "chat": FRIEND })).await["choices"], json!(["Red", "Blue"]));
    // The number stands for the answer, and the program gets the value it gave.
    say(&api, "M2", "2").await;
    until("the second question", async || program.count() >= 3).await;
    let last = program.all().into_iter().rfind(|a| a.path == "/").unwrap();
    assert_eq!((&last.body["text"], &last.body["picked"]), (&json!("Blue"), &json!("b-1")));
}

fn base64_of(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn paragraph(text: &str) -> Value {
    json!({ "type": "text", "content": { "type": "richText", "richText": [{ "type": "p", "children": [{ "text": text }] }] } })
}

/// A flow: asks for a name, then shows a menu, waits, and ends with a picture.
fn flow(a: &Asked) -> Value {
    let input = json!({ "id": "i1", "type": "text input" });
    let menu = json!({ "type": "choice input", "items": [{ "id": "c1", "content": "Prices" }, { "id": "c2", "content": "Hours" }] });
    if a.path.ends_with("/startChat") {
        return json!({ "sessionId": "s1", "typebot": {}, "messages": [], "input": input });
    }
    if !a.path.contains("/sessions/s1/") {
        return json!({ "status": 404, "says": { "message": "Session expired" } });
    }
    let mut moment = paragraph("One moment");
    moment["id"] = "b1".into();
    match a.body["message"]["text"].as_str() {
        Some("Prices") => json!({
            "messages": [moment],
            "clientSideActions": [{ "type": "wait", "wait": { "secondsToWaitFor": 1 }, "expectsDedicatedReply": true, "lastBubbleBlockId": "b1" }],
        }),
        None => {
            json!({ "messages": [paragraph("It is 5."), { "type": "image", "content": { "url": "https://127.0.0.1:1/none.png" } }] })
        }
        Some(name) => json!({ "messages": [paragraph(&format!("Hi {name}, choose:"))], "input": menu }),
    }
}

#[tokio::test]
async fn a_flow_of_typebot_runs_as_on_its_own_page() {
    let mut api = Api::linked().await;
    let program = Program::new(flow).await;
    let service = json!({ "type": "typebot", "url": program.url, "typebot": "my-flow" });
    let id = bot(&mut api, service, json!({ "choices": "buttons" })).await;
    // The flow begins with a question, and the first message is its answer.
    say(&api, "M1", "Ana").await;
    assert_eq!(answers(&api, 1).await, ["Hi Ana, choose:"]);
    let start = &program.all()[0];
    assert_eq!(start.path, "/api/v1/typebots/my-flow/startChat");
    let given = &start.body["prefilledVariables"];
    assert_eq!(
        (&given["phone"], &given["pushName"], &given["message"]),
        (&json!(FRIEND), &json!("Ana"), &json!("Ana"))
    );
    let buttons = match &api.whatsapp.sent.lock()[0].content {
        Content::Buttons { buttons, .. } => buttons.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!(buttons, 2);
    // Somebody presses a button. The flow waits by itself and goes on, up to its end.
    let press = Content::Choice { id: "1".into(), text: "Prices".into(), description: None, from: "buttons".into() };
    api.whatsapp.deliver("shop", received("M2", press, None)).await.unwrap();
    assert_eq!(answers(&api, 3).await[1..], ["One moment", "It is 5."]);
    until("the end", async || !told(&mut api, "bot.ended").await.is_empty()).await;
    let failed = api.call("bots.get", json!({ "id": id })).await["last_error"].clone();
    assert!(failed.as_str().unwrap().contains("could not be fetched"), "a missing picture is told: {failed}");
    // The next message begins the flow again.
    say(&api, "M3", "Budi").await;
    assert_eq!(answers(&api, 4).await[3], "Hi Budi, choose:");
    // Typebot forgets old sessions. The person notices nothing.
    api.core.store.write(|c| c.execute("UPDATE bot_talks SET memory = '{\"session\":\"gone\"}'", [])).await.unwrap();
    say(&api, "M4", "Cici").await;
    assert_eq!(answers(&api, 5).await[4], "Hi Cici, choose:");
}

#[tokio::test]
async fn dify_flowise_langflow_and_n8n_are_asked_in_their_own_way() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| match a.path.as_str() {
        "/v1/chat-messages" if a.body["conversation_id"] == "gone" => json!({ "status": 404, "says": { "message": "no such conversation" } }),
        "/v1/chat-messages" => json!(
            "data: {\"event\":\"agent_message\",\"answer\":\"Hello \",\"conversation_id\":\"c9\"}\n\nevent: ping\n\ndata: {\"event\":\"agent_message\",\"answer\":\"there\",\"conversation_id\":\"c9\"}\n\ndata: {\"event\":\"message_end\"}\n\n"
        ),
        "/v1/workflows/run" => json!(
            "data: {\"event\":\"workflow_started\"}\n\ndata: {\"event\":\"workflow_finished\",\"data\":{\"outputs\":{\"n\":1,\"reply\":\"Done\"},\"error\":null}}\n\n"
        ),
        "/v1/files/upload" => json!({ "id": "f1" }),
        "/api/v1/prediction/x" => json!({ "text": "From Flowise", "chatId": "1" }),
        "/api/v1/run/y" => json!({ "outputs": [{ "outputs": [{ "results": { "message": { "text": "From Langflow" } } }] }] }),
        "/webhook/z/chat" => json!("{\"type\":\"begin\"}\n{\"type\":\"item\",\"content\":\"From \"}\n{\"type\":\"item\",\"content\":\"n8n\"}\n{\"type\":\"end\"}\n"),
        other => panic!("{other}"),
    })
    .await;
    let url = |path: &str| format!("{}{path}", program.url);
    let dify = bot(&mut api, json!({ "type": "dify", "url": url("/v1/"), "key": "d" }), json!({})).await;
    say(&api, "M1", "Hi").await;
    assert_eq!(answers(&api, 1).await, ["Hello there"], "from the first to the last word");
    let ask = program.last();
    assert_eq!(
        (ask.header("authorization"), &ask.body["query"], &ask.body["user"]),
        ("Bearer d", &json!("Hi"), &json!(FRIEND))
    );
    let photo = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
    api.whatsapp
        .deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("M2", photo, None) })
        .await
        .unwrap();
    answers(&api, 2).await;
    assert_eq!(program.last().body["conversation_id"], "c9");
    assert_eq!(
        program.last().body["files"],
        json!([{ "type": "image", "transfer_method": "local_file", "upload_file_id": "f1" }])
    );
    api.core
        .store
        .write(|c| c.execute("UPDATE bot_talks SET memory = '{\"conversation\":\"gone\"}'", []))
        .await
        .unwrap();
    say(&api, "M3", "Still there?").await;
    assert_eq!(answers(&api, 3).await[2], "Hello there");

    let mut n = 3;
    for (service, answer) in [
        (json!({ "type": "dify", "url": url("/v1"), "app": "workflow", "input": "question" }), "Done"),
        (json!({ "type": "flowise", "url": url("/api/v1/prediction/x"), "key": "f" }), "From Flowise"),
        (json!({ "type": "langflow", "url": url("/api/v1/run/y"), "key": "l" }), "From Langflow"),
        (json!({ "type": "n8n", "url": url("/webhook/z/chat"), "user": "u", "key": "p" }), "From n8n"),
    ] {
        api.call("bots.end", json!({ "chat": FRIEND })).await;
        api.call("bots.update", json!({ "id": dify, "service": service })).await;
        n += 1;
        say(&api, &format!("N{n}"), "Next\nline").await;
        assert_eq!(answers(&api, n).await[n - 1], answer);
        let ask = program.last();
        let (words, talk) = (
            json!("Next\nline"),
            api.call("bots.conversation", json!({ "chat": FRIEND })).await["conversation"].clone(),
        );
        match service["type"].as_str().unwrap() {
            "dify" => assert_eq!(ask.body["inputs"]["question"], words),
            "flowise" => assert_eq!((&ask.body["question"], &ask.body["overrideConfig"]["sessionId"]), (&words, &talk)),
            "langflow" => assert_eq!((ask.header("x-api-key"), &ask.body["session_id"]), ("l", &talk)),
            _ => {
                assert_eq!(
                    (&ask.body["action"], &ask.body["chatInput"], &ask.body["sessionId"]),
                    (&json!("sendMessage"), &words, &talk)
                );
                assert_eq!(ask.header("authorization"), "Basic dTpw");
            }
        }
    }
}

#[tokio::test]
async fn a_model_knows_the_conversation_uses_tools_and_calls_a_person() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| {
        if a.path == "/orders" {
            return json!({ "state": "on its way" });
        }
        let in_chat = a.path == "/v1/chat/completions";
        let list = if in_chat { &a.body["messages"] } else { &a.body["input"] };
        let last = list.as_array().unwrap().last().unwrap();
        let words = last["content"].as_str().or(last["output"].as_str()).unwrap_or_default();
        let call = |name: &str, with: &str| {
            json!({ "choices": [{ "message": { "role": "assistant", "content": null, "tool_calls": [
                { "id": "t1", "type": "function", "function": { "name": name, "arguments": with } }] } }] })
        };
        match (in_chat, words) {
            (true, "Where is my order?") => call("find_order", "{\"order\": 7}"),
            (true, "I want a human") => call("hand_over_to_a_person", "{}"),
            (true, w) if w.contains("on its way") => json!({ "choices": [{ "message": { "role": "assistant", "content": "It is **on its way**." } }] }),
            (true, _) => json!({ "choices": [{ "message": { "role": "assistant", "content": "<think>a greeting</think>Hello Ana" } }] }),
            (false, w) => json!({ "output": [{ "type": "reasoning", "id": "r" }, { "type": "message", "role": "assistant",
                "content": [{ "type": "output_text", "text": format!("Read: {w}") }] }] }),
        }
    })
    .await;
    let tool = json!({ "name": "find_order", "description": "Looks up an order", "url": format!("{}/orders", program.url),
        "headers": { "x-key": "s" }, "parameters": { "properties": { "order": { "type": "integer" } } } });
    let service = json!({ "type": "openai", "url": format!("{}/v1", program.url), "key": "sk", "model": "small", "instructions": "You talk with {{name}}.",
        "more": { "temperature": 0.2 }, "tools": [tool], "may_call_person": true });
    let id = bot(&mut api, service.clone(), json!({})).await;
    say(&api, "M1", "Hi").await;
    assert_eq!(answers(&api, 1).await, ["Hello Ana"], "without its thoughts");
    say(&api, "M2", "Where is my order?").await;
    assert_eq!(answers(&api, 2).await[1], "It is *on its way*.");
    let all = program.all();
    let asked = &all[1].body;
    assert_eq!((&asked["model"], &asked["temperature"]), (&json!("small"), &json!(0.2)));
    let said: Vec<_> = asked["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (m["role"].as_str().unwrap(), m["content"].as_str().unwrap()))
        .collect();
    assert_eq!(
        said,
        [("system", "You talk with Ana."), ("user", "Hi"), ("assistant", "Hello Ana"), ("user", "Where is my order?")]
    );
    assert_eq!(
        (&all[2].body["with"], &all[2].body["from"]["phone"], all[2].header("x-key")),
        (&json!({ "order": 7 }), &json!(FRIEND), "s")
    );
    say(&api, "M3", "I want a human").await;
    until("the pause", async || !told(&mut api, "bot.paused").await.is_empty()).await;
    let talk = api.call("bots.conversation", json!({ "chat": FRIEND })).await;
    assert_eq!((&talk["paused"], &talk["paused_by"]), (&json!(true), &json!("bot")));
    say(&api, "M4", "Hello?").await;
    quiet(&api, 2).await;

    // The newer API of OpenAI, with nothing kept there.
    let mut newer = service;
    newer["api"] = "responses".into();
    api.call("bots.update", json!({ "id": id, "service": newer })).await;
    api.call("bots.end", json!({ "chat": FRIEND })).await;
    say(&api, "M5", "Fresh start").await;
    assert_eq!(answers(&api, 3).await[2], "Read: Fresh start");
    let ask = program.last();
    assert_eq!((&ask.body["store"], &ask.body["instructions"]), (&json!(false), &json!("You talk with Ana.")));
}

#[tokio::test]
async fn agents_that_speak_a2a_are_asked_in_the_old_and_the_new_form() {
    let mut api = Api::linked().await;
    for new in [false, true] {
        let program = Program::new(move |a| {
            let part = if new { json!({ "text": "Done" }) } else { json!({ "kind": "text", "text": "Done" }) };
            match a.body["method"].as_str().unwrap() {
                "message/send" if new => json!({ "jsonrpc": "2.0", "error": { "code": -32601, "message": "Method not found" } }),
                "SendMessage" => json!({ "result": { "task": { "id": "t", "contextId": "cx", "status": { "state": "TASK_STATE_WORKING" } } } }),
                "message/send" => json!({ "result": { "id": "t", "contextId": "cx", "status": { "state": "completed" }, "artifacts": [{ "parts": [part] }] } }),
                "GetTask" => json!({ "result": { "id": "t", "contextId": "cx", "status": { "state": "TASK_STATE_COMPLETED" }, "artifacts": [{ "parts": [part] }] } }),
                other => panic!("{other}"),
            }
        })
        .await;
        let id = bot(&mut api, json!({ "type": "a2a", "url": program.url, "key": "a" }), json!({})).await;
        say(&api, if new { "N1" } else { "O1" }, "Do it").await;
        let count = usize::from(new) + 1;
        assert_eq!(answers(&api, count).await[count - 1], "Done");
        assert_eq!(program.last().header("x-api-key"), "a");
        assert_eq!(program.last().header("a2a-version"), if new { "1.0" } else { "" });
        api.call("bots.delete", json!({ "id": id })).await;
    }
}

#[tokio::test]
async fn dialogflow_voiceflow_rasa_botpress_and_copilot_answer_too() {
    let mut api = Api::linked().await;
    let mine = Arc::new(Mutex::new(String::new()));
    let program = Program::new(move |a| {
        let path = a.path.split('?').next().unwrap();
        match path {
            "/token" => {
                assert!(String::from_utf8_lossy(&a.raw).contains("assertion=ey"));
                json!({ "access_token": "g1" })
            }
            p if p.ends_with(":detectIntent") && p.contains("/v3/") => json!({ "queryResult": { "responseMessages": [
                { "text": { "text": ["From CX"] } }, { "liveAgentHandoff": {} }] } }),
            p if p.ends_with(":detectIntent") => json!({ "queryResult": { "fulfillmentText": "x", "fulfillmentMessages": [
                { "text": { "text": ["From ES"] } }, { "platform": "SLACK", "text": { "text": ["not for us"] } },
                { "quickReplies": { "title": "Size?", "quickReplies": ["S", "M"] } }] } }),
            p if p.ends_with("/interact") => match a.body["action"]["type"].as_str().unwrap() {
                "launch" => json!([{ "type": "text", "payload": { "message": "Welcome" } }, { "type": "choice", "payload": { "buttons": [
                    { "name": "Yes", "request": { "type": "path-1", "payload": { "label": "Yes" } } }] } }]),
                "path-1" => json!([{ "type": "text", "payload": { "message": "Great" } }, { "type": "end" }]),
                other => panic!("{other}"),
            },
            "/webhooks/rest/webhook" => json!([{ "recipient_id": "x", "text": "From Rasa", "buttons": [{ "title": "Go", "payload": "/go" }] }]),
            "/bp/users" => json!({ "user": { "id": "u1" }, "key": "bk" }),
            "/bp/conversations" => json!({ "conversation": { "id": "b1" } }),
            "/bp/messages" => json!({ "message": { "id": "m1", "createdAt": "2026-01-01T00:00:01Z" } }),
            "/bp/conversations/b1/messages" => json!({ "messages": [
                { "id": "m2", "userId": "bot", "createdAt": "2026-01-01T00:00:02Z", "payload": { "type": "text", "text": "From Botpress" } },
                { "id": "m1", "userId": "u1", "createdAt": "2026-01-01T00:00:01Z", "payload": { "type": "text", "text": "Hi" } }] }),
            "/v3/directline/conversations" => json!({ "conversationId": "d1" }),
            "/v3/directline/conversations/d1/activities" if a.raw.is_empty() => {
                let own = json!({ "id": "a1", "type": "message", "from": { "id": mine.lock().clone() }, "text": "Hi" });
                let answer = json!({ "id": "a2", "type": "message", "from": { "id": "bot" }, "text": "From Copilot" });
                let new = if a.path.contains("watermark") { json!([]) } else { json!([own, answer]) };
                json!({ "watermark": "2", "activities": new })
            }
            "/v3/directline/conversations/d1/activities" => {
                *mine.lock() = a.body["from"]["id"].as_str().unwrap().into();
                json!({ "id": "a1" })
            }
            other => panic!("{other}"),
        }
    })
    .await;
    let pair = aws_lc_rs::rsa::KeyPair::generate(aws_lc_rs::rsa::KeySize::Rsa2048).unwrap();
    let der = aws_lc_rs::encoding::AsDer::<aws_lc_rs::encoding::Pkcs8V1Der>::as_der(&pair).unwrap();
    let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64_of(der.as_ref()));
    let account = json!({ "project_id": "shop-1", "client_email": "bot@shop-1.iam", "private_key": pem, "token_uri": format!("{}/token", program.url) });
    let (url, key) = (program.url.clone(), account.to_string());
    let id = bot(&mut api, json!({ "type": "dialogflow", "url": url, "key": key }), json!({})).await;
    let mut n = 0;
    for (service, expected) in [
        (Value::Null, vec!["From ES", "Size?\n\n1. S\n2. M"]),
        (
            json!({ "type": "dialogflow", "url": url, "key": key, "agent": "projects/p/locations/global/agents/a" }),
            vec!["From CX"],
        ),
        (json!({ "type": "voiceflow", "url": url, "key": "v" }), vec!["Welcome\n\n1. Yes"]),
        (json!({ "type": "rasa", "url": url, "key": "r" }), vec!["From Rasa\n\n1. Go"]),
        (json!({ "type": "botpress", "url": format!("{url}/bp") }), vec!["From Botpress"]),
        (json!({ "type": "direct_line", "url": url, "key": "s" }), vec!["From Copilot"]),
    ] {
        let kind = service["type"].as_str().unwrap_or_default().to_owned();
        if !service.is_null() {
            api.call("bots.end", json!({ "chat": FRIEND })).await;
            api.call("bots.update", json!({ "id": id, "service": service })).await;
        }
        say(&api, &format!("D{n}"), "Hi").await;
        n += expected.len();
        assert_eq!(answers(&api, n).await[n - expected.len()..], expected[..], "{kind}");
        if kind == "voiceflow" {
            say(&api, "V2", "1").await;
            n += 1;
            assert_eq!(answers(&api, n).await[n - 1], "Great");
        }
    }
    let shown = api.call("bots.get", json!({ "id": id })).await;
    assert!(!shown.to_string().contains("PRIVATE KEY") && shown["last_error"].is_null(), "{shown}");
}

#[tokio::test]
async fn a_bot_is_quiet_while_a_person_handles_the_chat() {
    let mut api = Api::linked().await;
    let program = echo().await;
    let more = json!({ "pause_words": ["#off"], "resume_words": ["#on"], "person_words": ["agent"] });
    let id = bot(&mut api, json!({ "type": "http", "url": program.url }), more).await;
    say(&api, "M1", "One").await;
    answers(&api, 1).await;
    // Somebody writes on the phone. The bot leaves them the chat, for an hour.
    let by_hand = |id: &str, text: &str| Inbound {
        from_me: true,
        sender: "628999@s.whatsapp.net".into(),
        ..received(id, words(text), None)
    };
    api.whatsapp.deliver("shop", by_hand("P1", "I take this one")).await.unwrap();
    until("the pause", async || !told(&mut api, "bot.paused").await.is_empty()).await;
    // On a full machine the bot hears of a message long after it is stored, so the test keeps note of what it heard.
    let note = "CREATE TABLE heard (message TEXT);
        CREATE TRIGGER hears AFTER INSERT ON bot_waiting BEGIN INSERT INTO heard VALUES (new.message); END";
    api.core.store.write(|c| c.execute_batch(note)).await.unwrap();
    say(&api, "M2", "Two").await;
    let store = api.core.store.clone();
    let hears = async |id: &str| {
        let heard = |c: &rusqlite::Connection| {
            c.query_row("SELECT count(*) FROM heard WHERE message = ?1", [id], |r| r.get::<_, i64>(0))
        };
        until("the bot hears of it", async || store.read_now(heard).unwrap() > 0).await;
    };
    hears("M2").await;
    quiet(&api, 1).await;
    let talk = api.call("bots.conversation", json!({ "chat": FRIEND })).await;
    let left = talk["paused_until"].as_i64().unwrap() - now();
    assert!(talk["paused_by"] == "person" && (3500..=3600).contains(&left), "{talk}");
    later(&api, 61).await;
    say(&api, "M3", "Three").await;
    assert_eq!(answers(&api, 2).await[1], "You said: Three");
    assert_eq!(program.last().body["first"], true, "what was said before the pause belongs to the past");

    // The same for a person who writes in the dashboard or in your own program, and never for a program.
    let send = |text: &str, by: bool| json!({ "to": FRIEND, "text": text, "by_person": by, "wait_seconds": 5 });
    api.call("messages.send_text", send("Your parcel left", false)).await;
    say(&api, "M4", "Four").await;
    answers(&api, 4).await;
    api.call("messages.send_text", send("Budi here", true)).await;
    say(&api, "M5", "Five").await;
    hears("M5").await;
    quiet(&api, 5).await;
    // Whoever resumes it goes on with the same conversation.
    let before = api.call("bots.conversation", json!({ "chat": FRIEND })).await["conversation"].clone();
    api.call("bots.resume", json!({ "chat": FRIEND })).await;
    say(&api, "M6", "Six").await;
    answers(&api, 6).await;
    assert_eq!((&program.last().body["conversation"], &program.last().body["first"]), (&before, &json!(false)));

    // By words: the person asks for somebody, and your side switches it off and on again.
    say(&api, "M7", " Agent ").await;
    until("a person", async || told(&mut api, "bot.paused").await.len() == 3).await;
    let waits = async |api: &mut Api| api.call("chats.list", json!({})).await["chats"][0]["waits_for_person"].clone();
    assert_eq!(waits(&mut api).await, true, "whoever is on duty sees in the list who asked for them");
    api.whatsapp.deliver("shop", by_hand("P2", "#on")).await.unwrap();
    until("the bot", async || told(&mut api, "bot.resumed").await.len() == 3).await;
    let why: Vec<Value> = told(&mut api, "bot.resumed").await.iter().map(|r| r["reason"].clone()).collect();
    assert_eq!(why, ["time", "request", "word"]);
    api.whatsapp.deliver("shop", by_hand("P3", "#off")).await.unwrap();
    until("silence", async || api.call("bots.conversation", json!({ "chat": FRIEND })).await["paused_by"] == "word")
        .await;
    assert_eq!(api.call("bots.conversation", json!({ "chat": FRIEND })).await["paused_until"], Value::Null);
    assert_eq!(waits(&mut api).await, false, "your side is there already");

    // A chat where no bot ever talked can be paused as well.
    let other = "6281200000077";
    let paused = api.call("bots.pause", json!({ "chat": other, "minutes": 5 })).await;
    assert_eq!((&paused["paused"], &paused["bot"]), (&json!(true), &Value::Null));
    let jid = format!("{other}@s.whatsapp.net");
    let from_other = |id: &str| Inbound { chat: jid.clone(), sender: jid.clone(), ..received(id, words("Hi"), None) };
    api.whatsapp.deliver("shop", from_other("X1")).await.unwrap();
    quiet(&api, 6).await;
    api.call("bots.end", json!({ "chat": other })).await;
    api.whatsapp.deliver("shop", from_other("X2")).await.unwrap();
    answers(&api, 7).await;
    assert_eq!(api.call("bots.conversations", json!({})).await.as_array().unwrap().len(), 2);

    // With 0 it goes on at once.
    api.call("bots.resume", json!({ "chat": FRIEND })).await;
    api.call("bots.update", json!({ "id": id, "quiet_minutes_after_person": 0 })).await;
    api.whatsapp.deliver("shop", by_hand("P4", "Me again")).await.unwrap();
    say(&api, "M8", "Eight").await;
    answers(&api, 8).await;
}

#[tokio::test]
async fn an_answer_that_comes_after_a_person_wrote_is_not_sent() {
    let mut api = Api::linked().await;
    let program = Program::new(|_| json!({ "wait_ms": 400, "says": { "text": "Too late" } })).await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({})).await;
    say(&api, "M1", "Hello").await;
    until("the question", async || program.count() == 1).await;
    api.call("messages.send_text", json!({ "to": FRIEND, "text": "I am here", "by_person": true })).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(sent(&api), ["I am here"]);
}

#[tokio::test]
async fn a_pause_counts_also_in_the_moment_the_bot_answers() {
    let mut api = Api::linked().await;
    let program = echo().await;
    let id = bot(&mut api, json!({ "type": "http", "url": program.url }), json!({ "typing": false })).await;
    let chats: Vec<String> = (0..60).map(|n| (6281200001000u64 + n).to_string()).collect();
    for (n, chat) in chats.iter().enumerate() {
        api.call("bots.start", json!({ "id": id, "chat": chat, "text": "Hi" })).await;
        // Before the question, during it, and around the answer.
        tokio::time::sleep(Duration::from_micros(n as u64 * 150)).await;
        api.call("bots.pause", json!({ "chat": chat })).await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    for chat in &chats {
        let talk = api.call("bots.conversation", json!({ "chat": chat })).await;
        assert_eq!((&talk["paused"], &talk["bot"]), (&json!(true), &json!(id)), "{chat}");
    }
}

#[tokio::test]
async fn a_conversation_ends_by_a_word_by_silence_and_by_the_bot() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| match a.body["text"].as_str() {
        Some("done") => json!("All set. #end"),
        Some("/quiet") => json!("Are you there?"),
        _ => json!("Yes?"),
    })
    .await;
    let more = json!({ "stop_words": ["bye"], "goodbye": "See you!", "ends_after_minutes": 30, "end_mark": "#end",
        "nudge": { "after_minutes": 5, "tell_bot": "/quiet" }, "restart_after_minutes": 10 });
    bot(&mut api, json!({ "type": "http", "url": program.url }), more).await;
    say(&api, "M1", "Hi").await;
    answers(&api, 1).await;
    // Nobody answers for five minutes, so the bot is told, once.
    later(&api, 6).await;
    wake(&mut api).await;
    until("a word", async || sent(&api).len() == 2).await;
    assert_eq!(sent(&api)[1], "Are you there?");
    say(&api, "M2", "Bye").await;
    assert_eq!(answers(&api, 3).await[2], "See you!");
    let ended = told(&mut api, "bot.ended").await;
    assert_eq!((&ended[0]["reason"], &ended[0]["bot_name"]), (&json!("word"), &json!("Helper")));
    // It does not start again at a "thank you", and after ten minutes it does.
    say(&api, "M3", "Thank you").await;
    quiet(&api, 3).await;
    later(&api, 11).await;
    say(&api, "M4", "Hi again").await;
    answers(&api, 4).await;
    assert_eq!(program.last().body["first"], true);
    // The bot ends it itself.
    say(&api, "M5", "done").await;
    assert_eq!(answers(&api, 5).await[4], "All set.");
    until("the end", async || told(&mut api, "bot.ended").await.len() == 2).await;
    later(&api, 11).await;
    say(&api, "M6", "Hi").await;
    answers(&api, 6).await;
    // Half an hour of silence ends it too, with a goodbye.
    api.core.store.write(|c| c.execute("UPDATE bot_talks SET nudge_at = NULL", [])).await.unwrap();
    later(&api, 31).await;
    wake(&mut api).await;
    until("the goodbye", async || sent(&api).len() == 7).await;
    assert_eq!(told(&mut api, "bot.ended").await[2]["reason"], "silence");
}

#[tokio::test]
async fn a_bot_talks_only_with_those_it_is_meant_for() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| json!(format!("{}:{}", a.path, a.body["name"].as_str().unwrap_or_default()))).await;
    let at = |path: &str| json!({ "type": "http", "url": format!("{}{path}", program.url) });
    let sales = bot(&mut api, at("/sales"), json!({ "words": ["price"], "except": ["6281200000005"] })).await;
    bot(&mut api, at("/all"), json!({ "chats": "everywhere", "only_when_they_start": true })).await;
    let from = |id: &str, phone: &str, text: &str| {
        let jid = format!("{phone}@s.whatsapp.net");
        Inbound { chat: jid.clone(), sender: jid, ..received(id, words(text), None) }
    };
    let whatsapp = api.whatsapp.clone();
    let deliver = async |m: Inbound| whatsapp.deliver("shop", m).await.unwrap();
    // The word decides, and an open conversation stays with its bot.
    deliver(from("A1", "6281200000001", "What is the PRICE?")).await;
    answers(&api, 1).await;
    deliver(from("A2", "6281200000001", "And in blue?")).await;
    deliver(from("A3", "6281200000002", "Hello")).await;
    let mut all = answers(&api, 3).await;
    all.sort();
    assert_eq!(all, ["/all:Ana", "/sales:Ana", "/sales:Ana"]);
    deliver(from("A4", "6281200000005", "price")).await;
    assert_eq!(answers(&api, 4).await[3], "/all:Ana", "somebody it must not answer");
    // In a group only when it is meant.
    let in_group = |id: &str, text: &str| Inbound { chat: GROUP.into(), ..received(id, words(text), None) };
    deliver(in_group("G1", "Good morning everybody")).await;
    quiet(&api, 4).await;
    let own = api.call("devices.get", json!({})).await["jid"].as_str().unwrap().to_owned();
    deliver(Inbound { mentions: vec![Address(own)], ..in_group("G2", "@shop are you open?") }).await;
    answers(&api, 5).await;
    let answer = api.whatsapp.sent.lock()[4].id.clone();
    deliver(Inbound { reply_to: Some(answer), ..in_group("G3", "And tomorrow?") }).await;
    answers(&api, 6).await;
    // Never for a status, a reaction, or somebody we wrote to first.
    deliver(Inbound { chat: "status@broadcast".into(), ..received("S1", words("price"), None) }).await;
    let heart = Change::Reaction { target: "A1".into(), emoji: "❤".into() };
    deliver(Inbound {
        content: Content::Other { kind: "change".into(), text: None },
        change: Some(heart),
        ..from("R1", "6281200000003", "")
    })
    .await;
    let first = json!({ "to": "6281200000009", "text": "We have news for you", "wait_seconds": 5 });
    api.call("messages.send_text", first).await;
    deliver(from("A9", "6281200000009", "Oh?")).await;
    quiet(&api, 7).await;
    // Hours that never come.
    api.call(
        "bots.update",
        json!({ "id": sales, "hours": { "timezone": "UTC", "from": "00:00", "until": "00:00", "outside": true } }),
    )
    .await;
    deliver(from("A6", "6281200000006", "price")).await;
    assert_eq!(answers(&api, 8).await[7], "/all:Ana");
    // A list of people is enough on its own.
    api.call("bots.update", json!({ "id": sales, "hours": null, "words": [], "only": ["6281200000007"] })).await;
    deliver(from("A7", "6281200000007", "Hi")).await;
    assert_eq!(answers(&api, 9).await[8], "/sales:Ana");
    // A rule that answers comes first, and nobody gets two answers.
    api.call(
        "rules.create",
        json!({ "name": "Hours", "words": ["open"], "reply": { "type": "text", "text": "From nine to five." } }),
    )
    .await;
    deliver(from("A8", "6281200000008", "When are you open?")).await;
    answers(&api, 10).await;
    quiet(&api, 10).await;
}

#[tokio::test]
async fn votes_and_reactions_answer_a_bot() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| match a.body["message_type"].as_str() {
        Some("text") => json!({ "text": "Which size?", "options": [{ "label": "Small", "value": "s" }, { "label": "Large", "value": "l" }] }),
        Some(kind) => json!(format!("{kind}: {} {}", a.body["text"].as_str().unwrap(), a.body["picked"])),
        None => panic!("no type"),
    })
    .await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({ "choices": "poll", "reactions": true })).await;
    say(&api, "M1", "Hi").await;
    answers(&api, 1).await;
    let poll = api.whatsapp.sent.lock()[0].id.clone();
    let change = |id: &str, change| received(id, Content::Other { kind: "change".into(), text: None }, Some(change));
    let vote = Change::Vote { target: poll, sealed: vec![1], nonce: Vec::new() };
    api.whatsapp.deliver("shop", change("V1", vote)).await.unwrap();
    assert_eq!(answers(&api, 2).await[1], "poll_vote: Large \"l\"");
    api.whatsapp
        .deliver("shop", change("R1", Change::Reaction { target: "M1".into(), emoji: "👍".into() }))
        .await
        .unwrap();
    assert_eq!(answers(&api, 3).await[2], "reaction: 👍 null");
}

#[tokio::test]
async fn voice_and_pictures_reach_the_bot() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| {
        if a.path == "/v1/audio/transcriptions" {
            let form = String::from_utf8_lossy(&a.raw).into_owned();
            assert!(form.contains("name=\"language\"\r\n\r\nid") && form.contains("filename=\"voice.ogg\""));
            return json!({ "text": " Berapa harganya? " });
        }
        json!(format!("{} {}", a.body["message_type"].as_str().unwrap(), a.body["text"].as_str().unwrap()))
    })
    .await;
    let listen = json!({ "url": format!("{}/v1", program.url), "key": "w", "language": "id" });
    let more = json!({ "listen": listen, "gateway_url": api.base });
    let id = bot(&mut api, json!({ "type": "http", "url": program.url }), more).await;
    assert_eq!(api.call("bots.get", json!({ "id": id })).await["listen_has_key"], true);
    let voice = Content::Voice { file: media("audio/ogg; codecs=opus"), view_once: false };
    api.whatsapp
        .deliver("shop", Inbound { raw: Some(b"OggS sound".to_vec()), ..received("V1", voice, None) })
        .await
        .unwrap();
    assert_eq!(answers(&api, 1).await, ["voice Berapa harganya?"]);
    assert_eq!(api.call("messages.get", json!({ "id": "V1" })).await["metadata"]["transcript"], "Berapa harganya?");
    let photo = Content::Image {
        file: media("image/jpeg"),
        caption: Some("This one".into()),
        view_once: false,
        compress: false,
    };
    api.whatsapp
        .deliver("shop", Inbound { raw: Some(sample("photo.jpg")), ..received("P1", photo, None) })
        .await
        .unwrap();
    assert_eq!(answers(&api, 2).await[1], "image This one");
    let file = program.last().body["files"][0].clone();
    assert_eq!(
        (&file["type"], &file["mime"], &file["base64"]),
        (&json!("image"), &json!("image/jpeg"), &json!(base64_of(&sample("photo.jpg"))))
    );
    // The link needs no key, and only this very link works.
    let link = file["url"].as_str().unwrap().to_owned();
    let got = reqwest::get(&link).await.unwrap();
    assert_eq!((got.status().as_u16(), got.headers()["content-type"].to_str().unwrap()), (200, "image/jpeg"));
    assert_eq!(got.bytes().await.unwrap(), sample("photo.jpg"));
    let own = api.call("messages.file_link", json!({ "id": "P1", "minutes": 5 })).await;
    assert!((290..=300).contains(&(own["until"].as_i64().unwrap() - now())), "{own}");
    let got = reqwest::get(format!("{}{}", api.base, own["url"].as_str().unwrap())).await.unwrap();
    assert_eq!(got.bytes().await.unwrap(), sample("photo.jpg"));
    let day_later = link.replacen(&(now() / 1000).to_string(), &(now() / 1000 + 90).to_string(), 1);
    let wrong = [link.replace("image%2Fjpeg", "text%2Fhtml"), day_later];
    for wrong in wrong.iter().filter(|w| **w != link) {
        assert_eq!(reqwest::get(wrong).await.unwrap().status(), 403, "{wrong}");
    }
}

#[tokio::test]
async fn a_bot_that_fails_says_why_and_nobody_waits_for_nothing() {
    let mut api = Api::linked().await;
    let program =
        Program::new(|_| json!({ "status": 500, "says": { "error": { "message": "The model is overloaded" } } })).await;
    let service = json!({ "type": "openai", "url": format!("{}/v1", program.url), "key": "sk-secret", "model": "m" });
    let id = bot(&mut api, service, json!({ "on_failure": "Somebody will write to you soon." })).await;
    say(&api, "M1", "Hi").await;
    assert_eq!(answers(&api, 1).await, ["Somebody will write to you soon."]);
    let shown = api.call("bots.get", json!({ "id": id })).await;
    assert!(shown["last_error"].as_str().unwrap().contains("The model is overloaded"), "{shown}");
    let failed = told(&mut api, "bot.failed").await;
    assert!(
        failed[0]["error"].as_str().unwrap().contains("with an error, 500")
            && !failed[0].to_string().contains("sk-secret")
    );
    // What cannot work is said when it is saved.
    for (wish, says) in [
        (json!({ "service": { "type": "http", "url": "bot.example.com" } }), "not a web address"),
        (json!({ "service": { "type": "typebot", "url": "https://t.id", "typebot": "" } }), "public name"),
        (json!({ "service": { "type": "openai" } }), "name the model"),
        (json!({ "service": { "type": "dialogflow", "key": "{}" } }), "private_key"),
        (json!({ "service": { "type": "smarterchild", "url": "https://t.id" } }), "unknown variant"),
        (json!({ "service": { "type": "http", "url": "https://t.id" }, "collect_seconds": 999 }), "at most 60"),
        (json!({ "service": { "type": "http", "url": "https://t.id" }, "nudge": { "after_minutes": 5 } }), "nudge"),
    ] {
        let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/bots", wish).await;
        assert!((status == 400 || status == 422) && answer.to_string().contains(says), "{says}: {status} {answer}");
    }
}

#[tokio::test]
async fn two_robots_do_not_talk_for_ever() {
    let mut api = Api::linked().await;
    let program = echo().await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({ "most_answers_per_hour": 3 })).await;
    for n in 0..5 {
        say(&api, &format!("L{n}"), "I am a robot").await;
    }
    until("the brake", async || !told(&mut api, "bot.paused").await.is_empty()).await;
    quiet(&api, 3).await;
    assert_eq!(told(&mut api, "bot.paused").await[0]["reason"], "too_many");
}

#[tokio::test]
async fn messages_in_a_row_get_one_answer() {
    let mut api = Api::linked().await;
    let program = echo().await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({ "collect_seconds": 1 })).await;
    let photo = Content::Image { file: media("image/jpeg"), caption: None, view_once: false, compress: false };
    let photo = Inbound { raw: Some(sample("photo.jpg")), ..received("M3", photo, None) };
    say(&api, "M1", "Hello").await;
    say(&api, "M2", "I have a question").await;
    api.whatsapp.deliver("shop", photo).await.unwrap();
    assert_eq!(answers(&api, 1).await, ["You said: Hello\nI have a question"]);
    assert_eq!(program.last().body["files"].as_array().unwrap().len(), 1, "with the picture");
    quiet(&api, 1).await;
    assert_eq!(program.count(), 1);
}

#[tokio::test]
async fn a_bot_starts_a_chat_and_can_be_tried_without_whatsapp() {
    let mut api = Api::linked().await;
    let program = Program::new(flow).await;
    let id = bot(&mut api, json!({ "type": "typebot", "url": program.url, "typebot": "my-flow" }), json!({})).await;
    let tried = api.call("bots.test", json!({ "id": id, "text": "Ana" })).await;
    assert_eq!(tried["steps"][0]["content"]["text"], "Hi Ana, choose:\n\n1. Prices\n2. Hours", "{tried}");
    let more = api.call("bots.test", json!({ "id": id, "text": "1", "conversation": tried["conversation"] })).await;
    assert_eq!(more["steps"][0]["content"]["text"], "One moment");
    assert_eq!(more["steps"].as_array().unwrap().last().unwrap()["type"], "end");
    assert!(sent(&api).is_empty() && told(&mut api, "bot.started").await.is_empty(), "nothing reached WhatsApp");
    // Other settings can be tried while the bot goes on with those it has.
    let draft = json!({ "id": id, "text": "Ana", "changes": { "choices": "buttons" } });
    let other = api.call("bots.test", draft).await;
    assert_eq!(other["steps"][0]["content"]["type"], "buttons", "{other}");
    assert_eq!(api.call("bots.get", json!({ "id": id })).await["choices"], "numbers", "nothing was saved");

    // The test follows the rules of the bot, so that nobody trusts an answer that no customer would get.
    let rules = json!({ "words": ["price"], "person_words": ["agent"] });
    let quiet = json!({ "id": id, "text": "Ana", "changes": rules });
    let quiet = api.call("bots.test", quiet).await;
    assert_eq!((&quiet["silent"], &quiet["steps"]), (&json!("words"), &json!([])), "{quiet}");
    let anyway = json!({ "id": id, "text": "Ana", "changes": rules, "anyway": true });
    let asked = api.call("bots.test", anyway).await;
    assert!(asked["silent"].is_null() && !asked["steps"].as_array().unwrap().is_empty());
    let more = json!({ "id": id, "text": "Agent", "changes": rules, "conversation": asked["conversation"] });
    assert_eq!(api.call("bots.test", more).await["steps"], json!([{ "type": "person" }]));

    let start = json!({ "id": id, "chat": FRIEND, "text": "Ana", "variables": { "order": "A-7" } });
    let talk = api.call("bots.start", start).await;
    assert_eq!((&talk["chat"], &talk["variables"]["order"]), (&json!(FRIEND_JID), &json!("A-7")));
    assert_eq!(answers(&api, 1).await, ["Hi Ana, choose:\n\n1. Prices\n2. Hours"]);
    api.call("contacts.save", json!({ "contact": FRIEND, "name": "Ana of the bakery" })).await;
    let all = api.call("bots.conversations", json!({})).await;
    assert_eq!(all[0]["name"], "Ana of the bakery", "a list of chats says who they are: {all}");
    assert_eq!(all[0]["bot_name"], "Helper", "and which bot is there: {all}");
    assert_eq!(api.call("bots.conversations", json!({ "chat": FRIEND })).await, all);
    assert_eq!(api.call("bots.conversations", json!({ "chat": "6281999999999" })).await, json!([]));
    let given =
        program.all().into_iter().rfind(|a| a.path.ends_with("startChat")).unwrap().body["prefilledVariables"].clone();
    assert_eq!((&given["order"], &given["phone"]), (&json!("A-7"), &json!(FRIEND)));
    let model = json!({ "id": id, "service": { "type": "openai", "model": "m" } });
    api.call("bots.update", model).await;
    let path = format!("/v1/devices/shop/bots/{id}/start");
    assert_eq!(
        api.ask("owner", "POST", &path, json!({ "chat": FRIEND })).await.0,
        400,
        "a model has nothing to say yet"
    );
}

#[tokio::test]
async fn a_bot_begins_by_the_clock() {
    let mut api = Api::linked().await;
    let program = Program::new(flow).await;
    let id = bot(&mut api, json!({ "type": "typebot", "url": program.url, "typebot": "my-flow" }), json!({})).await;
    let plan = |bot: Value| json!({ "to": FRIEND, "first_at": now(), "bot": bot });
    let made = plan(json!({ "id": id, "text": "Ana", "variables": { "order": "A-7" } }));
    let plan_id = api.call("schedules.create", made).await["id"].clone();
    assert_eq!(answers(&api, 1).await, ["Hi Ana, choose:\n\n1. Prices\n2. Hours"]);
    let given = program.all().into_iter().rfind(|a| a.path.ends_with("startChat")).unwrap().body;
    assert_eq!(given["prefilledVariables"]["order"], "A-7");
    until("the schedule is done", async || {
        api.call("schedules.get", json!({ "id": plan_id })).await["status"] == "completed"
    })
    .await;
    // What is wrong is said now, not on the day itself.
    let refused = async |api: &Api, plan: Value, why: &str| {
        let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/schedules", plan).await;
        assert!(status >= 400 && answer["error"]["message"].as_str().unwrap().contains(why), "{answer}");
    };
    refused(&api, plan(json!({ "id": "none" })), "There is no bot").await;
    let model = json!({ "id": id, "service": { "type": "openai", "model": "m" } });
    api.call("bots.update", model).await;
    refused(&api, plan(json!({ "id": id })), "only answers").await;
    let mut both = plan(json!({ "id": id, "text": "Hi" }));
    both["content"] = json!({ "type": "text", "text": "Hi" });
    refused(&api, both, "not both").await;
    refused(&api, json!({ "to": FRIEND, "first_at": now() }), "say what to send").await;
}

#[tokio::test]
async fn a_message_that_came_before_a_restart_is_still_answered() {
    let mut api = Api::linked().await;
    let slow = Arc::new(Mutex::new(true));
    let first = slow.clone();
    let program = Program::new(move |_| {
        let wait = if std::mem::take(&mut *first.lock()) { 60_000 } else { 0 };
        json!({ "wait_ms": wait, "says": { "text": "Here I am" } })
    })
    .await;
    bot(&mut api, json!({ "type": "http", "url": program.url }), json!({})).await;
    say(&api, "M1", "Hello?").await;
    until("the question", async || program.count() == 1).await;
    // The gateway stops while the program thinks, and starts again.
    assert!(tokio::time::timeout(std::time::Duration::from_secs(3), api.core.hang_up()).await.unwrap());
    assert!(api.core.bots_at_rest());
    let after = Arc::new(wavepost::engine::fake::Fake::default());
    let _core = Core::start(api.core.store.clone(), after.clone(), settings()).await.unwrap();
    until("the answer", async || !after.sent.lock().is_empty()).await;
    assert_eq!(after.sent.lock()[0].content.text(), Some("Here I am"));
}

#[tokio::test]
async fn the_practice_bot_answers_without_any_service() {
    let mut api = Api::linked().await;
    let id = bot(&mut api, json!({ "type": "practice" }), json!({})).await;
    say(&api, "M1", "Hi").await;
    assert!(answers(&api, 1).await[0].contains("I am a practice bot"));
    say(&api, "M2", "menu").await;
    assert!(answers(&api, 2).await[1].contains("2. Prices"));
    say(&api, "M3", "2").await;
    assert!(answers(&api, 3).await[2].contains("A cake is"));
    say(&api, "M4", "Do you deliver?").await;
    assert!(answers(&api, 4).await[3].starts_with("You wrote: Do you deliver?"));
    let tried = api.call("bots.test", json!({ "id": id, "text": "person" })).await;
    assert_eq!(tried["steps"].as_array().unwrap().last().unwrap()["type"], "person", "{tried}");
}

#[tokio::test]
async fn a_model_service_tells_which_models_it_has() {
    let mut api = Api::linked().await;
    let program = Program::new(|a| {
        if a.header("authorization") != "Bearer sk-right" {
            return json!({ "status": 401, "says": { "error": { "message": "Incorrect API key" } } });
        }
        let names = ["small", "big", "text-embedding-3", "whisper-1", "gpt-image-1", "sora-2"];
        json!({ "data": names.map(|id| json!({ "id": id })) })
    })
    .await;
    let url = format!("{}/v1", program.url);
    let service = |key: Value| json!({ "type": "openai", "url": url, "key": key, "model": "big" });
    let all = api.call("bots.models", json!({ "service": service(json!("sk-right")) })).await;
    assert_eq!(all, json!(["big", "small"]));
    assert_eq!(program.last().path, "/v1/models");
    let wrong = json!({ "service": service(json!("sk-wrong")) });
    let (status, answer) = api.ask("owner", "POST", "/v1/devices/shop/bots/models", wrong).await;
    assert!(status == 502 && answer.to_string().contains("with an error, 401"), "{status} {answer}");
    // The saved key of a bot is used, but never at another server.
    let id = bot(&mut api, service(json!("sk-right")), json!({})).await;
    assert_eq!(api.call("bots.models", json!({ "service": service(Value::Null), "bot": id })).await, all);
    let other = Program::new(|_| json!({ "data": [] })).await;
    let there = json!({ "type": "openai", "url": other.url });
    api.call("bots.models", json!({ "service": there, "bot": id })).await;
    assert_eq!(other.last().header("authorization"), "");
}

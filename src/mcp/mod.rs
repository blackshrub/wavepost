//! The operations as MCP tools at `/mcp`, over streamable HTTP. Every request stands alone, as MCP 2026-07-28 asks.
//! Clients of the versions before it start with `initialize` and get the same answers without a session.

pub mod pipe;
mod say;

use std::sync::Arc;

use axum::extract::Query;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Extension, Json, Router};
use jiff::tz::TimeZone;
use schemars::generate::SchemaSettings;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::core::{ApiError, Core};
use crate::ops::{Caller, Op, Registry, Scope, Verb};

const CURRENT: &str = "2026-07-28";
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const INSTRUCTIONS: &str = "Sends and reads WhatsApp messages for the linked numbers. Start with devices_list. Ask the person before you message someone new. To wait for an answer, call events_list with wait_seconds. Write a time as 2026-12-27T09:00:00+07:00.";

/// Our operations only change with a new version of the gateway, and what a key may see is private to it.
const FRESH_FOR_MS: u64 = 300_000;

fn supported() -> Vec<&'static str> {
    [CURRENT].into_iter().chain(EARLIER).collect()
}

struct Refusal {
    status: StatusCode,
    code: i64,
    message: String,
    data: Value,
}

impl Refusal {
    fn new(status: StatusCode, code: i64, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into(), data: Value::Null }
    }
}

/// A web page the person did not open must not reach a gateway on their own machine.
fn same_origin(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|v: &HeaderValue| v.to_str().ok());
    let Some(origin) = text(header::ORIGIN) else { return true };
    let host = text(header::HOST);
    origin.split_once("://").is_some_and(|(_, from)| Some(from) == host)
}

/// The version of this request. From 2026-07-28 on it is in the body and repeated in the headers, and both must agree.
fn version(headers: &HeaderMap, method: &str, params: &Value) -> Result<bool, Refusal> {
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let told = params.pointer("/_meta/io.modelcontextprotocol~1protocolVersion").and_then(Value::as_str);
    let Some(told) = told else { return Ok(false) };
    if told != CURRENT && !EARLIER.contains(&told) {
        let mut refusal = Refusal::new(StatusCode::BAD_REQUEST, -32022, "Unsupported protocol version");
        refusal.data = json!({ "supported": supported(), "requested": told });
        return Err(refusal);
    }
    if told != CURRENT {
        return Ok(false);
    }
    let name = params.get("name").and_then(Value::as_str).filter(|_| method == "tools/call");
    for (field, expected) in [("mcp-protocol-version", Some(told)), ("mcp-method", Some(method)), ("mcp-name", name)] {
        if expected.is_some() && header(field) != expected {
            let text = format!("The header {field} does not match the request.");
            return Err(Refusal::new(StatusCode::BAD_REQUEST, -32020, text));
        }
    }
    Ok(true)
}

#[derive(Deserialize)]
struct Choice {
    /// Only the tools of these areas, such as `messages,contacts`. A short list helps a model choose well.
    areas: Option<String>,
    /// Where the times of answers are, such as `Europe/London`. UTC when left out.
    timezone: Option<String>,
    /// Where the client reaches this gateway, for links to files.
    #[serde(skip)]
    home: String,
}

impl Choice {
    fn zone(&self) -> Result<TimeZone, Refusal> {
        let Some(name) = self.timezone.as_deref().filter(|name| !name.is_empty()) else { return Ok(TimeZone::UTC) };
        TimeZone::get(name).map_err(|_| {
            let text = format!("There is no time zone \"{name}\". Write it as Europe/London.");
            Refusal::new(StatusCode::BAD_REQUEST, -32602, text)
        })
    }
}

fn tool_name(op: &Op) -> String {
    op.name.replace('.', "_")
}

fn tool(op: &Op) -> Value {
    let mut generator = SchemaSettings::draft2020_12().with(|s| s.inline_subschemas = true).into_generator();
    let mut schema = (op.input)(&mut generator).to_value();
    if let Some(object) = schema.as_object_mut() {
        object.remove("title");
        object.remove("description");
        object.insert("type".into(), "object".into());
        let fields = object.entry("properties").or_insert_with(|| json!({}));
        if op.takes_device() {
            let text = "The id of the device to use. Leave it out when there is only one.";
            fields["device"] = json!({ "type": "string", "description": text });
        }
    }
    say::describe_times(&mut schema);
    json!({
        "name": tool_name(op),
        "description": op.summary,
        "inputSchema": schema,
        "annotations": {
            "readOnlyHint": op.scope == Scope::Read && op.verb == Verb::Get,
            // Ending a live stream deletes nothing.
            "destructiveHint": op.scope == Scope::Delete || (op.verb == Verb::Delete && op.scope != Scope::Read),
            "idempotentHint": matches!(op.verb, Verb::Get | Verb::Put | Verb::Delete),
        },
    })
}

/// What to do next, in the words of the tools. The answers of the API name its own paths and headers.
fn advice(core: &Core, caller: &Caller, e: &ApiError) -> String {
    let mut known = core.line_ids();
    known.retain(|id| caller.may_use(id).is_ok());
    known.sort();
    let todo = match (e.code, known.is_empty()) {
        ("DEVICE_ID_REQUIRED" | "DEVICE_NOT_FOUND", true) => "There is no device yet. devices_create makes one.",
        ("DEVICE_ID_REQUIRED" | "DEVICE_NOT_FOUND", false) => {
            return format!("{}: Name one of these in the field `device`: {}.", e.code, known.join(", "));
        }
        ("DEVICE_STOPPED", _) => "This device is stopped. devices_start starts it.",
        _ => return format!("{}: {}", e.code, e.message),
    };
    format!("{}: {todo}", e.code)
}

async fn call(
    registry: &Registry,
    core: Arc<Core>,
    caller: Caller,
    zone: &TimeZone,
    home: &str,
    params: &Value,
) -> Result<Value, Refusal> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
    let op = registry.ops().iter().find(|op| op.is_tool && tool_name(op) == name);
    let op = op.ok_or_else(|| Refusal::new(StatusCode::OK, -32602, format!("There is no tool \"{name}\".")))?;
    let mut input = params.get("arguments").and_then(Value::as_object).cloned().unwrap_or_default();
    say::times(&mut input, zone);
    let mut answer = registry.call(op, core.clone(), caller.clone(), None, input).await;
    if let Ok(about) = &answer
        && op.is_file
    {
        match say::file(&core, home, about).await {
            Ok(content) => return Ok(json!({ "content": content })),
            Err(e) => answer = Err(e),
        }
    }
    Ok(match answer {
        Ok(mut value) => {
            say::plain(&mut value, zone);
            let note = say::fit(&mut value);
            let mut content = vec![json!({ "type": "text", "text": value.to_string() })];
            content.extend(note.map(|note| json!({ "type": "text", "text": note })));
            let structured = if value.is_object() { value } else { json!({ "result": value }) };
            json!({ "content": content, "structuredContent": structured })
        }
        // A refused call is an answer the model can act on, not a protocol error.
        Err(e) => {
            json!({ "content": [{ "type": "text", "text": advice(&core, &caller, &e) }], "isError": true })
        }
    })
}

async fn result(
    registry: &Registry,
    core: Arc<Core>,
    caller: Caller,
    choice: &Choice,
    method: &str,
    params: &Value,
    current: bool,
) -> Result<Value, Refusal> {
    match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
            Ok(json!({
                "protocolVersion": EARLIER.iter().find(|v| **v == asked).unwrap_or(&EARLIER[0]),
                "capabilities": { "tools": {} },
                "serverInfo": server(),
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "server/discover" => Ok(json!({
            "supportedVersions": supported(),
            "capabilities": { "tools": {} },
            "instructions": INSTRUCTIONS,
            "ttlMs": FRESH_FOR_MS,
            "cacheScope": "public",
        })),
        "tools/list" => {
            let areas: Option<Vec<&str>> = choice.areas.as_deref().map(|a| a.split(',').map(str::trim).collect());
            let shown = registry.ops().iter().filter(|op| {
                op.is_tool
                    && caller.may_run(op).is_ok()
                    && areas.as_ref().is_none_or(|areas| areas.contains(&op.area()))
            });
            let mut list = json!({ "tools": shown.map(tool).collect::<Vec<_>>() });
            if current {
                list["ttlMs"] = FRESH_FOR_MS.into();
                list["cacheScope"] = "private".into();
            }
            Ok(list)
        }
        "tools/call" => call(registry, core, caller, &choice.zone()?, &choice.home, params).await,
        other => {
            let status = if current { StatusCode::NOT_FOUND } else { StatusCode::OK };
            Err(Refusal::new(status, -32601, format!("This server has no method \"{other}\".")))
        }
    }
}

fn server() -> Value {
    json!({ "name": "wavepost", "title": "WavePost", "version": env!("CARGO_PKG_VERSION") })
}

async fn answer(
    registry: Arc<Registry>,
    core: Arc<Core>,
    caller: Caller,
    choice: Choice,
    headers: HeaderMap,
    request: Map<String, Value>,
) -> Response {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(id) = request.get("id").filter(|id| !id.is_null()).cloned() else {
        return StatusCode::ACCEPTED.into_response();
    };
    let params = request.get("params").cloned().unwrap_or_default();
    let method = request.get("method").and_then(Value::as_str).unwrap_or_default();
    let outcome = match version(&headers, method, &params) {
        Ok(current) => result(&registry, core, caller, &choice, method, &params, current).await.map(|r| (r, current)),
        Err(refusal) => Err(refusal),
    };
    match outcome {
        Ok((mut result, current)) => {
            if current {
                result["resultType"] = "complete".into();
                result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server() });
            }
            Json(json!({ "jsonrpc": "2.0", "id": id, "result": result })).into_response()
        }
        Err(refusal) => {
            let mut error = json!({ "code": refusal.code, "message": refusal.message });
            if !refusal.data.is_null() {
                error["data"] = refusal.data;
            }
            (refusal.status, Json(json!({ "jsonrpc": "2.0", "id": id, "error": error }))).into_response()
        }
    }
}

pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let handle = move |Extension(caller): Extension<Caller>,
                       Query(choice): Query<Choice>,
                       headers: HeaderMap,
                       Json(request): Json<Map<String, Value>>| {
        let choice = Choice { home: crate::gowa::base(&headers), ..choice };
        answer(registry.clone(), core.clone(), caller, choice, headers, request)
    };
    Router::new().route("/mcp", post(handle))
}

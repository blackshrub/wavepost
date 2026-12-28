//! GOWA's REST contract, so its clients can switch by changing the address. Every path here is a translation around the
//! operations in `ops`, which also check what the API key may do.

pub mod calls;
mod chatwoot;
mod devices;
pub mod event;
mod groups;
mod keys;
mod people;
mod send;
pub mod socket;

use std::sync::Arc;

use axum::extract::{FromRequest, Multipart, RawPathParams, Request};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use axum::{Extension, Json, Router};
use futures_util::TryStreamExt;
use futures_util::future::BoxFuture;
use serde_json::{Map, Value, json};

use crate::core::{ApiError, Core};
use crate::ops::{Caller, Registry, Scope};

const BODY_LIMIT: usize = 64 * 1024 * 1024;

/// One request, with its path, query and body as one set of fields.
#[derive(Clone)]
pub(crate) struct Ask {
    pub core: Arc<Core>,
    registry: Arc<Registry>,
    pub caller: Caller,
    pub device: Option<String>,
    pub key: Option<String>,
    /// From the start of a call, for its files and recording.
    call_token: Option<String>,
    /// The address the client used, for links in answers.
    pub base: String,
    pub fields: Map<String, Value>,
}

enum Reply {
    Done(String, Value),
    Raw(Response),
}

type Answer = Result<Reply, ApiError>;

fn done(message: impl Into<String>, results: Value) -> Answer {
    Ok(Reply::Done(message.into(), results))
}

pub(crate) fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

/// GOWA leaves out what it does not know, where we write null.
pub(crate) fn known(value: Value) -> Value {
    match value {
        Value::Object(fields) => {
            fields.into_iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k, known(v))).collect::<Map<_, _>>().into()
        }
        Value::Array(items) => items.into_iter().map(known).collect(),
        other => other,
    }
}

/// Unix seconds as GOWA writes times.
fn time(value: &Value) -> Value {
    value.as_i64().map_or(Value::Null, |at| crate::webhook::rfc3339(at).into())
}

/// Stands for the number that is linked now, without telling it. Another number on the same device gives another one.
fn sender_ref(device: &Value) -> Option<String> {
    use sha2::{Digest, Sha256};
    let jid = device["jid"].as_str()?;
    Some(hex::encode(Sha256::digest(format!("sender\n{}\n{jid}", word(&device["id"])))))
}

pub(crate) fn word(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

pub(crate) fn rows(value: Value) -> Vec<Value> {
    match value {
        Value::Array(rows) => rows,
        _ => Vec::new(),
    }
}

impl Ask {
    /// Runs one of our operations with the rights of this caller.
    pub async fn call(&self, name: &str, input: Value) -> Result<Value, ApiError> {
        let op = self.registry.find(name).ok_or_else(|| anyhow::anyhow!("no operation {name}"))?;
        let mut fields = Map::new();
        if let Value::Object(input) = input {
            fields = input.into_iter().filter(|(_, v)| !v.is_null()).collect();
        }
        if op.takes_device()
            && let Some(device) = &self.device
        {
            fields.insert("device".into(), device.as_str().into());
        }
        // One request here can need the same operation twice, which is no repetition.
        let key = self.key.clone().filter(|_| op.keeps_limits || op.name == "schedules.create");
        self.registry.call(op, self.core.clone(), self.caller.clone(), key, fields).await
    }

    /// The numbers that live in this program. On several machines the door joins the lists of all.
    pub async fn own_devices(&self) -> Result<Vec<Value>, ApiError> {
        let op = self.registry.find("devices.list").ok_or_else(|| anyhow::anyhow!("no operation devices.list"))?;
        self.registry.run(op, self.core.clone(), self.caller.clone(), None, Map::new(), true).await.map(rows)
    }

    /// The device this request is about, for the few answers that need more than an operation gives.
    pub fn device(&self) -> Result<String, ApiError> {
        self.core.device_for(&self.caller, self.device.as_deref())
    }

    pub fn text(&self, name: &str) -> Option<String> {
        match self.fields.get(name)? {
            Value::String(text) => Some(text.trim()).filter(|t| !t.is_empty()).map(str::to_owned),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(on) => Some(on.to_string()),
            _ => None,
        }
    }

    pub fn need(&self, name: &str) -> Result<String, ApiError> {
        self.text(name).ok_or_else(|| wrong(format!("{name}: cannot be blank.")))
    }

    pub fn flag(&self, name: &str) -> Option<bool> {
        match self.text(name)?.to_ascii_lowercase().as_str() {
            "true" | "1" | "on" | "yes" => Some(true),
            _ => Some(false),
        }
    }

    pub fn is(&self, name: &str) -> bool {
        self.flag(name).unwrap_or(false)
    }

    pub fn number(&self, name: &str) -> Result<Option<i64>, ApiError> {
        let Some(text) = self.text(name) else { return Ok(None) };
        text.parse().map(Some).map_err(|_| wrong(format!("{name}: must be an integer.")))
    }

    /// An array, repeated form fields, JSON in a text field, or words between commas.
    pub fn list(&self, name: &str) -> Vec<String> {
        let text = |v: &Value| match v {
            Value::String(text) => text.trim().to_owned(),
            other => other.to_string(),
        };
        let from = |items: &[Value]| items.iter().map(text).filter(|t| !t.is_empty()).collect();
        match self.fields.get(name) {
            Some(Value::Array(items)) => from(items),
            Some(Value::String(one)) if one.trim_start().starts_with('[') => {
                serde_json::from_str::<Vec<Value>>(one).map(|items| from(&items)).unwrap_or_default()
            }
            Some(Value::String(one)) => one.split(',').map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect(),
            _ => Vec::new(),
        }
    }

    /// An uploaded file, or the address in `<name>_url`.
    fn file(&self, name: &str) -> Option<Value> {
        if let Some(file @ Value::Object(_)) = self.fields.get(name) {
            return Some(file.clone());
        }
        self.text(&format!("{name}_url")).or_else(|| self.text(name)).map(|url| match url.strip_prefix("data:") {
            Some(data) => json!({ "base64": data.split_once(',').map_or(data, |(_, bytes)| bytes) }),
            None => json!({ "url": url }),
        })
    }

    /// One page of a complete list. Everything when no limit was asked for.
    fn page(&self, items: Vec<Value>) -> Result<Value, ApiError> {
        let (total, offset) = (items.len(), self.offset()?);
        let limit = self.number("limit")?.filter(|l| *l > 0).map_or(total, |l| l as usize);
        let data: Vec<Value> = items.into_iter().skip(offset as usize).take(limit).collect();
        Ok(json!({ "data": data, "pagination": { "limit": limit, "offset": offset, "total": total } }))
    }

    fn offset(&self) -> Result<i64, ApiError> {
        Ok(self.number("offset")?.unwrap_or(0).max(0))
    }

    fn limit(&self, otherwise: i64) -> Result<i64, ApiError> {
        match self.number("limit")? {
            Some(limit) if limit < 1 => Err(wrong("limit: must be no less than 1.")),
            limit => Ok(limit.unwrap_or(otherwise)),
        }
    }
}

type Run = fn(Ask) -> BoxFuture<'static, Answer>;

struct Route {
    verb: MethodFilter,
    path: &'static str,
    run: Run,
}

/// `Verb "/path" function;` for every path.
macro_rules! routes {
    ($( $verb:ident $path:literal $run:path; )*) => {
        vec![ $( $crate::gowa::Route {
            verb: axum::routing::MethodFilter::$verb, path: $path, run: |ask| Box::pin($run(ask)),
        } ),* ]
    };
}
use routes;

fn put(fields: &mut Map<String, Value>, name: String, value: Value) {
    let name = name.trim_end_matches("[]").to_owned();
    match fields.remove(&name) {
        None => fields.insert(name, value),
        Some(Value::Array(mut many)) => {
            many.push(value);
            fields.insert(name, Value::Array(many))
        }
        Some(first) => fields.insert(name, Value::Array(vec![first, value])),
    };
}

/// JSON, a form, or a form with files, which go to disk while they arrive.
async fn body(core: &Core, request: Request) -> Result<Map<String, Value>, ApiError> {
    let invalid = |why: String| wrong(format!("The request is not valid: {why}"));
    let kind = request.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
    let mut fields = Map::new();
    if kind.starts_with("multipart/form-data") {
        let mut form = Multipart::from_request(request, &()).await.map_err(|e| invalid(e.body_text()))?;
        while let Some(field) = form.next_field().await.map_err(|e| invalid(e.body_text()))? {
            let name = field.name().unwrap_or_default().to_owned();
            let value = match field.file_name().map(str::to_owned) {
                // A form in a browser sends an empty file for a field nobody filled.
                Some(file) if file.is_empty() => continue,
                Some(file) => {
                    let id = core.media.receive(field.map_err(|e| wrong(e.body_text()))).await?;
                    json!({ "id": id, "name": file })
                }
                None => field.text().await.map_err(|e| invalid(e.body_text()))?.into(),
            };
            put(&mut fields, name, value);
        }
        return Ok(fields);
    }
    let bytes = axum::body::to_bytes(request.into_body(), BODY_LIMIT)
        .await
        .map_err(|_| ApiError::new(413, "BODY_TOO_LARGE", "The body is larger than 64 MB. Send files as a form."))?;
    if bytes.is_empty() {
        return Ok(fields);
    }
    if kind.starts_with("application/x-www-form-urlencoded") {
        let pairs: Vec<(String, String)> = serde_urlencoded::from_bytes(&bytes).map_err(|e| invalid(e.to_string()))?;
        pairs.into_iter().for_each(|(name, value)| put(&mut fields, name, value.into()));
        return Ok(fields);
    }
    match serde_json::from_slice(&bytes).map_err(|e| invalid(crate::ops::json_fault(&e)))? {
        Value::Object(object) => Ok(object),
        Value::Null => Ok(fields),
        _ => Err(invalid("the body must be a JSON object".into())),
    }
}

/// The address a browser or client used, also behind a proxy.
pub(crate) fn base(headers: &HeaderMap) -> String {
    let read = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let scheme = read("x-forwarded-proto").unwrap_or("http");
    let host = read("x-forwarded-host").or(read("host")).unwrap_or("localhost");
    format!("{scheme}://{host}")
}

pub(crate) async fn ask(
    core: Arc<Core>,
    registry: Arc<Registry>,
    caller: Caller,
    path: RawPathParams,
    request: Request,
) -> Result<Ask, ApiError> {
    let headers = request.headers().clone();
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).filter(|v| !v.trim().is_empty());
    let query: Vec<(String, String)> = serde_urlencoded::from_str(request.uri().query().unwrap_or_default())
        .map_err(|e| wrong(format!("The request is not valid: {e}")))?;
    let mut device = header("x-device-id").map(|d| d.trim().to_owned());
    let mut fields = body(&core, request).await?;
    // What stands in the query wins from the body, and the path from both.
    let mut asked = Map::new();
    query.into_iter().for_each(|(name, value)| put(&mut asked, name, value.into()));
    fields.extend(asked);
    for (name, value) in &path {
        fields.insert(name.into(), value.into());
    }
    let named = fields.get("device_id").and_then(Value::as_str).filter(|d| !d.is_empty()).map(str::to_owned);
    // The path names the device itself, everywhere else the header goes first.
    if path.iter().any(|(name, _)| name == "device_id") || device.is_none() {
        device = named.or(device);
    }
    let key = header("idempotency-key").map(str::to_owned);
    let call_token = header("x-call-token").map(str::to_owned);
    Ok(Ask { core, registry, caller, device, key, call_token, base: base(&headers), fields })
}

fn all() -> Vec<Route> {
    [
        devices::routes(),
        keys::routes(),
        send::routes(),
        people::routes(),
        calls::routes(),
        groups::routes(),
        chatwoot::routes(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Expects a `Caller` in the request, put there by the access check.
pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let mut router = Router::new();
    for Route { verb, path, run } in all() {
        let (registry, core) = (registry.clone(), core.clone());
        let answer = move |Extension(caller): Extension<Caller>, path: RawPathParams, request: Request| {
            let (registry, core) = (registry.clone(), core.clone());
            async move {
                let answer = match ask(core, registry, caller, path, request).await {
                    Ok(ask) => run(ask).await,
                    Err(e) => Err(e),
                };
                match answer {
                    Ok(Reply::Done(message, results)) => {
                        let body = json!({ "code": "SUCCESS", "message": message, "results": results });
                        Json(known(body)).into_response()
                    }
                    Ok(Reply::Raw(answer)) => answer,
                    Err(e) => {
                        let status = StatusCode::from_u16(e.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                        (status, Json(json!({ "code": e.code, "message": e.message }))).into_response()
                    }
                }
            }
        };
        router = router.route(path, on(verb, answer));
    }
    router.layer(axum::extract::DefaultBodyLimit::disable())
}

/// For answers about the server as a whole.
fn owner(ask: &Ask) -> Result<(), ApiError> {
    ask.caller.may(Scope::Admin)
}

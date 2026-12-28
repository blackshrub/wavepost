//! WuzAPI's REST contract, so its clients can switch by changing the address. Some of its paths are GOWA's as well, with
//! other fields. What tells them apart is the header `token`, which every request of a client of WuzAPI has: `theirs`
//! puts `/wuzapi` in front of such a request before anything looks at its path. Every path here is a translation around
//! the operations in `ops`, which also check what the API key may do.

pub(crate) mod admin;
mod chats;
pub mod event;
mod groups;
mod people;
mod send;
pub(crate) mod session;

use std::sync::Arc;

use axum::extract::{RawPathParams, Request};
use axum::http::uri::{PathAndQuery, Uri};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use axum::{Extension, Json, Router};
use futures_util::future::BoxFuture;
use serde_json::{Map, Value, json};

use crate::core::{ApiError, Core};
use crate::gowa::{Ask, ask, word, wrong};
use crate::ops::{Caller, Registry};

pub const PREFIX: &str = "/wuzapi";

type Answer = Result<Value, ApiError>;

struct Route {
    verb: Method,
    path: &'static str,
    run: fn(Ask) -> BoxFuture<'static, Answer>,
}

/// `VERB "/path" function;` for every path.
macro_rules! routes {
    ($( $verb:ident $path:literal $run:path; )*) => {
        vec![ $( Route { verb: Method::$verb, path: $path, run: |ask| Box::pin($run(ask)) } ),* ]
    };
}

fn all() -> Vec<Route> {
    routes! {
        GET "/admin/users" admin::list;
        POST "/admin/users" admin::add;
        GET "/admin/users/{id}" admin::list;
        PUT "/admin/users/{id}" admin::change;
        DELETE "/admin/users/{id}" admin::delete;
        DELETE "/admin/users/{id}/full" admin::delete;
        DELETE "/admin/users/{id}/preserve-devices" admin::keep_link;
        POST "/session/connect" session::connect;
        POST "/session/disconnect" session::disconnect;
        POST "/session/logout" session::logout;
        GET "/session/status" session::status;
        GET "/session/qr" session::qr;
        POST "/session/pairphone" session::pair;
        POST "/session/proxy" session::set_proxy;
        POST "/session/hmac/config" session::set_hmac;
        GET "/session/hmac/config" session::hmac;
        DELETE "/session/hmac/config" session::remove_hmac;
        GET "/webhook" session::webhook;
        POST "/webhook" session::set_webhook;
        PUT "/webhook" session::change_webhook;
        DELETE "/webhook" session::remove_webhook;
        POST "/chat/send/text" send::text;
        POST "/chat/send/image" send::image;
        POST "/chat/send/audio" send::audio;
        POST "/chat/send/voice" send::voice;
        POST "/chat/send/document" send::document;
        POST "/chat/send/video" send::video;
        POST "/chat/send/sticker" send::sticker;
        POST "/chat/send/location" send::location;
        POST "/chat/send/contact" send::contact;
        POST "/chat/send/poll" send::poll;
        POST "/chat/send/list" send::list;
        POST "/chat/send/buttons" send::buttons;
        POST "/chat/send/edit" send::edit;
        POST "/chat/react" send::react;
        POST "/chat/delete" send::delete;
        POST "/chat/markread" chats::read;
        POST "/chat/markplayed" chats::played;
        POST "/chat/presence" chats::presence;
        POST "/chat/archive" chats::archive;
        GET "/chat/history" chats::history;
        POST "/chat/downloadimage" chats::image;
        POST "/chat/downloadvideo" chats::video;
        POST "/chat/downloadaudio" chats::audio;
        POST "/chat/downloaddocument" chats::document;
        POST "/chat/downloadsticker" chats::sticker;
        POST "/user/check" people::check;
        POST "/user/info" people::info;
        POST "/user/avatar" people::avatar;
        GET "/user/contacts" people::contacts;
        GET "/user/lid/{jid}" people::lid;
        POST "/user/presence" people::presence;
        POST "/user/block" people::block;
        POST "/user/unblock" people::unblock;
        GET "/user/blocklist" people::blocked;
        POST "/status/set/text" people::about;
        POST "/call/reject" people::reject;
        GET "/group/list" groups::list;
        GET "/group/info" groups::info;
        GET "/group/invitelink" groups::invite;
        POST "/group/create" groups::create;
        POST "/group/join" groups::join;
        POST "/group/inviteinfo" groups::preview;
        POST "/group/leave" groups::leave;
        POST "/group/name" groups::name;
        POST "/group/topic" groups::topic;
        POST "/group/photo" groups::photo;
        POST "/group/photo/remove" groups::remove_photo;
        POST "/group/announce" groups::announce;
        POST "/group/locked" groups::locked;
        POST "/group/ephemeral" groups::ephemeral;
        POST "/group/updateparticipants" groups::people;
    }
}

/// Whether a path of this contract is meant. Braces stand for one part.
fn fits(pattern: &str, path: &str) -> bool {
    let (mut wanted, mut parts) = (pattern.split('/'), path.trim_end_matches('/').split('/'));
    loop {
        match (wanted.next(), parts.next()) {
            (None, None) => return true,
            (Some(w), Some(p)) if w == p || (w.starts_with('{') && !p.is_empty()) => {}
            _ => return false,
        }
    }
}

/// Whether the client of WuzAPI wrote this: its users have a token, and its admin sends his bare.
fn is_theirs(path: &str, query: &str, headers: &HeaderMap) -> bool {
    if path.starts_with("/admin/") {
        return headers.contains_key(header::AUTHORIZATION);
    }
    headers.contains_key("token") || query.split('&').any(|part| part.starts_with("token="))
}

/// Puts the prefix in front of a request from a client of WuzAPI, and its token where the access check looks for it.
/// `base` is the path before all of ours.
pub fn theirs(request: &mut Request, base: &str) {
    if let Some((uri, key)) = meant(request.uri(), request.method(), request.headers(), base) {
        *request.uri_mut() = uri;
        if let Some(key) = key {
            request.headers_mut().insert(header::AUTHORIZATION, key);
        }
    }
}

fn meant(uri: &Uri, method: &Method, headers: &HeaderMap, base: &str) -> Option<(Uri, Option<HeaderValue>)> {
    let path = uri.path().strip_prefix(base).filter(|p| p.starts_with('/'))?;
    let query = uri.query().unwrap_or_default();
    let first = path.split('/').nth(1).unwrap_or_default();
    // Nearly every request ends here, before the long list.
    if !matches!(first, "admin" | "session" | "webhook" | "chat" | "user" | "status" | "call" | "group")
        || !is_theirs(path, query, headers)
        || !all().iter().any(|route| route.verb == *method && fits(route.path, path))
    {
        return None;
    }
    let bare = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).filter(|v| !v.trim().contains(' '));
    let bare = bare.map(|token| token.trim().to_owned());
    let named = || {
        let all: Vec<(String, String)> = serde_urlencoded::from_str(query).unwrap_or_default();
        all.into_iter().find(|(name, _)| name == "token").map(|(_, token)| token)
    };
    // The header `token` is one that the access check knows.
    let secret = if first == "admin" { bare } else { named().filter(|_| !headers.contains_key("token")) };
    let whole = format!("{base}{PREFIX}{path}{}{query}", if query.is_empty() { "" } else { "?" });
    let mut parts = uri.clone().into_parts();
    parts.path_and_query = Some(whole.parse::<PathAndQuery>().ok()?);
    Some((Uri::from_parts(parts).ok()?, secret.and_then(|s| HeaderValue::from_str(&format!("Bearer {s}")).ok())))
}

fn answered(status: u16, told: Value) -> Response {
    (StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), Json(told)).into_response()
}

fn refusal(status: u16, message: &str) -> Response {
    answered(status, json!({ "code": status, "error": message, "success": false }))
}

/// Our errors with the numbers and words its clients look at.
fn refused(e: &ApiError) -> Response {
    match e.code {
        "DEVICE_NOT_READY" | "DEVICE_NOT_LINKED" => refusal(500, "no session"),
        "DEVICE_NOT_FOUND" => refusal(404, "user not found"),
        "DEVICE_ALREADY_EXISTS" => refusal(409, "user with this name already exists"),
        _ => refusal(e.status, &e.message),
    }
}

/// The answer to a client of WuzAPI whose token is missing or wrong.
pub fn unauthorized(path: &str) -> Option<Response> {
    path.starts_with("/wuzapi/").then(|| refusal(401, "unauthorized"))
}

/// A field that has to be there, under the name WuzAPI gives it in its error.
fn need(ask: &Ask, name: &str) -> Result<String, ApiError> {
    ask.text(&name.to_ascii_lowercase()).ok_or_else(|| wrong(format!("missing {name} in Payload")))
}

/// WuzAPI answers after WhatsApp did, so nothing waits here for a connection that is away.
fn ready(ask: &Ask) -> Result<String, ApiError> {
    let device = ask.device()?;
    if ask.core.is_online(&device) { Ok(device) } else { Err(ApiError::new(500, "NO_SESSION", "no session")) }
}

/// Its programs read the names of fields without regard to capitals, also those inside.
fn lower(value: Value) -> Value {
    match value {
        Value::Object(fields) => {
            let one = |(name, value): (String, Value)| (name.to_ascii_lowercase(), lower(value));
            fields.into_iter().map(one).collect::<Map<_, _>>().into()
        }
        Value::Array(items) => items.into_iter().map(lower).collect(),
        other => other,
    }
}

/// `{Details: ...}`, which most of its answers are.
fn done(details: &str) -> Value {
    json!({ "Details": details })
}

/// Expects a `Caller` in the request, put there by the access check.
pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let mut router = Router::new();
    for Route { verb, path, run } in all() {
        let (registry, core) = (registry.clone(), core.clone());
        let created = verb == Method::POST && path == "/admin/users";
        let answer = move |Extension(caller): Extension<Caller>, params: RawPathParams, request: Request| {
            let (registry, core) = (registry.clone(), core.clone());
            async move {
                let mut asked = match ask(core, registry, caller, params, request).await {
                    Ok(asked) => asked,
                    Err(_) => return refusal(400, "could not decode Payload"),
                };
                if let Value::Object(fields) = lower(Value::Object(std::mem::take(&mut asked.fields))) {
                    asked.fields = fields;
                }
                if path.starts_with("/admin/") {
                    let id = asked.text("id").filter(|_| path.contains("{id}")).unwrap_or_default();
                    asked.device = Some(session::device_of(&asked.core, &id)).filter(|d| !d.is_empty());
                }
                match run(asked).await {
                    Ok(told) if !told["message"].is_null() && path.starts_with("/admin/") => answered(200, told),
                    Ok(told) => {
                        let status = if created { 201 } else { 200 };
                        answered(status, json!({ "code": status, "data": told, "success": true }))
                    }
                    Err(e) => refused(&e),
                }
            }
        };
        let verb = MethodFilter::try_from(verb).expect("a usual verb");
        router = router.route(&format!("{PREFIX}{path}"), on(verb, answer));
    }
    router.layer(axum::extract::DefaultBodyLimit::disable())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(line: &str, headers: &[(&'static str, &str)]) -> (String, Option<String>) {
        let (verb, path) = line.split_once(' ').unwrap();
        let request = Request::builder().method(verb).uri(path);
        let request = headers.iter().fold(request, |request, (name, value)| request.header(*name, *value));
        let mut request = request.body(axum::body::Body::empty()).unwrap();
        theirs(&mut request, "/wa");
        let key = request.headers().get("authorization").map(|v| v.to_str().unwrap().to_owned());
        (request.uri().to_string(), key)
    }

    #[test]
    fn only_a_request_with_a_token_is_one_for_wuzapi() {
        let token = [("token", "abc")];
        assert_eq!(asked("POST /wa/group/name", &token).0, "/wa/wuzapi/group/name");
        assert_eq!(asked("GET /wa/user/lid/447700900123", &token).0, "/wa/wuzapi/user/lid/447700900123");
        // The same paths without it are GOWA's.
        assert_eq!(asked("POST /wa/group/name", &[]).0, "/wa/group/name");
        // What WuzAPI does not have stays what it is, also with a token.
        assert_eq!(asked("GET /wa/user/info?phone=1", &token).0, "/wa/user/info?phone=1");
        assert_eq!(asked("POST /group/name", &token).0, "/group/name");
    }

    #[test]
    fn a_token_in_the_address_or_of_the_admin_is_found() {
        let found = asked("GET /wa/session/status?token=a%2Fb", &[]);
        assert_eq!(
            (found.0.as_str(), found.1.as_deref()),
            ("/wa/wuzapi/session/status?token=a%2Fb", Some("Bearer a/b"))
        );
        let found = asked("GET /wa/admin/users", &[("authorization", "secret")]);
        assert_eq!((found.0.as_str(), found.1.as_deref()), ("/wa/wuzapi/admin/users", Some("Bearer secret")));
        let found = asked("GET /wa/admin/users", &[("authorization", "Bearer secret")]);
        assert_eq!(found.1.as_deref(), Some("Bearer secret"));
    }
}

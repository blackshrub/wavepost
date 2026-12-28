//! WAHA's REST contract, so its clients can switch by changing the address. The name of a session is the id of a device.
//! WAHA answers differently for each of its engines; these are the answers of NOWEB, with the id of a message in front.
//! Every path here is a translation around the operations in `ops`, which also check what the API key may do.

mod chats;
pub mod event;
mod groups;
pub(crate) mod message;
pub(crate) mod send;
pub(crate) mod session;

use std::sync::Arc;

use axum::extract::{RawPathParams, Request};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use axum::{Extension, Json, Router};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

use crate::core::{ApiError, Core};
use crate::gowa::{Ask, ask, word, wrong};
use crate::ops::{Caller, Registry};

/// The version whose contract this is.
const VERSION: &str = "2026.11.1";
/// The session of a request that names none.
const DEFAULT: &str = "default";

type Answer = Result<Value, ApiError>;

struct Route {
    verb: MethodFilter,
    path: &'static str,
    status: u16,
    run: fn(Ask) -> BoxFuture<'static, Answer>,
}

/// `Verb "/path" status function;` for every path.
macro_rules! routes {
    ($( $verb:ident $path:literal $status:literal $run:path; )*) => {
        vec![ $( Route { verb: MethodFilter::$verb, path: $path, status: $status, run: |ask| Box::pin($run(ask)) } ),* ]
    };
}

fn all() -> Vec<Route> {
    routes! {
        GET "/ping" 200 session::ping;
        GET "/api/version" 200 session::version;
        GET "/api/server/version" 200 session::version;
        GET "/api/sessions" 200 session::list;
        POST "/api/sessions" 201 session::create;
        POST "/api/sessions/start" 201 session::start_named;
        POST "/api/sessions/stop" 201 session::stop_named;
        POST "/api/sessions/logout" 201 session::logout_named;
        GET "/api/sessions/{session}" 200 session::get;
        PUT "/api/sessions/{session}" 200 session::update;
        DELETE "/api/sessions/{session}" 200 session::delete;
        GET "/api/sessions/{session}/me" 200 session::me;
        POST "/api/sessions/{session}/start" 201 session::start;
        POST "/api/sessions/{session}/stop" 201 session::stop;
        POST "/api/sessions/{session}/restart" 201 session::restart;
        POST "/api/sessions/{session}/logout" 201 session::logout;
        GET "/api/screenshot" 200 session::qr;
        GET "/api/{session}/auth/qr" 200 session::qr;
        POST "/api/{session}/auth/request-code" 201 session::code;
        GET "/api/{session}/profile" 200 session::profile;
        POST "/api/{session}/presence" 201 chats::presence;
        POST "/api/{session}/presence/{chatId}/subscribe" 201 chats::watch;
        GET "/api/sendText" 200 send::text;
        POST "/api/sendText" 201 send::text;
        POST "/api/reply" 201 send::text;
        POST "/api/sendImage" 201 send::image;
        POST "/api/sendFile" 201 send::document;
        POST "/api/sendVoice" 201 send::voice;
        POST "/api/sendVideo" 201 send::video;
        POST "/api/sendSticker" 201 send::sticker;
        POST "/api/sendLocation" 201 send::location;
        POST "/api/sendContactVcard" 201 send::contacts;
        POST "/api/sendPoll" 201 send::poll;
        POST "/api/sendList" 201 send::list;
        POST "/api/sendButtons" 201 send::buttons;
        POST "/api/sendLinkPreview" 201 send::link;
        POST "/api/forwardMessage" 201 send::forward;
        POST "/api/sendSeen" 201 send::seen;
        POST "/api/startTyping" 201 send::start_typing;
        POST "/api/stopTyping" 201 send::stop_typing;
        PUT "/api/reaction" 200 send::reaction;
        PUT "/api/star" 200 send::star;
        GET "/api/messages" 200 chats::messages;
        GET "/api/{session}/chats" 200 chats::list;
        GET "/api/{session}/chats/overview" 200 chats::overview;
        POST "/api/{session}/chats/overview" 201 chats::overview;
        DELETE "/api/{session}/chats/{chatId}" 200 chats::delete_chat;
        GET "/api/{session}/chats/{chatId}/picture" 200 chats::chat_picture;
        POST "/api/{session}/chats/{chatId}/archive" 201 chats::archive;
        POST "/api/{session}/chats/{chatId}/unarchive" 201 chats::unarchive;
        POST "/api/{session}/chats/{chatId}/unread" 201 chats::unread;
        GET "/api/{session}/chats/{chatId}/messages" 200 chats::messages;
        POST "/api/{session}/chats/{chatId}/messages/read" 201 chats::read;
        GET "/api/{session}/chats/{chatId}/messages/{messageId}" 200 chats::message;
        PUT "/api/{session}/chats/{chatId}/messages/{messageId}" 200 chats::edit;
        DELETE "/api/{session}/chats/{chatId}/messages/{messageId}" 200 chats::delete;
        GET "/api/contacts" 200 chats::contact;
        GET "/api/contacts/all" 200 chats::contacts;
        GET "/api/contacts/check-exists" 200 chats::check;
        GET "/api/checkNumberStatus" 200 chats::check;
        GET "/api/contacts/about" 200 chats::about;
        GET "/api/contacts/profile-picture" 200 chats::picture;
        POST "/api/contacts/block" 201 chats::block;
        POST "/api/contacts/unblock" 201 chats::unblock;
        GET "/api/{session}/lids/{lid}" 200 chats::by_lid;
        GET "/api/{session}/lids/pn/{phoneNumber}" 200 chats::by_phone;
        GET "/api/{session}/groups" 200 groups::list;
        POST "/api/{session}/groups" 201 groups::create;
        GET "/api/{session}/groups/{id}" 200 groups::get;
        POST "/api/{session}/groups/{id}/leave" 200 groups::leave;
        PUT "/api/{session}/groups/{id}/subject" 200 groups::rename;
        PUT "/api/{session}/groups/{id}/description" 200 groups::describe;
        GET "/api/{session}/groups/{id}/invite-code" 200 groups::invite;
        GET "/api/{session}/groups/{id}/participants" 200 groups::participants;
        GET "/api/{session}/groups/{id}/participants/v2" 200 groups::participants_v2;
        POST "/api/{session}/groups/{id}/participants/add" 200 groups::add;
        POST "/api/{session}/groups/{id}/participants/remove" 200 groups::remove;
        POST "/api/{session}/groups/{id}/admin/promote" 200 groups::promote;
        POST "/api/{session}/groups/{id}/admin/demote" 200 groups::demote;
    }
}

/// An object or a list in the body.
fn object(ask: &Ask, name: &str) -> Value {
    ask.fields.get(name).cloned().unwrap_or_default()
}

/// WAHA answers after WhatsApp did, so nothing waits here for a connection that is away.
async fn working(ask: &Ask) -> Result<String, ApiError> {
    let device = ask.device()?;
    if ask.core.is_online(&device) {
        return Ok(device);
    }
    let found = ask.core.device(&device).await?;
    Err(ApiError::new(422, "SESSION_NOT_WORKING", session::status(&ask.core, &found)))
}

fn refusal(status: u16, body: Value) -> Response {
    (StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), Json(body)).into_response()
}

fn plain(status: u16, message: &str) -> Response {
    let name = StatusCode::from_u16(status).ok().and_then(|s| s.canonical_reason()).unwrap_or("Error");
    refusal(status, json!({ "message": message, "error": name, "statusCode": status }))
}

/// Our errors with the numbers and words its clients look at.
fn refused(e: &ApiError, path: &str, name: &str) -> Response {
    match e.code {
        "DEVICE_NOT_FOUND" if path.starts_with("/api/sessions/{") => plain(404, "Session not found"),
        "DEVICE_NOT_FOUND" => {
            refusal(422, json!({ "error": format!("Session \"{name}\" does not exist"), "session": name }))
        }
        "DEVICE_ALREADY_EXISTS" => plain(422, &format!("Session '{name}' already exists. Use PUT to update it.")),
        "SESSION_NOT_WORKING" | "SESSION_NOT_SCANNING" => {
            let wanted = if e.code == "SESSION_NOT_WORKING" { "WORKING" } else { "SCAN_QR_CODE" };
            let text = "Session status is not as expected. Try again later or restart the session";
            refusal(422, json!({ "error": text, "session": name, "status": e.message, "expected": [wanted] }))
        }
        _ => plain(e.status, &e.message),
    }
}

/// The answer to a client of WAHA whose key is wrong.
pub fn unauthorized(path: &str, headers: &HeaderMap) -> Option<Response> {
    (path.starts_with("/api/") && headers.contains_key("x-api-key"))
        .then(|| refusal(401, json!({ "message": "Unauthorized", "statusCode": 401 })))
}

/// A picture comes as it is, unless the client asks for JSON and nothing else.
fn told(status: u16, answer: Value, json_only: bool) -> Response {
    let status = StatusCode::from_u16(status).unwrap_or_default();
    if let (Some(kind), Some(data), false) = (answer["mimetype"].as_str(), answer["data"].as_str(), json_only) {
        let bytes = BASE64_STANDARD.decode(data).unwrap_or_default();
        return (status, [(header::CONTENT_TYPE, kind.to_owned())], bytes).into_response();
    }
    if answer.is_null() { status.into_response() } else { (status, Json(answer)).into_response() }
}

/// Expects a `Caller` in the request, put there by the access check.
pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let mut router = Router::new();
    for Route { verb, path, status, run } in all() {
        let (registry, core) = (registry.clone(), core.clone());
        let answer = move |Extension(caller): Extension<Caller>, params: RawPathParams, request: Request| {
            let (registry, core) = (registry.clone(), core.clone());
            async move {
                let json_only = request.headers().get(header::ACCEPT).is_some_and(|v| v == "application/json");
                let mut asked = match ask(core, registry, caller, params, request).await {
                    Ok(asked) => asked,
                    Err(e) => return refused(&e, path, ""),
                };
                // The paths under /api/sessions call it `name`.
                let named = asked.text("name").filter(|_| path.starts_with("/api/sessions"));
                let name = asked.text("session").or(named).unwrap_or_else(|| DEFAULT.to_owned());
                asked.device = Some(name.clone());
                match run(asked).await {
                    Ok(answer) => told(status, answer, json_only),
                    Err(e) => refused(&e, path, &name),
                }
            }
        };
        // It takes a path with a slash at its end as well, and its own page of the API has some of them.
        router = router.route(path, on(verb, answer.clone())).route(&format!("{path}/"), on(verb, answer));
    }
    router.layer(axum::extract::DefaultBodyLimit::disable())
}

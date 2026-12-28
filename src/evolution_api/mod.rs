//! Evolution API's REST contract, so its clients can switch by changing the address. The name of an instance is the id of
//! a device. Every path here is a translation around the operations in `ops`, which also check what the API key may do.

pub(crate) mod chats;
pub mod event;
pub(crate) mod groups;
mod instance;
pub(crate) mod message;
pub(crate) mod send;

use std::sync::Arc;

use axum::extract::{RawPathParams, Request};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use axum::{Extension, Json, Router};
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

pub(crate) use self::instance::{behaving, known_as, wished};
use crate::core::{ApiError, Core};
use crate::gowa::{Ask, ask, word, wrong};
use crate::ops::{Caller, Registry};

/// The token of an instance as its app knows it, and the address its app uses. The receiver of a webhook gets both in every
/// event, to answer with.
pub const TABLES: &str = "
CREATE TABLE IF NOT EXISTS instances (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    token TEXT,
    address TEXT NOT NULL,
    metadata TEXT,
    old_id TEXT
) STRICT, WITHOUT ROWID;
";

/// The version whose contract this is.
const VERSION: &str = "2.3.8";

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

/// Its paths that end with the name of a number, without that name.
pub(crate) fn named() -> impl Iterator<Item = &'static str> {
    all().into_iter().filter_map(|route| route.path.strip_suffix("/{instanceName}"))
}

fn all() -> Vec<Route> {
    routes! {
        POST "/instance/create" 201 instance::create;
        GET "/instance/connect/{instanceName}" 200 instance::connect;
        GET "/instance/connectionState/{instanceName}" 200 instance::state;
        GET "/instance/fetchInstances" 200 instance::list;
        POST "/instance/restart/{instanceName}" 200 instance::restart;
        DELETE "/instance/logout/{instanceName}" 200 instance::logout;
        DELETE "/instance/delete/{instanceName}" 200 instance::delete;
        POST "/instance/setPresence/{instanceName}" 201 instance::presence;
        POST "/webhook/set/{instanceName}" 201 instance::set_webhook;
        GET "/webhook/find/{instanceName}" 200 instance::webhook;
        POST "/settings/set/{instanceName}" 201 instance::set_settings;
        GET "/settings/find/{instanceName}" 200 instance::settings;
        POST "/message/sendText/{instanceName}" 201 send::text;
        POST "/message/sendMedia/{instanceName}" 201 send::media;
        POST "/message/sendWhatsAppAudio/{instanceName}" 201 send::voice;
        POST "/message/sendSticker/{instanceName}" 201 send::sticker;
        POST "/message/sendLocation/{instanceName}" 201 send::location;
        POST "/message/sendContact/{instanceName}" 201 send::contact;
        POST "/message/sendReaction/{instanceName}" 201 send::reaction;
        POST "/message/sendPoll/{instanceName}" 201 send::poll;
        POST "/message/sendList/{instanceName}" 201 send::list;
        POST "/message/sendButtons/{instanceName}" 201 send::buttons;
        POST "/chat/whatsappNumbers/{instanceName}" 200 chats::numbers;
        POST "/chat/findChats/{instanceName}" 200 chats::chats;
        POST "/chat/findMessages/{instanceName}" 200 chats::messages;
        POST "/chat/findContacts/{instanceName}" 200 chats::contacts;
        POST "/chat/markMessageAsRead/{instanceName}" 201 chats::read;
        POST "/chat/sendPresence/{instanceName}" 201 chats::presence;
        POST "/chat/getBase64FromMediaMessage/{instanceName}" 201 chats::file;
        DELETE "/chat/deleteMessageForEveryone/{instanceName}" 201 chats::delete;
        POST "/chat/updateMessage/{instanceName}" 200 chats::edit;
        POST "/chat/fetchProfilePictureUrl/{instanceName}" 200 chats::picture;
        POST "/group/create/{instanceName}" 201 groups::create;
        GET "/group/fetchAllGroups/{instanceName}" 200 groups::list;
        GET "/group/participants/{instanceName}" 200 groups::participants;
        GET "/group/findGroupInfos/{instanceName}" 200 groups::info;
        POST "/group/updateParticipant/{instanceName}" 201 groups::update;
    }
}

/// Whose number or chat this is, written in any of the ways Evolution API takes.
pub(crate) fn address(text: &str) -> String {
    let text = text.trim();
    let (user, server) = text.split_once('@').map_or((text, None), |(user, server)| (user, Some(server)));
    let user = user.split(':').next().unwrap_or_default();
    if let Some(server) = server {
        return format!("{user}@{server}");
    }
    let digits: String = user.chars().filter(|c| c.is_ascii_digit() || *c == '-').collect();
    let digits = digits.trim_matches('-');
    if (digits.contains('-') && digits.len() >= 24) || digits.len() >= 18 {
        return format!("{digits}@g.us");
    }
    let digits = digits.replace('-', "");
    // A username has no digits to go by.
    if digits.is_empty() { user.to_owned() } else { digits }
}

/// An object in the body. A form with a file has it as text.
fn object(ask: &Ask, name: &str) -> Value {
    match ask.fields.get(name) {
        Some(Value::String(text)) => serde_json::from_str(text).unwrap_or_default(),
        other => other.cloned().unwrap_or_default(),
    }
}

fn refusal(status: u16, message: Value) -> Response {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let name = status.canonical_reason().unwrap_or("Error");
    (status, Json(json!({ "status": status.as_u16(), "error": name, "response": { "message": message } })))
        .into_response()
}

/// Our errors with the numbers and words its clients look at.
fn refused(e: &ApiError, name: &str, number: &str) -> Response {
    let list = |text: String| json!([text]);
    match e.code {
        "DEVICE_NOT_FOUND" => refusal(404, list(format!("The \"{name}\" instance does not exist"))),
        "DEVICE_ALREADY_EXISTS" => refusal(403, list(format!("This name \"{name}\" is already in use."))),
        "NOT_ON_WHATSAPP" => {
            let jid = address(number);
            let jid = if jid.contains('@') { jid } else { format!("{jid}@s.whatsapp.net") };
            refusal(400, json!([{ "jid": jid, "exists": false, "number": number }]))
        }
        "VALIDATION_ERROR" => refusal(400, json!([[e.message]])),
        _ => refusal(e.status, list(e.message.clone())),
    }
}

/// The answer to a client of Evolution API whose key is wrong. It always sends one in this header.
pub fn unauthorized(path: &str, headers: &HeaderMap) -> Option<Response> {
    let ours = |route: &Route| route.path.split("/{").next().is_some_and(|start| path.starts_with(start));
    (headers.contains_key("apikey") && all().iter().any(ours)).then(|| refusal(401, "Unauthorized".into()))
}

/// What `GET /` says to a program. A browser gets the dashboard there.
pub fn welcome(headers: &HeaderMap) -> Option<Response> {
    let accept = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let program = headers.contains_key("apikey") || accept.contains("application/json");
    (program && !accept.contains("text/html")).then(|| {
        Json(json!({
            "status": 200, "message": "Welcome to the Evolution API, it is working!", "version": VERSION,
            "clientName": "wavepost", "documentation": "https://doc.evolution-api.com", "whatsappWebVersion": null,
        }))
        .into_response()
    })
}

/// Expects a `Caller` in the request, put there by the access check.
pub fn router(registry: Arc<Registry>, core: Arc<Core>) -> Router {
    let mut router = Router::new();
    for Route { verb, path, status, run } in all() {
        let (registry, core) = (registry.clone(), core.clone());
        let answer = move |Extension(caller): Extension<Caller>, path: RawPathParams, request: Request| {
            let (registry, core) = (registry.clone(), core.clone());
            async move {
                let mut asked = match ask(core, registry, caller, path, request).await {
                    Ok(asked) => asked,
                    Err(e) => return refused(&e, "", ""),
                };
                asked.device = asked.text("instanceName");
                let (name, number) =
                    (asked.device.clone().unwrap_or_default(), asked.text("number").unwrap_or_default());
                match run(asked).await {
                    Ok(answer) => (StatusCode::from_u16(status).unwrap_or_default(), Json(answer)).into_response(),
                    Err(e) => refused(&e, &name, &number),
                }
            }
        };
        router = router.route(path, on(verb, answer));
    }
    router.layer(axum::extract::DefaultBodyLimit::disable())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_read_as_evolution_api_reads_it() {
        for (written, read) in [
            ("+44 7700 900-123", "447700900123"),
            ("447700900123:12@s.whatsapp.net", "447700900123@s.whatsapp.net"),
            ("120363041234567890", "120363041234567890@g.us"),
            ("447700900123-1632345678", "447700900123-1632345678@g.us"),
            ("120363041234567890@g.us", "120363041234567890@g.us"),
            ("status@broadcast", "status@broadcast"),
        ] {
            assert_eq!(address(written), read);
        }
    }
}

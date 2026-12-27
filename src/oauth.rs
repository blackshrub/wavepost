//! Lets a program in through the browser, for assistants that take an address and ask for no key: the OAuth 2.1 sign-in
//! of MCP. What such a program gets is a key like any other, so the list of keys shows it, limits it and ends it.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::rejection::{FormRejection, JsonRejection};
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Form, Json, Router};
use base64::Engine as _;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::access::hash;
use crate::core::{ApiError, Core, now};
use crate::ops::{Caller, Registry, Scope};

/// How long a program has to pick up its key after somebody let it in.
const PICKED_UP_WITHIN: Duration = Duration::from_secs(60);
/// What a program asks for when it does not say. The person who lets it in decides.
const USUAL: [&str; 2] = ["read", "send"];

/// A program that asks to be let in, as it describes itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Program {
    #[serde(default, rename = "client_name")]
    name: String,
    #[serde(rename = "redirect_uris")]
    addresses: Vec<String>,
}

/// What the address holds with which a program opens the browser.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Asked {
    client_id: String,
    redirect_uri: String,
    response_type: String,
    code_challenge: String,
    code_challenge_method: String,
    state: Option<String>,
    scope: String,
    resource: Option<String>,
}

/// A key that waits for its program.
pub struct Waiting {
    key: String,
    secret: String,
    scope: String,
    expires_at: Option<i64>,
    client: String,
    address: String,
    challenge: String,
}

/// An answer to a program, in the words that the standard has for it.
struct Wrong(&'static str, String);

impl IntoResponse for Wrong {
    fn into_response(self) -> Response {
        told(StatusCode::BAD_REQUEST, json!({ "error": self.0, "error_description": self.1 }))
    }
}

impl From<ApiError> for Wrong {
    fn from(e: ApiError) -> Self {
        Self("server_error", e.message)
    }
}

fn told(status: StatusCode, body: Value) -> Response {
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn refused(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "NOT_LET_IN", text)
}

/// The address of this gateway as the caller knows it.
fn home(core: &Core, headers: &HeaderMap) -> String {
    format!("{}{}", crate::gowa::base(headers), core.settings.base_path)
}

/// Tells a program without a key where it can ask for one.
pub(crate) fn pointer(core: &Core, headers: &HeaderMap) -> String {
    format!("Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource/mcp\"", home(core, headers))
}

async fn resource(State(core): State<Arc<Core>>, headers: HeaderMap) -> Response {
    let at = home(&core, &headers);
    let body = json!({
        "resource": format!("{at}/mcp"),
        "resource_name": "WavePost",
        "authorization_servers": [at],
        "bearer_methods_supported": ["header"],
        "scopes_supported": USUAL,
    });
    told(StatusCode::OK, body)
}

async fn server(State(core): State<Arc<Core>>, headers: HeaderMap) -> Response {
    let at = home(&core, &headers);
    let body = json!({
        "issuer": at,
        "authorization_endpoint": format!("{at}/dashboard/allow"),
        "token_endpoint": format!("{at}/oauth/token"),
        "registration_endpoint": format!("{at}/oauth/register"),
        "response_types_supported": ["code"],
        "response_modes_supported": ["query"],
        "grant_types_supported": ["authorization_code"],
        "token_endpoint_auth_methods_supported": ["none"],
        "code_challenge_methods_supported": ["S256"],
        "client_id_metadata_document_supported": true,
        "authorization_response_iss_parameter_supported": true,
        "scopes_supported": USUAL,
    });
    told(StatusCode::OK, body)
}

/// Whether this is an address on the computer of the person.
fn is_near(url: &Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// Where a browser may be sent with a code. A program on a phone or a computer can have a scheme of its own.
fn landing(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok().filter(|_| text.len() <= 500)?;
    let safe = match url.scheme() {
        "https" => true,
        "http" => is_near(&url),
        "javascript" | "data" | "vbscript" | "file" | "blob" | "filesystem" | "about" | "view-source" | "ftp"
        | "ws" | "wss" => false,
        _ => !url.cannot_be_a_base(),
    };
    (safe && url.fragment().is_none() && url.username().is_empty() && url.password().is_none()).then_some(url)
}

/// A program on the computer of the person listens on another port each time.
fn is_same(known: &Url, asked: &Url) -> bool {
    let parts = |url: &Url| (url.scheme().to_owned(), url.host_str().map(str::to_owned), url.path().to_owned());
    known == asked || is_near(known) && parts(known) == parts(asked) && known.query() == asked.query()
}

fn mac(secret: &str, text: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("a key of any length works");
    mac.update(b"program\n");
    mac.update(text.as_bytes());
    mac
}

impl Program {
    fn checked(mut self) -> Result<Self, Wrong> {
        if self.addresses.is_empty() || self.addresses.len() > 10 {
            return Err(Wrong("invalid_redirect_uri", "Give one to ten redirect_uris.".into()));
        }
        if let Some(bad) = self.addresses.iter().find(|a| landing(a).is_none()) {
            let bad: String = bad.chars().take(100).collect();
            let text = format!("{bad} cannot be used. Use https, or http on the computer itself.");
            return Err(Wrong("invalid_redirect_uri", text));
        }
        self.name = self.name.chars().filter(|c| !c.is_control()).take(60).collect::<String>().trim().to_owned();
        Ok(self)
    }

    /// The id says everything and is signed, so nothing has to be kept for programs that never come back.
    async fn id(&self, core: &Core) -> Result<String, ApiError> {
        let text = BASE64_URL_SAFE_NO_PAD.encode(serde_json::to_vec(self).map_err(anyhow::Error::from)?);
        let sign = mac(&core.link_secret().await?, &text).finalize().into_bytes();
        Ok(format!("{text}.{}", BASE64_URL_SAFE_NO_PAD.encode(sign)))
    }

    /// The page at the address of a program that is known by its address.
    fn described(id: &str, page: &[u8]) -> Result<Self, ApiError> {
        #[derive(Deserialize)]
        struct Page {
            client_id: String,
            #[serde(flatten)]
            program: Program,
        }
        let page: Page = serde_json::from_slice(page).map_err(|_| refused("The program does not describe itself."))?;
        if page.client_id != id {
            return Err(refused("The program describes itself under another address."));
        }
        page.program.checked().map_err(|e| refused(e.1))
    }

    async fn known(core: &Core, id: &str) -> Result<Self, ApiError> {
        if id.starts_with("https://") {
            if Url::parse(id).is_ok_and(|url| url.path().len() < 2) {
                return Err(refused("The program does not describe itself."));
            }
            return Self::described(id, &core.media.document(id).await?);
        }
        let unknown = || refused("This program is not known here. Remove WavePost from it and add it again.");
        let (text, sign) = id.split_once('.').ok_or_else(unknown)?;
        let sign = BASE64_URL_SAFE_NO_PAD.decode(sign).map_err(|_| unknown())?;
        mac(&core.link_secret().await?, text).verify_slice(&sign).map_err(|_| unknown())?;
        let whole = BASE64_URL_SAFE_NO_PAD.decode(text).map_err(|_| unknown())?;
        serde_json::from_slice(&whole).map_err(|_| unknown())
    }
}

impl Asked {
    /// The program, and the address to go back to.
    async fn checked(&self, core: &Core, headers: &HeaderMap) -> Result<(Program, Url), ApiError> {
        let program = Program::known(core, &self.client_id).await?;
        let asked = landing(&self.redirect_uri);
        let fits = |url: &Url| program.addresses.iter().filter_map(|a| landing(a)).any(|known| is_same(&known, url));
        let back =
            asked.filter(fits).ok_or_else(|| refused("The program wants to go back to an address it never named."))?;
        let proof = self.code_challenge_method == "S256" && self.code_challenge.len() == 43;
        if self.response_type != "code" || !proof {
            return Err(refused("The program asks in a way that is not safe. It needs OAuth 2.1 with PKCE."));
        }
        // Another server could send people here to get a key for itself.
        if let Some(wanted) = self.resource.as_deref() {
            let here = Url::parse(&home(core, headers)).ok();
            let wanted = Url::parse(wanted).ok();
            let place = |url: &Option<Url>| url.as_ref().map(|u| (u.host_str().map(str::to_owned), u.port()));
            if wanted.is_none() || place(&wanted) != place(&here) {
                return Err(refused("The program wants a key for another server than this one."));
            }
        }
        Ok((program, back))
    }

    fn answer(&self, mut back: Url, at: &str, (name, value): (&str, &str)) -> String {
        {
            let mut query = back.query_pairs_mut();
            query.append_pair(name, value);
            if let Some(state) = &self.state {
                query.append_pair("state", state);
            }
            query.append_pair("iss", at);
        }
        back.into()
    }
}

async fn register(State(core): State<Arc<Core>>, new: Result<Json<Program>, JsonRejection>) -> Result<Response, Wrong> {
    let Json(new) = new.map_err(|e| Wrong("invalid_client_metadata", e.body_text()))?;
    let new = new.checked()?;
    let body = json!({
        "client_id": new.id(&core).await?,
        "client_id_issued_at": now(),
        "client_name": new.name,
        "redirect_uris": new.addresses,
        "grant_types": ["authorization_code"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    Ok(told(StatusCode::CREATED, body))
}

/// Who asks, for the page on which somebody decides.
async fn look(
    State(core): State<Arc<Core>>,
    Extension(caller): Extension<Caller>,
    headers: HeaderMap,
    Json(asked): Json<Asked>,
) -> Result<Response, ApiError> {
    caller.may(Scope::Admin)?;
    let (program, back) = asked.checked(&core, &headers).await?;
    let wanted: Vec<Scope> =
        asked.scope.split_whitespace().filter_map(|one| serde_json::from_value(one.into()).ok()).collect();
    let usual = || USUAL.iter().filter_map(|one| serde_json::from_value((*one).into()).ok()).collect();
    let place = match back.scheme() {
        _ if is_near(&back) => None,
        "https" => back.host_str().map(str::to_owned),
        own => Some(own.to_owned()),
    };
    let refuse = asked.answer(back, &home(&core, &headers), ("error", "access_denied"));
    let body = json!({
        "name": program.name,
        // Nothing for a program on the computer of the person.
        "place": place,
        "permissions": if wanted.is_empty() { usual() } else { wanted },
        "refuse": refuse,
    });
    Ok(told(StatusCode::OK, body))
}

#[derive(Deserialize)]
struct Allowed {
    asked: Asked,
    /// What `keys.create` takes.
    key: Map<String, Value>,
}

/// Makes the key and says where the browser has to go with the code for it.
async fn allow(
    State(core): State<Arc<Core>>,
    Extension(registry): Extension<Arc<Registry>>,
    Extension(caller): Extension<Caller>,
    headers: HeaderMap,
    Json(Allowed { asked, key }): Json<Allowed>,
) -> Result<Response, ApiError> {
    caller.may(Scope::Admin)?;
    let (_, back) = asked.checked(&core, &headers).await?;
    let op = registry.find("keys.create").expect("it is an operation");
    let made = registry.call(op, core.clone(), caller, None, key).await?;
    let text = |name: &str| made[name].as_str().unwrap_or_default().to_owned();
    let scopes = made["permissions"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let waiting = Waiting {
        key: text("id"),
        secret: text("secret"),
        scope: scopes.collect::<Vec<_>>().join(" "),
        expires_at: made["expires_at"].as_i64(),
        client: asked.client_id.clone(),
        address: asked.redirect_uri.clone(),
        challenge: asked.code_challenge.clone(),
    };
    let code = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()].map(|u| u.simple().to_string()).concat();
    let place = hash(&code);
    core.let_in.lock().insert(place, waiting);
    let later = core.clone();
    tokio::spawn(async move {
        tokio::time::sleep(PICKED_UP_WITHIN).await;
        let left = later.let_in.lock().remove(&place);
        if let Some(left) = left {
            tracing::warn!("A program that was let in never came for its key. The key is ended.");
            let _ = later.access.revoke(&later.store, left.key).await;
        }
    });
    Ok(told(StatusCode::OK, json!({ "go": asked.answer(back, &home(&core, &headers), ("code", &code)) })))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Pickup {
    grant_type: String,
    code: String,
    client_id: String,
    redirect_uri: String,
    code_verifier: String,
}

async fn token(State(core): State<Arc<Core>>, asked: Result<Form<Pickup>, FormRejection>) -> Result<Response, Wrong> {
    let Form(asked) = asked.map_err(|e| Wrong("invalid_request", e.body_text()))?;
    if asked.grant_type != "authorization_code" {
        let text = "Only authorization_code. The key works until it is ended, so there is nothing to refresh.";
        return Err(Wrong("unsupported_grant_type", text.into()));
    }
    // A code works once, also when what comes with it is wrong.
    let found = core.let_in.lock().remove(&hash(&asked.code));
    let gone = || Wrong("invalid_grant", "This code is not known, was used, or is older than a minute.".into());
    let found = found.ok_or_else(gone)?;
    let proof = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(asked.code_verifier.as_bytes()));
    if (&found.client, &found.address, &found.challenge) != (&asked.client_id, &asked.redirect_uri, &proof) {
        core.access.revoke(&core.store, found.key).await?;
        return Err(Wrong("invalid_grant", "This code belongs to another program.".into()));
    }
    let mut body = json!({ "access_token": found.secret, "token_type": "Bearer", "scope": found.scope });
    if let Some(end) = found.expires_at {
        body["expires_in"] = (end - now()).max(0).into();
    }
    Ok(told(StatusCode::OK, body))
}

/// For everybody: who asks here has no key yet.
pub fn open() -> Router<Arc<Core>> {
    Router::new()
        .route("/.well-known/oauth-protected-resource", get(resource))
        .route("/.well-known/oauth-protected-resource/mcp", get(resource))
        .route("/.well-known/oauth-authorization-server", get(server))
        // Below a path of its own this is the only one of the usual places that belongs to us.
        .route("/.well-known/openid-configuration", get(server))
        .route("/oauth/register", post(register))
        .route("/oauth/token", post(token))
        .layer(DefaultBodyLimit::max(32 << 10))
}

/// For somebody who has signed in.
pub fn private(registry: Arc<Registry>) -> Router<Arc<Core>> {
    Router::new().route("/v1/oauth/look", post(look)).route("/v1/oauth/allow", post(allow)).layer(Extension(registry))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_is_only_sent_to_safe_places() {
        for good in [
            "https://helper.example/mcp/callback",
            "http://localhost:3118/callback",
            "http://[::1]:9/x",
            "helper://signed-in/callback",
        ] {
            assert!(landing(good).is_some(), "{good}");
        }
        for bad in [
            "javascript://x/%0aalert(1)",
            "JavaScript:alert(1)",
            "data:text/html,x",
            "http://example.com/cb",
            "https://a@example.com/",
            "https://example.com/#x",
            "file:///etc/passwd",
            "nothing",
        ] {
            assert!(landing(bad).is_none(), "{bad}");
        }
        let same = |a: &str, b: &str| is_same(&landing(a).unwrap(), &landing(b).unwrap());
        assert!(same("http://localhost/callback", "http://localhost:3118/callback"));
        assert!(!same("http://localhost/callback", "http://127.0.0.1:3118/callback"));
        assert!(!same("http://localhost/callback", "http://localhost:3118/other"));
        assert!(!same("https://example.com/cb", "https://example.com:444/cb"));
    }

    #[test]
    fn a_program_known_by_its_address_describes_itself_there() {
        let id = "https://helper.example/oauth/client.json";
        let page = |id: &str, back: &str| {
            json!({ "client_id": id, "client_name": "Helper", "redirect_uris": [back] }).to_string()
        };
        let good = Program::described(id, page(id, "http://localhost/callback").as_bytes()).unwrap();
        assert_eq!((good.name.as_str(), good.addresses.len()), ("Helper", 1));
        assert!(
            Program::described(id, page("https://evil.example/x", "http://localhost/callback").as_bytes()).is_err()
        );
        assert!(Program::described(id, page(id, "javascript:alert(1)").as_bytes()).is_err());
        assert!(Program::described(id, b"<html>").is_err());
    }
}

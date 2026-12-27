//! Questions to Meta's Graph API, which the official WhatsApp API is a part of.

use std::path::Path;
use std::time::Duration;

use reqwest::multipart::{Form, Part};
use reqwest::{Method, StatusCode, Url};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;

use crate::core::ApiError;
use crate::engine::{Proxy, SendFailure};

/// The version that was newest when this was written. An account can name another.
pub const VERSION: &str = "v27.0";
pub const HOME: &str = "https://graph.facebook.com";

/// What Meta said no with. `code` is its own number.
#[derive(Debug, Clone)]
pub struct Refusal {
    pub status: u16,
    pub code: i64,
    pub text: String,
    /// The request went out and nobody knows what became of it.
    pub unsure: bool,
}

impl Refusal {
    fn read(status: StatusCode, body: &Value) -> Self {
        let error = &body["error"];
        // The sentence in `details` or `error_user_msg` says what to do. `message` often only names the kind.
        let more = [&error["error_data"]["details"], &error["error_user_msg"]].into_iter().find_map(Value::as_str);
        let text = match (error["message"].as_str(), more) {
            (Some(message), Some(more)) if !message.contains(more) => format!("{message} {more}"),
            (Some(message), _) => message.to_owned(),
            _ => format!("The official API answered with status {}.", status.as_u16()),
        };
        let code = error["code"].as_i64().unwrap_or_default();
        Self { status: status.as_u16(), code, text, unsure: code == 0 && status.is_server_error() }
    }

    fn wrong(text: impl Into<String>) -> Self {
        Self { status: 422, code: 100, text: text.into(), unsure: false }
    }

    fn away(e: reqwest::Error) -> Self {
        Self { status: 0, code: 0, unsure: !e.is_connect(), text: e.without_url().to_string() }
    }

    /// Why a message failed that Meta had taken, as its webhook says it. Meta does not try such a message again.
    pub fn told(error: &Value) -> SendFailure {
        let why = Self::read(StatusCode::BAD_REQUEST, &json!({ "error": error }));
        Self::ends(why)
    }

    fn ends(self) -> SendFailure {
        let code = match self.code {
            131047 => "CLOUD_WINDOW_CLOSED",
            131026 => "NOT_ON_WHATSAPP",
            131049 | 130472 => "CLOUD_HELD_BY_META",
            131050 => "CLOUD_OPTED_OUT",
            132000..=132999 => "CLOUD_TEMPLATE_WRONG",
            131042 => "CLOUD_PAYMENT_MISSING",
            _ => "CLOUD_REFUSED",
        };
        let hint = if code == "CLOUD_WINDOW_CLOSED" {
            " Only a template (messages.send_template) can begin the conversation again."
        } else {
            ""
        };
        SendFailure::Permanent { code, reason: format!("{} (Meta's code {}){hint}", self.text, self.code) }
    }

    /// Nothing is wrong with the request: Meta is busy, or asks for less at a time.
    pub fn passes(&self) -> bool {
        self.status >= 500
            || self.status == 429
            || matches!(self.code, 1 | 2 | 4 | 80007 | 130429 | 131016 | 131056 | 131057 | 133004)
    }
}

impl From<Refusal> for ApiError {
    fn from(r: Refusal) -> Self {
        let (status, code) = match (r.status, r.code) {
            (0, _) => (502, "CLOUD_UNREACHABLE"),
            (401, _) | (_, 190) => (409, "CLOUD_TOKEN_REFUSED"),
            (_, 3 | 10 | 200..=299) => (403, "CLOUD_NOT_ALLOWED"),
            _ if r.passes() => (503, "CLOUD_BUSY"),
            (404, _) => (404, "CLOUD_NOT_FOUND"),
            _ => (422, "CLOUD_REFUSED"),
        };
        let number = if r.code == 0 { String::new() } else { format!(" (Meta's code {})", r.code) };
        ApiError::new(status, code, format!("{}{number}", r.text))
    }
}

impl From<Refusal> for SendFailure {
    fn from(r: Refusal) -> Self {
        if r.status == 0 || r.passes() { SendFailure::Retry(r.text) } else { r.ends() }
    }
}

/// One account at Meta. The token never appears in a log or an error: it travels only in the header.
#[derive(Clone)]
pub struct Graph {
    http: reqwest::Client,
    home: String,
    token: String,
}

impl Graph {
    pub fn new(proxy: Option<&Proxy>, home: &str, version: &str, token: String) -> Result<Self, ApiError> {
        let no = |e: reqwest::Error| ApiError::from(anyhow::Error::from(e));
        let mut http = crate::tls::client(crate::tls::trusting())
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10));
        if let Some(proxy) = proxy {
            http = http.proxy(reqwest::Proxy::all(proxy.whole()).map_err(no)?);
        }
        Ok(Self { http: http.build().map_err(no)?, home: format!("{home}/{version}"), token })
    }

    /// For the one question that is asked before there is a token.
    pub fn anonymous(home: Option<&str>) -> Result<Self, ApiError> {
        Self::new(None, home.unwrap_or(HOME), VERSION, String::new())
    }

    /// A file that Meta names with an address of its own, such as the screens of a flow.
    pub async fn open(&self, place: &str) -> Result<Vec<u8>, Refusal> {
        let url = Url::parse(place).ok().filter(|url| self.is_home(url));
        let url = url.ok_or_else(|| Refusal::wrong("Meta named no address for this file."))?;
        let answer = self.http.get(url).timeout(Duration::from_secs(60)).send().await.map_err(Refusal::away)?;
        let status = answer.status();
        let bytes = answer.bytes().await.map_err(Refusal::away)?;
        if status.is_success() { Ok(bytes.to_vec()) } else { Err(Refusal::read(status, &json!({}))) }
    }

    async fn answer(&self, ask: reqwest::RequestBuilder) -> Result<Value, Refusal> {
        let ask = if self.token.is_empty() { ask } else { ask.bearer_auth(&self.token) };
        let answer = ask.send().await.map_err(Refusal::away)?;
        let status = answer.status();
        let body = match answer.json::<Value>().await {
            Ok(body) => body,
            Err(e) if status.is_success() => return Err(Refusal { unsure: true, ..Refusal::away(e) }),
            Err(_) => Value::Null,
        };
        if status.is_success() && body.get("error").is_none() { Ok(body) } else { Err(Refusal::read(status, &body)) }
    }

    /// `path` begins after the version. `query` belongs to a GET or a DELETE, `body` to a POST.
    pub async fn ask(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, Refusal> {
        let ask = self.http.request(method, format!("{}/{}", self.home, path.trim_start_matches('/')));
        let ask = ask.timeout(Duration::from_secs(60)).query(query);
        self.answer(if let Some(body) = body { ask.json(body) } else { ask }).await
    }

    pub async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value, Refusal> {
        self.ask(Method::GET, path, query, None).await
    }

    pub async fn delete(&self, path: &str, query: &[(&str, &str)]) -> Result<Value, Refusal> {
        self.ask(Method::DELETE, path, query, None).await
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<Value, Refusal> {
        self.ask(Method::POST, path, &[], Some(body)).await
    }

    /// Puts a file with Meta for 30 days and gives its id.
    pub async fn upload(&self, number: &str, file: &Path, mime: &str, name: &str) -> Result<String, Refusal> {
        let part = Part::file(file).await.map_err(|e| Refusal::wrong(e.to_string()))?;
        let part = part.file_name(name.to_owned()).mime_str(mime).map_err(|e| Refusal::wrong(e.to_string()))?;
        let form = Form::new().text("messaging_product", "whatsapp").text("type", mime.to_owned()).part("file", part);
        let said = self.form(&format!("{number}/media"), form).await?;
        let id = said["id"].as_str().map(str::to_owned);
        id.ok_or_else(|| Refusal::wrong("The official API gave no id for the file."))
    }

    pub async fn form(&self, path: &str, form: Form) -> Result<Value, Refusal> {
        let ask = self.http.post(format!("{}/{path}", self.home)).timeout(Duration::from_secs(300));
        self.answer(ask.multipart(form)).await
    }

    /// A picture for the profile or for a template goes to the app, in two steps. The answer names it.
    pub async fn handle(&self, bytes: Vec<u8>, mime: &str) -> Result<String, Refusal> {
        let app = self.get("app", &[]).await?;
        let app = app["id"].as_str().ok_or_else(|| Refusal::wrong("Meta does not say which app this token is of."))?;
        let size = bytes.len().to_string();
        let about = [("file_length", size.as_str()), ("file_type", mime)];
        let begun = self.ask(Method::POST, &format!("{app}/uploads"), &about, None).await?;
        let place = begun["id"].as_str().ok_or_else(|| Refusal::wrong("The official API did not take the picture."))?;
        let ask = self.http.post(format!("{}/{place}", self.home)).timeout(Duration::from_secs(300));
        // This one step wants the token in another form.
        let answer =
            ask.header("authorization", format!("OAuth {}", self.token)).header("file_offset", "0").body(bytes);
        let answer = answer.send().await.map_err(Refusal::away)?;
        let (status, said) = (answer.status(), answer.json::<Value>().await.unwrap_or_default());
        match said["h"].as_str() {
            Some(handle) if status.is_success() => Ok(handle.to_owned()),
            _ => Err(Refusal::read(status, &said)),
        }
    }

    /// The token goes to Meta and to nobody else, whatever an answer names as the place of a file.
    fn is_home(&self, url: &Url) -> bool {
        let home = Url::parse(&self.home).ok();
        let same = home.is_some_and(|h| h.origin() == url.origin());
        let metas = [".facebook.com", ".fbsbx.com", ".fbcdn.net", ".whatsapp.net"];
        same || url.scheme() == "https" && url.host_str().is_some_and(|h| metas.iter().any(|m| h.ends_with(m)))
    }

    /// Writes a file that came in to `to`. Its address works for five minutes, and only with the token.
    pub async fn save(&self, id: &str, to: &Path) -> Result<(), Refusal> {
        let about = self.get(id, &[]).await?;
        let url = about["url"].as_str().and_then(|u| Url::parse(u).ok()).filter(|u| self.is_home(u));
        let url = url.ok_or_else(|| Refusal::wrong("Meta named no address for this file."))?;
        let ask = self.http.get(url).timeout(Duration::from_secs(300)).bearer_auth(&self.token);
        let mut answer = ask.send().await.map_err(Refusal::away)?;
        if !answer.status().is_success() {
            return Err(Refusal::read(answer.status(), &json!({})));
        }
        let here = |e: std::io::Error| Refusal { status: 500, code: 0, text: e.to_string(), unsure: false };
        let mut file = tokio::fs::File::create(to).await.map_err(here)?;
        while let Some(part) = answer.chunk().await.map_err(Refusal::away)? {
            file.write_all(&part).await.map_err(here)?;
        }
        file.flush().await.map_err(here)
    }
}

/// One of Meta's ids, which becomes a part of an address.
pub fn id(text: &str) -> Result<&str, ApiError> {
    let fits = (1..=40).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    let no = || ApiError::new(400, "VALIDATION_ERROR", format!("\"{text}\" is no id of Meta, which has only digits."));
    if fits { Ok(text) } else { Err(no()) }
}

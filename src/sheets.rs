//! Messages as rows of a Google Sheet, and a tab of it as a list of people. A small script inside the sheet does the
//! work there (`integrations/google-sheets/wavepost.gs`), so WavePost needs no account at Google.

use std::time::Duration;

use reqwest::header::LOCATION;
use reqwest::{StatusCode, Url};
use rusqlite::{Connection, OptionalExtension, params_from_iter};
use serde_json::{Value, json};

use crate::core::{ApiError, Core};
use crate::people::number;
use crate::webhook::{SAMPLE, Wish, cause, missing, urls};

const SCRIPT: &str = include_str!("../integrations/google-sheets/wavepost.gs");
const MOST_BYTES: usize = 5 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(20);
const CLOSED: &str = "Google answered with a page and not with the script. Deploy it as a web app with access for \
                      \"Anyone\", and use the address that ends in /exec.";

/// The script for the sheet with the key in its place.
pub fn script(key: &str) -> String {
    SCRIPT.replacen("\"...\"", &json!(key).to_string(), 1)
}

/// The cells of a tab as CSV, the way the sheet shows them.
pub async fn rows(http: &reqwest::Client, url: &str, key: &str, tab: &str) -> Result<String, ApiError> {
    let said = ask(http, url, &json!({ "key": key, "read": tab })).await;
    let (_, said) = said.map_err(|(_, why)| ApiError::new(502, "SHEET_UNREACHABLE", why))?;
    match refusal(&said) {
        Some(why) => Err(ApiError::new(400, "SHEET_REFUSED", why)),
        None => Ok(csv(&said["values"])),
    }
}

async fn put(http: &reqwest::Client, url: &str, key: &str, rows: &[Value]) -> (Option<u16>, Option<String>) {
    match ask(http, url, &json!({ "key": key, "rows": rows })).await {
        Ok((status, said)) => (Some(status), refusal(&said)),
        Err((status, why)) => (status, Some(why)),
    }
}

fn refusal(said: &Value) -> Option<String> {
    (said["ok"] != true).then(|| said["error"].as_str().unwrap_or("The script refused it and gave no reason.").into())
}

/// The status and what the script said, or why it said nothing.
type Said = Result<(u16, Value), (Option<u16>, String)>;

async fn ask(http: &reqwest::Client, url: &str, question: &Value) -> Said {
    let said = tokio::time::timeout(PATIENCE, talk(http, url, question)).await;
    said.unwrap_or_else(|_| Err((None, "Google did not answer in 20 seconds.".into())))
}

async fn talk(http: &reqwest::Client, url: &str, question: &Value) -> Said {
    let lost = |e: reqwest::Error| (None::<u16>, cause(&e));
    let first = Url::parse(url).map_err(|_| (None::<u16>, "This is not a web address.".to_owned()))?;
    let mut answer = http.post(first.clone()).timeout(PATIENCE).json(question).send().await.map_err(lost)?;
    // The script runs at the first address, and what it said lies behind the next.
    for _ in 0..3 {
        if !answer.status().is_redirection() {
            break;
        }
        let to = answer.headers().get(LOCATION).and_then(|to| to.to_str().ok());
        let Some(to) = to.and_then(|to| answer.url().join(to).ok()).filter(|to| allowed(&first, to)) else {
            return Err((Some(answer.status().as_u16()), CLOSED.into()));
        };
        answer = http.get(to).timeout(PATIENCE).send().await.map_err(lost)?;
    }
    let status = answer.status();
    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        return Err((Some(status.as_u16()), format!("Google answered {status}.")));
    }
    let mut said = Vec::new();
    while let Some(piece) = answer.chunk().await.map_err(lost)? {
        if said.len() + piece.len() > MOST_BYTES {
            return Err((Some(status.as_u16()), "The tab holds more than 5 MB. Split it into several.".into()));
        }
        said.extend_from_slice(&piece);
    }
    match serde_json::from_slice::<Value>(&said) {
        Ok(said) if said["ok"].is_boolean() => Ok((status.as_u16(), said)),
        _ => Err((Some(status.as_u16()), CLOSED.into())),
    }
}

/// Where an answer may lie: at Google, or where the webhook itself points.
fn allowed(first: &Url, to: &Url) -> bool {
    let host = to.host_str().unwrap_or_default();
    let google = host == "script.google.com" || host.ends_with(".googleusercontent.com");
    (google && to.scheme() == "https") || to.origin() == first.origin()
}

fn csv(values: &Value) -> String {
    let cell = |c: &Value| {
        let text = c.as_str().map_or_else(|| c.to_string(), str::to_owned);
        format!("\"{}\"", text.replace('"', "\"\""))
    };
    let line = |row: &Value| {
        let cells = row.as_array().map(Vec::as_slice).unwrap_or_default();
        // An empty row stays an empty line, so that the numbers of the lines are those of the sheet.
        let empty = cells.iter().all(|c| c == "");
        if empty { "\n".into() } else { cells.iter().map(cell).collect::<Vec<_>>().join(",") + "\n" }
    };
    values.as_array().into_iter().flatten().map(line).collect()
}

/// A message as a row. `at` is the moment of its event, for one that says no time itself.
fn row(m: &Value, at: &Value, device: &str, name_of: impl Fn(&str) -> String) -> Value {
    let word = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let (chat, out) = (word(&m["chat_id"]), m["is_from_me"] == true);
    let direct = chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid");
    let person = match out {
        false => word(&m["from"]),
        true if direct => chat.clone(),
        true => String::new(),
    };
    let own = word(&m["sender_display_name"]);
    let name = match person.is_empty() {
        false if out || own.is_empty() => name_of(&person),
        true => String::new(),
        false => own,
    };
    // The digits of a hidden id are no phone number.
    let phone = if person.ends_with("@s.whatsapp.net") { format!("+{}", number(&person)) } else { String::new() };
    let file = &m["content"]["file"];
    json!({
        "id": m["id"], "time": m["timestamp"].as_str().or(at.as_str()), "number": device,
        "direction": if out { "out" } else { "in" }, "name": name, "phone": phone, "chat": name_of(&chat),
        "type": m["type"], "text": word(&m["body"]), "file": file["name"].as_str().or(file["mime"].as_str()).unwrap_or_default(),
    })
}

impl Core {
    /// A tab of the sheet behind a webhook of the form `google_sheets`, as CSV.
    pub async fn sheet(&self, webhook: &str, tab: &str) -> Result<String, ApiError> {
        let wish = self.webhooks.wish(webhook).ok_or_else(|| missing(webhook))?;
        if wish.form != crate::webhook::Form::GoogleSheets {
            let text = "This webhook leads to no Google Sheet. Its form has to be google_sheets.";
            return Err(ApiError::new(400, "VALIDATION_ERROR", text));
        }
        let url = urls(&wish.url).next().unwrap_or_default();
        let http = self.webhooks.http_for(url, &wish).await;
        let http = http.map_err(|why| ApiError::new(502, "SHEET_UNREACHABLE", why))?;
        rows(http, url, wish.secret.as_deref().unwrap_or_default(), tab).await
    }

    /// Hands an event to the script of a sheet. The key goes into the body, because Google shows a script no headers.
    pub(crate) async fn tell_sheet(&self, url: &str, wish: &Wish, body: &str) -> (Option<u16>, Option<String>) {
        let told: Value = serde_json::from_str(body).unwrap_or_default();
        let (event, m) = (told["event"].as_str().unwrap_or_default(), &told["payload"]);
        let rows: Vec<Value> = match event {
            "message" | "message.sent" => {
                let device = told["device_id"].as_str().unwrap_or_default();
                let shown = self.called("SELECT name FROM devices WHERE id = ?1", &[device]);
                let shown = shown.unwrap_or_else(|| device.to_owned());
                let name_of = |id: &str| {
                    let chat = self.called("SELECT name FROM chats WHERE device_id = ?1 AND chat = ?2", &[device, id]);
                    self.name_of(device, id).or(chat).unwrap_or_else(|| number(id))
                };
                let each = m["messages"].as_array().map_or(std::slice::from_ref(m), Vec::as_slice);
                each.iter().map(|m| row(m, &told["timestamp"], &shown, name_of)).collect()
            }
            // A test writes nothing, and the script still says whether the key fits.
            SAMPLE => Vec::new(),
            _ => return (None, None),
        };
        match self.webhooks.http_for(url, wish).await {
            Ok(http) => put(http, url, wish.secret.as_deref().unwrap_or_default(), &rows).await,
            Err(why) => (None, Some(why)),
        }
    }

    fn called(&self, sql: &str, which: &[&str]) -> Option<String> {
        let read = |c: &Connection| {
            let mut asked = c.prepare_cached(sql)?;
            asked.query_row(params_from_iter(which), |r| r.get::<_, Option<String>>(0)).optional()
        };
        self.store.read_now(read).ok().flatten().flatten().filter(|name| !name.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_becomes_a_row() {
        let told = |m: Value| row(&m, &json!("2026-12-28T09:00:00Z"), "Shop", |id| format!("<{}>", number(id)));
        let came = told(json!({
            "id": "A", "chat_id": "447700900123@s.whatsapp.net", "from": "447700900123@s.whatsapp.net", "type": "text",
            "sender_display_name": "Ann", "timestamp": "2026-12-28T08:00:00Z", "body": "=1+1", "is_from_me": false,
        }));
        let whole = json!({
            "id": "A", "time": "2026-12-28T08:00:00Z", "number": "Shop", "direction": "in", "name": "Ann",
            "phone": "+447700900123", "chat": "<447700900123>", "type": "text", "text": "=1+1", "file": "",
        });
        assert_eq!(came, whole);
        let sent = told(json!({
            "id": "B", "chat_id": "447700900123@s.whatsapp.net", "type": "document", "body": "The bill", "is_from_me": true,
            "content": { "file": { "name": "bill.pdf", "mime": "application/pdf" } },
        }));
        assert_eq!([&sent["time"], &sent["direction"]], ["2026-12-28T09:00:00Z", "out"]);
        assert_eq!([&sent["name"], &sent["phone"]], ["<447700900123>", "+447700900123"]);
        assert_eq!([&sent["text"], &sent["file"]], ["The bill", "bill.pdf"]);
        let group = told(json!({
            "id": "C", "chat_id": "120363@g.us", "from": "77@lid", "sender_display_name": "Ben", "type": "image",
            "body": null, "is_from_me": false, "content": { "file": { "mime": "image/jpeg" } },
        }));
        assert_eq!([&group["name"], &group["phone"], &group["chat"]], ["Ben", "", "<120363>"]);
        assert_eq!([&group["text"], &group["file"]], ["", "image/jpeg"]);
    }

    #[test]
    fn the_key_is_put_into_the_script() {
        assert!(script("a\"b").contains("const KEY = \"a\\\"b\";"));
    }

    #[tokio::test]
    async fn the_answer_of_google_lies_behind_a_second_address() {
        use axum::extract::Path;
        use axum::routing::{get, post};
        let found = |to: String| (StatusCode::FOUND, [("location", to)]);
        let run = async move |axum::Json(q): axum::Json<Value>| {
            let right = q["key"] == "k";
            found(if q["read"].is_string() && right { "/tab".into() } else { format!("/said/{right}") })
        };
        let said = async |Path(right): Path<bool>| axum::Json(json!({ "ok": right, "error": "The key is wrong." }));
        let tab =
            async || axum::Json(json!({ "ok": true, "values": [["Phone", "Name"], ["", ""], ["+44", "A \"B\""]] }));
        let web = axum::Router::new()
            .route("/exec", post(run))
            .route("/said/{right}", get(said))
            .route("/tab", get(tab))
            .route("/closed", post(async move || found("/page".into())))
            .route("/page", get(async || axum::response::Html("<html>Sign in</html>")))
            .route("/away", post(async move || found("https://accounts.google.com/".into())));
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = |path: &str| format!("http://{}{path}", socket.local_addr().unwrap());
        let [exec, closed, away] = ["/exec", "/closed", "/away"].map(at);
        tokio::spawn(async { axum::serve(socket, web).await });
        let http = crate::tls::client(crate::tls::trusting()).redirect(reqwest::redirect::Policy::none());
        let http = http.build().unwrap();

        assert_eq!(put(&http, &exec, "k", &[json!({ "id": "A" })]).await, (Some(200), None));
        assert_eq!(put(&http, &exec, "", &[]).await, (Some(200), Some("The key is wrong.".into())));
        assert_eq!(put(&http, &closed, "k", &[]).await, (Some(200), Some(CLOSED.into())));
        assert_eq!(put(&http, &away, "k", &[]).await, (Some(302), Some(CLOSED.into())));
        assert_eq!(rows(&http, &exec, "k", "People").await.unwrap(), "\"Phone\",\"Name\"\n\n\"+44\",\"A \"\"B\"\"\"\n");
        assert_eq!(rows(&http, &exec, "x", "People").await.unwrap_err().code, "SHEET_REFUSED");
    }

    #[test]
    fn an_answer_is_fetched_only_at_google() {
        let to =
            |to: &str| allowed(&"https://script.google.com/macros/s/A/exec".parse().unwrap(), &to.parse().unwrap());
        assert!(to("https://script.googleusercontent.com/macros/echo?a=b") && to("https://script.google.com/a"));
        assert!(!to("http://script.googleusercontent.com/") && !to("https://googleusercontent.com.example.com/"));
    }
}

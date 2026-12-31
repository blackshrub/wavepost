//! Important messages go on through another device while a number is restricted or logged out: one on the official API, or
//! one that hands its messages to a program, for SMS for example. The message keeps its id and its chat.

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cluster;
use crate::content::Content;
use crate::core::{ApiError, Core, now};
use crate::engine::{LinkEvent, SendFailure};
use crate::outbox::Due;
use crate::rules::DeviceSettings;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS carried (
    via TEXT NOT NULL,
    id TEXT NOT NULL,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    was_new INTEGER NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (via, id)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS carried_chat ON carried (device_id, chat);
";

/// Meta lets a number write freely for this long after a person wrote to it.
const WINDOW: i64 = 86_400;
/// The longest text Meta takes in one blank of a template.
const BLANK: usize = 1024;

/// A template at Meta that holds a whole message in its one blank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportantTemplate {
    pub name: String,
    /// The language of the template as Meta writes it, such as `en` or `pt_BR`.
    pub language: String,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

/// Writes down that a message goes through another device. Says no when that device has a message with the same id.
pub(crate) fn note(
    c: &Connection,
    device: &str,
    id: &str,
    chat: &str,
    via: &str,
    was_new: bool,
) -> rusqlite::Result<bool> {
    let sql = "INSERT INTO carried (via, id, device_id, chat, was_new, at) SELECT ?1, ?2, ?3, ?4, ?5, ?6
        WHERE NOT EXISTS (SELECT 1 FROM messages WHERE device_id = ?1 AND id = ?2) ON CONFLICT DO NOTHING";
    if c.prepare_cached(sql)?.execute(params![via, id, device, chat, was_new, now()])? == 0 {
        return Ok(false);
    }
    // What was made ready for the first way does not fit the second one.
    let sql = "UPDATE messages SET extras = json_set(coalesce(extras, '{}'), '$.via', ?3), raw = NULL
        WHERE device_id = ?1 AND id = ?2 AND from_me = 1";
    c.prepare_cached(sql)?.execute(params![device, id, via])?;
    Ok(true)
}

/// The text without line breaks, tabs and long gaps, which Meta refuses in the blank of a template.
fn in_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Core {
    /// The device whose message this is, when another one carried it.
    pub(crate) fn owner_of(&self, via: &str, id: &str) -> Result<Option<String>> {
        let sql = "SELECT device_id FROM carried WHERE via = ?1 AND id = ?2";
        self.store.read_now(|c| c.prepare_cached(sql)?.query_row([via, id], |r| r.get(0)).optional())
    }

    /// What the other way tells about a message belongs to the device that sent it.
    pub(crate) fn owner_of_news(&self, device: &str, event: &LinkEvent) -> Result<Option<String>> {
        match event {
            LinkEvent::Ack { id, .. } => self.owner_of(device, id),
            LinkEvent::Receipt { ids, .. } if ids.len() == 1 => self.owner_of(device, &ids[0]),
            _ => Ok(None),
        }
    }

    pub(crate) async fn check_other_way(&self, device: &str, new: &mut DeviceSettings) -> Result<(), ApiError> {
        if let Some(template) = &mut new.important_template {
            template.name = template.name.trim().to_owned();
            template.language = template.language.trim().to_owned();
            if template.name.is_empty() || template.language.is_empty() {
                return Err(wrong("important_template: name and language."));
            }
        }
        let Some(via) = &new.important_via else { return Ok(()) };
        if via == device {
            return Err(wrong("important_via: name another device."));
        }
        let fits = match self.line(via) {
            Ok(_) => self.store.read_now(|c| crate::relay::has_own_way(c, via))?,
            Err(_) if cluster::others() > 0 => cluster::whole::post(via, "way", &()).await?,
            Err(e) => return Err(e),
        };
        if !fits {
            let text = "important_via: name a device on the official API (cloud.connect) or one that hands its messages to \
                your program (relay.connect). A second linked number is no way out: WhatsApp would restrict that one too.";
            return Err(wrong(text));
        }
        Ok(())
    }

    /// WhatsApp refused this message because the number is restricted. An important one starts again on the other way.
    pub(crate) async fn go_other_way(&self, device: &str, id: &str) -> Result<bool> {
        let (row, wanted) = (device.to_owned(), id.to_owned());
        let goes = self
            .store
            .write(move |c| {
                let Some(via) = crate::rules::settings(c, &row)?.important_via else { return Ok(false) };
                let sql =
                    "SELECT chat FROM messages WHERE device_id = ?1 AND id = ?2 AND from_me = 1 AND state IN (0, 1)
                    AND iif(json_valid(extras), extras ->> '$.important' AND extras ->> '$.via' IS NULL, 0)
                    AND chat LIKE '%@s.whatsapp.net'";
                let chat: Option<String> =
                    c.prepare_cached(sql)?.query_row([&row, &wanted], |r| r.get(0)).optional()?;
                let Some(chat) = chat else {
                    // Another copy of this refusal may already have moved the message.
                    return c
                        .prepare_cached("SELECT 1 FROM carried WHERE device_id = ?1 AND id = ?2")?
                        .exists([&row, &wanted]);
                };
                if !note(c, &row, &wanted, &chat, &via, true)? {
                    return Ok(false);
                }
                let sql = "UPDATE messages SET state = 1, attempts = 0, not_before = 0, updated_at = 0
                    WHERE device_id = ?1 AND id = ?2 AND from_me = 1";
                c.prepare_cached(sql)?.execute(params![row, wanted])?;
                Ok(true)
            })
            .await?;
        if goes && let Ok(line) = self.line(device) {
            line.wake.notify_one();
        }
        Ok(goes)
    }

    /// Hands a message to the other device.
    pub(crate) async fn carry_through(
        &self,
        device: &str,
        via: &str,
        due: &mut Due,
    ) -> Result<Result<(), SendFailure>> {
        // The other number never saw the message that this one answers.
        due.out.reply = None;
        let template = self.store.read_now(|c| crate::rules::settings(c, device))?.important_template;
        if self.line(via).is_err() && cluster::others() > 0 {
            return Ok(self.carry_far(device, via, due, template).await);
        }
        self.send_through(via, due, template).await
    }

    /// Sends a message that is not of this device.
    pub(crate) async fn send_through(
        &self,
        via: &str,
        due: &mut Due,
        template: Option<ImportantTemplate>,
    ) -> Result<Result<(), SendFailure>> {
        let offline = || {
            let reason = format!("The device \"{via}\", which carries the important messages, is not connected.");
            Ok(Err(SendFailure::Retry(reason)))
        };
        let Ok(line) = self.line(via) else { return offline() };
        let mut interrupted = line.interrupted.subscribe();
        let Ok(link) = self.online_link(via).await else { return offline() };
        if let Err(failure) = self.in_code_template(via, &mut due.out)? {
            return Ok(Err(failure));
        }
        // What counts is whether the person wrote to the official number, and that one is always here.
        let sql = "SELECT EXISTS (SELECT 1 FROM chats WHERE device_id = ?1 AND chat = ?2 AND last_in_at > ?3)";
        let free = self.store.read_now(|c| {
            Ok(!crate::cloud::is_official(c, via)?
                || c.prepare_cached(sql)?.query_row(params![via, due.out.chat, now() - WINDOW], |r| r.get(0))?)
        })?;
        if let Err(reason) = if free { Ok(()) } else { fit_window(template, due) } {
            return Ok(Err(SendFailure::Permanent { code: "NEEDS_TEMPLATE", reason }));
        }
        tokio::select! {
            biased;
            _ = interrupted.changed() => offline(),
            done = self.hand_over(link.as_ref(), due) => done,
        }
    }
}

/// Outside the 24 hours after a person wrote, Meta takes only a template.
fn fit_window(template: Option<ImportantTemplate>, due: &mut Due) -> Result<(), String> {
    if matches!(due.out.content, Content::Template { .. }) {
        return Ok(());
    }
    let Some(template) = template else {
        let why = "This person did not write to the official number in the last 24 hours, so Meta takes only a template. \
            Name one in the device setting important_template.";
        return Err(why.into());
    };
    let text = due.out.content.text().map(in_one_line).filter(|t| !t.is_empty());
    let Some(text) = text.filter(|t| t.chars().count() <= BLANK) else {
        return Err(format!("Only a message with 1 to {BLANK} characters of text fits into the template."));
    };
    due.out.content = Content::Template {
        name: template.name,
        language: template.language,
        components: vec![json!({ "type": "body", "parameters": [{ "type": "text", "text": text }] })],
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::in_one_line;

    #[test]
    fn a_text_fits_into_the_blank_of_a_template() {
        assert_eq!(in_one_line(" Your code:\n\n\t123 456     now "), "Your code: 123 456 now");
    }
}

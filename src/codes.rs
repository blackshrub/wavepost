//! Login codes: WavePost makes the code, sends it, and later says whether somebody typed the right one. The app keeps
//! nothing, and nobody can guess for long.

use hmac::{Hmac, KeyInit, Mac};
use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Sha256;

use crate::content::{Content, Extras};
use crate::core::{ApiError, Core, NewMessage, now};
use crate::engine::{Outgoing, SendFailure};
use crate::limits::Bound;
use crate::ops::types::Address;
use crate::ops::whatsapp::ContactCheck;
use crate::rules::DeviceSettings;
use crate::template::{self, Variables};

/// One code for each person. A new one takes the place of the old one.
pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS login_codes (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    chat TEXT NOT NULL,
    proof BLOB,
    salt BLOB NOT NULL,
    tries INTEGER NOT NULL DEFAULT 0,
    expires_at INTEGER NOT NULL,
    sent_at INTEGER NOT NULL,
    hour_from INTEGER NOT NULL,
    in_hour INTEGER NOT NULL,
    PRIMARY KEY (device_id, chat)
) STRICT, WITHOUT ROWID;
";

const TRIES: i64 = 5;
/// Seconds between two codes for one person, and how many an hour brings at most.
const PAUSE: i64 = 30;
const IN_AN_HOUR: i64 = 5;

/// A template at Meta for login codes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CodeTemplate {
    pub name: String,
    /// The language of the template as Meta writes it, such as `en` or `pt_BR`.
    pub language: String,
}

impl CodeTemplate {
    /// Meta wants the code twice: in the text, and behind the button that copies it.
    fn with(self, code: &str) -> Content {
        let code = json!([{ "type": "text", "text": code }]);
        let components = vec![
            json!({ "type": "body", "parameters": code }),
            json!({ "type": "button", "sub_type": "url", "index": "0", "parameters": code }),
        ];
        Content::Template { name: self.name, language: self.language, components }
    }
}

fn no_template(device: &str) -> String {
    format!(
        "From an official number Meta takes a login code only in a template for codes. Name one in the setting \
        code_template of the device \"{device}\"."
    )
}

/// A login code to send. WavePost makes the code itself.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewLoginCode {
    /// The phone number with its country code.
    pub to: Address,
    /// The name of your app, for the text.
    #[serde(default)]
    pub app: Option<String>,
    /// Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number
    /// on the official API people get the words of Meta's template in its place.
    #[serde(default)]
    pub text: Option<String>,
    /// How many digits, 4 to 8. 6 when left out.
    #[serde(default)]
    pub digits: Option<u32>,
    /// How long it works, 1 to 60 minutes. 5 when left out.
    #[serde(default)]
    pub minutes: Option<u32>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CodeSent {
    pub to: String,
    pub message_id: String,
    pub expires_at: i64,
    /// When this person can get another code.
    pub again_at: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CodeChecked {
    /// True once. The same code never works a second time.
    pub ok: bool,
    /// `wrong`, `expired`, `too_many_tries` or `no_code`, when it is not right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    /// How often the person can still try this code.
    pub tries_left: i64,
}

fn proof(salt: &[u8], code: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(salt).expect("HMAC takes a key of any length");
    mac.update(code.as_bytes());
    mac
}

/// Every code is as likely as any other.
fn made(digits: u32) -> String {
    let all = 10_u128.pow(digits);
    // 122 random bits leave no digit more likely than another that anybody could notice.
    format!("{:0width$}", uuid::Uuid::new_v4().as_u128() % all, width = digits as usize)
}

fn person(core: &Core, device: &str, to: &Address) -> Result<String, ApiError> {
    let chat = core.chat_named(device, &to.0)?;
    if chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid") {
        return Ok(chat);
    }
    Err(ApiError::new(400, "VALIDATION_ERROR", "to: A login code goes to one person, not to a group."))
}

impl NewLoginCode {
    fn text(&self, code: &str, minutes: u32) -> Result<String, ApiError> {
        let app = self.app.as_deref().map(str::trim).filter(|a| !a.is_empty());
        let text = match (&self.text, app) {
            (Some(own), _) => own.as_str(),
            (None, Some(_)) => {
                "{{code}} is your code for {{app}}. It works for {{minutes}} minutes. Do not share it with anybody."
            }
            (None, None) => "{{code}} is your code. It works for {{minutes}} minutes. Do not share it with anybody.",
        };
        let content = Content::Text { text: text.into(), link_preview: false };
        if !template::names(&content).iter().any(|n| n.eq_ignore_ascii_case("code")) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "text: Put {{code}} where the code belongs."));
        }
        let mut with = Variables::from([("code".into(), code.into()), ("minutes".into(), minutes.to_string())]);
        with.extend(app.map(|a| ("app".to_owned(), a.to_owned())));
        Ok(template::fill(&content, &with)?.text().unwrap_or_default().to_owned())
    }
}

impl Core {
    pub async fn send_code(
        &self,
        bound: Option<std::sync::Arc<Bound>>,
        device: &str,
        new: NewLoginCode,
    ) -> Result<CodeSent, ApiError> {
        self.line(device)?;
        let chat = person(self, device, &new.to)?;
        let (digits, minutes) = (new.digits.unwrap_or(6), new.minutes.unwrap_or(5));
        if !(4..=8).contains(&digits) || !(1..=60).contains(&minutes) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "digits: 4 to 8. minutes: 1 to 60."));
        }
        let code = made(digits);
        let text = new.text(&code, minutes)?;
        let (official, own_way) = self
            .store
            .read_now(|c| Ok((crate::cloud::is_official(c, device)?, crate::relay::has_own_way(c, device)?)))?;
        if official && self.device_settings(device)?.code_template.is_none() {
            return Err(ApiError::new(422, "NEEDS_TEMPLATE", no_template(device)));
        }
        // The app can take another way at once, such as SMS, in place of waiting for a code that never comes. Only a linked
        // phone can ask WhatsApp who is there.
        if chat.ends_with("@s.whatsapp.net") && !own_way && self.is_online(device) {
            let known = self.act(device, ContactCheck { phones: vec![Address(chat.clone())] }).await?;
            if known.iter().all(|k| !k.on_whatsapp) {
                return Err(ApiError::new(422, "NOT_ON_WHATSAPP", "This number is not on WhatsApp."));
            }
        }
        let salt = uuid::Uuid::new_v4().as_bytes().to_vec();
        let sum = proof(&salt, &code).finalize().into_bytes().to_vec();
        let (row, to, at) = (device.to_owned(), chat.clone(), now());
        let expires_at = at + i64::from(minutes) * 60;
        let wait: Option<i64> = self
            .store
            .write(move |c| {
                let last: Option<(i64, i64, i64)> = c
                    .prepare_cached(
                        "SELECT sent_at, hour_from, in_hour FROM login_codes WHERE device_id = ?1 AND chat = ?2",
                    )?
                    .query_row([&row, &to], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                    .optional()?;
                let (from, count) = match last {
                    Some((sent, _, _)) if at < sent + PAUSE => return Ok(Some(sent + PAUSE - at)),
                    Some((_, from, count)) if at < from + 3600 && count >= IN_AN_HOUR => {
                        return Ok(Some(from + 3600 - at));
                    }
                    Some((_, from, count)) if at < from + 3600 => (from, count + 1),
                    _ => (at, 1_i64),
                };
                c.prepare_cached("DELETE FROM login_codes WHERE expires_at < ?1 AND hour_from < ?1 - 3600")?
                    .execute([at])?;
                c.prepare_cached("INSERT OR REPLACE INTO login_codes VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, ?7, ?8)")?
                    .execute(params![row, to, sum, salt, expires_at, at, from, count])?;
                Ok(None)
            })
            .await?;
        if let Some(wait) = wait {
            let text = format!("This person just got a code. Send the next one in {wait} seconds.");
            return Err(ApiError::new(429, "CODE_TOO_SOON", text));
        }
        let message = NewMessage {
            id: None,
            device: device.into(),
            chat: chat.clone(),
            content: Content::Text { text, link_preview: false },
            // Somebody waits for it with the phone in the hand.
            extras: Extras { any_hour: true, important: true, code: Some(code), ..Extras::default() },
            reply_to: None,
            idempotency_key: None,
            send_at: None,
            metadata: Some(json!({ "login_code": true })),
        };
        let sent = self.send_by(bound, message).await?;
        Ok(CodeSent { to: chat, message_id: sent.id, expires_at, again_at: at + PAUSE })
    }

    pub(crate) fn check_code_template(&self, device: &str, new: &mut DeviceSettings) -> Result<(), ApiError> {
        let Some(template) = &mut new.code_template else { return Ok(()) };
        template.name = template.name.trim().to_owned();
        template.language = template.language.trim().to_owned();
        if template.name.is_empty() || template.language.is_empty() {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "code_template: name and language."));
        }
        if !self.store.read_now(|c| crate::cloud::is_official(c, device))? {
            let text = "code_template: only a number on the official API has templates. cloud.connect sets one up.";
            return Err(ApiError::new(422, "ONLY_ON_CLOUD_API", text));
        }
        Ok(())
    }

    /// A login code leaves an official number in the template for codes, and in nothing else. The chat keeps the text.
    pub(crate) fn in_code_template(&self, device: &str, out: &mut Outgoing) -> anyhow::Result<Result<(), SendFailure>> {
        let Some(code) = &out.extras.code else { return Ok(Ok(())) };
        if !self.store.read_now(|c| crate::cloud::is_official(c, device))? {
            return Ok(Ok(()));
        }
        let Some(template) = self.store.read_now(|c| crate::rules::settings(c, device))?.code_template else {
            return Ok(Err(SendFailure::Permanent { code: "NEEDS_TEMPLATE", reason: no_template(device) }));
        };
        out.content = template.with(code);
        Ok(Ok(()))
    }

    pub async fn check_code(&self, device: &str, to: &Address, code: &str) -> Result<CodeChecked, ApiError> {
        self.line(device)?;
        let chat = person(self, device, to)?;
        // People type it with a space in the middle.
        let code: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        let device = device.to_owned();
        // In one transaction, so that a hundred tries at the same moment count as a hundred.
        let checked = self.store.write(move |c| {
            let no = |reason, tries_left| Ok(CodeChecked { ok: false, reason: Some(reason), tries_left });
            let sql = "SELECT proof, salt, tries, expires_at FROM login_codes WHERE device_id = ?1 AND chat = ?2";
            type Kept = (Option<Vec<u8>>, Vec<u8>, i64, i64);
            let kept: Option<Kept> = c
                .prepare_cached(sql)?
                .query_row([&device, &chat], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .optional()?;
            let Some((Some(sum), salt, tries, expires_at)) = kept else { return no("no_code", 0) };
            if expires_at <= now() {
                return no("expired", 0);
            }
            if tries >= TRIES {
                return no("too_many_tries", 0);
            }
            if proof(&salt, &code).verify_slice(&sum).is_err() {
                let sql = "UPDATE login_codes SET tries = tries + 1 WHERE device_id = ?1 AND chat = ?2";
                c.prepare_cached(sql)?.execute([&device, &chat])?;
                return no("wrong", TRIES - tries - 1);
            }
            // The row stays, because it counts the codes of this hour.
            let sql = "UPDATE login_codes SET proof = NULL WHERE device_id = ?1 AND chat = ?2";
            c.prepare_cached(sql)?.execute([&device, &chat])?;
            Ok(CodeChecked { ok: true, reason: None, tries_left: 0 })
        });
        Ok(checked.await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_has_its_digits_and_a_text_its_code() {
        assert!((0..200).all(|_| made(4).len() == 4 && made(8).bytes().all(|b| b.is_ascii_digit())));
        let new = |app: Option<&str>, text: Option<&str>| NewLoginCode {
            to: Address("447700900123".into()),
            app: app.map(Into::into),
            text: text.map(Into::into),
            digits: None,
            minutes: None,
        };
        assert!(new(None, None).text("0042", 5).unwrap().starts_with("0042 is your code. It works for 5 minutes."));
        assert!(new(Some("Bakery"), None).text("0042", 5).unwrap().contains("your code for Bakery."));
        assert_eq!(new(None, Some("Kode Anda {{ Code }}")).text("0042", 5).unwrap(), "Kode Anda 0042");
        assert!(new(None, Some("Kode Anda")).text("0042", 5).is_err());
    }
}

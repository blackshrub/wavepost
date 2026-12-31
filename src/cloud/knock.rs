//! Meta's webhook. One address serves every number: each word of Meta names the number or the account it is about.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::graph::Refusal;
use super::{Account, Ids, read};
use crate::core::{ApiError, Core};
use crate::engine::{Change, Inbound, LinkEvent, SendFailure, Sink};

/// Meta signs every request with the secret of the app.
pub(super) fn proven(secret: &str, headers: &HeaderMap, body: &[u8]) -> bool {
    let given = headers.get("x-hub-signature-256").and_then(|v| v.to_str().ok());
    let given = given.and_then(|v| v.strip_prefix("sha256=")).and_then(|v| hex::decode(v).ok());
    let (Some(given), Ok(mut mac)) = (given, Hmac::<Sha256>::new_from_slice(secret.as_bytes())) else { return false };
    mac.update(body);
    mac.verify_slice(&given).is_ok()
}

/// Meta asks once whether this address belongs to whoever entered it.
pub async fn greet(
    State(core): State<Arc<Core>>,
    Query(asked): Query<BTreeMap<String, String>>,
) -> Result<String, ApiError> {
    let given = asked.get("hub.verify_token").map(String::as_str).unwrap_or_default();
    let known = core.cloud_accounts()?.iter().any(|a| bool::from(a.verify_token.as_bytes().ct_eq(given.as_bytes())));
    if !known {
        let text = "This is not the verify_token of a device here. cloud.get shows it.";
        return Err(ApiError::new(403, "FORBIDDEN", text));
    }
    Ok(asked.get("hub.challenge").cloned().unwrap_or_default())
}

/// Answers only when everything is on disk. Meta sends the same again otherwise, for up to seven days.
pub async fn knock(State(core): State<Arc<Core>>, headers: HeaderMap, body: Bytes) -> Result<&'static str, ApiError> {
    let mine: Vec<Account> =
        core.cloud_accounts()?.into_iter().filter(|a| proven(&a.wish.app_secret, &headers, &body)).collect();
    if mine.is_empty() {
        let text = "This request is not signed with the app_secret of a device here.";
        return Err(ApiError::new(401, "UNAUTHORIZED", text));
    }
    let no = |_| ApiError::new(400, "BAD_REQUEST", "This is not a webhook of Meta.");
    let said: Value = serde_json::from_slice(&body).map_err(no)?;
    for entry in said["entry"].as_array().into_iter().flatten() {
        for change in entry["changes"].as_array().into_iter().flatten() {
            let (about, value) = (change["field"].as_str().unwrap_or_default(), &change["value"]);
            let number = value["metadata"]["phone_number_id"].as_str();
            for account in &mine {
                let is_for = match number {
                    Some(number) => account.wish.phone_number_id == number,
                    None => entry["id"].as_str() == Some(&account.wish.account_id),
                };
                if is_for {
                    core.cloud_said(&account.device, about, value).await?;
                }
            }
        }
    }
    Ok("OK")
}

fn each(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

/// Reactions, edits and answers name our own messages with Meta's id, and everybody here knows them by ours.
fn renamed(ids: &Ids, mut m: Inbound) -> anyhow::Result<Inbound> {
    if let Some(Change::Reaction { target, .. } | Change::Edit { target, .. } | Change::Revoke { target, .. }) =
        &mut m.change
    {
        *target = ids.ours(target)?;
    }
    m.reply_to = m.reply_to.map(|id| ids.ours(&id)).transpose()?;
    Ok(m)
}

impl Core {
    async fn cloud_said(&self, device: &str, about: &str, value: &Value) -> Result<(), ApiError> {
        let ids = Ids { store: self.store.clone(), device: device.to_owned() };
        match about {
            "messages" => {
                let mut batch = Vec::new();
                for m in each(&value["messages"]) {
                    if let Some(news) = read::new_number(m) {
                        self.handle(device, news).await?;
                    } else if let Some(one) = read::message(m, &value["contacts"], None) {
                        batch.push(renamed(&ids, one)?);
                    }
                }
                if !batch.is_empty() {
                    self.inbound(device, batch).await?;
                }
                for s in each(&value["statuses"]) {
                    self.cloud_status(device, &ids, s).await?;
                }
                for e in each(&value["errors"]) {
                    self.cloud_news(device, "errors", e).await?;
                }
            }
            "smb_message_echoes" => {
                let to = |m: &Value| read::person(&m["to"], &m["to_user_id"]);
                let one = |m: &Value| read::message(m, &Value::Null, Some(&to(m)?)).map(|m| renamed(&ids, m));
                let batch = each(&value["message_echoes"]).filter_map(one).collect::<anyhow::Result<Vec<_>>>()?;
                if !batch.is_empty() {
                    self.inbound(device, batch).await?;
                }
            }
            "history" => {
                let own = read::person(&value["metadata"]["display_phone_number"], &Value::Null).unwrap_or_default();
                for part in each(&value["history"]) {
                    if part["errors"].is_array() {
                        self.handle(device, LinkEvent::PastLost).await?;
                    } else {
                        self.handle(device, LinkEvent::Past(read::past(part, &own))).await?;
                    }
                }
            }
            "smb_app_state_sync" => self.handle(device, LinkEvent::People(read::people(value))).await?,
            "account_update" => {
                for limit in each(&value["restriction_info"]) {
                    if limit["restriction_type"] == "RESTRICTED_BIZ_INITIATED_MESSAGING" {
                        let reason = Some("Meta does not let this number write to people first.".into());
                        let until = limit["expiration"].as_i64();
                        self.handle(device, LinkEvent::Restricted { until, reason }).await?;
                    }
                }
                self.cloud_news(device, about, value).await?;
            }
            // Templates, the quality of the number, choices of people about advertising, and what Meta adds later.
            _ => self.cloud_news(device, about, value).await?,
        }
        Ok(())
    }

    async fn cloud_news(&self, device: &str, about: &str, value: &Value) -> Result<(), ApiError> {
        Ok(self.device_event(device, "cloud.news", json!({ "about": about, "data": value })).await?)
    }

    async fn cloud_status(&self, device: &str, ids: &Ids, s: &Value) -> Result<(), ApiError> {
        let Some(theirs) = s["id"].as_str() else { return Ok(()) };
        let ours = match s["biz_opaque_callback_data"].as_str() {
            Some(ours) => {
                ids.keep(ours, theirs).await?;
                ours.to_owned()
            }
            None => ids.ours(theirs)?,
        };
        if s["status"] == "failed" {
            let SendFailure::Permanent { code, reason } = Refusal::told(&s["errors"][0]) else { return Ok(()) };
            // Meta took the message at first, so it counts as sent until now.
            return Ok(self.fail_late(device, &ours, code, &reason).await?);
        }
        if let Some(news) = read::status(s, ours) {
            self.handle(device, news).await?;
        }
        Ok(())
    }
}

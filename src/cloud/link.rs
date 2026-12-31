//! A number on the official API, as a connection like any other.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};
use async_trait::async_trait;
use serde_json::{Value, json};

use super::graph::Refusal;
use super::{Account, Graph, Ids, Tried, about, out};
use crate::content::Content;
use crate::core::ApiError;
use crate::engine::{Link, LinkEvent, Outgoing, Sealed, SendFailure, Sink, Talk, Wires};
use crate::ops::types::{Key, Media, Typing};
use crate::ops::whatsapp::{Action, BusinessChange};

/// How often Meta is asked whether the number and the token still work, in seconds.
const LOOK: u64 = 600;
const LOOK_AGAIN: u64 = if cfg!(debug_assertions) { 1 } else { 30 };

const PROFILE: &str = "about,address,description,email,profile_picture_url,websites,vertical";

pub(super) struct Official {
    graph: Graph,
    number: String,
    catalog: Option<String>,
    ids: Ids,
    sink: Arc<dyn Sink>,
    watch: tokio::task::AbortHandle,
}

fn only_linked(what: &str) -> ApiError {
    let text = format!("The official API of WhatsApp cannot do this ({what}). A number that is linked to a phone can.");
    ApiError::new(422, "NOT_ON_CLOUD_API", text)
}

/// `to` for a phone number, `recipient` for a business-scoped id, and a group by its own kind.
fn place(chat: &str) -> Value {
    match chat.split_once('@') {
        Some((group, "g.us")) => json!({ "recipient_type": "group", "to": group }),
        Some((id, "lid")) => json!({ "recipient_type": "individual", "recipient": id }),
        Some((number, _)) => json!({ "recipient_type": "individual", "to": number }),
        None => json!({ "recipient_type": "individual", "to": chat }),
    }
}

/// A person as the block list takes them.
fn person(contact: &str) -> Value {
    match contact.split_once('@') {
        Some((id, "lid")) => json!({ "user_id": id }),
        Some((number, _)) => json!({ "user": format!("+{number}") }),
        None => json!({ "user": contact }),
    }
}

/// Tells when the number can be used and when not. The first answer opens the queue.
async fn watch(graph: Graph, device: String, number: String, sink: Arc<dyn Sink>) {
    let online = AtomicBool::new(false);
    loop {
        let pause = match about(&graph, &number).await {
            Ok(found) => {
                if !online.swap(true, Ordering::Relaxed) {
                    let jid = found.address().unwrap_or_else(|| format!("{number}@s.whatsapp.net"));
                    sink.event(&device, LinkEvent::Online { jid, name: found.verified_name.unwrap_or_default() }).await;
                }
                LOOK
            }
            Err(e) => {
                tracing::warn!(device, reason = e.message, "the official API does not answer for this number");
                online.store(false, Ordering::Relaxed);
                sink.event(&device, LinkEvent::Offline { reason: e.message }).await;
                LOOK_AGAIN
            }
        };
        tokio::time::sleep(Duration::from_secs(pause)).await;
    }
}

impl Official {
    pub fn open(account: &Account, graph: Graph, ids: Ids, sink: Arc<dyn Sink>) -> Self {
        let number = account.wish.phone_number_id.clone();
        let watch = tokio::spawn(watch(graph.clone(), account.device.clone(), number.clone(), sink.clone()));
        Self { graph, number, catalog: account.wish.catalog_id.clone(), ids, sink, watch: watch.abort_handle() }
    }

    async fn put(&self, file: &Media) -> Result<String, SendFailure> {
        let gone = || SendFailure::Permanent {
            code: "MEDIA_MISSING",
            reason: "The file of this message is not here any more.".into(),
        };
        let path = file.file.as_deref().ok_or_else(gone)?;
        let mime = file.mime.as_deref().unwrap_or("application/octet-stream");
        Ok(self.graph.upload(&self.number, path, mime, file.name.as_deref().unwrap_or("file")).await?)
    }

    async fn say(&self, mut message: Value) -> Result<Value, Refusal> {
        message["messaging_product"] = "whatsapp".into();
        self.graph.post(&format!("{}/messages", self.number), &message).await
    }

    async fn blocks(&self, remove: bool, contact: &str) -> Result<Value, ApiError> {
        let body = json!({ "messaging_product": "whatsapp", "block_users": [person(contact)] });
        let verb = if remove { reqwest::Method::DELETE } else { reqwest::Method::POST };
        self.graph.ask(verb, &format!("{}/block_users", self.number), &[], Some(&body)).await?;
        Ok(json!({ "ok": true }))
    }

    async fn profile(&self) -> Result<Value, ApiError> {
        let path = format!("{}/whatsapp_business_profile", self.number);
        Ok(self.graph.get(&path, &[("fields", PROFILE)]).await?["data"][0].take())
    }

    async fn set_profile(&self, mut fields: Value) -> Result<Value, ApiError> {
        fields["messaging_product"] = "whatsapp".into();
        self.graph.post(&format!("{}/whatsapp_business_profile", self.number), &fields).await?;
        Ok(json!({ "ok": true }))
    }

    async fn change_business(&self, wish: BusinessChange) -> Result<Value, ApiError> {
        let more = wish.cart.is_some()
            || wish.hours.is_some()
            || wish.timezone.is_some()
            || wish.hours_note.is_some()
            || wish.latitude.is_some()
            || wish.longitude.is_some();
        if more {
            return Err(only_linked("hours, a place on the map and the cart. cloud.change_shop turns the cart on"));
        }
        let mut fields = json!({});
        for (field, value) in [("description", wish.description), ("email", wish.email), ("address", wish.address)] {
            if let Some(value) = value {
                fields[field] = value.into();
            }
        }
        if let Some(websites) = wish.websites {
            fields["websites"] = websites.into();
        }
        if let Some(kinds) = wish.categories {
            let [kind] = kinds.as_slice() else {
                let text = "categories: the official API takes one, such as RETAIL.";
                return Err(ApiError::new(400, "VALIDATION_ERROR", text));
            };
            fields["vertical"] = kind.to_uppercase().into();
        }
        self.set_profile(fields).await
    }

    /// Meta shows "typing" only as an answer to a message, and marks that message as read with it.
    async fn seen(&self, message: &str, typing: bool) -> Result<Value, ApiError> {
        let mut told = json!({ "status": "read", "message_id": self.ids.theirs(message)? });
        if typing {
            told["typing_indicator"] = json!({ "type": "text" });
        }
        self.say(told).await?;
        Ok(json!({ "ok": true }))
    }
}

#[async_trait]
impl Link for Official {
    async fn prepare(&self, m: &Outgoing) -> Result<Vec<u8>, SendFailure> {
        let said = |e: ApiError| SendFailure::Permanent { code: e.code, reason: e.message };
        let mut put = Vec::new();
        for file in out::files(&m.content) {
            put.push((file.id.clone(), self.put(file).await?));
        }
        let id =
            |file: &Media| put.iter().find(|(own, _)| *own == file.id).map(|(_, id)| id.clone()).unwrap_or_default();
        let mut whole = out::message(&m.content, self.catalog.as_deref(), &id).map_err(said)?;
        for (field, value) in place(&m.chat).as_object().into_iter().flatten() {
            whole[field] = value.clone();
        }
        // Meta gives this back with every status, so a status that overtakes the answer still finds its message.
        whole["biz_opaque_callback_data"] = m.id.clone().into();
        if let Some(asked) = &m.reply {
            let quoted = self.ids.theirs(&asked.id).map_err(|e| SendFailure::Retry(e.to_string()))?;
            whole["context"] = json!({ "message_id": quoted });
        }
        Ok(whole.to_string().into_bytes())
    }

    /// An id goes to Meta once. When no answer came, only Meta's webhook can say whether the message went out.
    async fn send(&self, m: &Outgoing) -> Result<(), SendFailure> {
        let here = |e: anyhow::Error| SendFailure::Retry(format!("{e:#}"));
        let raw = match &m.raw {
            Some(raw) => raw.clone(),
            None => self.prepare(m).await?,
        };
        let body: Value = serde_json::from_slice(&raw).map_err(|e| here(e.into()))?;
        let unsure = || SendFailure::Permanent {
            code: "CLOUD_NO_ANSWER",
            reason: "Meta did not answer. The message may have arrived, so it does not go out again.".into(),
        };
        match self.ids.begin(&m.id).await.map_err(here)? {
            Tried::Never => {}
            Tried::Unsure => return Err(unsure()),
            Tried::Accepted => {
                self.sink.event(&self.ids.device, LinkEvent::Ack { id: m.id.clone(), refused: None }).await;
                return Ok(());
            }
        }
        match self.say(body).await {
            Ok(answer) => {
                let theirs = answer["messages"][0]["id"].as_str().filter(|id| !id.is_empty()).ok_or_else(unsure)?;
                self.ids.keep(&m.id, theirs).await.map_err(|_| unsure())?;
                self.sink.event(&self.ids.device, LinkEvent::Ack { id: m.id.clone(), refused: None }).await;
                Ok(())
            }
            Err(e) if e.unsure => Err(unsure()),
            Err(e) => {
                self.ids.forget(&m.id).await.map_err(here)?;
                Err(e.into())
            }
        }
    }

    async fn download(&self, raw: &[u8], _of: Option<Key>, to: PathBuf) -> Result<(), ApiError> {
        let m: Value = serde_json::from_slice(raw).unwrap_or_default();
        let id = m["type"].as_str().and_then(|kind| m[kind]["id"].as_str());
        let id = id.ok_or_else(|| ApiError::new(404, "NO_FILE", "This message has no file."))?;
        Ok(self.graph.save(id, &to).await?)
    }

    // Votes and edits come in the clear here.
    async fn unseal(&self, _: Sealed) -> Option<Vec<String>> {
        None
    }

    async fn unseal_edit(&self, _: Sealed) -> Option<Content> {
        None
    }

    async fn act(&self, action: Action) -> Result<Value, ApiError> {
        let done = json!({ "ok": true });
        match action {
            Action::React(wish) => {
                let target = self.ids.theirs(&wish.key.id)?;
                let mut told = place(&wish.key.chat);
                told["type"] = "reaction".into();
                told["reaction"] = json!({ "message_id": target, "emoji": wish.emoji });
                let id = self.say(told).await?["messages"][0]["id"].take();
                Ok(json!({ "id": id }))
            }
            Action::MarkRead(wish) => match wish.ids.last() {
                Some(last) => self.seen(last, false).await,
                None => Ok(done),
            },
            Action::ChatTyping(wish) if matches!(wish.state, Typing::Stopped) => Ok(done),
            Action::ChatTyping(wish) => match self.ids.last_from(&wish.chat.0)? {
                Some(last) => self.seen(&last, true).await,
                None => {
                    let text = "The official API shows typing only as an answer, and nobody wrote in this chat yet.";
                    Err(ApiError::new(409, "NOTHING_TO_ANSWER", text))
                }
            },
            Action::ContactBlocked(_) => {
                let path = format!("{}/block_users", self.number);
                let found = self.graph.get(&path, &[("limit", "1000")]).await?;
                let one = |p: &Value| {
                    let id = super::read::person(&p["wa_id"], &p["user_id"])?;
                    Some(json!({ "id": id, "blocked_at": null }))
                };
                Ok(found["data"].as_array().into_iter().flatten().filter_map(one).collect())
            }
            Action::ContactBlock(wish) => self.blocks(false, &wish.contact.0).await,
            Action::ContactUnblock(wish) => self.blocks(true, &wish.contact.0).await,
            Action::BusinessGet(wish) => {
                let own = about(&self.graph, &self.number).await?.address();
                if own.as_ref() != Some(&wish.business.0) {
                    return Err(only_linked("the profile of somebody else"));
                }
                let p = self.profile().await?;
                let kinds: Vec<Value> =
                    p["vertical"].as_str().map(|v| json!({ "id": v, "name": v })).into_iter().collect();
                Ok(json!({
                    "id": own, "description": p["description"], "email": p["email"], "address": p["address"],
                    "websites": p["websites"].as_array().cloned().unwrap_or_default(), "categories": kinds,
                    "timezone": null, "hours": [],
                }))
            }
            Action::BusinessChange(wish) => self.change_business(wish).await,
            Action::ProfileSetAbout(wish) => self.set_profile(json!({ "about": wish.about })).await,
            Action::ProfileSetPicture(wish) => {
                let gone = || ApiError::new(400, "VALIDATION_ERROR", "picture: this file is not here.");
                let path = wish.picture.file.as_deref().ok_or_else(gone)?;
                let bytes = crate::convert::as_avatar(tokio::fs::read(path).await.map_err(|_| gone())?).await?;
                let handle = self.graph.handle(bytes, "image/jpeg").await?;
                self.set_profile(json!({ "profile_picture_handle": handle })).await
            }
            other => Err(only_linked(other.name())),
        }
    }

    async fn dial(&self, _: &str, _: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        Err(only_linked("calls"))
    }

    async fn pick_up(&self, _: &str, _: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        Err(only_linked("calls"))
    }

    async fn pair_code(&self, _: &str) -> Result<String> {
        bail!("A number on the official API is not linked with a code.")
    }

    async fn answer_passkey(&self, _: Vec<u8>, _: Vec<u8>) -> Result<()> {
        bail!("A number on the official API has no passkey.")
    }

    async fn confirm_passkey(&self) -> Result<()> {
        bail!("A number on the official API has no passkey.")
    }

    /// No phone lists this device.
    async fn logout(&self) -> bool {
        true
    }

    async fn stop(&self) {
        self.watch.abort();
    }
}

impl Drop for Official {
    fn drop(&mut self) {
        self.watch.abort();
    }
}

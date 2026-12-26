//! The labels of a chat, next to the chat. They live on the phone, so the last list is kept for a moment.

use std::sync::Arc;
use std::time::{Duration, Instant};

use schemars::JsonSchema;
use serde::Serialize;
use tokio::time::timeout;

use crate::core::{ApiError, Core};
use crate::ops::types::Label;
use crate::ops::whatsapp::LabelList;
use crate::people::{Chat, Contact};

const FRESH: Duration = Duration::from_secs(60);
/// A list of chats never waits longer than this for the labels.
const PATIENCE: Duration = Duration::from_secs(1);

/// The last list, and when it came. News about a label ends it at once.
#[derive(Default)]
pub(crate) struct Labels {
    known: Option<Arc<Vec<Label>>>,
    at: Option<Instant>,
}

impl Labels {
    /// The old list stays for the time without a connection.
    pub(crate) fn stale(&mut self) {
        self.at = None;
    }

    pub(crate) fn learn(&mut self, all: Vec<Label>) {
        *self = Self { known: Some(Arc::new(all)), at: Some(Instant::now()) };
    }
}

/// A label as it stands next to a chat.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct OnChat {
    pub id: String,
    pub name: String,
    pub color: Option<i32>,
}

impl Core {
    /// The labels as they were a moment ago, asked again when that is too long ago.
    async fn known_labels(&self, device: &str) -> Arc<Vec<Label>> {
        let Ok(line) = self.line(device) else { return Arc::default() };
        let (known, fresh) = {
            let mut labels = line.labels.lock();
            let fresh = labels.at.is_some_and(|at| at.elapsed() < FRESH);
            // Whoever fails now is not asked again with the next request.
            labels.at = Some(labels.at.filter(|_| fresh).unwrap_or_else(Instant::now));
            (labels.known.clone(), fresh)
        };
        if !fresh && self.is_online(device) {
            let (core, id) = (self.arc(), device.to_owned());
            let ask = tokio::spawn(async move { core.act(&id, LabelList {}).await });
            // The question goes on when nobody waits for it any more.
            if timeout(PATIENCE, ask).await.is_ok() {
                return line.labels.lock().known.clone().unwrap_or_default();
            }
        }
        known.unwrap_or_default()
    }

    /// The chats with a label. Without a connection it is the last list that was seen.
    pub(crate) async fn labeled(&self, device: &str, label: &str) -> Result<Vec<String>, ApiError> {
        let mut all = self.known_labels(device).await;
        if all.is_empty() {
            all = Arc::new(self.act(device, LabelList {}).await?);
        }
        let found = all.iter().find(|l| l.id == label || l.name.eq_ignore_ascii_case(label));
        found
            .map(|l| l.chats.clone())
            .ok_or_else(|| ApiError::new(404, "LABEL_NOT_FOUND", "This number has no such label."))
    }

    pub(crate) async fn labels_on(&self, device: &str, chat: &str) -> Vec<OnChat> {
        on(&self.known_labels(device).await, chat)
    }

    pub(crate) async fn label_chats(&self, device: &str, chats: &mut [Chat]) {
        let all = self.known_labels(device).await;
        chats.iter_mut().for_each(|c| c.labels = on(&all, &c.id));
    }

    pub(crate) async fn label_contacts(&self, device: &str, people: &mut [Contact]) {
        let all = self.known_labels(device).await;
        people.iter_mut().for_each(|p| p.labels = on(&all, &p.id));
    }
}

fn on(all: &[Label], chat: &str) -> Vec<OnChat> {
    let here = all.iter().filter(|l| l.chats.iter().any(|c| c == chat));
    here.map(|l| OnChat { id: l.id.clone(), name: l.name.clone(), color: l.color }).collect()
}

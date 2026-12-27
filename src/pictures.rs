//! Where the pictures of people and groups are. WhatsApp gives an address that works for some days, so the last one is kept
//! and asked for again when it has run out.

use std::collections::VecDeque;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use crate::core::{ApiError, Core, now};
use crate::ops::types::{Address, Picture};
use crate::ops::whatsapp::{ContactPicture, GroupPicture};
use crate::people::Chat;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS pictures (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    url TEXT,
    until INTEGER NOT NULL,
    PRIMARY KEY (device_id, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS abouts (
    device_id TEXT PRIMARY KEY NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    about TEXT NOT NULL
) STRICT, WITHOUT ROWID;
";

/// Between two questions about pictures nobody waits for. Phones ask faster than this while somebody scrolls.
const PACE: Duration = Duration::from_millis(700);
/// More than one screen of chats is never waiting.
const MOST_DUE: usize = 200;
/// Who has no picture, or hides it, is asked again after this long.
const NONE_FOR: i64 = 86_400;

/// Until when an address works. WhatsApp writes it into the address itself.
fn until(url: &str) -> i64 {
    let end = url.split(['?', '&']).find_map(|part| part.strip_prefix("oe="));
    end.and_then(|hex| i64::from_str_radix(hex, 16).ok()).unwrap_or_else(|| now() + 86_400)
}

/// The address of a picture as far as it is known. `None` when it has to be asked for.
pub(crate) fn known(c: &Connection, device: &str, id: &str) -> rusqlite::Result<Option<Option<String>>> {
    let sql = "SELECT url FROM pictures WHERE device_id = ?1 AND id = ?2 AND until > ?3";
    c.prepare_cached(sql)?.query_row(params![device, id, now()], |r| r.get(0)).optional()
}

impl Core {
    pub(crate) async fn keep_picture(&self, device: &str, id: &str, answer: &Value) -> anyhow::Result<()> {
        let url = answer["url"].as_str().map(str::to_owned);
        let end = url.as_deref().map_or_else(|| now() + NONE_FOR, until);
        let (device, id) = (device.to_owned(), id.to_owned());
        let sql = "INSERT OR REPLACE INTO pictures (device_id, id, url, until) VALUES (?1, ?2, ?3, ?4)";
        self.store.write(move |c| c.prepare_cached(sql)?.execute(params![device, id, url, end]).map(drop)).await
    }

    /// Somebody changed or removed a picture.
    pub(crate) async fn picture_changed(&self, device: &str, id: &str, removed: bool) -> anyhow::Result<()> {
        if removed {
            return self.keep_picture(device, id, &Value::Null).await;
        }
        let (device, id) = (device.to_owned(), id.to_owned());
        let sql = "DELETE FROM pictures WHERE device_id = ?1 AND id = ?2";
        self.store.write(move |c| c.prepare_cached(sql)?.execute([device, id]).map(drop)).await
    }

    /// Puts the known pictures next to the chats. The others are asked for one after the other, and are there the next time.
    pub(crate) fn show_pictures(&self, device: &str, chats: &mut [Chat]) -> Result<(), ApiError> {
        let mut missing = Vec::new();
        self.store.read_now(|c| {
            for chat in chats.iter_mut().filter(|c| matches!(c.kind, "person" | "group")) {
                match known(c, device, &chat.id)? {
                    Some(url) => chat.picture_url = url,
                    None => missing.push(chat.id.clone()),
                }
            }
            Ok(())
        })?;
        if missing.is_empty() || !self.is_online(device) {
            return Ok(());
        }
        let line = self.line(device)?;
        let idle = {
            let mut due = line.pictures_due.lock();
            let (all, idle) = due.get_or_insert_with(|| (VecDeque::new(), true));
            missing.retain(|id| !all.contains(id));
            all.extend(missing);
            all.truncate(MOST_DUE);
            std::mem::replace(idle, false)
        };
        if idle {
            let (core, device) = (self.arc(), device.to_owned());
            tokio::spawn(async move { core.fetch_pictures(&device).await });
        }
        Ok(())
    }

    async fn fetch_pictures(&self, device: &str) {
        let Ok(line) = self.line(device) else { return };
        loop {
            let next = line.pictures_due.lock().as_mut().and_then(|(all, _)| all.pop_front());
            let Some(id) = next else { break };
            let (place, small) = (Address(id.clone()), true);
            let asked = if id.ends_with("@g.us") {
                self.act(device, GroupPicture { group: place, small, community: false }).await
            } else {
                self.act(device, ContactPicture { contact: place, small }).await
            };
            if asked.is_err() {
                // Slow down, or offline. Whoever looks at the list again starts it again.
                break;
            }
            tokio::time::sleep(PACE).await;
        }
        *line.pictures_due.lock() = None;
    }

    /// After login: what the number shows about itself, once.
    pub(crate) async fn learn_self(&self, device: &str, jid: &str) -> Result<(), ApiError> {
        let sql = "SELECT EXISTS (SELECT 1 FROM abouts WHERE device_id = ?1)";
        let own = Address(jid.to_owned());
        if !self.store.read_now(|c| c.query_row(sql, [device], |r| r.get::<_, bool>(0)))? {
            let me = self.act(device, crate::ops::whatsapp::ContactInfo { contact: own.clone() }).await?;
            // Whoever set a new one while WhatsApp was answering has the last word.
            let (device, about) = (device.to_owned(), me.about.unwrap_or_default());
            let sql = "INSERT OR IGNORE INTO abouts VALUES (?1, ?2)";
            self.store.write(move |c| c.execute(sql, [device, about]).map(drop)).await?;
        }
        if self.store.read_now(|c| known(c, device, jid))?.is_none() {
            let _: Picture = self.act(device, ContactPicture { contact: own, small: true }).await?;
        }
        Ok(())
    }

    pub(crate) async fn keep_about(&self, device: &str, about: String) -> anyhow::Result<()> {
        let device = device.to_owned();
        self.store
            .write(move |c| c.execute("INSERT OR REPLACE INTO abouts VALUES (?1, ?2)", [device, about]).map(drop))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_says_itself_how_long_it_works() {
        let url = "https://pps.whatsapp.net/v/t61.24694-24/1_n.jpg?ccb=11-4&oh=01_Q5&oe=6B49D200&_nc_cat=100";
        assert_eq!(until(url), 0x6B49_D200);
        assert!(until("https://example.com/ana.jpg") > now());
    }
}

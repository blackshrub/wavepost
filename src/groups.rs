//! What the gateway adds to WhatsApp's own answers about groups: names for the list of chats, the place of this number
//! in a group, one answer for many equal questions, and a new group that is never made twice.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use parking_lot::Mutex;
use rusqlite::params;
use serde_json::{Value, json};
use tokio::sync::OnceCell;
use tokio::time::timeout;

use crate::core::{ApiError, Core, now};
use crate::engine::Link;
use crate::ops::types::{Address, Group, GroupWishes};
use crate::ops::whatsapp::{Action, GroupCreate, GroupGet, GroupList, GroupSettings};

/// How long an answer about one group is given again. News about any group ends it at once.
const FRESH: Duration = Duration::from_secs(10);
/// A group without a name makes the gateway read the list of all groups, at most this often.
const ASK_NAMES: i64 = 3600;

/// The last answers about single groups. Programs ask the same thing in a row, and WhatsApp slows down whoever does.
#[derive(Default)]
pub(crate) struct Answers(Mutex<HashMap<String, (Instant, Place)>>);

/// Where the answer to one question comes to stand. Whoever asks the same waits for it here.
type Place = Arc<OnceCell<Value>>;

impl Answers {
    fn place(&self, group: &str) -> Place {
        let mut all = self.0.lock();
        all.retain(|_, (at, _)| at.elapsed() < FRESH);
        all.entry(group.to_owned()).or_insert_with(|| (Instant::now(), Arc::default())).1.clone()
    }

    pub(crate) fn forget(&self) {
        self.0.lock().clear();
    }
}

/// The part of a list that somebody asked for. `who` holds every id of the person to look for.
pub(crate) fn chosen(mut all: Vec<Group>, ask: &GroupList, who: &[String]) -> Vec<Group> {
    if let Some(words) = ask.search.as_deref().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()) {
        all.retain(|g| g.name.as_ref().is_some_and(|n| n.to_lowercase().contains(&words)));
    }
    if !who.is_empty() {
        let known = |id: Option<&String>| id.is_some_and(|id| who.contains(id));
        all.retain(|g| {
            g.participants.iter().any(|p| known(Some(&p.id)) || known(p.phone.as_ref()) || known(p.lid.as_ref()))
        });
    }
    all.sort_by_cached_key(|g| (g.name.as_ref().map(|n| n.to_lowercase()), g.id.clone()));
    let most = ask.limit.map_or(usize::MAX, |l| l as usize);
    all.into_iter().skip(ask.offset.unwrap_or(0) as usize).take(most).collect()
}

impl GroupWishes {
    fn any(&self) -> bool {
        let Self {
            only_admins_send,
            only_admins_edit,
            approve_members,
            members_can_add,
            members_can_share_link,
            share_history,
        } = self;
        [only_admins_send, only_admins_edit, approve_members, members_can_add, members_can_share_link, share_history]
            .iter()
            .any(|wish| wish.is_some())
    }

    fn of(self, group: &str) -> GroupSettings {
        GroupSettings {
            group: Address(group.to_owned()),
            only_admins_send: self.only_admins_send,
            only_admins_edit: self.only_admins_edit,
            approve_members: self.approve_members,
            members_can_add: self.members_can_add,
            members_can_share_link: self.members_can_share_link,
            share_history: self.share_history,
            block_frequently_forwarded: None,
            admin_reports: None,
            limit_sharing: None,
            disappearing_seconds: None,
        }
    }
}

/// One question to WhatsApp, and a clear word when no answer comes.
pub(crate) async fn ask(link: &Arc<dyn Link>, action: Action, seconds: u64) -> Result<Value, ApiError> {
    timeout(Duration::from_secs(seconds), link.act(action))
        .await
        .map_err(|_| ApiError::new(504, "WA_NO_ANSWER", "WhatsApp did not answer in time. Try again."))?
}

impl Core {
    /// Reads one group. Equal questions within a few seconds share one answer.
    pub(crate) async fn one_group(&self, device: &str, link: &Arc<dyn Link>, a: GroupGet) -> Result<Value, ApiError> {
        let place = self.line(device)?.groups.place(&a.group.0);
        place.get_or_try_init(|| ask(link, Action::GroupGet(a), 60)).await.cloned()
    }

    /// Makes a group. When the answer gets lost, it looks whether the group is there before it speaks of a failure.
    pub(crate) async fn new_group(
        &self,
        device: &str,
        link: &Arc<dyn Link>,
        a: GroupCreate,
    ) -> Result<Value, ApiError> {
        let (name, wishes, from) = (a.name.clone(), a.settings.clone(), now());
        let mut made = match ask(link, Action::GroupCreate(a), 60).await {
            Err(e) if e.code == "WA_NO_ANSWER" => made_anyway(self, device, link, &name, from).await?,
            answer => answer?,
        };
        let id = made["id"].as_str().unwrap_or_default().to_owned();
        if !wishes.any() {
            return Ok(made);
        }
        match ask(link, Action::GroupSettings(wishes.of(&id)), 60).await {
            Err(e) => made["settings_error"] = e.message.into(),
            Ok(_) => {
                if let Ok(now) = ask(link, Action::GroupGet(GroupGet { group: Address(id) }), 20).await {
                    made["settings"] = now["settings"].clone();
                }
            }
        }
        Ok(made)
    }

    /// Whoever pulls strangers into groups is restricted like whoever writes to them, so they count as new chats.
    pub(crate) async fn count_strangers(&self, device: &str, asked: Vec<Address>, answer: &Value) -> Result<()> {
        let told = answer.as_array().or(answer["not_added"].as_array());
        let refused = |id: &str| told.is_some_and(|all| all.iter().any(|c| c["id"] == id && c["ok"] == false));
        let added: Vec<String> = asked.into_iter().map(|a| a.0).filter(|id| !refused(id)).collect();
        let device = device.to_owned();
        self.store
            .write(move |c| {
                let sql = "INSERT INTO chats (device_id, chat, first_out_at) VALUES (?1, ?2, ?3)
                    ON CONFLICT DO UPDATE SET first_out_at = ?3 WHERE first_out_at IS NULL AND last_in_at IS NULL";
                let mut put = c.prepare_cached(sql)?;
                added.iter().try_for_each(|id| put.execute(params![device, id, now()]).map(drop))
            })
            .await
    }

    /// Takes the names out of an answer, and says what this number is in each group.
    pub(crate) async fn know_groups(&self, device: &str, answer: &mut Value) -> Result<()> {
        let own = self.store.read_now(|c| crate::person::own_ids(c, device))?;
        let mut names = Vec::new();
        let mut look = |g: &mut Value| {
            if let (Some(id), Some(name)) = (g["id"].as_str(), g["name"].as_str()) {
                names.push((id.to_owned(), name.to_owned()));
            }
            let mine = |p: &&Value| {
                ["id", "phone", "lid"].iter().any(|k| p[k].as_str().is_some_and(|id| own.iter().any(|o| o == id)))
            };
            if let Some(role) =
                g["participants"].as_array().and_then(|all| all.iter().find(mine)).map(|p| p["role"].clone())
            {
                let open = g["settings"]["only_admins_send"] != true || role != "member";
                g["can_write"] = json!(open && g["suspended"] != true);
                g["role"] = role;
            }
        };
        match answer {
            Value::Array(all) => all.iter_mut().for_each(look),
            one => look(one),
        }
        self.name_groups(device, names).await
    }

    /// Writes only what is new, because a list with hundreds of groups is read again and again.
    pub(crate) async fn name_groups(&self, device: &str, mut names: Vec<(String, String)>) -> Result<()> {
        self.store.read_now(|c| {
            let mut known = c.prepare_cached(
                "SELECT EXISTS (SELECT 1 FROM chats WHERE device_id = ?1 AND chat = ?2 AND name = ?3)",
            )?;
            let mut new = Vec::new();
            for (id, name) in names.drain(..) {
                if !known.query_row([device, &id, &name], |r| r.get::<_, bool>(0))? {
                    new.push((id, name));
                }
            }
            names = new;
            Ok(())
        })?;
        if names.is_empty() {
            return Ok(());
        }
        let device = device.to_owned();
        self.store
            .write(move |c| {
                let sql =
                    "INSERT INTO chats (device_id, chat, name) VALUES (?1, ?2, ?3) ON CONFLICT DO UPDATE SET name = ?3";
                let mut put = c.prepare_cached(sql)?;
                names.iter().try_for_each(|(id, name)| put.execute(params![device, id, name]).map(drop))
            })
            .await
    }

    /// A message came from a group whose name nobody knows yet. One question brings the names of all groups.
    pub(crate) async fn learn_names(&self, device: &str, chats: Vec<String>) -> Result<()> {
        let line = self.line(device).map_err(|e| anyhow::anyhow!(e.message))?;
        let nameless = self.store.read_now(|c| {
            let sql = "SELECT EXISTS (SELECT 1 FROM chats WHERE device_id = ?1 AND chat = ?2 AND name IS NOT NULL)";
            let mut named = c.prepare_cached(sql)?;
            for chat in &chats {
                if !named.query_row([device, chat], |r| r.get::<_, bool>(0))? {
                    return Ok(true);
                }
            }
            Ok(false)
        })?;
        {
            let mut asked = line.names_asked.lock();
            if !nameless || now() - *asked < ASK_NAMES || !self.is_online(device) {
                return Ok(());
            }
            *asked = now();
        }
        let all = GroupList { details: false, search: None, member: None, limit: None, offset: None };
        if self.act(device, all).await.is_err() {
            // The next message may try again.
            *line.names_asked.lock() = 0;
        }
        Ok(())
    }
}

/// The group that WhatsApp made although its answer never came. A second try would make a second one.
async fn made_anyway(
    core: &Core,
    device: &str,
    link: &Arc<dyn Link>,
    name: &str,
    from: i64,
) -> Result<Value, ApiError> {
    let list = GroupList { details: true, search: Some(name.to_owned()), member: None, limit: None, offset: None };
    let found = ask(link, Action::GroupList(list), 20).await.unwrap_or_default();
    // The clocks of two servers differ a little.
    let new = |g: &&Value| g["name"] == name && g["created_at"].as_i64().is_some_and(|at| at >= from - 60);
    let mut possible = found.as_array().into_iter().flatten().filter(new);
    let unsure = || {
        let text =
            "WhatsApp did not confirm the new group. Check groups.list before trying again to avoid a duplicate.";
        ApiError::new(504, "WA_NO_ANSWER", text)
    };
    // Another group can have the same name, even in the same second. Never apply the settings to that one.
    let group = possible.next().filter(|_| possible.next().is_none()).ok_or_else(unsure)?;
    let id = group["id"].as_str().ok_or_else(unsure)?;
    let owner = group["owner"].as_str().ok_or_else(unsure)?;
    let ours = core.store.read_now(|c| {
        let known: bool =
            c.query_row("SELECT EXISTS (SELECT 1 FROM chats WHERE device_id = ?1 AND chat = ?2)", [device, id], |r| {
                r.get(0)
            })?;
        Ok(!known && crate::person::own_ids(c, device)?.iter().any(|me| me == owner))
    });
    if !matches!(ours, Ok(true)) {
        return Err(unsure());
    }
    Ok(group.clone())
}

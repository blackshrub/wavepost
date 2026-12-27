//! The proxies that all numbers share: those the server was started with, and those added since.

use rusqlite::{Connection, params};
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::core::{ApiError, Core, now};
use crate::engine::{Exit, Proxy, Reach};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS proxies (
    id TEXT PRIMARY KEY,
    address TEXT NOT NULL UNIQUE,
    added_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
";

/// What a device has in place of an address when it goes to WhatsApp directly, whatever the list holds.
pub const DIRECT: &str = "direct";

#[derive(Clone)]
pub struct Shared {
    pub id: String,
    pub proxy: Proxy,
    /// Nothing when it comes from the environment.
    pub added_at: Option<i64>,
}

/// A proxy of the shared list and who goes through it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Listed {
    pub id: String,
    /// Without its name and password.
    pub address: String,
    /// It stands in `WIGWAG_PROXY`, so only a restart with other settings takes it away.
    pub from_environment: bool,
    pub added_at: Option<i64>,
    pub devices: Vec<String>,
}

/// What a trial of a proxy found.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ProxyTried {
    #[serde(flatten)]
    pub reach: Reach,
    /// The address the proxy leaves from, and its country.
    pub exit: Option<Exit>,
}

/// The same for the same address, so a proxy that is added again gets its old id.
fn id_of(proxy: &Proxy) -> String {
    Sha256::digest(proxy.whole()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn open(c: &Connection, environment: Vec<Proxy>) -> rusqlite::Result<Vec<Shared>> {
    let mut all: Vec<Shared> =
        environment.into_iter().map(|proxy| Shared { id: id_of(&proxy), proxy, added_at: None }).collect();
    let added: Vec<(String, String, i64)> = c
        .prepare("SELECT id, address, added_at FROM proxies ORDER BY added_at, id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, address, at) in added {
        if let Ok(proxy) = Proxy::parse(&address)
            && all.iter().all(|s| s.id != id)
        {
            all.push(Shared { id, proxy, added_at: Some(at) });
        }
    }
    Ok(all)
}

impl Core {
    /// The proxy of the shared list that a device without one of its own goes through.
    pub(crate) fn shared_proxy(&self, device: &str) -> Option<Proxy> {
        let all: Vec<Proxy> = self.proxies.read().iter().map(|s| s.proxy.clone()).collect();
        Proxy::of(&all, device).cloned()
    }

    pub fn proxy_list(&self) -> Result<Vec<Listed>, ApiError> {
        let sql = "SELECT id FROM devices WHERE proxy IS NULL ORDER BY id";
        let numbers: Vec<String> =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_map([], |r| r.get(0))?.collect())?;
        let on: Vec<(String, Option<Proxy>)> =
            numbers.into_iter().map(|d| (d.clone(), self.shared_proxy(&d))).collect();
        let all = self.proxies.read();
        let list = all.iter().map(|s| Listed {
            id: s.id.clone(),
            address: s.proxy.shown(),
            from_environment: s.added_at.is_none(),
            added_at: s.added_at,
            devices: on.iter().filter(|(_, p)| p.as_ref() == Some(&s.proxy)).map(|(d, _)| d.clone()).collect(),
        });
        Ok(list.collect())
    }

    fn listed(&self, id: &str) -> Result<Listed, ApiError> {
        self.proxy_list()?.into_iter().find(|p| p.id == id).ok_or_else(unknown)
    }

    /// Puts a proxy into the list, in the place of `old` when there is one. Only numbers whose proxy changes connect again.
    pub async fn keep_proxy(&self, old: Option<&str>, address: &str) -> Result<Listed, ApiError> {
        let proxy = Proxy::parse(address)?;
        let (id, at) = (id_of(&proxy), now());
        if let Some(old) = old {
            self.own_entry(old)?;
        }
        if old != Some(id.as_str()) && self.proxies.read().iter().any(|s| s.id == id) {
            return Err(ApiError::new(409, "PROXY_EXISTS", "This proxy is in the list already."));
        }
        let before = self.ways()?;
        let (row, gone) = ((id.clone(), proxy.whole().to_owned()), old.map(str::to_owned));
        self.store
            .write(move |c| {
                c.execute("DELETE FROM proxies WHERE id = ?1", [&gone])?;
                c.execute("INSERT INTO proxies (id, address, added_at) VALUES (?1, ?2, ?3)", params![row.0, row.1, at])
            })
            .await?;
        {
            let mut all = self.proxies.write();
            all.retain(|s| Some(s.id.as_str()) != old);
            all.push(Shared { id: id.clone(), proxy, added_at: Some(at) });
        }
        self.follow_proxies(before)?;
        self.listed(&id)
    }

    pub async fn remove_proxy(&self, id: &str) -> Result<(), ApiError> {
        self.own_entry(id)?;
        let before = self.ways()?;
        let row = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM proxies WHERE id = ?1", [row])).await?;
        self.proxies.write().retain(|s| s.id != id);
        self.follow_proxies(before)
    }

    /// Goes through one proxy to WhatsApp and to a page that says where a request came from.
    pub async fn try_proxy(&self, id: &str) -> Result<ProxyTried, ApiError> {
        let proxy = self.proxies.read().iter().find(|s| s.id == id).map(|s| s.proxy.clone()).ok_or_else(unknown)?;
        Ok(self.try_way(Some(&proxy)).await)
    }

    pub(crate) async fn try_way(&self, proxy: Option<&Proxy>) -> ProxyTried {
        let (reach, exit) = tokio::join!(self.reach(proxy), self.engine().exit(proxy));
        ProxyTried { reach, exit }
    }

    /// One that was added here. Those of the environment stay as long as it does.
    fn own_entry(&self, id: &str) -> Result<(), ApiError> {
        let all = self.proxies.read();
        let entry = all.iter().find(|s| s.id == id).ok_or_else(unknown)?;
        if entry.added_at.is_none() {
            let text = "This proxy comes from WIGWAG_PROXY. Change it there and restart the server.";
            return Err(ApiError::new(409, "FROM_ENVIRONMENT", text));
        }
        Ok(())
    }

    /// Which way each connected number goes now.
    fn ways(&self) -> Result<Vec<(String, Option<Proxy>)>, ApiError> {
        self.line_ids().into_iter().filter(|d| self.is_online(d)).map(|d| Ok((d.clone(), self.proxy(&d)?))).collect()
    }

    /// One after the other, so that a list of a hundred numbers does not come to WhatsApp at once.
    fn follow_proxies(&self, before: Vec<(String, Option<Proxy>)>) -> Result<(), ApiError> {
        let mut moved = Vec::new();
        for (device, way) in before {
            if self.proxy(&device)? != way {
                moved.push(device);
            }
        }
        let core = self.arc();
        tokio::spawn(async move {
            for device in moved {
                if let Err(e) = core.reconnect_for(&device, "proxy").await {
                    tracing::warn!(device, error = e.message, "could not connect through the other proxy");
                }
            }
        });
        Ok(())
    }
}

fn unknown() -> ApiError {
    ApiError::new(404, "PROXY_NOT_FOUND", "There is no proxy with this id in the list.")
}

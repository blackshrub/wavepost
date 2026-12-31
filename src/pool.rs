//! The proxies that all numbers share: those the server was started with, and those added since.

use std::sync::atomic::Ordering;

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
CREATE TABLE IF NOT EXISTS proxy_limits (
    id TEXT PRIMARY KEY REFERENCES proxies(id) ON DELETE CASCADE,
    most INTEGER NOT NULL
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
    /// So many numbers go through it at most.
    pub most: Option<u32>,
}

/// A proxy of the shared list and who goes through it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Listed {
    pub id: String,
    /// Without its name and password.
    pub address: String,
    /// It stands in `WAVEPOST_PROXY`, so only a restart with other settings takes it away.
    pub from_environment: bool,
    pub added_at: Option<i64>,
    /// So many numbers go through it at most. When every proxy is full, the numbers that are left go through the emptiest
    /// one all the same, and never without a proxy.
    pub most: Option<u32>,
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
pub(crate) fn id_of(proxy: &Proxy) -> String {
    Sha256::digest(proxy.whole()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn open(c: &Connection, environment: Vec<Proxy>) -> rusqlite::Result<Vec<Shared>> {
    let mut all: Vec<Shared> =
        environment.into_iter().map(|proxy| Shared { id: id_of(&proxy), proxy, added_at: None, most: None }).collect();
    let added: Vec<(String, String, i64, Option<u32>)> = c
        .prepare(
            "SELECT id, unseal(address), added_at, most FROM proxies LEFT JOIN proxy_limits USING (id) ORDER BY added_at, id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, address, at, most) in added {
        if let Ok(proxy) = Proxy::parse(&address)
            && all.iter().all(|s| s.id != id)
        {
            all.push(Shared { id, proxy, added_at: Some(at), most });
        }
    }
    Ok(all)
}

/// Which proxy of the list each number goes through. The numbers stand in the order in which they came, so a new one never
/// takes the place of one that was there before.
fn spread(all: &[Shared], numbers: &[String]) -> Vec<usize> {
    let mut on = vec![0_u32; all.len()];
    let pick = |device: &String| {
        let room = |i: &usize| all[*i].most.is_none_or(|most| on[*i] < most);
        let best = (0..all.len()).filter(room).max_by_key(|i| all[*i].proxy.weight(device));
        let at = best.or_else(|| (0..all.len()).min_by_key(|i| on[*i].saturating_sub(all[*i].most.unwrap_or(0))));
        let at = at.unwrap_or_default();
        on[at] += 1;
        at
    };
    numbers.iter().map(pick).collect()
}

impl Core {
    /// The proxy of the shared list that a device without one of its own goes through.
    pub(crate) fn shared_proxy(&self, device: &str) -> Result<Option<Proxy>, ApiError> {
        let all = self.proxies.read().clone();
        if all.iter().all(|s| s.most.is_none()) {
            let all: Vec<Proxy> = all.into_iter().map(|s| s.proxy).collect();
            return Ok(Proxy::of(&all, device).cloned());
        }
        let numbers = self.sharing()?;
        let place = numbers.iter().position(|n| n == device).and_then(|i| spread(&all, &numbers).get(i).copied());
        Ok(place.map(|at| all[at].proxy.clone()))
    }

    /// The numbers without a way of their own, the oldest first.
    fn sharing(&self) -> Result<Vec<String>, ApiError> {
        let sql = "SELECT id FROM devices WHERE proxy IS NULL ORDER BY session";
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_map([], |r| r.get(0))?.collect())?)
    }

    pub fn proxy_list(&self) -> Result<Vec<Listed>, ApiError> {
        let (numbers, all) = (self.sharing()?, self.proxies.read().clone());
        if all.is_empty() {
            return Ok(Vec::new());
        }
        let mut on: Vec<(usize, String)> = spread(&all, &numbers).into_iter().zip(numbers).collect();
        on.sort();
        let list = all.iter().enumerate().map(|(at, s)| Listed {
            id: s.id.clone(),
            address: s.proxy.shown(),
            from_environment: s.added_at.is_none(),
            added_at: s.added_at,
            most: s.most,
            devices: on.iter().filter(|(place, _)| *place == at).map(|(_, d)| d.clone()).collect(),
        });
        Ok(list.collect())
    }

    fn listed(&self, id: &str) -> Result<Listed, ApiError> {
        self.proxy_list()?.into_iter().find(|p| p.id == id).ok_or_else(unknown)
    }

    /// Puts a proxy into the list, in the place of `old` when there is one. Only numbers whose proxy changes connect again.
    pub async fn keep_proxy(&self, old: Option<&str>, address: &str, most: Option<u32>) -> Result<Listed, ApiError> {
        if most == Some(0) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "most: at least 1. Nothing takes the limit away."));
        }
        let proxy = Proxy::parse(address)?;
        let (core, old) = (self.arc(), old.map(str::to_owned));
        self.finish(async move {
            let saved = core.save_proxy(old.as_deref(), proxy, most).await?;
            crate::cluster::whole::shared_changed().await;
            Ok(saved)
        })
        .await
    }

    async fn save_proxy(&self, old: Option<&str>, proxy: Proxy, most: Option<u32>) -> Result<Listed, ApiError> {
        let _change = self.changing_proxies.lock().await;
        let (id, at) = (id_of(&proxy), now());
        if let Some(old) = old {
            self.own_entry(old)?;
        }
        if old != Some(id.as_str()) && self.proxies.read().iter().any(|s| s.id == id) {
            return Err(ApiError::new(409, "PROXY_EXISTS", "This proxy is in the list already."));
        }
        let (row, gone) = ((id.clone(), proxy.whole().to_owned()), old.map(str::to_owned));
        self.store
            .write(move |c| {
                c.execute("DELETE FROM proxies WHERE id = ?1", [&gone])?;
                c.execute(
                    "INSERT INTO proxies (id, address, added_at) VALUES (?1, seal(?2), ?3)",
                    params![row.0, row.1, at],
                )?;
                c.execute("INSERT INTO proxy_limits SELECT ?1, ?2 WHERE ?2 IS NOT NULL", params![row.0, most])
            })
            .await?;
        {
            let mut all = self.proxies.write();
            all.retain(|s| Some(s.id.as_str()) != old);
            all.push(Shared { id: id.clone(), proxy, added_at: Some(at), most });
            // Match open() when changes were saved in the same second.
            all.sort_by(|a, b| match (a.added_at, b.added_at) {
                (Some(a_at), Some(b_at)) => (a_at, &a.id).cmp(&(b_at, &b.id)),
                _ => a.added_at.cmp(&b.added_at),
            });
        }
        self.follow_proxies();
        self.listed(&id)
    }

    pub async fn remove_proxy(&self, id: &str) -> Result<(), ApiError> {
        let (core, id) = (self.arc(), id.to_owned());
        self.finish(async move {
            core.drop_proxy(&id).await?;
            crate::cluster::whole::shared_changed().await;
            Ok(())
        })
        .await
    }

    async fn drop_proxy(&self, id: &str) -> Result<(), ApiError> {
        let _change = self.changing_proxies.lock().await;
        self.own_entry(id)?;
        let row = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM proxies WHERE id = ?1", [row])).await?;
        self.proxies.write().retain(|s| s.id != id);
        self.follow_proxies();
        Ok(())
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
            let text = "This proxy comes from WAVEPOST_PROXY. Change it there and restart the server.";
            return Err(ApiError::new(409, "FROM_ENVIRONMENT", text));
        }
        Ok(())
    }

    /// A number can leave a place for another one when it leaves a proxy with a limit.
    pub(crate) fn space_on_proxies(&self) {
        if self.proxies.read().iter().any(|entry| entry.most.is_some()) {
            self.follow_proxies();
        }
    }

    /// One after the other. Compare the route actually opened with the latest list under the
    /// device lock: other edits or a new connection can overtake this one while it waits.
    pub(crate) fn follow_proxies(&self) {
        let core = self.arc();
        tokio::spawn(async move {
            for device in core.line_ids() {
                let Ok(line) = core.line(&device) else { continue };
                if line.stopped.load(Ordering::Relaxed) || line.link.try_lock().is_ok_and(|link| link.is_none()) {
                    continue;
                }
                let Ok(_change) = core.change(&device, &line).await else { continue };
                if line.link.lock().await.is_none() || !core.is_linked(&device).unwrap_or(false) {
                    continue;
                }
                let next = match core.proxy(&device) {
                    Ok(proxy) => proxy.as_ref().map(id_of),
                    Err(e) => {
                        tracing::warn!(device, error = e.message, "could not read the proxy");
                        continue;
                    }
                };
                if *line.opened_with.lock() == next {
                    continue;
                }
                if let Err(e) = core.reopen(&device, &line, "proxy").await {
                    tracing::warn!(device, error = e.message, "could not connect through the other proxy");
                }
            }
        });
    }
}

fn unknown() -> ApiError {
    ApiError::new(404, "PROXY_NOT_FOUND", "There is no proxy with this id in the list.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_proxy_takes_no_more_numbers() {
        let one = |host: &str, most| {
            let proxy = Proxy::parse(&format!("http://{host}:3128")).unwrap();
            Shared { id: host.into(), proxy, added_at: Some(1), most }
        };
        let numbers: Vec<String> = (0..12).map(|n| format!("n{n}")).collect();
        let on = |all: &[Shared], n: usize| {
            let places = spread(all, &numbers[..n]);
            (0..all.len()).map(|i| places.iter().filter(|p| **p == i).count()).collect::<Vec<_>>()
        };
        let all = [one("10.0.0.1", Some(2)), one("10.0.0.2", Some(3)), one("10.0.0.3", None)];
        let full = on(&all, 12);
        assert!(full[0] <= 2 && full[1] <= 3 && full.iter().sum::<usize>() == 12, "{full:?}");
        assert_eq!(spread(&all, &numbers)[..7], spread(&all, &numbers[..7])[..], "a new number moves nobody");
        // More numbers than places: everybody still has a proxy, and it stays even.
        assert_eq!(on(&all[..2], 9), [4, 5]);
    }
}

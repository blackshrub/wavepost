//! A number without a connection: when it is tried again, when it is left alone, and what people hear about it.
//!
//! The protocol library tries again by itself after a cut, and gives up without a word when WhatsApp turns the number
//! away or lets another program take its place. So WavePost keeps its own clock for every linked number.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use rusqlite::params;
use serde_json::{Value, json};

use crate::core::{ApiError, Core, Line, now};
use crate::ops::types::Presence;
use crate::ops::whatsapp::{Action, ProfilePresence};

pub const SCHEMA: &str = "
-- Devices that somebody stopped. They stay so after a restart.
CREATE TABLE IF NOT EXISTS stopped (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
";

/// Seconds until the first try. Each one after it waits twice as long.
const FIRST: i64 = 60;
const LONGEST: i64 = 3600;
/// A connection that held this long was a good one, and the pauses begin anew.
const HELD: i64 = 600;
/// Pushed out twice within this time means that two programs use one login, and neither would ever keep it.
const TWICE: i64 = 3600;
/// WhatsApp ends the link of a device that looks forgotten, and only one that shows itself as online counts as used.
/// The phone is silent while it does, so it is short.
const SHOWN_EVERY: i64 = 24 * 3600;
const SHOWN_FOR: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(crate) struct Away {
    tries: u32,
    /// When WavePost looks after it again.
    next: i64,
    online_at: i64,
    banned_until: i64,
    replaced_at: i64,
    /// Why there is no connection, in words.
    pub why: Option<String>,
    /// It went away at this moment, and nobody was told yet.
    untold: Option<Instant>,
}

impl Away {
    /// Each opening that brought nothing doubles the pause.
    fn wait(&mut self) {
        self.next = now() + (FIRST << self.tries.saturating_sub(1).min(10)).min(LONGEST);
    }

    /// A new connection is being opened.
    pub fn trying(&mut self) {
        self.tries = self.tries.saturating_add(1);
        self.wait();
    }

    /// Whether people heard that it was away.
    pub fn back(&mut self) -> bool {
        self.online_at = now();
        self.forgive();
        self.untold.take().is_none()
    }

    pub fn lost(&mut self, why: String) {
        let online_at = std::mem::take(&mut self.online_at);
        if online_at != 0 && now() - online_at >= HELD {
            self.tries = 1;
        }
        self.why = Some(why);
        self.wait();
    }

    pub fn banned(&mut self, until: i64, why: String) {
        (self.next, self.banned_until, self.why) = (until.saturating_add(60), until, Some(why));
    }

    pub fn is_banned(&self) -> bool {
        self.banned_until > now()
    }

    /// What was wrong with the last number says nothing about the next one.
    pub fn forgive(&mut self) {
        (self.banned_until, self.why) = (0, None);
    }

    /// Why no code can come. An open connection may still bring one, unless the number is banned.
    pub fn no_code(&self, open: bool) -> Option<String> {
        self.why.clone().filter(|_| !open || self.banned_until > now())
    }

    /// Whether it may try again.
    fn replaced(&mut self) -> bool {
        let twice = now() - self.replaced_at < TWICE;
        self.replaced_at = now();
        let why = "Another program took over the login of this device.";
        self.lost(why.into());
        if twice {
            self.next = i64::MAX;
        }
        !twice
    }

    pub fn gave_up(&self) -> bool {
        self.next == i64::MAX
    }

    /// Minutes until the next try, for a number that WhatsApp turned away.
    pub fn minutes(&self) -> i64 {
        (self.next.saturating_sub(now()).max(0) + 59) / 60
    }
}

/// What people read when WhatsApp gives a number.
fn words(code: i32) -> &'static str {
    match code {
        400 => "WhatsApp did not accept the login of this device.",
        429 => "Too many connections came from this internet address.",
        500 | 501 | 503 => "WhatsApp has trouble of its own.",
        _ => "WhatsApp turned this device away.",
    }
}

impl Core {
    /// Closes the connection. `again` says whether a new one comes by itself.
    pub(crate) async fn close(&self, id: &str, line: &Line, reason: &str, again: bool) -> Result<(), ApiError> {
        // From here on the old connection has nothing more to say.
        line.turn.fetch_add(1, Ordering::Relaxed);
        let online = line.offline();
        let link = line.link.lock().await.take();
        if let Some(link) = link {
            link.stop().await;
        }
        self.linking_over(id, line, "The connection was closed.").await?;
        let late = !again && line.away.lock().untold.take().is_some();
        if online || late {
            self.device_event(id, "device.disconnected", json!({ "reason": reason, "auto_reconnect": again })).await?;
        }
        Ok(())
    }

    /// No connection until somebody starts it again, also not after a restart. The number stays linked.
    pub async fn stop_device(&self, id: &str) -> Result<(), ApiError> {
        self.change_device(id, |core, id, line| async move { core.stop_line(&id, &line).await }).await
    }

    async fn stop_line(&self, id: &str, line: &Line) -> Result<(), ApiError> {
        let row = id.to_owned();
        let sql = "INSERT OR IGNORE INTO stopped (device_id, at) VALUES (?1, ?2)";
        self.store.write(move |c| c.execute(sql, params![row, now()])).await?;
        line.stopped.store(true, Ordering::Relaxed);
        self.close(id, line, "stopped", false).await
    }

    /// Whether somebody stopped it, linked or not.
    pub(crate) fn rests(&self, id: &str) -> bool {
        self.line(id).is_ok_and(|line| line.stopped.load(Ordering::Relaxed))
    }

    /// Whether it was stopped.
    pub(crate) async fn allow(&self, id: &str, line: &Line) -> Result<bool, ApiError> {
        let was = line.stopped.load(Ordering::Relaxed);
        if was {
            let row = id.to_owned();
            self.store.write(move |c| c.execute("DELETE FROM stopped WHERE device_id = ?1", [row])).await?;
            line.away.lock().tries = 0;
            line.stopped.store(false, Ordering::Relaxed);
        }
        Ok(was)
    }

    /// Does nothing to a device that is connected.
    pub async fn start_device(&self, id: &str) -> Result<(), ApiError> {
        self.change_device(id, |core, id, line| async move {
            core.allow(&id, &line).await?;
            if line.online.load(Ordering::Relaxed) {
                return Ok(());
            }
            core.reopen(&id, &line, "reconnect").await
        })
        .await
    }

    /// WhatsApp refuses the keys of a link that ended for ever. The next link begins with new ones, and everything else
    /// of the device stays.
    pub(crate) async fn new_keys(&self, id: &str, line: &Line) -> anyhow::Result<()> {
        let session = self.engine().create().await?;
        let row = id.to_owned();
        let sql = "UPDATE devices SET jid = NULL, session = ?2, linked_at = NULL, restricted_until = NULL,
            restricted_reason = NULL WHERE id = ?1";
        let saved = self.store.write(move |c| c.execute(sql, params![row, session])).await;
        self.keep_session(session, saved).await?;
        line.pairing.store(false, Ordering::Relaxed);
        *line.new_chats.lock() = (0, None);
        *line.away.lock() = Away::default();
        let (old, core) = (line.session.swap(session, Ordering::Relaxed), self.arc());
        self.space_on_proxies();
        // The engine waits for the old connection to finish saving before removing it.
        // This can be its last event, so let the callback return while shutdown waits.
        let clearing = self.closing.subscribe();
        tokio::spawn(async move {
            let _clearing = clearing;
            if let Err(e) = core.engine().remove(old).await {
                tracing::warn!(error = %format!("{e:#}"), "could not clear an ended WhatsApp session");
            }
        });
        Ok(())
    }

    /// The connection was lost and the library tries again.
    pub(crate) async fn lost(&self, device: &str, line: &Arc<Line>, reason: String) -> anyhow::Result<()> {
        if !line.offline() {
            return Ok(());
        }
        line.away.lock().lost(reason.clone());
        let settings = self.device_settings(device).unwrap_or_default();
        let stays_away = settings.reconnect_tries == Some(0);
        if stays_away {
            self.leave(device, line);
        }
        let data = json!({ "reason": reason, "auto_reconnect": !stays_away });
        let patience = settings.tell_offline_after;
        if patience == 0 {
            return self.device_event(device, "device.disconnected", data).await;
        }
        let at = Instant::now();
        line.away.lock().untold = Some(at);
        // A page that somebody looks at shows it at once.
        self.tell("device.disconnected", device, vec![], data.clone());
        let (core, line, device) = (self.me.clone(), Arc::downgrade(line), device.to_owned());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(patience.into())).await;
            let (Some(core), Some(line)) = (core.upgrade(), line.upgrade()) else { return };
            let Ok(_change) = core.change(&device, &line).await else { return };
            // It may have come back and gone away again since, and then that time counts from its own beginning.
            let still = line.away.lock().untold.take_if(|since| *since == at).is_some();
            if still && let Err(e) = core.device_event(&device, "device.disconnected", data).await {
                tracing::error!(device, error = %format!("{e:#}"), "could not tell that a number is away");
            }
        });
        Ok(())
    }

    /// Leaves a device stopped, because its settings allow no more tries.
    fn leave(&self, device: &str, line: &Arc<Line>) {
        let (core, device) = (self.arc(), device.to_owned());
        let (line, turn) = (line.clone(), line.turn.load(Ordering::Relaxed));
        tokio::spawn(async move {
            let Ok(_change) = core.change(&device, &line).await else { return };
            if line.turn.load(Ordering::Relaxed) != turn || line.online.load(Ordering::Relaxed) {
                return;
            }
            tracing::warn!(device, "the connection is lost, and the settings of this device allow no more tries");
            if let Err(e) = core.stop_line(&device, &line).await {
                tracing::warn!(device, error = e.message, "could not stop the device");
            }
        });
    }

    /// Another connection with the same login took over: a copy of this folder, or an old server that still runs.
    pub(crate) async fn replaced(&self, device: &str, line: &Line) -> anyhow::Result<()> {
        let again = line.away.lock().replaced();
        tracing::warn!(device, again, "another program uses the login of this device");
        self.close(device, line, "replaced", again).await.map_err(|e| anyhow::anyhow!(e.message))
    }

    /// WhatsApp did not let the number in, and did not end the link either.
    pub(crate) async fn refused(
        &self,
        device: &str,
        line: &Line,
        code: i32,
        said: Option<String>,
    ) -> anyhow::Result<()> {
        let said = said.map(|s| format!(" It said: {s}")).unwrap_or_default();
        let why = format!("{} (code {code}).{said}", words(code).trim_end_matches('.'));
        let new = line.away.lock().why.as_ref() != Some(&why);
        line.away.lock().lost(why.clone());
        line.offline();
        line.turn.fetch_add(1, Ordering::Relaxed);
        let link = line.link.lock().await.take();
        if let Some(link) = link {
            link.stop().await;
        }
        tracing::warn!(device, code, "WhatsApp did not let this number in");
        self.linking_over(device, line, &why).await?;
        if new {
            let data = json!({ "reason": "refused", "code": code, "message": why, "auto_reconnect": true });
            self.device_event(device, "device.disconnected", data).await?;
        }
        Ok(())
    }

    pub(crate) async fn appear(&self, device: &str, online: bool) -> Result<(), ApiError> {
        let presence = if online { Presence::Online } else { Presence::Offline };
        let link = self.online_link(device).await?;
        let wait = self.settings.answer_within.clamp(1, 10).unsigned_abs();
        crate::groups::ask(&link, Action::ProfilePresence(ProfilePresence { presence }), wait).await?;
        Ok(())
    }

    /// Shows every number once a day that would never be seen online.
    pub(crate) fn show_use(self: &Arc<Self>) {
        for device in self.line_ids() {
            let (Ok(line), Ok(own)) = (self.line(&device), self.device_settings(&device)) else { continue };
            let due = line.shown.load(Ordering::Relaxed) + SHOWN_EVERY <= now();
            // Without a linked phone nobody sees a number online.
            let own_way = self.own_way(&device).unwrap_or_default();
            if own.show_online || own_way || !due || !line.online.load(Ordering::Relaxed) {
                continue;
            }
            line.shown.store(now(), Ordering::Relaxed);
            let core = self.clone();
            tokio::spawn(async move {
                if let Err(e) = core.appear(&device, true).await {
                    return tracing::warn!(device, error = e.message, "could not show that the number is in use");
                }
                tokio::time::sleep(SHOWN_FOR).await;
                // Somebody may have asked for more in the meantime. A new connection begins offline.
                if core.device_settings(&device).is_ok_and(|own| !own.show_online) {
                    let _ = core.appear(&device, false).await;
                }
            });
        }
    }

    pub(crate) fn wait_out_ban(&self, id: &str, line: &Arc<Line>, until: i64, reason: &str) -> String {
        let why = format!("WhatsApp banned this number until {}: {reason}.", crate::webhook::rfc3339(until));
        line.away.lock().banned(until, why.clone());
        let (core, device, line) = (self.me.clone(), id.to_owned(), Arc::downgrade(line));
        tokio::spawn(async move {
            while until > now() {
                let seconds = (until - now()).clamp(0, 3600) as u64;
                tokio::time::sleep(Duration::from_secs(seconds)).await;
            }
            let (Some(core), Some(line)) = (core.upgrade(), line.upgrade()) else { return };
            let Ok(_change) = core.change(&device, &line).await else { return };
            if line.away.lock().banned_until != until || line.online.load(Ordering::Relaxed) {
                return;
            }
            if let Err(e) = core.reopen(&device, &line, "ban_ended").await {
                tracing::warn!(device, error = e.message, "could not connect after the ban ended");
            }
        });
        why
    }

    /// Linked numbers that nobody stopped and that are away for too long get a new connection, as soon as WhatsApp can
    /// be reached.
    pub(crate) async fn bring_back(self: &Arc<Self>) -> anyhow::Result<()> {
        let sql = "SELECT id, jid IS NOT NULL FROM devices";
        let devices: Vec<(String, bool)> = self
            .store
            .read(|c| c.prepare_cached(sql)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
            .await?;
        for (id, linked) in devices {
            let Ok(line) = self.line(&id) else { continue };
            let turn = line.turn.load(Ordering::Relaxed);
            if turn == 0 || (!linked && !line.pairing.load(Ordering::Relaxed)) {
                continue;
            }
            let busy = line.online.load(Ordering::Relaxed) || line.stopped.load(Ordering::Relaxed);
            {
                let mut away = line.away.lock();
                if busy || away.next > now() || away.is_banned() {
                    continue;
                }
                // Looked at again soon when WhatsApp cannot be reached now.
                away.next = now() + 20;
            }
            let most = self.device_settings(&id).ok().and_then(|own| own.reconnect_tries);
            // The first opening of a connection counts as a try too.
            if most.is_some_and(|most| line.away.lock().tries > most) {
                self.leave(&id, &line);
                continue;
            }
            let core = self.clone();
            tokio::spawn(async move {
                if !core.own_way(&id).unwrap_or_default() {
                    let Ok(proxy) = core.proxy(&id) else { return };
                    if !tokio::time::timeout(Duration::from_secs(15), core.reach(proxy.as_ref()))
                        .await
                        .is_ok_and(|r| r.reachable)
                    {
                        return;
                    }
                }
                let Ok(_change) = core.change(&id, &line).await else { return };
                if line.turn.load(Ordering::Relaxed) != turn || line.online.load(Ordering::Relaxed) {
                    return;
                }
                if let Err(e) = core.reopen(&id, &line, "away").await {
                    tracing::warn!(device = id, error = e.message, "could not connect again");
                }
            });
        }
        Ok(())
    }

    /// Opens the connections of a server that starts. All at once would look like an attack from one address.
    pub(crate) async fn open_all(&self, linked: Vec<(String, Arc<Line>)>) {
        const TOGETHER: usize = 10;
        const APART: Duration = Duration::from_millis(200);
        let open = async |core: &Core, id: &str, line: &Arc<Line>| {
            let Ok(_change) = core.change(id, line).await else { return };
            if line.turn.load(Ordering::Relaxed) == 0
                && let Err(e) = core.open_line(id, line).await
            {
                tracing::error!(device = id, error = %format!("{e:#}"), "could not open the device");
            }
        };
        let mut waiting = linked.into_iter();
        for (id, line) in waiting.by_ref().take(TOGETHER) {
            open(self, &id, &line).await;
        }
        let (core, mut closing) = (self.me.clone(), self.closing.subscribe());
        tokio::spawn(async move {
            for (id, line) in waiting {
                tokio::select! {
                    _ = closing.wait_for(|end| *end) => return,
                    () = tokio::time::sleep(APART) => {}
                }
                let Some(core) = core.upgrade() else { return };
                open(&core, &id, &line).await;
            }
        });
    }

    /// Tests do not wait for the next try.
    #[doc(hidden)]
    pub fn hurry(&self, id: &str) {
        if let Ok(line) = self.line(id) {
            let mut away = line.away.lock();
            away.next = if away.gave_up() { away.next } else { 0 };
        }
    }

    /// Why a device that is asked for something has no connection.
    pub(crate) fn not_ready(&self, device: &str) -> ApiError {
        let line = self.line(device);
        if line.as_ref().is_ok_and(|l| l.stopped.load(Ordering::Relaxed)) {
            let text = format!("The device \"{device}\" is stopped. Start it with POST /v1/devices/{device}/start.");
            return ApiError::new(409, "DEVICE_STOPPED", text);
        }
        let why = line.ok().and_then(|l| l.away.lock().why.clone()).map(|w| format!(" {w}")).unwrap_or_default();
        let text = format!("The device \"{device}\" is not connected to WhatsApp.{why}");
        ApiError::new(409, "DEVICE_NOT_READY", text)
    }
}

/// Words for the end of a link. WhatsApp gives a number and no reason.
pub(crate) fn ended(code: i32) -> Value {
    match code {
        403 => "WhatsApp locked this account. Open WhatsApp on the phone, it says what to do. Then link it again.",
        _ => "The phone removed this device, or WhatsApp did, as it does when a phone was not used for 14 days.",
    }
    .into()
}

#[test]
fn refused_connections_back_off_even_before_the_first_login() {
    let mut away = Away::default();
    for n in 1..=4 {
        away.trying();
        away.lost("refused".into());
        assert_eq!(away.tries, n);
    }
    away.back();
    away.online_at -= HELD;
    away.lost("disconnected".into());
    assert_eq!(away.tries, 1);
    away.trying();
    away.lost("refused".into());
    assert_eq!(away.tries, 2);
}

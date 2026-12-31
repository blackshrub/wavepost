//! An engine without WhatsApp, for tests and for trying the dashboard with `--demo`.
//! Numbers that end in 463 are refused the way WhatsApp refuses a new chat from a restricted number.
//! With `--demo` the people behind the other numbers take their time and have habits, see `PEOPLE`.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use parking_lot::Mutex;
use serde_json::Value;

use crate::content::Content;
use crate::core::ApiError;
use crate::ops::types::{Key, NewChatLimit};
use crate::ops::whatsapp::Action;

use super::moved::{Adopted, Keys};
use super::world::World;
use super::{
    CallNews, Engine, Exit, Inbound, Link, LinkEvent, Mark, Outgoing, Passkey, Past, PastChat, Proxy, Reach, Sealed,
    SendFailure, Shown, Sink, Talk, TalkNews, Wires,
};

type Peers = Arc<Mutex<HashMap<String, async_channel::Sender<()>>>>;

/// What the person behind a number does with a message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    Answers,
    Reads,
    LeavesUnread,
    /// The phone is off, so nothing is delivered.
    IsOff,
    HasNoWhatsApp,
    IsRefused,
}

/// Test numbers. The last three digits decide, and everyone else reads.
pub const PEOPLE: [(&str, Habit, &str); 6] = [
    ("447700900001", Habit::Answers, "Reads it and writes back"),
    ("447700900002", Habit::Reads, "Reads it and stays silent"),
    ("447700900100", Habit::LeavesUnread, "Gets it and does not open it"),
    ("447700900200", Habit::IsOff, "Has the phone switched off"),
    ("447700900404", Habit::HasNoWhatsApp, "Is not on WhatsApp"),
    ("447700900463", Habit::IsRefused, "Never wrote to you, and WhatsApp refuses new chats"),
];

const ECHO: &str = "I read: ";
/// Seconds without new chats after a refusal in the playground. Real numbers wait for days, and nobody tries things out that long.
const PRACTICE_HOLD: i64 = 15;

fn habit(chat: &str) -> Habit {
    let phone = chat.split('@').next().unwrap_or_default();
    let known = PEOPLE.iter().find(|(number, ..)| phone.ends_with(&number[number.len() - 3..]));
    known.filter(|_| chat.ends_with("@s.whatsapp.net")).map_or(Habit::Reads, |(_, habit, _)| *habit)
}

#[derive(Default)]
pub struct Fake {
    /// People take their time and have habits, and every device has a world of its own.
    lively: bool,
    worlds: Mutex<HashMap<String, Arc<Mutex<World>>>>,
    next: AtomicI32,
    /// How many times each message id reached "WhatsApp". WhatsApp itself drops repeats of an id.
    pub seen: Arc<Mutex<HashMap<String, u32>>>,
    /// When set, messages reach WhatsApp but its answer is lost, like a crash or a dead socket.
    pub lose_answers: Arc<AtomicBool>,
    /// The name each phone lists for its linked device.
    pub shown: Arc<Mutex<HashMap<String, String>>>,
    pub world: Arc<Mutex<World>>,
    /// Everything "WhatsApp" accepted, in order.
    pub sent: Arc<Mutex<Vec<Outgoing>>>,
    /// Everything a test asked "WhatsApp" to do, in order.
    pub asked: Arc<Mutex<Vec<Action>>>,
    /// Nobody gets or reads a message by themselves. The test says who does, with `tell`.
    pub no_eyes: Arc<AtomicBool>,
    /// The messages whose file was fetched, once for each time.
    pub fetched: Arc<Mutex<Vec<String>>>,
    /// How long an upload takes, in milliseconds.
    pub upload_ms: Arc<AtomicU64>,
    /// So many uploads fail before one works.
    pub upload_fails: Arc<AtomicU64>,
    sinks: Arc<Mutex<HashMap<String, Arc<dyn Sink>>>>,
    /// The phone behind each device. It is the same one when the device is linked again.
    phones: Mutex<HashMap<String, String>>,
    /// The keys each device used last, and those that WhatsApp takes no more.
    used: Mutex<HashMap<String, i32>>,
    dead: Arc<Mutex<HashSet<i32>>>,
    /// How many connections were opened for each device.
    pub opened: Arc<Mutex<HashMap<String, u32>>>,
    /// The address used at the last opening, with any credentials removed.
    pub routes: Mutex<HashMap<String, String>>,
    /// Nobody scans a code by themselves. The test says when, with `tell`.
    pub no_hands: AtomicBool,
    /// WhatsApp cannot be reached, as when the network is down.
    pub away: AtomicBool,
    /// Numbers that were linked before they came here.
    moved: Mutex<HashMap<i32, (String, String)>>,
    /// What breaks WavePost: a chat it writes to, a poll whose vote it opens, or the word `act`.
    pub breaks: Arc<Mutex<HashSet<String>>>,
    /// The other side of each call. Sending something hangs up there.
    peers: Peers,
    /// When set, "WhatsApp" refuses this version until it is renewed.
    pub outdated: AtomicBool,
    /// What "WhatsApp" refuses: `renew`, `pair_code`, `confirm_passkey`, `decline` or `download`.
    pub refuses: Arc<Mutex<HashSet<&'static str>>>,
    /// What it never answers: `qr`, `pair_code` or `confirm_passkey`.
    pub silent: Arc<Mutex<HashSet<&'static str>>>,
}

impl Fake {
    /// The one behind `--demo`. Tests use the default, which answers at once.
    pub fn lively() -> Self {
        // Counts on from the clock, because a demo folder may hold devices of an earlier start.
        let start = i32::try_from(crate::core::now() - 1_700_000_000).unwrap_or(0);
        Self { lively: true, next: AtomicI32::new(start), ..Self::default() }
    }

    /// A new process talking to the same "WhatsApp".
    pub fn remembering(earlier: &Fake) -> Self {
        Self { seen: earlier.seen.clone(), world: earlier.world.clone(), ..Self::default() }
    }

    /// Anything else "WhatsApp" can tell a device.
    pub async fn tell(&self, device: &str, event: LinkEvent) {
        let sink = self.sinks.lock().get(device).cloned();
        if let Some(sink) = sink {
            sink.event(device, event).await;
        }
    }

    /// What the current connection of a device tells its news to.
    pub fn ear(&self, device: &str) -> Arc<dyn Sink> {
        self.sinks.lock()[device].clone()
    }

    /// The next code of a device is scanned with another phone.
    pub fn hand_over(&self, device: &str, jid: &str) {
        self.phones.lock().insert(device.into(), jid.into());
    }

    /// From now on "WhatsApp" refuses the keys this device uses, as it does after a goodbye.
    pub fn kill(&self, device: &str) {
        if let Some(session) = self.used.lock().get(device) {
            self.dead.lock().insert(*session);
        }
    }

    /// The other side of a call hangs up.
    pub fn hang_up(&self, call: &str) {
        if let Some(peer) = self.peers.lock().remove(call) {
            let _ = peer.try_send(());
        }
    }

    /// Lets something arrive on a device, as if someone had sent it.
    pub async fn deliver(&self, device: &str, message: Inbound) -> Result<()> {
        let sink = self.sinks.lock().get(device).cloned();
        match sink {
            Some(sink) => sink.inbound(device, vec![message]).await,
            None => anyhow::bail!("the device {device} was never opened"),
        }
    }
}

struct FakeLink {
    session: i32,
    dead: Arc<Mutex<HashSet<i32>>>,
    lively: bool,
    device: String,
    jid: String,
    world: Arc<Mutex<World>>,
    sink: Arc<dyn Sink>,
    seen: Arc<Mutex<HashMap<String, u32>>>,
    sent: Arc<Mutex<Vec<Outgoing>>>,
    asked: Arc<Mutex<Vec<Action>>>,
    no_eyes: Arc<AtomicBool>,
    fetched: Arc<Mutex<Vec<String>>>,
    upload_ms: Arc<AtomicU64>,
    upload_fails: Arc<AtomicU64>,
    lose_answers: Arc<AtomicBool>,
    breaks: Arc<Mutex<HashSet<String>>>,
    peers: Peers,
    refuses: Arc<Mutex<HashSet<&'static str>>>,
    silent: Arc<Mutex<HashSet<&'static str>>>,
}

/// Someone who says back everything they hear, and shows back every picture.
struct Echo {
    id: String,
    news: async_channel::Receiver<TalkNews>,
    over: async_channel::Sender<()>,
    world: Arc<Mutex<World>>,
}

#[async_trait]
impl Talk for Echo {
    fn id(&self) -> &str {
        &self.id
    }

    async fn news(&self) -> Option<TalkNews> {
        self.news.recv().await.ok()
    }

    async fn hang_up(&self) {
        let _ = self.over.try_send(());
    }

    async fn mute(&self, _on: bool) -> Result<()> {
        Ok(())
    }

    fn ask_keyframe(&self) {}

    fn turned(&self, turns: u8) {
        self.world.lock().turned.push(turns);
    }
}

impl FakeLink {
    fn talk(&self, id: String, wires: Wires, answered: Option<CallNews>) -> Arc<dyn Talk> {
        let ((tell, news), (over, ended)) = (async_channel::bounded(8), async_channel::bounded(1));
        self.peers.lock().insert(id.clone(), over.clone());
        let (sink, device) = (self.sink.clone(), self.device.clone());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            if let Some(answered) = answered {
                sink.event(&device, LinkEvent::Call(answered)).await;
            }
            let _ = tell.send(TalkNews::Connected).await;
            let _ = tell.send(TalkNews::Keyframe).await;
            let pictures = async {
                let Some((from, to)) = &wires.camera else { return std::future::pending().await };
                while let Ok(picture) = from.recv().await {
                    let _ = to.try_send(picture);
                }
                std::future::pending().await
            };
            let sound = async {
                while let Ok(frame) = wires.mic.recv().await {
                    let _ = wires.speaker.try_send(frame);
                }
            };
            tokio::select! { () = pictures => {}, () = sound => {}, _ = ended.recv() => {} }
        });
        Arc::new(Echo { id, news, over, world: self.world.clone() })
    }
}

#[async_trait]
impl Engine for Fake {
    async fn create(&self) -> Result<i32> {
        Ok(self.next.fetch_add(1, Ordering::Relaxed) + 1)
    }

    async fn adopt(&self, keys: &Keys) -> Result<Adopted> {
        let session = self.create().await?;
        let phone = keys.jid.split([':', '@']).next().unwrap_or_default();
        self.moved.lock().insert(session, (format!("{phone}@s.whatsapp.net"), keys.name.clone()));
        Ok(Adopted { session, conversations: keys.sessions.len(), unreadable: 0 })
    }

    async fn exit(&self, proxy: Option<&Proxy>) -> Option<Exit> {
        let reachable = self.reach(proxy).await.reachable;
        reachable.then(|| Exit { address: "203.0.113.7".into(), country: Some("ID".into()) })
    }

    async fn reach(&self, proxy: Option<&Proxy>) -> Reach {
        let refused = proxy.is_some_and(|p| p.whole().contains("unreachable")) || self.away.load(Ordering::Relaxed);
        let error = refused.then(|| "connection refused".to_owned());
        Reach { reachable: !refused, status: (!refused).then_some(200), took_ms: 1, error }
    }

    async fn open(
        &self,
        device: &str,
        session: i32,
        proxy: Option<&Proxy>,
        shown: &Shown,
        sink: Arc<dyn Sink>,
    ) -> Result<Arc<dyn Link>> {
        let known = self.moved.lock().get(&session).cloned();
        let scan = known.is_none();
        *self.opened.lock().entry(device.into()).or_default() += 1;
        if !self.lively {
            self.routes.lock().insert(device.into(), proxy.map(Proxy::shown).unwrap_or_default());
        }
        let own = format!("1555{:07}@s.whatsapp.net", session % 10_000_000);
        let own = self.phones.lock().entry(device.into()).or_insert(own).clone();
        let (jid, name) = known.unwrap_or_else(|| (own, "Demo".to_owned()));
        let world = match self.lively {
            true => self.worlds.lock().entry(device.into()).or_default().clone(),
            false => self.world.clone(),
        };
        self.used.lock().insert(device.into(), session);
        let link = Arc::new(FakeLink {
            session,
            dead: self.dead.clone(),
            lively: self.lively,
            device: device.into(),
            jid: jid.clone(),
            world,
            sink: sink.clone(),
            seen: self.seen.clone(),
            sent: self.sent.clone(),
            asked: self.asked.clone(),
            no_eyes: self.no_eyes.clone(),
            fetched: self.fetched.clone(),
            upload_ms: self.upload_ms.clone(),
            upload_fails: self.upload_fails.clone(),
            lose_answers: self.lose_answers.clone(),
            breaks: self.breaks.clone(),
            peers: self.peers.clone(),
            refuses: self.refuses.clone(),
            silent: self.silent.clone(),
        });
        self.sinks.lock().insert(device.into(), sink.clone());
        self.shown.lock().insert(device.into(), shown.name.clone());
        let device = device.to_owned();
        let outdated = self.outdated.load(Ordering::Relaxed);
        let dead = self.dead.lock().contains(&session);
        let no_hands = self.no_hands.load(Ordering::Relaxed);
        let silent = self.silent.lock().contains("qr");
        tokio::spawn(async move {
            if outdated {
                return sink.event(&device, LinkEvent::Outdated).await;
            }
            if dead {
                let gone = LinkEvent::LoggedOut { reason: "LoggedOut".into(), code: 401, on_connect: true };
                return sink.event(&device, gone).await;
            }
            if silent {
                return;
            }
            if scan {
                let code = format!("wavepost-demo-{session}");
                sink.event(&device, LinkEvent::Qr { code, ttl: Duration::from_secs(20) }).await;
                if no_hands {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
                sink.event(&device, LinkEvent::Paired { business: true }).await;
            }
            sink.event(&device, LinkEvent::Online { jid, name }).await;
        });
        Ok(link)
    }

    async fn remove(&self, _session: i32) -> Result<()> {
        Ok(())
    }

    fn practices(&self) -> bool {
        true
    }

    async fn renew(&self) -> Result<bool> {
        Ok(!self.refuses.lock().contains("renew") && self.outdated.swap(false, Ordering::Relaxed))
    }
}

/// What someone who answers writes back. To a bot that repeats the words of this person there is no answer, or the two would
/// never stop.
fn reply(to: &Outgoing) -> Option<Inbound> {
    let text = match &to.content {
        Content::Text { text, .. } if text.contains(ECHO) => return None,
        Content::Text { text, .. } => format!("{ECHO}{text}"),
        other => format!("Thank you for the {}!", other.kind().replace('_', " ")),
    };
    Some(Inbound {
        id: format!("3EB0{}", &uuid::Uuid::new_v4().simple().to_string()[..18]).to_uppercase(),
        sender: to.chat.clone(),
        chat: to.chat.clone(),
        from_me: false,
        name: "Ana".into(),
        content: Content::Text { text, link_preview: false },
        change: None,
        reply_to: Some(to.id.clone()),
        mentions: vec![],
        sender_lid: None,
        username: None,
        origin: None,
        raw: None,
        at: 0,
    })
}

impl FakeLink {
    fn may_break(&self, on: &str) {
        assert!(!self.breaks.lock().contains(on), "a fault that a test asked for");
    }
}

#[async_trait]
impl Link for FakeLink {
    async fn prepare(&self, message: &Outgoing) -> Result<Vec<u8>, SendFailure> {
        tokio::time::sleep(Duration::from_millis(self.upload_ms.load(Ordering::Relaxed))).await;
        let mut content = message.content.clone();
        for media in content.files() {
            let there = media.file.as_ref().is_some_and(|path| path.is_file());
            if !there {
                return Err(SendFailure::Permanent { code: "MEDIA_NOT_FOUND", reason: "The file is gone.".into() });
            }
        }
        let fails = |left: u64| left.checked_sub(1);
        if self.upload_fails.fetch_update(Ordering::Relaxed, Ordering::Relaxed, fails).is_ok() {
            return Err(SendFailure::Retry("Failed to upload to all available media hosts".into()));
        }
        Ok(serde_json::to_vec(&content).unwrap_or_default())
    }

    /// The raw form of a simulated message is the file itself.
    async fn download(&self, raw: &[u8], of: Option<Key>, to: PathBuf) -> Result<(), ApiError> {
        self.fetched.lock().extend(of.map(|k| k.id));
        if self.refuses.lock().contains("download") {
            return Err(ApiError::new(502, "MEDIA_UNREACHABLE", "The file could not be fetched from WhatsApp now."));
        }
        tokio::fs::write(to, raw).await.map_err(|e| anyhow::Error::from(e).into())
    }

    /// A simulated vote is not encrypted: it is the numbers of the chosen options.
    async fn unseal(&self, vote: Sealed) -> Option<Vec<String>> {
        self.may_break(&vote.message);
        if vote.nonce == b"another key" {
            return None;
        }
        if vote.is_event {
            return String::from_utf8(vote.sealed).ok().map(|word| vec![word]);
        }
        Some(vote.sealed.iter().filter_map(|i| vote.options.get(usize::from(*i))).cloned().collect())
    }

    /// Nor is an edit: it is the new text.
    async fn unseal_edit(&self, edit: Sealed) -> Option<Content> {
        String::from_utf8(edit.sealed).ok().map(|text| Content::Text { text, link_preview: false })
    }

    async fn send(&self, message: &Outgoing) -> Result<(), SendFailure> {
        self.may_break(&message.chat);
        // Only tests ask for these two lists, and in a playground they would grow for ever.
        if !self.lively {
            *self.seen.lock().entry(message.id.clone()).or_default() += 1;
        }
        if self.silent.lock().contains("send") {
            std::future::pending::<()>().await;
        }
        if self.lose_answers.load(Ordering::Relaxed) {
            return Ok(());
        }
        let habit = habit(&message.chat);
        if self.lively {
            if habit == Habit::HasNoWhatsApp {
                let reason = "This number is not on WhatsApp.".into();
                return Err(SendFailure::Permanent { code: "NOT_ON_WHATSAPP", reason });
            }
            tokio::time::sleep(Duration::from_millis(450)).await;
        }
        let refused = (habit == Habit::IsRefused).then(|| "463".to_owned());
        if refused.is_some() {
            let hold = if self.lively { PRACTICE_HOLD } else { 5400 };
            let limit = &mut self.world.lock().new_chats;
            (limit.held_back, limit.held_back_until) = (true, Some(crate::core::now() + hold));
        }
        let accepted = refused.is_none();
        if accepted && !self.lively {
            self.sent.lock().push(message.clone());
        }
        self.sink.event(&self.device, LinkEvent::Ack { id: message.id.clone(), refused }).await;
        if !accepted && self.lively {
            let (sink, device, world) = (self.sink.clone(), self.device.clone(), self.world.clone());
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(PRACTICE_HOLD.unsigned_abs())).await;
                world.lock().new_chats = NewChatLimit::default();
                sink.event(&device, LinkEvent::Restricted { until: None, reason: None }).await;
            });
        }
        let silent = self.no_eyes.load(Ordering::Relaxed) || self.lively && habit == Habit::IsOff;
        if accepted && !silent {
            let (sink, device, id, chat) =
                (self.sink.clone(), self.device.clone(), message.id.clone(), message.chat.clone());
            let steps = if self.lively && habit == Habit::LeavesUnread { 1 } else { 2 };
            let answer = (self.lively && habit == Habit::Answers).then(|| reply(message)).flatten();
            let pauses = if self.lively { [700, 1100] } else { [20, 20] };
            tokio::spawn(async move {
                for (mark, pause) in [Mark::Delivered, Mark::Read].into_iter().zip(pauses).take(steps) {
                    tokio::time::sleep(Duration::from_millis(pause)).await;
                    let event = LinkEvent::Receipt {
                        ids: vec![id.clone()],
                        chat: chat.clone(),
                        from: chat.clone(),
                        lid: None,
                        mark,
                        at: crate::core::now(),
                    };
                    sink.event(&device, event).await;
                }
                if let Some(answer) = answer {
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                    let _ = sink.inbound(&device, vec![Inbound { at: crate::core::now(), ..answer }]).await;
                }
            });
        }
        Ok(())
    }

    async fn act(&self, action: Action) -> Result<Value, ApiError> {
        self.may_break("act");
        if !self.lively {
            self.asked.lock().push(action.clone());
        }
        if self.silent.lock().contains("act") {
            std::future::pending::<()>().await;
        }
        if matches!(action, Action::GroupCreate(_)) && self.silent.lock().contains("groups.create") {
            // WhatsApp makes the group, and its answer gets lost on the way.
            let _ = self.world.lock().act(&self.jid, action);
            return Err(ApiError::new(504, "WA_NO_ANSWER", "WhatsApp did not answer in time. Try again."));
        }
        if matches!(action, Action::GroupSettings(_)) && self.refuses.lock().contains("settings") {
            return Err(ApiError::new(502, "WA_REFUSED", "members_can_add: WhatsApp refused it."));
        }
        if matches!(action, Action::Decline(_)) && self.refuses.lock().contains("decline") {
            return Err(ApiError::new(502, "WA_REFUSED", "WhatsApp did not take the refusal."));
        }
        if let Action::AskHistory(ask) = &action {
            // The phone knows one message from a minute earlier.
            let (sink, device, chat, at) = (self.sink.clone(), self.device.clone(), ask.chat.clone(), ask.at - 60);
            let earlier = Inbound {
                id: format!("BEFORE-{}", ask.id),
                sender: chat.clone(),
                chat: chat.clone(),
                from_me: false,
                name: String::new(),
                content: Content::Text { text: "An older message".into(), link_preview: false },
                change: None,
                reply_to: None,
                mentions: vec![],
                sender_lid: None,
                username: None,
                origin: None,
                raw: None,
                at,
            };
            let chat = PastChat { id: chat, last_at: Some(at), ..PastChat::default() };
            let past = Past { chats: vec![chat], messages: vec![earlier], ..Past::default() };
            tokio::spawn(async move { sink.event(&device, LinkEvent::Past(past)).await });
        }
        if let Action::ContactWatch(watch) = &action
            && habit(&watch.contact.0) != Habit::LeavesUnread
        {
            // Whose phone is off was last seen an hour ago, and who leaves messages unread hides it.
            let last_seen = (habit(&watch.contact.0) == Habit::IsOff).then(|| crate::core::now() - 3600);
            let news = LinkEvent::Presence { who: watch.contact.0.clone(), online: last_seen.is_none(), last_seen };
            let (sink, device) = (self.sink.clone(), self.device.clone());
            tokio::spawn(async move { sink.event(&device, news).await });
        }
        self.world.lock().act(&self.jid, action)
    }

    /// Numbers that end in 404 never answer.
    async fn dial(&self, to: &str, wires: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        let id = format!("OUT{}", uuid::Uuid::new_v4().simple()).to_uppercase();
        let silent = to.split('@').next().is_some_and(|n| n.ends_with("404"));
        if silent {
            let ((tell, news), (over, ended)) = (async_channel::bounded(1), async_channel::bounded(1));
            tokio::spawn(async move {
                let _ = ended.recv().await;
                drop((tell, wires));
            });
            return Ok(Arc::new(Echo { id, news, over, world: self.world.clone() }));
        }
        let answered = CallNews {
            id: id.clone(),
            from: self.jid.clone(),
            creator: self.jid.clone(),
            by: to.into(),
            group: None,
            step: "accept",
            video: false,
            reason: None,
            platform: Some("android".into()),
            version: None,
            at: crate::core::now(),
            missed: false,
        };
        Ok(self.talk(id, wires, Some(answered)))
    }

    async fn pick_up(&self, call: &str, wires: Wires) -> Result<Arc<dyn Talk>, ApiError> {
        Ok(self.talk(call.into(), wires, None))
    }

    async fn pair_code(&self, _phone: &str) -> Result<String> {
        if self.silent.lock().contains("pair_code") {
            std::future::pending::<()>().await;
        }
        anyhow::ensure!(!self.refuses.lock().contains("pair_code"), "rate-overlimit");
        Ok("DEMO2345".into())
    }

    async fn answer_passkey(&self, _answer: Vec<u8>, _credential: Vec<u8>) -> Result<()> {
        let (sink, device) = (self.sink.clone(), self.device.clone());
        let compare = Passkey::Compare { code: "DEMO-2345".into(), known: false };
        tokio::spawn(async move { sink.event(&device, LinkEvent::Passkey(compare)).await });
        Ok(())
    }

    async fn confirm_passkey(&self) -> Result<()> {
        anyhow::ensure!(!self.refuses.lock().contains("confirm_passkey"), "the time for it is over");
        if self.silent.lock().contains("confirm_passkey") {
            return Ok(());
        }
        let (sink, device, jid) = (self.sink.clone(), self.device.clone(), self.jid.clone());
        tokio::spawn(async move { sink.event(&device, LinkEvent::Online { jid, name: "Demo".into() }).await });
        Ok(())
    }

    async fn logout(&self) -> bool {
        self.dead.lock().insert(self.session);
        !self.lose_answers.load(Ordering::Relaxed)
    }
    async fn stop(&self) {}
}

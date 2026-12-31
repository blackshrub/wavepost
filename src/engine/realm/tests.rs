//! Two numbers of the real engine that talk to each other.

use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::core::{Core, Settings};
use crate::engine::linked::Linked;
use crate::ops::{Caller, Registry, all};
use crate::store::Store;

const ANA: &str = "628111000001";
const BUDI: &str = "628111000002";
const CITRA: &str = "628111000003";

/// A gateway whose numbers are linked with the stand-in.
struct Town {
    realm: Arc<Realm>,
    core: Arc<Core>,
    ops: Registry,
    _dir: TempDir,
}

/// How often something is looked at, 10 ms apart, before it counts as lost. A full machine is slow, and who waits for
/// something that comes does not wait longer for it.
const PATIENCE: usize = 6000;

impl Town {
    async fn new() -> Self {
        // RUST_LOG=whatsapp_rust=debug shows what the engine does.
        let filter = tracing_subscriber::EnvFilter::from_default_env();
        let _ = tracing_subscriber::fmt().with_env_filter(filter).with_test_writer().try_init();
        Self::open(Realm::new(), tempfile::tempdir().unwrap()).await
    }

    async fn open(realm: Arc<Realm>, dir: TempDir) -> Self {
        let engine = Linked::open(&dir.path().join(crate::backup::SESSIONS)).await.unwrap().on(realm.clone());
        let store = Store::open(&dir.path().join("wavepost.db")).unwrap();
        let settings = Settings { new_chats_per_minute: 1000, answer_within: 30, ..Default::default() };
        let core = Core::start(store, Arc::new(engine), settings).await.unwrap();
        Self { realm, core, ops: all(), _dir: dir }
    }

    async fn backup(self) -> (Arc<Realm>, Vec<u8>, String) {
        assert!(self.core.hang_up().await);
        let password = uuid::Uuid::new_v4().to_string();
        let (copy, _) = crate::backup::make(self._dir.path(), Vec::new(), &password, 4, false).unwrap();
        (self.realm, copy, password)
    }

    async fn restore(realm: Arc<Realm>, copy: Vec<u8>, password: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let report = crate::backup::restore(dir.path(), copy.as_slice(), password, false).await.unwrap();
        assert_eq!(report.numbers.len(), 2);
        let town = Self::open(realm, dir).await;
        for device in ["ana", "budi"] {
            town.until(device, "devices.get", json!({}), |a| a["state"] == "logged_in").await;
        }
        town
    }

    async fn ask(&self, device: &str, name: &str, mut input: Value) -> Result<Value, String> {
        let op = self.ops.find(name).unwrap_or_else(|| panic!("no operation {name}"));
        let fields = input.as_object_mut().unwrap();
        if op.takes_device() {
            fields.insert("device".into(), device.into());
        }
        let answer = self.ops.call(op, self.core.clone(), Caller::owner(), None, std::mem::take(fields)).await;
        answer.map_err(|e| format!("{e:?}"))
    }

    async fn call(&self, device: &str, name: &str, input: Value) -> Value {
        self.ask(device, name, input).await.unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// Links a device of the gateway with the phone of this number, by its QR code.
    async fn link(&self, device: &str, phone: &str) {
        self.call(device, "devices.create", json!({ "id": device })).await;
        let code = self.until(device, "devices.qr", json!({}), |a| a["code"].is_string()).await;
        self.realm.scan(code["code"].as_str().unwrap(), phone);
        self.until(device, "devices.get", json!({}), |a| a["state"] == "logged_in").await;
    }

    async fn until(&self, device: &str, name: &str, input: Value, fits: impl Fn(&Value) -> bool) -> Value {
        let mut last = Value::Null;
        for _ in 0..PATIENCE {
            match self.ask(device, name, input.clone()).await {
                Ok(answer) if fits(&answer) => return answer,
                Ok(answer) => last = answer,
                Err(e) => last = e.into(),
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("{name} of {device} never fitted: {last:#}");
    }

    async fn send(&self, device: &str, to: &str, text: &str) -> String {
        let sent = self.call(device, "messages.send", json!({ "type": "text", "to": to, "text": text })).await;
        sent["id"].as_str().unwrap().to_owned()
    }

    /// Waits until this device has a message with this text in a chat.
    async fn reads(&self, device: &str, chat: &str, text: &str) -> Value {
        let found = |a: &Value| a["messages"].as_array().is_some_and(|all| all.iter().any(|m| m["text"] == text));
        let all = self.until(device, "messages.list", json!({ "chat": chat }), found).await;
        all["messages"].as_array().unwrap().iter().find(|m| m["text"] == text).unwrap().clone()
    }

    /// Waits until the phone of this number shows a message with this text.
    async fn shows(&self, phone: &str, text: &str) -> phone::Shown {
        for _ in 0..PATIENCE {
            if let Some(shown) = self.realm.shows(phone).into_iter().find(|s| s.text() == text) {
                return shown;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let shows: Vec<String> = self.realm.shows(phone).iter().map(phone::Shown::text).collect();
        panic!("the phone {phone} never showed {text:?}: {shows:?}, closed: {:?}", self.realm.closed(phone));
    }

    /// What this phone shows under an id.
    async fn shown(&self, phone: &str, id: &str) -> crate::content::Content {
        for _ in 0..PATIENCE {
            if let Some(there) = self.realm.shows(phone).into_iter().find(|s| s.id == id) {
                return super::super::read::content(&there.message);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("{phone} never showed {id}");
    }

    /// What these people have in their role in a group: `owner`, `admin`, `member`, or nothing when they are not in it.
    async fn roles(&self, device: &str, group: &str, want: &[(&str, &str)]) {
        let role = |a: &Value, who: &str| {
            let all = a["participants"].as_array().unwrap();
            let found = all.iter().find(|p| p["phone"].as_str().is_some_and(|n| n.starts_with(who)));
            found.map_or_else(String::new, |p| p["role"].as_str().unwrap().to_owned())
        };
        let fits = |a: &Value| want.iter().all(|(who, what)| role(a, who) == *what);
        self.until(device, "groups.get", json!({ "group": group }), fits).await;
    }

    /// Waits until a sent message has come this far.
    async fn stands(&self, device: &str, id: &str, status: &str) {
        self.until(device, "messages.get", json!({ "id": id }), |m| m["state"] == status).await;
    }
}

mod channels;
mod groups;
mod kinds;
mod phones;
mod sharing;

fn text(text: &str) -> wa::Message {
    let mut message = wa::Message::default();
    message.conversation = Some(text.into());
    message
}

/// Ana and Budi, each with a phone and one device of the gateway.
async fn two() -> Town {
    let town = Town::new().await;
    town.realm.person(ANA, "Ana");
    town.realm.person(BUDI, "Budi");
    tokio::join!(town.link("ana", ANA), town.link("budi", BUDI));
    town
}

#[tokio::test(flavor = "multi_thread")]
async fn two_linked_numbers_write_to_each_other() {
    let town = two().await;
    let asked = town.send("ana", BUDI, "Is the shop open?").await;
    let got = town.reads("budi", ANA, "Is the shop open?").await;
    assert_eq!((&got["id"], &got["from_me"]), (&json!(asked), &json!(false)), "{got:#}");
    town.stands("ana", &asked, "delivered").await;
    town.call("budi", "messages.read", json!({ "id": asked })).await;
    town.stands("ana", &asked, "read").await;
    town.send("budi", ANA, "Until six.").await;
    town.reads("ana", BUDI, "Until six.").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reconnect_waits_for_the_old_session_to_let_go_of_storage() {
    let town = two().await;
    let previous = town.core.online_link("ana").await.unwrap();
    let mut again = std::pin::pin!(town.core.reconnect("ana"));
    assert!(tokio::time::timeout(Duration::from_millis(200), &mut again).await.is_err());
    drop(previous);
    tokio::time::timeout(Duration::from_secs(6), again).await.unwrap().unwrap();
    town.until("ana", "devices.get", json!({}), |a| a["state"] == "logged_in").await;
    let sent = town.send("ana", BUDI, "Back in the shop").await;
    assert_eq!(town.reads("budi", ANA, "Back in the shop").await["id"], sent);
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_after_logout_waits_for_the_ended_session_to_be_removed() {
    let town = two().await;
    let old = town.core.line("ana").unwrap().session.load(std::sync::atomic::Ordering::Relaxed);
    let previous = town.core.online_link("ana").await.unwrap();
    town.call("ana", "devices.logout", json!({})).await;
    let mut stop = std::pin::pin!(town.core.hang_up());
    assert!(tokio::time::timeout(Duration::from_millis(200), &mut stop).await.is_err());
    drop(previous);
    assert!(tokio::time::timeout(Duration::from_secs(6), stop).await.unwrap());
    let db = rusqlite::Connection::open_with_flags(
        town._dir.path().join(crate::backup::SESSIONS),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert!(!db.prepare("SELECT 1 FROM device WHERE id = ?1").unwrap().exists([old]).unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pairing_saved_before_the_first_connected_event_survives_a_restart() {
    let mut town = two().await;
    town.call("budi", "devices.stop", json!({})).await;
    town.call("new", "devices.create", json!({ "id": "new" })).await;
    assert!(town.core.hang_up().await);
    // The phone accepted the pairing, but the process ended before the gateway recorded it.
    town.core
        .store
        .write(|c| c.execute("UPDATE devices SET jid = NULL, linked_at = NULL WHERE id = 'ana'", []))
        .await
        .unwrap();
    let engine = Linked::open(&town._dir.path().join(crate::backup::SESSIONS)).await.unwrap().on(town.realm.clone());
    town.core = Core::start(town.core.store.clone(), Arc::new(engine), town.core.settings.clone()).await.unwrap();
    town.until("ana", "devices.get", json!({}), |a| a["state"] == "logged_in").await;
    assert_eq!(town.call("budi", "devices.get", json!({})).await["state"], "stopped");
    assert_eq!(town.call("new", "devices.get", json!({})).await["state"], "disconnected");
    town.call("budi", "devices.start", json!({})).await;
    let sent = town.send("ana", BUDI, "After restart").await;
    let got = town.reads("budi", ANA, "After restart").await;
    assert_eq!(got["id"], sent);
    town.stands("ana", &sent, "delivered").await;
}

/// Restored history remains readable, but a new send needs a fresh session for every device.
#[tokio::test(flavor = "multi_thread")]
async fn restored_numbers_can_write_to_each_other_without_pairing_again() {
    let town = two().await;
    let first = town.send("ana", BUDI, "Before the backup").await;
    town.reads("budi", ANA, "Before the backup").await;
    town.shows(BUDI, "Before the backup").await;
    town.stands("ana", &first, "delivered").await;
    let (realm, copy, password) = town.backup().await;
    let town = Town::restore(realm, copy, &password).await;
    assert_eq!(town.reads("budi", ANA, "Before the backup").await["id"], first);
    let sent = town.send("ana", BUDI, "After the backup").await;
    let result = town.core.settle("ana", &sent, Duration::from_secs(30)).await.unwrap();
    assert!(matches!(result.state, "accepted" | "delivered"), "{} {:?}", result.state, result.error_code);
    let got = town.reads("budi", ANA, "After the backup").await;
    assert_eq!(got["id"], sent);
    assert_eq!(town.shows(BUDI, "After the backup").await.id, sent);
    town.stands("ana", &sent, "delivered").await;
    let reply = town.send("budi", ANA, "Reply after the backup").await;
    assert_eq!(town.reads("ana", BUDI, "Reply after the backup").await["id"], reply);
    town.stands("budi", &reply, "delivered").await;
}

/// A phone writes while the gateway is down. Its queued delivery and an existing group must still work.
#[tokio::test(flavor = "multi_thread")]
async fn a_restored_number_reads_a_late_message_and_writes_to_an_existing_group() {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    let group = town.call("ana", "groups.create", json!({ "name": "Support", "participants": [BUDI, CITRA] })).await;
    let chat = group["id"].as_str().unwrap();
    town.send("ana", chat, "Before closing").await;
    town.reads("budi", chat, "Before closing").await;
    town.shows(CITRA, "Before closing").await;
    let to = format!("{ANA}@{SERVER}");
    town.realm.types(CITRA, &to, &text("First question"));
    town.reads("ana", CITRA, "First question").await;
    let (realm, copy, password) = town.backup().await;
    let pending = realm.types(CITRA, &to, &text("While away"));
    let town = Town::restore(realm, copy, &password).await;
    assert_eq!(town.reads("ana", CITRA, "While away").await["id"], pending);
    let id = town.send("ana", chat, "After reopening").await;
    assert_eq!(town.reads("budi", chat, "After reopening").await["id"], id);
    assert_eq!(town.shows(CITRA, "After reopening").await.id, id);
}

/// The library says that its codes are used up and closes in the same moment. Whoever asks later gets new ones.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_shows_new_codes_after_nobody_scanned_the_old_ones() {
    let town = Town::new().await;
    town.realm.person(ANA, "Ana");
    town.realm.has_no_codes(true);
    for round in 0..20 {
        let id = format!("late{round}");
        town.call(&id, "devices.create", json!({ "id": id })).await;
        let mut news = town.core.subscribe();
        let line = town.core.line(&id).unwrap();
        town.core.connect(&id, &line).await.unwrap();
        let over = async { while news.recv().await.unwrap().event != "device.qr_expired" {} };
        tokio::time::timeout(Duration::from_secs(5), over).await.expect("nobody heard that the codes are used up");
    }
    town.realm.has_no_codes(false);
    town.link("ana", ANA).await;
}

/// The network goes away in the middle. The message that came in the meantime is there once it is back, and once only.
#[tokio::test(flavor = "multi_thread")]
async fn a_number_that_was_away_gets_what_it_missed() {
    let town = two().await;
    town.send("ana", BUDI, "one").await;
    town.reads("budi", ANA, "one").await;
    town.call("budi", "devices.stop", json!({})).await;
    for text in ["two", "three", "four"] {
        town.send("ana", BUDI, text).await;
    }
    town.call("budi", "devices.start", json!({})).await;
    town.reads("budi", ANA, "four").await;
    let texts = |a: &Value| -> Vec<String> {
        a["messages"].as_array().unwrap().iter().map(|m| m["text"].as_str().unwrap().to_owned()).collect()
    };
    let all = town.call("budi", "messages.list", json!({ "chat": ANA })).await;
    assert_eq!(texts(&all).len(), 4, "{all:#}");
    town.realm.cut(BUDI);
    town.send("ana", BUDI, "five").await;
    town.reads("budi", ANA, "five").await;
}

/// A proxy that changes its address, or a bad line, ends the connection again and again.
#[tokio::test(flavor = "multi_thread")]
async fn a_line_that_breaks_all_the_time_loses_nothing() {
    let town = two().await;
    let wanted: Vec<String> = (1..=8).map(|n| format!("message {n}")).collect();
    for text in &wanted {
        // Once while the other side is away, once while the sender is.
        town.realm.cut(BUDI);
        town.realm.cut(ANA);
        town.send("ana", BUDI, text).await;
        town.reads("budi", ANA, text).await;
    }
    let all = town.call("budi", "messages.list", json!({ "chat": ANA })).await;
    let mut got: Vec<&str> = all["messages"].as_array().unwrap().iter().filter_map(|m| m["text"].as_str()).collect();
    got.sort_unstable();
    assert_eq!(got, wanted, "each message once: {all:#}");
    for device in ["ana", "budi"] {
        town.until(device, "devices.get", json!({}), |a| a["state"] == "logged_in").await;
    }
}

/// Everybody in a group reads what is written there, also somebody who links again and has new keys.
#[tokio::test(flavor = "multi_thread")]
async fn a_group_reads_along_also_after_somebody_links_again() {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    town.link("citra", CITRA).await;
    let made = town.call("ana", "groups.create", json!({ "name": "Team", "participants": [BUDI, CITRA] })).await;
    let group = made["id"].as_str().unwrap();
    town.send("ana", group, "Welcome").await;
    let (a, b) = tokio::join!(town.reads("budi", group, "Welcome"), town.reads("citra", group, "Welcome"));
    let ana = json!(format!("{ANA}@{SERVER}"));
    assert_eq!((&a["sender"], &b["sender"]), (&ana, &ana));
    town.send("citra", group, "Hello all").await;
    tokio::join!(town.reads("ana", group, "Hello all"), town.reads("budi", group, "Hello all"));
    town.call("citra", "devices.logout", json!({})).await;
    town.link("citra2", CITRA).await;
    town.send("ana", group, "Back again?").await;
    tokio::join!(town.reads("budi", group, "Back again?"), town.reads("citra2", group, "Back again?"));
    town.send("citra2", group, "Yes").await;
    tokio::join!(town.reads("ana", group, "Yes"), town.reads("budi", group, "Yes"));
}

/// One number linked twice: both devices have every message, whoever wrote it.
#[tokio::test(flavor = "multi_thread")]
async fn two_devices_of_one_number_have_the_same_messages() {
    let town = two().await;
    town.link("office", ANA).await;
    let id = town.send("ana", BUDI, "From the shop").await;
    let copy = town.reads("office", BUDI, "From the shop").await;
    assert_eq!((&copy["id"], &copy["from_me"]), (&json!(id), &json!(true)), "{copy:#}");
    town.send("budi", ANA, "Thanks").await;
    tokio::join!(town.reads("ana", BUDI, "Thanks"), town.reads("office", BUDI, "Thanks"));
    assert_eq!(town.realm.sent(ANA, "message").len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_registered_recipient_keeps_the_message_until_their_device_list_is_available() {
    check_recipient(None).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_busy_contact_service_cannot_rule_out_a_registered_recipient() {
    check_recipient(Some(super::ContactProblem::Busy)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_contact_answer_cannot_rule_out_a_registered_recipient() {
    check_recipient(Some(super::ContactProblem::Omitted)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_registration_status_cannot_rule_out_a_registered_recipient() {
    check_recipient(Some(super::ContactProblem::Unknown)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_short_list_of_contacts_cannot_rule_out_a_registered_recipient() {
    check_recipient(Some(super::ContactProblem::NoUser)).await;
}

async fn check_recipient(problem: Option<super::ContactProblem>) {
    let town = two().await;
    town.realm.person(CITRA, "Citra");
    town.realm.power(CITRA, false);
    let devices = std::mem::take(&mut town.realm.world.lock().people.get_mut(CITRA).unwrap().devices);
    town.realm.world.lock().contact_problem = problem;
    let check = town.ask("ana", "contacts.check", json!({ "phones": [CITRA, BUDI] })).await;
    let before = town.realm.sent(ANA, "message").len();
    let id = town.send("ana", CITRA, "Waiting for your phone").await;
    let first = town
        .until("ana", "messages.get", json!({ "id": id }), |m| {
            m["error_code"].is_string() || !matches!(m["state"].as_str(), Some("sending" | "queued"))
        })
        .await;
    town.realm.world.lock().contact_problem = None;
    town.realm.world.lock().people.get_mut(CITRA).unwrap().devices = devices;
    town.realm.power(CITRA, true);
    if problem.is_some() {
        let registered = check.as_ref().ok().and_then(|v| v[0]["on_whatsapp"].as_bool());
        assert_eq!((registered, first["error_code"].as_str()), (None, Some("TRIED_AGAIN")));
        assert!(check.is_err());
    } else {
        assert_eq!(check.unwrap()[0]["on_whatsapp"], true);
    }
    assert_eq!(first["error_code"], "TRIED_AGAIN");
    assert_eq!(town.shows(CITRA, "Waiting for your phone").await.id, id);
    town.stands("ana", &id, "delivered").await;
    assert_eq!(town.realm.sent(ANA, "message").len(), before + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unregistered_recipient_fails_without_claiming_the_message_was_sent() {
    let town = two().await;
    let before = town.realm.sent(ANA, "message").len();
    let id = town.send("ana", CITRA, "An unknown number").await;
    let result = town.core.settle("ana", &id, Duration::from_secs(15)).await.unwrap();
    assert_eq!(result.state, "failed");
    assert_eq!(result.error_code.as_deref(), Some("NOT_ON_WHATSAPP"));
    assert_eq!(town.realm.sent(ANA, "message").len(), before);
}

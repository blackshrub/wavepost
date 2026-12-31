//! Numbers on the official WhatsApp API of Meta (the Cloud API). Such a device has an account here in place of a linked
//! phone. Its connection is a `Link` like any other, so queue, bots, webhooks and Chatwoot work the same for both.

pub mod flow;
mod graph;
pub mod knock;
mod link;
mod out;
mod read;

use std::sync::Arc;

use rusqlite::{Connection, OptionalExtension, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::content::Content;
use crate::core::{ApiError, Core, now};
use crate::engine::{Link, Proxy, Sink};
use crate::store::Store;

pub use graph::{Graph, id as meta_id};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS cloud_accounts (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    config TEXT NOT NULL,
    verify_token TEXT NOT NULL,
    since INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS cloud_ids (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    theirs TEXT,
    at INTEGER NOT NULL,
    PRIMARY KEY (device_id, id)
) STRICT, WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS cloud_ids_theirs ON cloud_ids (device_id, theirs);
CREATE TABLE IF NOT EXISTS cloud_flows (
    device_id TEXT PRIMARY KEY REFERENCES devices(id) ON DELETE CASCADE,
    key TEXT NOT NULL,
    public_key TEXT NOT NULL,
    forward_url TEXT,
    secret TEXT NOT NULL
) STRICT;
";

/// What is asked of Meta about a number, to show it and to see that the token works.
const ABOUT: &str = "id,display_phone_number,verified_name,quality_rating,status,code_verification_status,name_status,platform_type,throughput,messaging_limit_tier";

/// It has no `Debug`, so the token and the secret cannot end up in a log.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloudWish {
    /// The access token of a system user, with the rights `whatsapp_business_messaging` and
    /// `whatsapp_business_management`. Nothing shows it again.
    pub token: String,
    /// Meta's id of the phone number, a long number that is not the phone number itself.
    pub phone_number_id: String,
    /// The id of the WhatsApp Business account that the number belongs to.
    pub account_id: String,
    /// The secret of your app at Meta. It proves that a webhook really comes from Meta.
    pub app_secret: String,
    /// The id of the catalog whose products this number shows.
    #[serde(default)]
    pub catalog_id: Option<String>,
    /// Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the
    /// number here by itself, and you change nothing in Meta's dashboard.
    #[serde(default)]
    pub gateway: Option<String>,
    /// The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out.
    #[serde(default)]
    pub version: Option<String>,
    /// Another address for Meta's API, for a proxy of your own or for tests.
    #[serde(default)]
    pub server: Option<String>,
}

impl CloudWish {
    fn check(&mut self) -> Result<(), ApiError> {
        let wrong = |text: &str| ApiError::new(400, "VALIDATION_ERROR", text);
        for text in [&mut self.token, &mut self.phone_number_id, &mut self.account_id, &mut self.app_secret] {
            *text = text.trim().to_owned();
        }
        for text in [&mut self.catalog_id, &mut self.gateway, &mut self.version, &mut self.server] {
            *text = text.take().map(|t| t.trim().trim_end_matches('/').to_owned()).filter(|t| !t.is_empty());
        }
        if self.token.is_empty() || self.app_secret.is_empty() {
            return Err(wrong("token and app_secret: both are needed. Meta's dashboard shows them."));
        }
        for (field, id) in [("phone_number_id", &self.phone_number_id), ("account_id", &self.account_id)] {
            graph::id(id).map_err(|_| wrong(&format!("{field}: Meta's id has only digits.")))?;
        }
        if let Some(version) = &self.version {
            let fits = version.strip_prefix('v').is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit() || b == b'.'));
            if !fits {
                return Err(wrong("version: write it as v27.0."));
            }
        }
        for (field, address) in [("gateway", &self.gateway), ("server", &self.server)] {
            let web = |a: &String| reqwest::Url::parse(a).is_ok_and(|u| matches!(u.scheme(), "https" | "http"));
            if address.as_ref().is_some_and(|a| !web(a)) {
                return Err(wrong(&format!("{field}: write the whole address, such as https://whatsapp.example.com.")));
            }
        }
        Ok(())
    }

    fn graph(&self, proxy: Option<&Proxy>) -> Result<Graph, ApiError> {
        let (home, version) = (self.server.as_deref(), self.version.as_deref());
        Graph::new(proxy, home.unwrap_or(graph::HOME), version.unwrap_or(graph::VERSION), self.token.clone())
    }
}

/// An account as it is stored.
#[derive(Clone)]
pub struct Account {
    pub device: String,
    pub wish: CloudWish,
    pub verify_token: String,
    pub since: i64,
}

/// The official account of a device, without its secrets.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CloudAccount {
    pub phone_number_id: String,
    pub account_id: String,
    pub catalog_id: Option<String>,
    pub version: String,
    /// The address in place of Meta's own, when `cloud.connect` got one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// Where Meta has to send its webhooks. Without `gateway` it is only the path.
    pub webhook: String,
    /// Meta asks for this word when you enter the address of the webhook in its dashboard.
    pub verify_token: String,
    pub since: i64,
    /// The number as Meta describes it now. Missing when Meta did not answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<CloudNumber>,
    /// What still has to be done, in a sentence. Missing when all is well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo: Option<String>,
}

/// A phone number at Meta.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CloudNumber {
    pub id: String,
    #[serde(default)]
    pub display_phone_number: Option<String>,
    /// The name that people see.
    #[serde(default)]
    pub verified_name: Option<String>,
    /// `GREEN`, `YELLOW`, `RED` or `UNKNOWN`: what people think of the messages.
    #[serde(default)]
    pub quality_rating: Option<String>,
    /// Such as `CONNECTED`, `PENDING` or `BANNED`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub code_verification_status: Option<String>,
    #[serde(default)]
    pub name_status: Option<String>,
    /// `CLOUD_API` once the number is registered.
    #[serde(default)]
    pub platform_type: Option<String>,
    /// How many people a day this number may write to first, such as `TIER_1K`.
    #[serde(default)]
    pub messaging_limit_tier: Option<String>,
    #[serde(default)]
    pub throughput: Option<Value>,
}

impl CloudNumber {
    fn address(&self) -> Option<String> {
        let digits: String = self.display_phone_number.as_ref()?.chars().filter(char::is_ascii_digit).collect();
        (!digits.is_empty()).then(|| format!("{digits}@s.whatsapp.net"))
    }
}

fn account(r: &rusqlite::Row) -> rusqlite::Result<Option<Account>> {
    let (device, config, verify_token, since) = (r.get(0)?, r.get::<_, String>(1)?, r.get(2)?, r.get(3)?);
    Ok(serde_json::from_str(&config).ok().map(|wish| Account { device, wish, verify_token, since }))
}

fn accounts(c: &Connection) -> rusqlite::Result<Vec<Account>> {
    let sql =
        "SELECT device_id, unseal(config) AS config, unseal(verify_token) AS verify_token, since FROM cloud_accounts";
    let all: rusqlite::Result<Vec<_>> = c.prepare_cached(sql)?.query_map([], account)?.collect();
    Ok(all?.into_iter().flatten().collect())
}

/// Whether a device is on the official API.
pub(crate) fn is_official(c: &Connection, device: &str) -> rusqlite::Result<bool> {
    let sql = "SELECT EXISTS (SELECT 1 FROM cloud_accounts WHERE device_id = ?1)";
    c.prepare_cached(sql)?.query_row([device], |r| r.get(0))
}

/// Whether nobody told Meta where this gateway is, as far as can be seen from here: no address was given, and nothing came in.
pub(crate) fn is_deaf(c: &Connection, device: &str) -> rusqlite::Result<bool> {
    let sql = "SELECT EXISTS (SELECT 1 FROM cloud_accounts a WHERE a.device_id = ?1 AND unseal(a.config) ->> 'gateway' IS NULL
            AND NOT EXISTS (SELECT 1 FROM messages m WHERE m.device_id = ?1 AND m.from_me = 0 AND m.created_at >= a.since))";
    c.prepare_cached(sql)?.query_row([device], |r| r.get(0))
}

/// Which id of Meta belongs to which of ours. A row stands here before a message goes out, so none goes out twice.
#[derive(Clone)]
pub(crate) struct Ids {
    pub store: Store,
    pub device: String,
}

/// How far an earlier try with the same id got.
enum Tried {
    Never,
    /// It was handed to Meta, and no answer came.
    Unsure,
    Accepted,
}

impl Ids {
    async fn begin(&self, id: &str) -> anyhow::Result<Tried> {
        let (device, id) = (self.device.clone(), id.to_owned());
        self.store
            .write(move |c| {
                let sql = "INSERT INTO cloud_ids (device_id, id, at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING";
                if c.execute(sql, params![device, id, now()])? > 0 {
                    return Ok(Tried::Never);
                }
                let sql = "SELECT theirs IS NOT NULL FROM cloud_ids WHERE device_id = ?1 AND id = ?2";
                let known: bool = c.query_row(sql, [device, id], |r| r.get(0))?;
                Ok(if known { Tried::Accepted } else { Tried::Unsure })
            })
            .await
    }

    /// Meta said no, or was never reached. The same id may go out again.
    async fn forget(&self, id: &str) -> anyhow::Result<()> {
        let (device, id) = (self.device.clone(), id.to_owned());
        let sql = "DELETE FROM cloud_ids WHERE device_id = ?1 AND id = ?2 AND theirs IS NULL";
        self.store.write(move |c| c.execute(sql, [device, id])).await.map(drop)
    }

    async fn keep(&self, id: &str, theirs: &str) -> anyhow::Result<()> {
        let row = (self.device.clone(), id.to_owned(), theirs.to_owned(), now());
        let sql = "INSERT INTO cloud_ids (device_id, id, theirs, at) VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT DO UPDATE SET theirs = ?3";
        self.store.write(move |c| c.execute(sql, row)).await.map(drop)
    }

    /// Meta's id of a message. One that came in has no other.
    fn theirs(&self, id: &str) -> anyhow::Result<String> {
        let sql = "SELECT theirs FROM cloud_ids WHERE device_id = ?1 AND id = ?2";
        let found = self.store.read_now(|c| {
            c.prepare_cached(sql)?.query_row([&self.device, id], |r| r.get::<_, Option<String>>(0)).optional()
        });
        Ok(found?.flatten().unwrap_or_else(|| id.to_owned()))
    }

    /// Our id of a message that this number sent, for a word of Meta about it.
    fn ours(&self, theirs: &str) -> anyhow::Result<String> {
        let sql = "SELECT id FROM cloud_ids WHERE device_id = ?1 AND theirs = ?2";
        let found =
            self.store.read_now(|c| c.prepare_cached(sql)?.query_row([&self.device, theirs], |r| r.get(0)).optional());
        Ok(found?.unwrap_or_else(|| theirs.to_owned()))
    }

    /// The last message somebody wrote in a chat.
    fn last_from(&self, chat: &str) -> anyhow::Result<Option<String>> {
        let sql = "SELECT id FROM messages WHERE device_id = ?1 AND chat = ?2 AND from_me = 0
            ORDER BY created_at DESC, seq DESC LIMIT 1";
        self.store.read_now(|c| c.prepare_cached(sql)?.query_row([&self.device, chat], |r| r.get(0)).optional())
    }
}

/// Opens the connection of an account. It asks Meta about the number from time to time, and tells when that fails.
pub(crate) fn open(
    store: Store,
    account: &Account,
    proxy: Option<&Proxy>,
    sink: Arc<dyn Sink>,
) -> Result<Arc<dyn Link>, ApiError> {
    let ids = Ids { store, device: account.device.clone() };
    Ok(Arc::new(link::Official::open(account, account.wish.graph(proxy)?, ids, sink)))
}

impl Core {
    pub(crate) fn cloud_account(&self, device: &str) -> Result<Option<Account>, ApiError> {
        let sql = "SELECT device_id, unseal(config) AS config, unseal(verify_token) AS verify_token, since FROM cloud_accounts WHERE device_id = ?1";
        let found = self.store.read_now(|c| c.prepare_cached(sql)?.query_row([device], account).optional())?;
        Ok(found.flatten())
    }

    fn cloud_accounts(&self) -> Result<Vec<Account>, ApiError> {
        Ok(self.store.read_now(accounts)?)
    }

    fn the_account(&self, device: &str) -> Result<Account, ApiError> {
        self.line(device)?;
        let text = "This device is not on the official API. cloud.connect sets it up.";
        self.cloud_account(device)?.ok_or_else(|| ApiError::new(409, "NOT_ON_CLOUD_API", text))
    }

    /// Meta's API with the token of this device, and the account it belongs to.
    pub(crate) fn graph(&self, device: &str) -> Result<(Graph, CloudWish), ApiError> {
        let account = self.the_account(device)?;
        Ok((account.wish.graph(self.proxy(device)?.as_ref())?, account.wish))
    }

    /// Whether this kind of message can go out through the way this device has.
    pub(crate) fn fits_way(&self, device: &str, chat: &str, content: &Content) -> Result<(), ApiError> {
        if let Some(account) = self.cloud_account(device)? {
            if chat.ends_with("@broadcast") || chat.ends_with("@newsletter") {
                return Err(out::refuse("a status or a message in a channel"));
            }
            return out::message(content, account.wish.catalog_id.as_deref(), &|_| String::new()).map(drop);
        }
        if matches!(content, Content::Template { .. } | Content::Flow { .. }) {
            let text = "Only a number on the official API can send this. cloud.connect sets one up.";
            return Err(ApiError::new(422, "ONLY_ON_CLOUD_API", text));
        }
        if (chat.ends_with("@broadcast") || chat.ends_with("@newsletter")) && self.relay_of(device)?.is_some() {
            let text = "A device that hands its messages to your program has no statuses and no channels.";
            return Err(ApiError::new(422, "NOT_ON_RELAY", text));
        }
        Ok(())
    }

    /// The chats of two numbers do not get mixed in one device, unless its settings allow it.
    pub(crate) fn same_number(&self, device: &str, jid: &str) -> Result<(), ApiError> {
        let sql = "SELECT EXISTS (SELECT 1 FROM device_numbers WHERE device_id = ?1 AND jid <> ?2)";
        let other = self.store.read_now(|c| c.query_row(sql, [device, jid], |r| r.get::<_, bool>(0)))?;
        if other && !self.device_settings(device)?.allow_other_number {
            let text = "This device holds the chats of another number. Make a new device for this one, or allow another number in its settings (allow_other_number).";
            return Err(ApiError::new(409, "OTHER_NUMBER", text));
        }
        Ok(())
    }

    /// Only an account that Meta knows is kept.
    pub async fn connect_cloud(&self, device: &str, wish: CloudWish) -> Result<CloudAccount, ApiError> {
        let (core, device) = (self.arc(), device.to_owned());
        self.finish(async move { core.set_cloud(&device, wish).await }).await
    }

    async fn set_cloud(&self, device: &str, mut wish: CloudWish) -> Result<CloudAccount, ApiError> {
        wish.check()?;
        let line = self.line(device)?;
        if (self.is_linked(device)? || line.pairing.load(std::sync::atomic::Ordering::Relaxed))
            && self.cloud_account(device)?.is_none()
        {
            let text =
                "This device is linked to a phone. Log it out first, or make another device for the official API.";
            return Err(ApiError::new(409, "DEVICE_LINKED", text));
        }
        let taken = |a: &Account| a.wish.phone_number_id == wish.phone_number_id && a.device != device;
        if let Some(other) = self.cloud_accounts()?.iter().find(|a| taken(a)) {
            let text = format!("The device {} has this number already.", other.device);
            return Err(ApiError::new(409, "CLOUD_NUMBER_TAKEN", text));
        }
        let graph = wish.graph(self.proxy(device)?.as_ref())?;
        let number = about(&graph, &wish.phone_number_id).await?;
        let _change = self.change(device, &line).await?;
        if (self.is_linked(device)? || line.pairing.load(std::sync::atomic::Ordering::Relaxed))
            && self.cloud_account(device)?.is_none()
        {
            return Err(ApiError::new(409, "DEVICE_LINKED", "This device was linked while Meta was answering."));
        }
        let jid = number.address().unwrap_or_else(|| format!("{}@s.whatsapp.net", wish.phone_number_id));
        self.same_number(device, &jid)?;
        let verify = uuid::Uuid::new_v4().simple().to_string();
        let (row, text) = (device.to_owned(), json!(wish).to_string());
        self.store
            .write(move |c| {
                // With its number the device opens again after a restart, like one that is linked.
                c.execute("UPDATE devices SET jid = ?2 WHERE id = ?1", [&row, &jid])?;
                c.execute(
                    "INSERT INTO cloud_accounts (device_id, config, verify_token, since) VALUES (?1, seal(?2), seal(?3), ?4)
                     ON CONFLICT DO UPDATE SET config = ?2",
                    params![row, text, verify, now()],
                )
            })
            .await?;
        // The old connection has the old token, or waits for somebody to scan a code.
        self.close(device, &line, "another account", false).await?;
        self.allow(device, &line).await?;
        self.open_line(device, &line).await?;
        drop(_change);
        let mut account = self.cloud(device, Some(number)).await?;
        if let Err(e) = self.point_webhook(device).await {
            account.todo = Some(format!("Meta did not take the address of the webhook: {}", e.message));
        }
        Ok(account)
    }

    /// Lets the app of the token hear about the account, and points the webhook of this one number here.
    async fn point_webhook(&self, device: &str) -> Result<(), ApiError> {
        let account = self.the_account(device)?;
        let Some(gateway) = &account.wish.gateway else { return Ok(()) };
        let (graph, wish) = self.graph(device)?;
        graph.post(&format!("{}/subscribed_apps", wish.account_id), &json!({})).await?;
        let place = json!({ "override_callback_uri": self.cloud_hook(gateway), "verify_token": account.verify_token });
        graph.post(&wish.phone_number_id, &json!({ "webhook_configuration": place })).await?;
        Ok(())
    }

    fn cloud_hook(&self, gateway: &str) -> String {
        format!("{gateway}{}/cloud/webhook", self.settings.base_path)
    }

    pub async fn cloud(&self, device: &str, number: Option<CloudNumber>) -> Result<CloudAccount, ApiError> {
        let account = self.the_account(device)?;
        let number = match number {
            Some(number) => Some(number),
            None => about(&self.graph(device)?.0, &account.wish.phone_number_id).await.ok(),
        };
        let asleep = number.as_ref().is_some_and(|n| n.platform_type.as_deref().is_some_and(|p| p != "CLOUD_API"));
        let todo = if asleep {
            Some("The number is not registered yet. cloud.register does that, with a PIN of 6 digits.".into())
        } else if self.store.read_now(|c| is_deaf(c, device))? {
            Some("Enter the address of the webhook and the verify_token in Meta's dashboard, or send gateway with cloud.connect.".into())
        } else {
            None
        };
        Ok(CloudAccount {
            webhook: self.cloud_hook(account.wish.gateway.as_deref().unwrap_or_default()),
            phone_number_id: account.wish.phone_number_id,
            account_id: account.wish.account_id,
            catalog_id: account.wish.catalog_id,
            server: account.wish.server,
            version: account.wish.version.unwrap_or_else(|| graph::VERSION.into()),
            verify_token: account.verify_token,
            since: account.since,
            number,
            todo,
        })
    }

    /// Chats and messages stay. The device can be linked to a phone afterwards.
    pub async fn disconnect_cloud(&self, device: &str) -> Result<(), ApiError> {
        self.the_account(device)?;
        self.logout(device).await.map(drop)
    }

    /// After a logout the device is free for a phone or for another account.
    pub(crate) async fn forget_cloud(&self, device: &str) -> Result<(), ApiError> {
        let Some(account) = self.cloud_account(device)? else { return Ok(()) };
        if account.wish.gateway.is_some() {
            let (graph, wish) = self.graph(device)?;
            // The account can be gone at Meta already, and then there is nothing to take back.
            let none = json!({ "webhook_configuration": { "override_callback_uri": "" } });
            if let Err(e) = graph.post(&wish.phone_number_id, &none).await {
                tracing::warn!(device, reason = e.text, "Meta kept the address of the webhook");
            }
        }
        let row = device.to_owned();
        self.store
            .write(move |c| {
                c.execute("DELETE FROM cloud_flows WHERE device_id = ?1", [&row])?;
                c.execute("DELETE FROM cloud_accounts WHERE device_id = ?1", [&row])
            })
            .await?;
        Ok(())
    }
}

impl Core {
    /// How long Meta took to answer about the number, or why it cannot be used.
    pub(crate) async fn ask_meta(&self, device: &str) -> Result<Result<i64, String>, ApiError> {
        let (graph, account) = self.graph(device)?;
        let from = std::time::Instant::now();
        Ok(match about(&graph, &account.phone_number_id).await {
            Ok(_) => Ok(from.elapsed().as_millis() as i64),
            Err(e) => Err(e.message),
        })
    }
}

async fn about(graph: &Graph, number: &str) -> Result<CloudNumber, ApiError> {
    let found = graph.get(number, &[("fields", ABOUT)]).await?;
    serde_json::from_value(found).map_err(|e| ApiError::new(502, "CLOUD_REFUSED", format!("Meta's answer: {e}")))
}

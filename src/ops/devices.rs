//! The connection of a device, and the state of the server.

use base64::prelude::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::patch::{Alone, Patch};
use super::types::Address;
use super::{Context, DONE, Nothing, Op, Scope, Verb, op};
use crate::core::{ApiError, PasskeyStep};
use crate::engine::Proxy;
use crate::webhook::{self, Webhook, Wish};

#[derive(Debug, Serialize, JsonSchema)]
struct ProxyInfo {
    /// The device's own proxy, without its name and password.
    proxy: Option<String>,
    /// The proxy it goes through: its own, or the one for the whole server.
    in_use: Option<String>,
    /// It goes without any proxy, whatever the shared list holds.
    direct: bool,
    /// Whether the device was connected and now connects again.
    reconnected: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Checked {
    /// The proxy that was tried, without its name and password. Nothing for a direct connection.
    through: Option<String>,
    #[serde(flatten)]
    tried: crate::pool::ProxyTried,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetProxy {
    /// Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through
    /// one of the shared list again. `direct` goes without any proxy, whatever the list holds.
    proxy: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CheckProxy {
    /// Try this address instead of the one in use.
    proxy: Option<String>,
}

/// What `navigator.credentials.get()` gave, with its bytes in base64url.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PasskeyAnswer {
    id: String,
    raw_id: String,
    #[serde(rename = "type")]
    kind: String,
    response: PasskeyProof,
}

impl PasskeyAnswer {
    /// The answer as WhatsApp reads it, and the id of the passkey.
    pub(crate) fn open(&self) -> Result<(Vec<u8>, Vec<u8>), ApiError> {
        let bad = |_| ApiError::new(400, "VALIDATION_ERROR", "rawId: this is not base64url.");
        let credential = BASE64_URL_SAFE_NO_PAD.decode(self.raw_id.trim_end_matches('=')).map_err(bad)?;
        Ok((serde_json::to_vec(self).map_err(anyhow::Error::from)?, credential))
    }
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct PasskeyProof {
    #[serde(rename = "clientDataJSON")]
    client_data: String,
    authenticator_data: String,
    signature: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_handle: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneChannel {
    channel: Address,
}

#[derive(Debug, Serialize, JsonSchema)]
struct ServerInfo {
    version: &'static str,
    /// A newer version, when one is out.
    update: Option<crate::update::Release>,
    /// Whether `server.update` works here. It needs Linux on a 64-bit Intel, AMD or ARM processor or on 32-bit ARM.
    can_update: bool,
    /// The last update that did not come up, after which the version before went on.
    update_failed: Option<crate::renew::Failed>,
    /// When the newest version was looked up, which happens once a day. Nothing when that is turned off, or nobody answered yet.
    update_checked_at: Option<i64>,
    /// The version of WhatsApp Web that this one was made for. It follows newer ones by itself.
    whatsapp_web_version: &'static str,
    os: &'static str,
    /// The kind of processor, such as `x86_64`, `aarch64` or `arm`.
    arch: &'static str,
    /// The address with a certificate of its own, from `WAVEPOST_HTTPS`, once that works.
    https_address: Option<String>,
    /// The largest file it takes, in bytes.
    max_file_bytes: u64,
    /// Whether sound and video can be converted here, which needs ffmpeg. Pictures always can.
    can_convert: bool,
    /// Whether a speech server is set, for `speech.say` and for writing down what people say.
    can_speak: bool,
    /// How many people a number may write to for the first time in a minute, when its own settings do not say it.
    new_chats_per_minute: i64,
    /// The same for a day. Nothing means that it grows with the age of the number: 20 on the first day, 400 after two
    /// weeks, no limit after a month. 0 means no limit.
    new_chats_per_day: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeSettings {
    /// Such as `{"WAVEPOST_KEEP_FILES_DAYS": "90"}`. `null` takes a setting away. docs/settings.md lists all of them.
    settings: std::collections::BTreeMap<String, Option<String>>,
}

/// Only for a key that is not kept to some devices, and never on a playground.
fn whole_server(cx: &Context) -> Result<(), ApiError> {
    if cx.caller.devices.is_empty() && cx.core.settings.guests == 0 {
        return Ok(());
    }
    let text = "This API key is for some devices, so it cannot change the server for all of them.";
    Err(ApiError::new(403, "KEY_FOR_SOME_DEVICES", text))
}

fn proxy_info(cx: &Context, reconnected: bool) -> Result<ProxyInfo, ApiError> {
    let own = cx.core.own_proxy(&cx.device)?;
    let used = cx.core.proxy(&cx.device)?;
    let direct = cx.core.goes_directly(&cx.device)?;
    Ok(ProxyInfo { proxy: own.map(|p| p.shown()), in_use: used.map(|p| p.shown()), direct, reconnected })
}

/// The device's own webhook. An empty one when it has none.
async fn own_webhook(cx: &Context) -> Result<Webhook, ApiError> {
    let id = webhook::own(&cx.device);
    if let Ok(webhook) = cx.core.webhook(&id) {
        return Ok(webhook);
    }
    let created_at = cx.core.device(&cx.device).await?.created_at;
    Ok(Webhook::new(id, Some(cx.device.clone()), Wish::default(), created_at))
}

pub fn ops() -> Vec<Op> {
    use Scope::{Admin, Read, Session};
    use Verb::{Delete, Get, Patch as Change, Post, Put};
    vec![
        op(
            "devices.reconnect",
            Post,
            "/devices/{device}/reconnect",
            Session,
            "Close the connection to WhatsApp and open a new one.",
            |cx, _: Nothing| async move { cx.core.reconnect(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.stop",
            Post,
            "/devices/{device}/stop",
            Session,
            "Close the connection and leave the device stopped, also after a restart. The number stays linked, and messages wait until it is started.",
            |cx, _: Nothing| async move { cx.core.stop_device(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.start",
            Post,
            "/devices/{device}/start",
            Session,
            "Connect a stopped device again.",
            |cx, _: Nothing| async move { cx.core.start_device(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.proxy",
            Get,
            "/devices/{device}/proxy",
            Admin,
            "Read which proxy a device goes through.",
            |cx, _: Nothing| async move { proxy_info(&cx, false) },
        ),
        op(
            "devices.set_proxy",
            Put,
            "/devices/{device}/proxy",
            Admin,
            "Give a device its own proxy, or take it away. A connected device connects again.",
            |cx, i: SetProxy| async move {
                let reconnected = cx.core.set_proxy(&cx.device, i.proxy.as_deref()).await?;
                proxy_info(&cx, reconnected)
            },
        ),
        op(
            "devices.check_proxy",
            Post,
            "/devices/{device}/proxy/check",
            Admin,
            "Check whether WhatsApp can be reached through a proxy, and from which address and country it leaves.",
            |cx, i: CheckProxy| async move {
                let given = i.proxy.filter(|p| !p.trim().is_empty()).map(|p| Proxy::parse(&p)).transpose()?;
                let way = if given.is_some() { given } else { cx.core.proxy(&cx.device)? };
                let tried = cx.core.try_way(way.as_ref()).await;
                Ok::<_, ApiError>(Checked { through: way.map(|p| p.shown()), tried })
            },
        ),
        op(
            "devices.passkey",
            Get,
            "/devices/{device}/passkey",
            Admin,
            "Read whether linking waits for a passkey, with the challenge for the browser.",
            |cx, _: Nothing| async move { Ok::<PasskeyStep, ApiError>(cx.core.line(&cx.device)?.passkey()) },
        ),
        op(
            "devices.answer_passkey",
            Post,
            "/devices/{device}/passkey",
            Admin,
            "Pass on what the browser answered to the passkey challenge.",
            |cx, i: PasskeyAnswer| async move {
                let (answer, credential) = i.open()?;
                cx.core.answer_passkey(&cx.device, answer, credential).await.map(|()| DONE)
            },
        )
        .not_a_tool(),
        op(
            "devices.confirm_passkey",
            Post,
            "/devices/{device}/passkey/confirm",
            Admin,
            "Confirm that the phone shows the same code.",
            |cx, _: Nothing| async move { cx.core.confirm_passkey(&cx.device).await.map(|()| DONE) },
        )
        .not_a_tool(),
        op(
            "devices.webhook",
            Get,
            "/devices/{device}/webhook",
            Admin,
            "Read the device's own webhook.",
            |cx, _: Nothing| async move { own_webhook(&cx).await },
        ),
        op(
            "devices.set_webhook",
            Change,
            "/devices/{device}/webhook",
            Admin,
            "Change the device's own webhook. An empty url turns it off. A new url clears the secret and headers unless you send them too.",
            |cx, i: Patch<Wish, Alone>| async move {
                let id = webhook::own(&cx.device);
                let wish = i.webhook(&cx.core.webhook_wish(&id).unwrap_or_default())?;
                if !wish.url.trim().is_empty() {
                    return cx.core.save_webhook(id, Some(cx.device.clone()), wish).await;
                }
                if cx.core.webhook(&id).is_ok() {
                    cx.core.remove_webhook(&id).await?;
                }
                own_webhook(&cx).await
            },
        ),
        op(
            "devices.health",
            Get,
            "/devices/{device}/health",
            Read,
            "Read how a number is doing, in words: the connection, a restriction, what failed, how many people answer, and what to do about it.",
            |cx, _: Nothing| async move { cx.core.condition(&cx.device).await },
        ),
        op(
            "devices.test",
            Post,
            "/devices/{device}/test",
            Session,
            "Test a number: it sends a message to itself, which deletes itself again. When WhatsApp does not answer, the connection is opened anew.",
            |cx, _: Nothing| async move { cx.core.test_device(&cx.device).await },
        ),
        op(
            "channels.live",
            Post,
            "/devices/{device}/channels/{channel}/live",
            Read,
            "Follow the views and reactions of a channel live, until you stop it.",
            |cx, i: OneChannel| async move { cx.core.follow_live(&cx.device, &i.channel.0).await },
        ),
        op(
            "channels.live_list",
            Get,
            "/devices/{device}/live-channels",
            Read,
            "List the channels that are followed live.",
            |cx, _: Nothing| async move { cx.core.live_channels(&cx.device).await },
        ),
        op(
            "channels.live_stop",
            Delete,
            "/devices/{device}/channels/{channel}/live",
            Read,
            "Stop following a channel live.",
            |cx, i: OneChannel| async move { cx.core.stop_live(&cx.device, &i.channel.0).await.map(|()| DONE) },
        ),
        op(
            "server.info",
            Get,
            "/server",
            Read,
            "Read the version and the limits of this server, and whether a newer version is out.",
            |cx, _: Nothing| async move {
                let can_convert = crate::convert::can_convert().await;
                Ok::<_, ApiError>(ServerInfo {
                    version: crate::update::running(),
                    update: cx.core.update(),
                    can_update: crate::renew::is_possible(&cx.core),
                    update_failed: crate::renew::failed(&cx.core.store.folder),
                    update_checked_at: cx.core.update.lock().as_ref().map(|(at, _)| *at),
                    whatsapp_web_version: crate::engine::linked::WEB,
                    os: std::env::consts::OS,
                    arch: std::env::consts::ARCH,
                    https_address: crate::https::open()
                        .filter(|(_, step)| *step == crate::https::Step::Here)
                        .map(|(address, _)| address),
                    max_file_bytes: crate::media::LARGEST,
                    can_convert,
                    can_speak: cx.core.settings.speech.as_ref().is_some_and(|s| s.speaks()),
                    new_chats_per_minute: cx.core.settings.new_chats_per_minute,
                    new_chats_per_day: cx.core.settings.new_chats_per_day,
                })
            },
        ),
        op(
            "server.health",
            Get,
            "/server/health",
            Admin,
            "Read how the server is doing, in words: the disk, memory, faults, the bucket, the live copy and its version, and what to do about each.",
            |cx, _: Nothing| async move { cx.core.server_health().await },
        ),
        op(
            "server.stats",
            Get,
            "/server/stats",
            Read,
            "Count the messages of all your devices: by day or hour, by kind, by hour of the day, and the busiest chats.",
            |cx, i: crate::stats::Wanted| async move { cx.core.stats(cx.core.devices_of(&cx.caller), i).await },
        ),
        op(
            "devices.stats",
            Get,
            "/devices/{device}/stats",
            Read,
            "Count the messages of one number, or of one chat: by day or hour, by kind, and who writes most.",
            |cx, i: crate::stats::Wanted| async move { cx.core.stats(vec![cx.device], i).await },
        ),
        op(
            "groups.stats",
            Get,
            "/devices/{device}/groups/{group}/stats",
            Read,
            "Count what each member of a group wrote, when each wrote last, and who stays silent.",
            |cx, i: crate::stats::GroupWanted| async move { cx.core.group_stats(&cx.device, i).await },
        ),
        op(
            "server.audit",
            Get,
            "/server/audit",
            Admin,
            "Read who did what in the last 90 days: each request that changed something, its key, its address and how it ended.",
            |cx, i: crate::audit::Asked| async move { cx.core.audit_log(&cx.caller, i).await },
        ),
        op(
            "server.log",
            Get,
            "/server/log",
            Admin,
            "Read the last 300 warnings and errors of this server, newest first. They are kept until it ends.",
            |_, _: Nothing| async move { Ok::<_, ApiError>(crate::log::last()) },
        ),
        op(
            "server.settings",
            Get,
            "/server/settings",
            Admin,
            "Read which settings the server was started with. A secret is only named.",
            |_, _: Nothing| async move { Ok::<_, ApiError>(crate::settings::active()) },
        ),
        op(
            "server.change_settings",
            Change,
            "/server/settings",
            Admin,
            "Change settings of the server. They are checked, kept in `settings.env` in its data folder, and count from its next start on. The answer shows every setting as it will be.",
            |cx, i: ChangeSettings| async move {
                whole_server(&cx)?;
                crate::settings::change(&cx.core.store.folder, i.settings)
            },
        )
        .not_a_tool(),
        op(
            "server.restart",
            Post,
            "/server/restart",
            Admin,
            "End the program in order and start it again at once. Numbers are back within seconds, and nothing that waits is lost.",
            |cx, _: Nothing| async move {
                whole_server(&cx)?;
                cx.core.again.notify_one();
                Ok::<_, ApiError>(DONE)
            },
        )
        .not_a_tool(),
        op(
            "server.update",
            Post,
            "/server/update",
            Admin,
            "Install the newest version and start it. It is fetched from our releases, its signature is checked, and it first opens a copy of your data. If it does not start, the version before goes on. Takes up to a few minutes, and numbers are away for seconds.",
            |cx, _: Nothing| async move {
                whole_server(&cx)?;
                // It goes on when whoever asked does not wait for the end.
                let core = cx.core.clone();
                let work = tokio::spawn(async move {
                    let release = core.renew().await?;
                    core.again.notify_one();
                    Ok::<_, ApiError>(release)
                });
                work.await.map_err(anyhow::Error::from)?
            },
        )
        .not_a_tool(),
        op(
            "server.metrics",
            Get,
            "/server/metrics",
            Admin,
            "Read what the server handled since its start, and the memory and disk it uses.",
            |cx, _: Nothing| async move { cx.core.metrics().await },
        ),
    ]
}

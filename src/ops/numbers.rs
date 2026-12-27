//! Operations on many numbers at once: the shared proxies, tags, and the numbers nobody uses.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::{Context, DONE, Done, Nothing, Op, Scope, Verb, op};
use crate::core::ApiError;
use crate::ops::types::{Address, Media};
use crate::ops::whatsapp::GroupGet;
use crate::own_bucket;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddProxy {
    /// Such as `socks5://user:password@host:1080`.
    address: String,
    /// So many numbers go through it at most, for a provider that allows only some.
    #[serde(default)]
    most: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeProxy {
    /// The id of the proxy, from `proxies.list`.
    proxy: String,
    /// The new address. The numbers of the old one move here.
    address: String,
    /// So many numbers go through it at most. Left out, there is no limit.
    #[serde(default)]
    most: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneProxy {
    /// The id of the proxy, from `proxies.list`.
    proxy: String,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Purge {
    /// Numbers that sent and got nothing for so many days, and that are not connected now.
    unused_days: u32,
    /// Only tell which ones it would delete. Send `false` to delete them.
    #[serde(default = "yes")]
    dry_run: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Purged {
    /// Nothing was deleted. This is only the list.
    dry_run: bool,
    devices: Vec<Unused>,
}

/// A number nobody used for a while.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Unused {
    pub id: String,
    pub jid: Option<String>,
    /// The time of its last message, or when it was added.
    pub last_used_at: i64,
}

/// One tag and the devices that carry it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Tag {
    pub tag: String,
    pub devices: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ExportDevice {
    /// Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this.
    password: String,
    /// Take the files of its messages along.
    #[serde(default = "yes")]
    with_files: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ImportDevice {
    /// The id of the file, from `media.upload`.
    file: String,
    /// The password it was sealed with.
    password: String,
    /// Another id for the device. It keeps its own when left out.
    id: Option<String>,
    /// Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time.
    #[serde(default = "yes")]
    start: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewChatsOf {
    /// How many days to look back, up to 90.
    days: Option<u32>,
}

/// The people a number wrote to first, which is what WhatsApp watches.
#[derive(Debug, Serialize, JsonSchema)]
pub struct NewChats {
    /// In the last 24 hours, without an answer so far.
    pub unanswered_today: i64,
    /// The most that WavePost allows in 24 hours now. Nothing means no limit.
    pub allowed_per_day: Option<i64>,
    pub allowed_per_minute: Option<i64>,
    /// Each day in UTC, the newest first. Days without any are left out.
    pub days: Vec<NewChatDay>,
    /// When WhatsApp held new chats back, or let them through again, the newest first.
    pub incidents: Vec<Incident>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct NewChatDay {
    /// Such as `2026-12-27`.
    pub day: String,
    pub started: i64,
    pub answered: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Incident {
    pub at: i64,
    /// Whether it began. `false` when it was over.
    pub held_back: bool,
    /// When WhatsApp wanted to end it.
    pub ends_at: Option<String>,
    pub reason: Option<String>,
}

async fn purge(cx: &Context, i: Purge) -> Result<Purged, ApiError> {
    if i.unused_days == 0 {
        return Err(ApiError::new(400, "VALIDATION_ERROR", "unused_days: at least 1."));
    }
    let before = crate::core::now() - i64::from(i.unused_days) * 86_400;
    let mut devices = cx.core.unused_since(before).await?;
    devices.retain(|d| cx.caller.may_use(&d.id).is_ok());
    if !i.dry_run {
        for device in &devices {
            cx.core.remove_device(&device.id, false).await?;
        }
    }
    Ok(Purged { dry_run: i.dry_run, devices })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneGroup {
    group: Address,
}

/// A country, with the two letters that `channels.directory` takes.
#[derive(Debug, Serialize, JsonSchema)]
struct Country {
    code: &'static str,
    name: &'static str,
}

/// ISO 3166, from the time zone database, which is in the public domain.
const COUNTRIES: &str = include_str!("countries.txt");

fn countries() -> Vec<Country> {
    COUNTRIES.lines().filter_map(|l| l.split_once('\t')).map(|(code, name)| Country { code, name }).collect()
}

/// One cell of a table. Quoted always, and a text that a spreadsheet would run as a formula gets a sign that stops it.
fn cell(text: &str) -> String {
    let risky = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    format!("\"{}{}\"", if risky { "'" } else { "" }, text.replace('"', "\"\""))
}

/// The members of a group as a table that every spreadsheet opens.
async fn members(cx: &Context, group: Address) -> Result<Media, ApiError> {
    let about = cx.core.act(&cx.device, GroupGet { group }).await?;
    let mut table = String::from("\u{feff}phone,name,role,label,username,id\r\n");
    for p in &about.participants {
        let name = [Some(&p.id), p.phone.as_ref()].into_iter().flatten().find_map(|id| cx.core.name_of(&cx.device, id));
        let phone = p.phone.as_deref().or(p.id.ends_with("@s.whatsapp.net").then_some(&p.id)).unwrap_or_default();
        let phone = phone.split('@').next().unwrap_or_default();
        let row = [
            phone,
            &name.unwrap_or_default(),
            &p.role,
            p.label.as_deref().unwrap_or_default(),
            p.username.as_deref().unwrap_or_default(),
            &p.id,
        ];
        table += &row.map(cell).join(",");
        table += "\r\n";
    }
    let id = cx.core.media.put(table.as_bytes()).await?;
    let name = about.name.filter(|n| !n.trim().is_empty()).unwrap_or(about.id);
    Ok(Media { id: Some(id), name: Some(format!("{name}.csv")), mime: Some("text/csv".into()), ..Media::default() })
}

pub fn ops() -> Vec<Op> {
    use Scope::{Admin, Read, Session};
    use Verb::{Delete, Get, Post, Put};
    vec![
        op(
            "devices.tags",
            Get,
            "/tags",
            Read,
            "List the tags of your devices, and which device has which. `devices.change_settings` sets them.",
            |cx, _: Nothing| async move {
                let mut tags: BTreeMap<String, BTreeSet<String>> = Default::default();
                for device in cx.core.devices().await?.into_iter().filter(|d| cx.caller.may_use(&d.id).is_ok()) {
                    for tag in device.tags {
                        tags.entry(tag).or_default().insert(device.id.clone());
                    }
                }
                let of = |(tag, devices): (String, BTreeSet<String>)| Tag { tag, devices: devices.into_iter().collect() };
                Ok(tags.into_iter().map(of).collect::<Vec<_>>())
            },
        ),
        op(
            "devices.purge",
            Post,
            "/devices/purge",
            Session,
            "Find the numbers nobody used for some days, and delete them with their messages when you say so.",
            |cx, i: Purge| async move { purge(&cx, i).await },
        ),
        op(
            "devices.new_chats",
            Get,
            "/devices/{device}/new-chats",
            Read,
            "See how many new people a number wrote to each day, how many answered, and when WhatsApp held it back.",
            |cx, i: NewChatsOf| async move { cx.core.new_chats(&cx.device, i.days.unwrap_or(30).clamp(1, 90)).await },
        ),
        op(
            "devices.bucket",
            Get,
            "/devices/{device}/bucket",
            Admin,
            "Read the bucket that gets a copy of the files of one device.",
            |cx, _: Nothing| async move { cx.core.own_bucket(&cx.device).await },
        ),
        op(
            "devices.set_bucket",
            Put,
            "/devices/{device}/bucket",
            Admin,
            "Copy every file of one device into a bucket of its own (Amazon S3, MinIO, R2). It is tried before it is kept.",
            |cx, i: own_bucket::BucketWish| async move { cx.core.set_own_bucket(&cx.device, i).await },
        )
        .not_a_tool(),
        op(
            "devices.test_bucket",
            Post,
            "/devices/{device}/bucket/test",
            Admin,
            "Write, read and remove a small file in the bucket of one device.",
            |cx, _: Nothing| async move { cx.core.try_own_bucket(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.remove_bucket",
            Delete,
            "/devices/{device}/bucket",
            Admin,
            "Stop copying files into the bucket of one device. What is there stays there.",
            |cx, _: Nothing| async move { cx.core.remove_own_bucket(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "devices.export",
            Post,
            "/devices/{device}/export",
            Admin,
            "Put one number into one sealed file, with its keys, messages and settings, to go on with it on another server.",
            |cx, i: ExportDevice| async move {
                let part = cx.core.hand_out(&cx.device, &i.password, i.with_files).await?;
                let id = cx.core.media.adopt(part).await?;
                let name = format!("{}.tar.gz.age", cx.device.replace(|c: char| !c.is_ascii_alphanumeric(), "-"));
                super::gateway::described(&cx, Media { id: Some(id), name: Some(name), ..Media::default() }).await
            },
        )
        .file()
        .not_a_tool(),
        op(
            "devices.import",
            Post,
            "/devices/import",
            Admin,
            "Bring in one number from a file of `devices.export`. It goes on without a new QR code.",
            |cx, i: ImportDevice| async move {
                if !cx.caller.devices.is_empty() {
                    let text = "This key is limited to some devices, so it cannot bring in another one.";
                    return Err(ApiError::new(403, "DEVICE_NOT_ALLOWED", text));
                }
                let none = || ApiError::new(404, "MEDIA_NOT_FOUND", "There is no such file. Upload it first.");
                let file = cx.core.media.here(&i.file).await?.ok_or_else(none)?;
                cx.core.take_in(&file, &i.password, i.id, i.start).await
            },
        )
        .status(201)
        .not_a_tool(),
        op(
            "devices.log",
            Get,
            "/devices/{device}/log",
            Admin,
            "Read the last warnings and errors about one device, newest first. `server.log` has those of the whole server.",
            |cx, _: Nothing| async move { Ok::<_, ApiError>(crate::log::about(&cx.device)) },
        ),
        op(
            "proxies.list",
            Get,
            "/proxies",
            Admin,
            "List the proxies your numbers share, and which number goes through which.",
            |cx, _: Nothing| async move { cx.core.proxy_list() },
        ),
        op(
            "proxies.add",
            Post,
            "/proxies",
            Admin,
            "Add a proxy to the shared list. Some numbers move to it, and all others keep theirs.",
            |cx, i: AddProxy| async move { cx.core.keep_proxy(None, &i.address, i.most).await },
        )
        .status(201),
        op(
            "proxies.change",
            Put,
            "/proxies/{proxy}",
            Admin,
            "Give a proxy of the shared list another address.",
            |cx, i: ChangeProxy| async move { cx.core.keep_proxy(Some(&i.proxy), &i.address, i.most).await },
        ),
        op(
            "proxies.remove",
            Delete,
            "/proxies/{proxy}",
            Admin,
            "Take a proxy off the shared list. Its numbers move to the others.",
            |cx, i: OneProxy| async move { cx.core.remove_proxy(&i.proxy).await.map(|()| DONE) as Result<Done, _> },
        ),
        op(
            "groups.members_file",
            Get,
            "/devices/{device}/groups/{group}/members.csv",
            Read,
            "Download the members of a group as a table: phone, name, role, label, username and id.",
            |cx, i: OneGroup| async move {
                let table = members(&cx, i.group).await?;
                super::gateway::described(&cx, table).await
            },
        )
        .file(),
        op(
            "channels.countries",
            Get,
            "/channels/countries",
            Read,
            "List the countries that channels can be searched in.",
            |_, _: Nothing| async move { Ok::<_, ApiError>(countries()) },
        ),
        op(
            "proxies.test",
            Post,
            "/proxies/{proxy}/test",
            Admin,
            "Try a proxy: whether WhatsApp can be reached through it, from which address it leaves, and in which country.",
            |cx, i: OneProxy| async move { cx.core.try_proxy(&i.proxy).await },
        ),
    ]
}

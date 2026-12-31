//! What a device does by itself: its settings, and answers to messages that match a rule.

use jiff::civil::Time;
use jiff::{Timestamp, tz::TimeZone};
use rusqlite::{Connection, OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::codes::CodeTemplate;
use crate::content::{Content, Extras, KINDS};
use crate::core::{ApiError, Core, NewMessage, Settings, now};
use crate::engine::Inbound;
use crate::ops::types::{Address, Key};
use crate::ops::whatsapp::{LabelAdd, MarkRead, React};
use crate::other_way::ImportantTemplate;
use crate::schedule::zone;
use crate::template::{self, Variables};

/// Messages older than this came from the time the gateway was off. Answering them now would surprise people.
pub(crate) const FRESH: i64 = 600;

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|w| (*w).to_owned()).collect()
}

/// How one device behaves. Send only the fields that change.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct DeviceSettings {
    /// Whoever sends exactly one of these words gets no more blasts.
    pub opt_out_words: Vec<String>,
    /// Whoever sends exactly one of these words gets blasts again.
    pub opt_in_words: Vec<String>,
    /// Sent once to a person who opts out.
    pub opt_out_reply: Option<String>,
    /// Send read receipts for every message that arrives.
    pub mark_read: bool,
    /// Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them.
    pub read_on_answer: bool,
    /// Do not store messages of groups, and send no webhooks for them.
    pub ignore_groups: bool,
    pub ignore_channels: bool,
    pub ignore_statuses: bool,
    /// Decline every incoming call.
    pub reject_calls: bool,
    /// Sent to the caller after a declined call.
    pub reject_call_reply: Option<String>,
    /// New chats this device may start per minute. The server's setting counts when left out. 0 means no limit.
    pub new_chats_per_minute: Option<i64>,
    /// New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day,
    /// no limit after a month. 0 means no limit.
    pub new_chats_per_day: Option<i64>,
    /// Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not
    /// answer it, the connection is opened anew. 0 means never.
    pub self_test_hours: u32,
    /// Show this number as online all the time. Its phone stays silent for new messages then.
    pub show_online: bool,
    /// Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet.
    /// 0 tells every cut at once.
    pub tell_offline_after: u32,
    /// The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked.
    pub name_on_phone: Option<String>,
    /// The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always
    /// the one of Windows.
    pub icon_on_phone: Icon,
    /// Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again,
    /// so the chats of two numbers never mix.
    pub allow_other_number: bool,
    /// The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a
    /// message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`.
    pub send_hours: Option<Hours>,
    /// This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs
    /// and sets off no rule. Receipts still come, and the words that end the blasts still work.
    pub only_send: bool,
    /// Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until
    /// somebody opens it, and WhatsApp removes old files.
    pub fetch_files_mb: u32,
    /// How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left
    /// out WhatsApp chooses. It counts the next time the number is linked.
    pub history_days: Option<u32>,
    /// How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left
    /// out, WhatsApp chooses. It counts the next time the number is linked.
    pub history_mb: Option<u32>,
    /// Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted.
    pub keep_deleted: bool,
    /// Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`.
    pub refused_files: Vec<String>,
    /// Your own tags, to find and group your devices by, such as `north` or `test`.
    pub tags: Vec<String>,
    /// Show a preview of the first link in every text this number sends, also when the request does not ask for one.
    pub link_previews: bool,
    /// How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the
    /// first cut. Without a number it never gives up.
    pub reconnect_tries: Option<u32>,
    /// Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the
    /// settings of the server decide.
    pub keep_per_chat: Option<u32>,
    /// The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged
    /// out: one on the official API, or one that hands its messages to your program, for SMS for example.
    pub important_via: Option<String>,
    /// For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one
    /// for people who did not write to that number in the last 24 hours.
    pub important_template: Option<ImportantTemplate>,
    /// For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other
    /// message. It is of the category `AUTHENTICATION`, with a button that copies the code.
    pub code_template: Option<CodeTemplate>,
    /// Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them.
    pub fields: Map<String, Value>,
}

impl DeviceSettings {
    /// Whether a file is one of those nobody here may open. The ending counts too, because the writer chooses the type.
    pub fn refuses(&self, name: Option<&str>, mime: Option<&str>) -> bool {
        let (name, mime) = (name.unwrap_or_default().to_lowercase(), mime.unwrap_or_default().to_lowercase());
        let kind = mime.split(';').next().unwrap_or_default().trim();
        let ending = name.trim_end_matches(['.', ' ']).rsplit_once('.').map_or("", |(_, ending)| ending);
        self.refused_files.iter().any(|f| if f.contains('/') { f == kind } else { f == ending })
    }
}

/// What a phone shows beside a linked device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    #[default]
    Chrome,
    Firefox,
    Safari,
    Edge,
    Opera,
    /// WhatsApp's program for Mac.
    Mac,
    /// WhatsApp's program for Windows.
    Windows,
}

impl Default for DeviceSettings {
    fn default() -> Self {
        Self {
            opt_out_words: words(&["stop", "unsubscribe"]),
            opt_in_words: words(&["start"]),
            opt_out_reply: None,
            mark_read: false,
            read_on_answer: false,
            ignore_groups: false,
            ignore_channels: false,
            ignore_statuses: false,
            reject_calls: false,
            reject_call_reply: None,
            new_chats_per_minute: None,
            new_chats_per_day: None,
            self_test_hours: 0,
            show_online: false,
            tell_offline_after: 0,
            name_on_phone: None,
            icon_on_phone: Icon::default(),
            allow_other_number: false,
            send_hours: None,
            only_send: false,
            fetch_files_mb: 0,
            history_days: None,
            history_mb: None,
            keep_deleted: false,
            refused_files: Vec::new(),
            tags: Vec::new(),
            link_previews: false,
            reconnect_tries: None,
            keep_per_chat: None,
            important_via: None,
            important_template: None,
            code_template: None,
            fields: Map::new(),
        }
    }
}

/// WhatsApp publishes no numbers. These are careful, and `new_chats_per_day` changes them.
pub fn daily_limit(chosen: Option<i64>, linked_at: Option<i64>, at: i64) -> Option<i64> {
    if let Some(chosen) = chosen {
        return (chosen > 0).then_some(chosen);
    }
    match (at - linked_at.unwrap_or(at)) / 86_400 {
        ..1 => Some(20),
        1..3 => Some(40),
        3..7 => Some(80),
        7..14 => Some(160),
        14..30 => Some(400),
        _ => None,
    }
}

/// How many new chats a device may start in a minute and in a day, as it was chosen. On the official API Meta counts them,
/// and only templates it approved reach people first. A relay is no WhatsApp at all. So there only a limit of the device itself
/// holds.
pub(crate) fn chosen_limits(
    c: &Connection,
    device: &str,
    own: &DeviceSettings,
    all: &Settings,
) -> rusqlite::Result<(Option<i64>, Option<i64>)> {
    let (minute, day) = if crate::relay::has_own_way(c, device)? {
        (own.new_chats_per_minute.unwrap_or(0), Some(own.new_chats_per_day.unwrap_or(0)))
    } else {
        let day = own.new_chats_per_day.or(all.new_chats_per_day);
        (own.new_chats_per_minute.unwrap_or(all.new_chats_per_minute), day)
    };
    Ok((Some(minute).filter(|n| *n > 0), day))
}

pub(crate) fn settings(c: &Connection, device: &str) -> rusqlite::Result<DeviceSettings> {
    let text: Option<String> =
        c.prepare_cached("SELECT settings FROM devices WHERE id = ?1")?.query_row([device], |r| r.get(0)).optional()?;
    let Some(text) = text else { return Ok(DeviceSettings::default()) };
    // A newer release may know more fields. Keep the limits we understand, and report damaged values.
    serde_json::from_str(&text)
        .or_else(|_| {
            let mut saved: Map<String, Value> = serde_json::from_str(&text)?;
            let known = serde_json::to_value(DeviceSettings::default())?;
            saved.retain(|k, _| known.get(k).is_some());
            serde_json::from_value(Value::Object(saved))
        })
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, e.into()))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Match {
    /// One of the words stands in the message.
    #[default]
    Contains,
    /// The message is one of the words and nothing else.
    Exact,
    StartsWith,
    /// The words are regular expressions.
    Pattern,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Where {
    #[default]
    Direct,
    Groups,
    Everywhere,
}

/// Opening hours on the clock of a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hours {
    /// Such as `Europe/London`.
    pub timezone: String,
    /// 0 or 7 is Sunday, 6 is Saturday. Every day when left out.
    #[serde(default)]
    pub days: Vec<i8>,
    /// Such as `09:00`.
    pub from: String,
    /// Such as `17:00`. Earlier than `from` means the next morning.
    pub until: String,
    /// Turns it around: every time but these hours. For an away message.
    #[serde(default)]
    pub outside: bool,
}

/// When a message arrives that fits, do this. Rules are tried in the order they were made.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Wish {
    pub name: String,
    pub paused: bool,
    /// Upper and lower case count as the same. Empty means every message.
    pub words: Vec<String>,
    #[serde(rename = "match")]
    pub how: Match,
    pub chats: Where,
    /// Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
    pub kinds: Vec<String>,
    /// Only messages from these people.
    pub from: Vec<Address>,
    /// Only the first message a person ever sends, for a welcome.
    pub first_only: bool,
    pub hours: Option<Hours>,
    /// `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
    pub reply: Option<Content>,
    /// Quote the message in the reply.
    pub quote: bool,
    pub react: Option<String>,
    pub mark_read: bool,
    pub forward_to: Option<Address>,
    /// Put this label on the chat.
    pub label: Option<String>,
    /// Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
    pub follow_up: Option<String>,
    /// Show "typing" for this long before the reply. At most 30.
    pub typing_seconds: u64,
    /// The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
    pub cooldown_seconds: Option<i64>,
    /// So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet
    /// there, because another robot is probably answering it. 20 when left out, 0 means no limit.
    pub most_answers_per_hour: Option<i64>,
    /// Try the rules after this one too.
    pub go_on: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Rule {
    pub id: String,
    #[serde(flatten)]
    pub wish: Wish,
    pub hits: i64,
    pub last_at: Option<i64>,
    pub created_at: i64,
}

fn bad(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn clock(text: &str) -> Result<Time, ApiError> {
    text.parse().map_err(|_| bad(format!("hours: \"{text}\" is not a time. Write it like 09:00.")))
}

impl Hours {
    pub fn open(&self, zone: TimeZone, at: i64) -> Result<bool, ApiError> {
        let (from, until) = (clock(&self.from)?, clock(&self.until)?);
        let local = Timestamp::from_second(at).map_err(anyhow::Error::from)?.to_zoned_datetime(zone);
        let time = local.time();
        let overnight = until <= from;
        let early = overnight && time < until;
        let day = local.weekday().to_sunday_zero_offset();
        // Two in the morning still belongs to the evening before.
        let day = if early { (day + 6) % 7 } else { day };
        let within = if overnight { time >= from || early } else { time >= from && time < until };
        Ok(within && (self.days.is_empty() || self.days.iter().any(|d| d % 7 == day)))
    }

    pub fn check(&self) -> Result<(), ApiError> {
        if self.days.iter().any(|d| !(0..=7).contains(d)) {
            return Err(bad("hours.days: use 0 to 7. Both 0 and 7 are Sunday."));
        }
        self.allow(now()).map(drop)
    }

    /// Whether this is a time to do it, with `outside` taken into account.
    pub fn allow(&self, at: i64) -> Result<bool, ApiError> {
        Ok(self.open(zone(Some(&self.timezone))?, at)? != self.outside)
    }

    /// The next moment that is a time to do it.
    pub fn next(&self, at: i64) -> Result<Option<i64>, ApiError> {
        let zone = zone(Some(&self.timezone))?;
        let today = Timestamp::from_second(at).map_err(anyhow::Error::from)?.to_zoned_datetime(zone.clone()).date();
        // It can only begin where the hours begin or end, or where a day begins.
        let turns = [Time::midnight(), clock(&self.from)?, clock(&self.until)?];
        let mut all = Vec::new();
        for days in 0..=8 {
            let day = today.checked_add(jiff::Span::new().days(days)).map_err(anyhow::Error::from)?;
            for turn in turns {
                let moment = day.to_datetime(turn).to_zoned_datetime(zone.clone()).map_err(anyhow::Error::from)?;
                all.push(moment.timestamp().as_second());
            }
        }
        all.sort_unstable();
        for moment in all.into_iter().filter(|moment| *moment > at) {
            if self.allow(moment)? {
                return Ok(Some(moment));
            }
        }
        Ok(None)
    }
}

impl DeviceSettings {
    /// When the sending hours begin, if this is not the time for them.
    pub fn opens(&self, at: i64) -> Option<i64> {
        let hours = self.send_hours.as_ref()?;
        if hours.allow(at).unwrap_or(true) {
            return None;
        }
        // Hours that never come are looked at again tomorrow, when somebody may have changed them.
        Some(hours.next(at).ok().flatten().unwrap_or(at + 86_400))
    }
}

impl Wish {
    fn check(&self) -> Result<(), ApiError> {
        let acts = self.reply.is_some()
            || self.react.is_some()
            || self.mark_read
            || self.forward_to.is_some()
            || self.label.is_some()
            || self.follow_up.is_some();
        if !acts {
            return Err(bad("Say what to do: reply, react, mark_read, forward_to, label or follow_up."));
        }
        if self.how == Match::Pattern {
            for word in &self.words {
                regex::Regex::new(word).map_err(|e| bad(format!("words: {e}")))?;
            }
        }
        if let Some(kind) = self.kinds.iter().find(|k| !KINDS.contains(&k.as_str())) {
            return Err(bad(format!("kinds: \"{kind}\" is none of {}.", KINDS.join(", "))));
        }
        self.hours.as_ref().map_or(Ok(()), Hours::check)?;
        if self.typing_seconds > 30 {
            return Err(bad("typing_seconds: at most 30."));
        }
        if self.most_answers_per_hour.is_some_and(|most| !(0..=3600).contains(&most)) {
            return Err(bad("most_answers_per_hour: 0 to 3600."));
        }
        self.reply.as_ref().map_or(Ok(()), Content::check)
    }

    /// Why this message does not set the rule off. Nothing when it does.
    fn passes_by(&self, m: &Inbound, at: i64) -> Option<&'static str> {
        let group = m.chat.ends_with("@g.us");
        if self.paused {
            return Some("It is off.");
        }
        match self.chats {
            Where::Direct if group => return Some("It listens only in chats with one person."),
            Where::Groups if !group => return Some("It listens only in groups."),
            _ => {}
        }
        if !(self.kinds.is_empty() || self.kinds.iter().any(|k| k == m.content.kind())) {
            return Some("It waits for another kind of message.");
        }
        if !(self.from.is_empty() || self.from.iter().any(|f| f.0 == m.sender)) {
            return Some("It listens only to the people chosen for it.");
        }
        if self.hours.as_ref().is_some_and(|hours| !hours.allow(at).unwrap_or(false)) {
            return Some("It does not answer at this hour.");
        }
        let hears = self.words.is_empty() || hears(&self.words, self.how, m.content.text().unwrap_or_default());
        (!hears).then_some("Its words do not fit this text.")
    }
}

/// A message to try the rules with.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Trial {
    /// What somebody would write.
    pub text: String,
    /// As if it was written in a group.
    #[serde(default)]
    pub group: bool,
}

/// What one rule does with the message of a trial.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Tried {
    pub id: String,
    pub name: String,
    pub fits: bool,
    /// Why it stays quiet.
    pub why: Option<&'static str>,
    /// What would go out.
    pub reply: Option<Content>,
}

/// Whether one of the words is in the text, in the way that was asked for.
pub(crate) fn hears(words: &[String], how: Match, text: &str) -> bool {
    let low = text.trim().to_lowercase();
    words.iter().any(|word| match how {
        Match::Contains => low.contains(&word.to_lowercase()),
        Match::Exact => low == word.trim().to_lowercase(),
        Match::StartsWith => low.starts_with(&word.to_lowercase()),
        Match::Pattern => {
            let built = regex::RegexBuilder::new(word).case_insensitive(true).build();
            built.is_ok_and(|p| p.is_match(text))
        }
    })
}

fn rule(r: &Row) -> rusqlite::Result<Rule> {
    let wish = serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or(Wish { paused: true, ..Wish::default() });
    Ok(Rule { id: r.get(0)?, wish, hits: r.get(2)?, last_at: r.get(3)?, created_at: r.get(4)? })
}

/// Opting out and in by a word. Returns the event to tell, if something changed.
pub(crate) fn heard(
    c: &Connection,
    device: &str,
    m: &Inbound,
    s: &DeviceSettings,
) -> rusqlite::Result<Option<&'static str>> {
    if m.from_me || !(m.chat.ends_with("@s.whatsapp.net") || m.chat.ends_with("@lid")) {
        return Ok(None);
    }
    let text = m.content.text().unwrap_or_default().trim().to_lowercase();
    let is = |words: &[String]| !text.is_empty() && words.iter().any(|w| w.trim().to_lowercase() == text);
    if is(&s.opt_out_words) {
        return Ok(crate::blast::opt_out(c, device, &m.chat, "message", true, m.at)?.then_some("contact.opted_out"));
    }
    if is(&s.opt_in_words) {
        return Ok(crate::blast::opt_out(c, device, &m.chat, "message", false, m.at)?.then_some("contact.opted_in"));
    }
    Ok(None)
}

/// What the places in an answer are filled with.
fn places(m: &Inbound) -> Variables {
    let phone = m.sender.split('@').next().unwrap_or_default().to_owned();
    Variables::from([
        ("name".into(), if m.name.is_empty() { phone.clone() } else { m.name.clone() }),
        ("phone".into(), phone),
        ("text".into(), m.content.text().unwrap_or_default().to_owned()),
    ])
}

impl Core {
    pub fn device_settings(&self, device: &str) -> Result<DeviceSettings, ApiError> {
        self.line(device)?;
        Ok(self.store.read_now(|c| settings(c, device))?)
    }

    pub async fn set_device_settings(&self, device: &str, new: DeviceSettings) -> Result<DeviceSettings, ApiError> {
        self.edit_device_settings(device, move |_| Ok(new)).await
    }

    /// Apply a patch to the latest settings even if two clients started with the same view.
    pub(crate) async fn edit_device_settings(
        &self,
        device: &str,
        edit: impl FnOnce(&DeviceSettings) -> Result<DeviceSettings, ApiError> + Send + 'static,
    ) -> Result<DeviceSettings, ApiError> {
        self.change_device(device, move |core, id, line| async move {
            let old = core.device_settings(&id)?;
            let new = edit(&old)?;
            core.save_device_settings(&id, &line, old, new).await
        })
        .await
    }

    async fn save_device_settings(
        &self,
        device: &str,
        line: &std::sync::Arc<crate::core::Line>,
        old: DeviceSettings,
        mut new: DeviceSettings,
    ) -> Result<DeviceSettings, ApiError> {
        if new.name_on_phone.as_ref().is_some_and(|n| n.trim().is_empty() || n.chars().count() > 40) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "name_on_phone: 1 to 40 characters."));
        }
        for (name, most) in
            [("new_chats_per_minute", new.new_chats_per_minute), ("new_chats_per_day", new.new_chats_per_day)]
        {
            if most.is_some_and(|n| n < 0) {
                return Err(ApiError::new(400, "VALIDATION_ERROR", format!("{name}: 0 or more. 0 means no limit.")));
            }
        }
        if new.history_days.is_some_and(|days| days > 1095) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "history_days: 0 to 1095."));
        }
        if new.history_mb.is_some_and(|size| !(1..=102_400).contains(&size)) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "history_mb: 1 to 102400."));
        }
        // WhatsApp takes no larger file.
        if new.fetch_files_mb > 2048 {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "fetch_files_mb: 0 to 2048."));
        }
        new.send_hours.as_ref().map_or(Ok(()), Hours::check)?;
        crate::person::check_fields(&new.fields)?;
        new.refused_files.iter_mut().for_each(|f| *f = f.trim().trim_start_matches('.').to_lowercase());
        new.refused_files.retain(|f| !f.is_empty());
        if new.refused_files.len() > 100 || new.refused_files.iter().any(|f| f.len() > 100) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "refused_files: at most 100 endings or types."));
        }
        new.tags.iter_mut().for_each(|t| *t = t.trim().to_owned());
        new.tags.retain(|t| !t.is_empty());
        new.tags.sort();
        new.tags.dedup();
        if new.tags.len() > 20 || new.tags.iter().any(|t| t.chars().count() > 50) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "tags: at most 20, each of at most 50 characters."));
        }
        if new.keep_per_chat == Some(0) {
            return Err(ApiError::new(
                400,
                "VALIDATION_ERROR",
                "keep_per_chat: at least 1. Nothing takes the limit away.",
            ));
        }
        if old.important_via != new.important_via || old.important_template != new.important_template {
            self.check_other_way(device, &mut new).await?;
        }
        if old.code_template != new.code_template {
            self.check_code_template(device, &mut new)?;
        }
        let shown = |s: &DeviceSettings| (s.name_on_phone.clone(), s.icon_on_phone, s.history_days, s.history_mb);
        let renamed = shown(&old) != shown(&new);
        let hours = old.send_hours != new.send_hours;
        self.keep_settings(device, &new, hours).await?;
        if hours {
            self.clock.notify_one();
        }
        line.wake.notify_one();
        if old.show_online != new.show_online && self.is_online(device) {
            self.appear(device, new.show_online).await?;
        }
        // A code that waits for its scan carries what was set before.
        if renamed && line.qr.lock().is_some() {
            self.reopen(device, line, "settings").await?;
        }
        Ok(new)
    }

    pub(crate) async fn keep_settings(&self, device: &str, new: &DeviceSettings, hours: bool) -> anyhow::Result<()> {
        let (row, mut values) = (device.to_owned(), serde_json::to_value(new)?);
        self.store
            .write(move |c| {
                // A rollback must leave the extra fields for the next upgrade.
                let before: String = c.query_row("SELECT settings FROM devices WHERE id = ?1", [&row], |r| r.get(0))?;
                let saved: Map<String, Value> = serde_json::from_str(&before)
                    .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, e.into()))?;
                for (key, value) in saved {
                    if values.get(&key).is_none() {
                        values[key] = value;
                    }
                }
                let text = values.to_string();
                c.execute("UPDATE devices SET settings = ?2 WHERE id = ?1", [&row, &text])?;
                if hours {
                    crate::outbox::open_hours(c, &row, None)?;
                }
                Ok(())
            })
            .await
    }

    pub fn rules(&self, device: &str) -> Result<Vec<Rule>, ApiError> {
        let sql =
            "SELECT id, config, hits, last_at, created_at FROM rules WHERE device_id = ?1 ORDER BY created_at, rowid";
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_map([device], rule)?.collect())?)
    }

    pub fn rule(&self, device: &str, id: &str) -> Result<Rule, ApiError> {
        let found = self.rules(device)?.into_iter().find(|r| r.id == id);
        found.ok_or_else(|| ApiError::new(404, "RULE_NOT_FOUND", format!("There is no rule \"{id}\".")))
    }

    pub async fn save_rule(&self, device: &str, id: Option<String>, mut wish: Wish) -> Result<Rule, ApiError> {
        self.line(device)?;
        if let Some(id) = &id {
            self.rule(device, id)?;
        }
        wish.check()?;
        if let Some(reply) = &mut wish.reply {
            self.keep_files(reply).await?;
        }
        let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let text = serde_json::to_string(&wish).map_err(anyhow::Error::from)?;
        let (row, owner) = (id.clone(), device.to_owned());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO rules (id, device_id, config, created_at) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT DO UPDATE SET config = ?3",
                    params![row, owner, text, now()],
                )
            })
            .await?;
        self.rule(device, &id)
    }

    pub async fn remove_rule(&self, device: &str, id: &str) -> Result<(), ApiError> {
        self.rule(device, id)?;
        let id = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM rules WHERE id = ?1", [id])).await?;
        Ok(())
    }

    /// Runs after a message is on disk. A problem here never stops messages from arriving.
    /// What the rules would do if somebody new wrote this now, in the order they are tried. Nothing is sent or counted.
    pub fn try_rules(&self, device: &str, trial: Trial) -> Result<Vec<Tried>, ApiError> {
        let at = now();
        let chat = if trial.group { "120363000000000000@g.us" } else { "447700900123@s.whatsapp.net" };
        let m = Inbound {
            id: "trial".into(),
            chat: chat.into(),
            sender: "447700900123@s.whatsapp.net".into(),
            from_me: false,
            name: "Ana".into(),
            content: Content::Text { text: trial.text, link_preview: false },
            change: None,
            reply_to: None,
            mentions: Vec::new(),
            sender_lid: None,
            username: None,
            origin: None,
            raw: None,
            at,
        };
        let mut answered = false;
        let each = self.rules(device)?.into_iter().map(|rule| {
            let why = if answered { Some("One before it answers already.") } else { rule.wish.passes_by(&m, at) };
            let fits = why.is_none();
            answered |= fits && !rule.wish.go_on;
            let reply =
                rule.wish.reply.as_ref().filter(|_| fits).map(|r| template::fill(r, &places(&m))).transpose()?;
            Ok(Tried { id: rule.id, name: rule.wish.name, fits, why, reply })
        });
        each.collect()
    }

    pub(crate) async fn react_to(&self, device: &str, m: Inbound) {
        let answered = self.follow_rules(device, &m).await.unwrap_or_else(|e| {
            tracing::warn!(device, message = m.id, error = e.message, "a rule could not finish");
            false
        });
        // One message gets one answer.
        if !answered && let Err(e) = self.bots_hear(device, &m).await {
            tracing::warn!(device, message = m.id, error = e.message, "no bot got this message");
        }
    }

    /// True when a rule answered and nothing after it may.
    async fn follow_rules(&self, device: &str, m: &Inbound) -> Result<bool, ApiError> {
        let person = m.chat.ends_with("@s.whatsapp.net") || m.chat.ends_with("@lid");
        if m.from_me || m.at < now() - FRESH || !(person || m.chat.ends_with("@g.us")) {
            return Ok(false);
        }
        let settings = self.device_settings(device)?;
        if settings.mark_read {
            self.seen(device, m).await?;
        }
        for rule in self.rules(device)?.into_iter().filter(|r| r.wish.passes_by(m, now()).is_none()) {
            if rule.wish.first_only {
                let sql = "SELECT count(*) FROM (SELECT 1 FROM messages WHERE device_id = ?1 AND chat = ?2 LIMIT 2)";
                let known: i64 = self.store.read_now(|c| c.query_row(sql, [device, &m.chat], |r| r.get(0)))?;
                if known > 1 {
                    continue;
                }
            }
            if self.runs_in_circles(device, &rule, &m.chat)? || !self.may_fire(&rule, &m.chat).await? {
                continue;
            }
            self.follow(device, m, &rule).await?;
            if !rule.wish.go_on {
                return Ok(rule.wish.reply.is_some());
            }
        }
        Ok(false)
    }

    /// Two robots that answer each other would never stop by themselves, and WhatsApp restricts numbers for less.
    fn runs_in_circles(&self, device: &str, rule: &Rule, chat: &str) -> Result<bool, ApiError> {
        let most = rule.wish.most_answers_per_hour.unwrap_or(20);
        if most == 0 || rule.wish.reply.is_none() {
            return Ok(false);
        }
        // In a circle every second message is an answer, so the newest few of the chat say enough.
        let sql = "SELECT count(*) FILTER (WHERE created_at > ?3 - 3600), count(*) FROM (
                SELECT created_at, idempotency_key AS key FROM messages WHERE device_id = ?1 AND chat = ?2 ORDER BY seq DESC LIMIT ?4
            ) WHERE created_at > ?3 - 86400 AND key LIKE 'rule:%'";
        let answers = |c: &Connection| {
            c.query_row(sql, params![device, chat, now(), most * 6 + 60], |r| Ok((r.get(0)?, r.get(1)?)))
        };
        let (hour, day): (i64, i64) = self.store.read_now(answers)?;
        let quiet = hour >= most || day >= most * 3;
        if quiet {
            tracing::warn!(
                device,
                rule = rule.id,
                "a chat got too many automatic answers, so this rule is quiet there for now"
            );
        }
        Ok(quiet)
    }

    async fn may_fire(&self, rule: &Rule, chat: &str) -> Result<bool, ApiError> {
        let (id, chat, pause) = (rule.id.clone(), chat.to_owned(), rule.wish.cooldown_seconds.unwrap_or(60).max(0));
        let fired = self.store.write(move |c| {
            let at = now();
            let fired = c.execute(
                "INSERT INTO rule_uses (rule_id, chat, at) VALUES (?1, ?2, ?3)
                 ON CONFLICT DO UPDATE SET at = ?3 WHERE at <= ?3 - ?4",
                params![id, chat, at, pause],
            )?;
            if fired > 0 {
                c.execute("UPDATE rules SET hits = hits + 1, last_at = ?2 WHERE id = ?1", params![id, at])?;
            }
            Ok(fired > 0)
        });
        Ok(fired.await?)
    }

    async fn seen(&self, device: &str, m: &Inbound) -> Result<(), ApiError> {
        let sender = m.chat.ends_with("@g.us").then(|| m.sender.clone());
        self.act(device, MarkRead { chat: m.chat.clone(), sender, ids: vec![m.id.clone()], played: false }).await?;
        Ok(())
    }

    async fn follow(&self, device: &str, m: &Inbound, rule: &Rule) -> Result<(), ApiError> {
        let wish = &rule.wish;
        if wish.mark_read {
            self.seen(device, m).await?;
        }
        if let Some(emoji) = &wish.react {
            let key = Key { chat: m.chat.clone(), id: m.id.clone(), sender: Some(m.sender.clone()), from_me: false };
            let server_id = m.origin.as_ref().and_then(|o| o.server_id);
            self.act(device, React { key, emoji: emoji.clone(), server_id }).await?;
        }
        if let Some(id) = wish.follow_up.as_ref().filter(|_| !m.chat.ends_with("@g.us")) {
            let person = crate::blast::Person { to: m.chat.clone(), variables: places(m) };
            self.start_follow_up(device, id, vec![person], None).await?;
        }
        if let Some(label) = &wish.label {
            self.act(device, LabelAdd { label: label.clone(), chat: Address(m.chat.clone()) }).await?;
        }
        let new = |to: &str, content, what: &str| NewMessage {
            id: None,
            device: device.into(),
            chat: to.into(),
            content,
            // Whoever set the rule wants to hear of it now, at night too.
            extras: Extras { any_hour: true, ..Extras::default() },
            reply_to: None,
            idempotency_key: Some(format!("{what}:{}:{}", rule.id, m.id)),
            send_at: None,
            metadata: Some(serde_json::json!({ "rule": rule.id })),
        };
        if let Some(to) = &wish.forward_to {
            let mut content = m.content.clone();
            if content.file().is_some() {
                let media = self.message_file(device, &m.id).await?;
                if let Some(file) = content.files().into_iter().next() {
                    *file = media;
                }
            }
            let mut forward = new(&to.0, content, "forward");
            forward.extras.forwarded = true;
            self.send(forward).await?;
        }
        if let Some(reply) = &wish.reply {
            let mut answer = new(&m.chat, template::fill(reply, &places(m))?, "rule");
            answer.extras.typing_seconds = u32::try_from(wish.typing_seconds).ok().filter(|s| *s > 0);
            answer.reply_to = wish.quote.then(|| m.id.clone());
            self.send(answer).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_hours_may_pass_midnight() {
        let hours = |from: &str, until: &str, days: &[i8]| Hours {
            timezone: "UTC".into(),
            days: days.into(),
            from: from.into(),
            until: until.into(),
            outside: false,
        };
        // 1 January 2026 was a Thursday.
        let at = |text: &str| crate::schedule::moment(text, None).unwrap();
        let open = |h: &Hours, text: &str| h.open(TimeZone::UTC, at(text)).unwrap();
        let day = hours("09:00", "17:00", &[4]);
        assert!(open(&day, "2026-01-01T09:00") && !open(&day, "2026-01-01T17:00") && !open(&day, "2026-01-02T10:00"));
        // 4 January 2026 was a Sunday, which has two numbers.
        for sunday in [0, 7] {
            let sunday = hours("09:00", "17:00", &[sunday]);
            assert!(open(&sunday, "2026-01-04T10:00") && !open(&sunday, "2026-01-05T10:00"));
        }
        let night = hours("22:00", "02:00", &[4]);
        assert!(open(&night, "2026-01-01T23:00") && open(&night, "2026-01-02T01:00"));
        assert!(!open(&night, "2026-01-01T01:00") && !open(&night, "2026-01-02T23:00"));
    }

    #[test]
    fn a_closed_number_knows_when_it_opens() {
        let at = |text: &str| crate::schedule::moment(text, None).unwrap();
        let own = |from: &str, until: &str, days: &[i8], outside: bool| DeviceSettings {
            send_hours: Some(Hours {
                timezone: "Asia/Jakarta".into(),
                days: days.into(),
                from: from.into(),
                until: until.into(),
                outside,
            }),
            ..DeviceSettings::default()
        };
        // Monday to Friday, eight to eight. 2 January 2026 was a Friday, and Jakarta is seven hours ahead.
        let work = own("08:00", "20:00", &[1, 2, 3, 4, 5], false);
        assert_eq!(work.opens(at("2026-01-02T03:00Z")), None, "ten in the morning");
        assert_eq!(work.opens(at("2026-01-02T00:30Z")), Some(at("2026-01-02T01:00Z")), "half past seven");
        assert_eq!(work.opens(at("2026-01-02T14:00Z")), Some(at("2026-01-05T01:00Z")), "over the weekend");
        // The other way round: never at night, from ten to six.
        let night = own("22:00", "06:00", &[], true);
        assert_eq!(night.opens(at("2026-01-02T16:00Z")), Some(at("2026-01-02T23:00Z")));
        assert_eq!(night.opens(at("2026-01-02T23:00Z")), None);
        // Hours that never come do not lose the message.
        let never = own("00:00", "00:00", &[], true);
        assert_eq!(never.opens(at("2026-01-02T00:00Z")), Some(at("2026-01-03T00:00Z")));
        assert_eq!(DeviceSettings::default().opens(0), None);
    }

    #[test]
    fn the_daily_limit_grows_with_age_until_it_ends() {
        let day = 86_400;
        assert_eq!(daily_limit(None, Some(0), 100), Some(20));
        assert_eq!(daily_limit(None, Some(0), 5 * day), Some(80));
        assert_eq!(daily_limit(None, Some(0), 40 * day), None);
        assert_eq!((daily_limit(Some(0), Some(0), 1), daily_limit(Some(9), None, 1)), (None, Some(9)));
    }
}

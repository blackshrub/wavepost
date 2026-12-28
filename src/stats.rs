//! How much was written: over time, by kind, by hour of the day, and in which chats.

use std::collections::{BTreeMap, HashMap};

use jiff::tz::TimeZone;
use jiff::{Span, Timestamp, ZonedDateTime};
use rusqlite::{Connection, params, params_from_iter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::core::{ApiError, Core, now};
use crate::ops::types::Address;

/// Every time zone is a whole number of quarters of an hour away from the others.
const QUARTER: i64 = 900;
/// Chats and people named in an answer, those with the most messages first.
const SHOWN: usize = 20;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Each {
    #[default]
    Day,
    Hour,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Wanted {
    /// This many days, today included: 1 to 366, 30 when left out.
    pub days: Option<u16>,
    /// One number per day, or per hour for at most 31 days.
    pub each: Each,
    /// Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
    pub time_zone: Option<String>,
    /// Only this chat. For a group the answer also says who wrote most.
    pub chat: Option<Address>,
}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Stats {
    /// Unix seconds.
    pub since: i64,
    pub sent: i64,
    pub received: i64,
    /// Of those that were to be sent.
    pub failed: i64,
    /// Chats with at least one message in this time.
    pub chats: i64,
    /// How many of each kind, such as `text` or `image`.
    pub kinds: BTreeMap<String, i64>,
    /// Every day or hour of the time, the oldest first, also those without a message.
    pub times: Vec<Period>,
    /// All messages by hour of the day, 24 numbers that begin at midnight.
    pub hours: Vec<i64>,
    /// The chats with the most messages.
    pub busiest: Vec<Busy>,
    /// For one group: who wrote most.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub writers: Vec<Busy>,
}

#[derive(Debug, Default, Clone, Serialize, JsonSchema)]
pub struct Period {
    /// When it began, in Unix seconds.
    pub at: i64,
    pub sent: i64,
    pub received: i64,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Busy {
    pub device: String,
    /// A chat, or a person.
    pub id: String,
    pub name: Option<String>,
    pub messages: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GroupWanted {
    /// The address of the group.
    pub group: Address,
    /// How many days back, today included, up to 366.
    #[serde(default = "thirty")]
    pub days: u16,
}

const fn thirty() -> u16 {
    30
}

/// Who writes in a group, and who never does.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GroupStats {
    pub id: String,
    pub name: Option<String>,
    pub since: i64,
    /// Everybody in the group now, the one who writes most first.
    pub members: Vec<MemberStats>,
    /// Those of them without a message in this time.
    pub silent: usize,
    /// Messages of people who have left the group.
    pub from_former: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct MemberStats {
    pub id: String,
    pub phone: Option<String>,
    pub name: Option<String>,
    /// `member`, `admin` or `owner`.
    pub role: String,
    /// Messages in this time.
    pub messages: i64,
    /// Their newest message here, also from before that time. Empty when WavePost has none.
    pub last_at: Option<i64>,
}

/// What the database counted for one number.
struct Counted {
    /// Quarter of an hour, from this number or not, kind, how many.
    parts: Vec<(i64, bool, String, i64)>,
    failed: i64,
    chats: i64,
    busiest: Vec<Busy>,
    writers: Vec<Busy>,
}

fn busy(c: &Connection, device: &str, found: Vec<(String, i64)>) -> rusqlite::Result<Vec<Busy>> {
    let ids = json!(found.iter().map(|(id, _)| id).collect::<Vec<_>>()).to_string();
    let mut names = crate::outbox::names_of(c, device, &ids)?;
    let one = |(id, messages): (String, i64)| {
        let name = names.remove(&id);
        Busy { device: device.to_owned(), id, name, messages }
    };
    Ok(found.into_iter().map(one).collect())
}

fn count(c: &Connection, device: &str, since: i64, chat: Option<&str>) -> rusqlite::Result<Counted> {
    let only = if chat.is_some() { " AND chat = ?3" } else { "" };
    let values = || {
        params_from_iter(
            [device.to_owned().into(), since.into()]
                .into_iter()
                .chain(chat.map(str::to_owned).map(rusqlite::types::Value::from)),
        )
    };
    let parts = c
        .prepare_cached(&format!(
            "SELECT created_at / {QUARTER}, from_me, kind, count(*) FROM messages
             WHERE device_id = ?1 AND created_at >= ?2{only} GROUP BY 1, 2, 3"
        ))?
        .query_map(values(), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let failed = c
        .prepare_cached(&format!(
            "SELECT count(*) FROM messages WHERE device_id = ?1 AND created_at >= ?2 AND state = -1{only}"
        ))?
        .query_row(values(), |r| r.get(0))?;
    // The index of the chats has all that this needs, so no message is read for it.
    let mut each: Vec<(String, i64)> = c
        .prepare_cached(&format!(
            "SELECT chat, count(*) AS n FROM messages INDEXED BY messages_of_chat
             WHERE device_id = ?1 AND created_at >= ?2{only} AND chat <> 'status@broadcast' GROUP BY chat ORDER BY n DESC"
        ))?
        .query_map(values(), |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let chats = each.len() as i64;
    each.truncate(SHOWN);
    let mut writers = Vec::new();
    if let Some(chat) = chat.filter(|c| c.ends_with("@g.us")) {
        let sql = "SELECT sender, count(*) AS n FROM messages WHERE device_id = ?1 AND chat = ?2 AND created_at >= ?3
            AND sender IS NOT NULL GROUP BY sender ORDER BY n DESC LIMIT ?4";
        writers = c
            .prepare_cached(sql)?
            .query_map(params![device, chat, since, SHOWN as i64], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(Counted { parts, failed, chats, busiest: busy(c, device, each)?, writers: busy(c, device, writers)? })
}

impl Core {
    pub async fn group_stats(&self, device: &str, wanted: GroupWanted) -> Result<GroupStats, ApiError> {
        if !(1..=366).contains(&wanted.days) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "days: 1 to 366."));
        }
        let group = self.act(device, crate::ops::whatsapp::GroupGet { group: wanted.group }).await?;
        let since = now() - i64::from(wanted.days) * 86_400;
        let (of, chat) = (device.to_owned(), group.id.clone());
        let mut wrote: HashMap<String, (i64, i64)> = self
            .store
            .read(move |c| {
                c.prepare_cached(
                    "SELECT coalesce(sender, ''), count(*) FILTER (WHERE created_at >= ?3), max(created_at)
                     FROM messages WHERE device_id = ?1 AND chat = ?2 GROUP BY 1",
                )?
                .query_map(params![of, chat, since], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?
                .collect()
            })
            .await?;
        let own = self.device(device).await?;
        let mine = |p: &crate::ops::types::Participant| {
            [Some(&p.id), p.phone.as_ref(), p.lid.as_ref()].into_iter().flatten().any(|id| own.jid.as_ref() == Some(id))
        };
        let mut members = Vec::with_capacity(group.participants.len());
        for p in group.participants {
            let mut seen = (0, None);
            // What this number wrote itself has no sender in the database.
            let own = mine(&p).then_some("");
            for id in [Some(&*p.id), p.phone.as_deref(), p.lid.as_deref(), own].into_iter().flatten() {
                if let Some((count, last)) = wrote.remove(id) {
                    seen = (seen.0 + count, seen.1.max(Some(last)));
                }
            }
            let ids = [Some(&p.id), p.phone.as_ref()];
            let name = ids.into_iter().flatten().find_map(|id| self.name_of(device, id));
            let (messages, last_at) = seen;
            members.push(MemberStats { id: p.id, phone: p.phone, name, role: p.role, messages, last_at });
        }
        members.sort_by_key(|m| (std::cmp::Reverse(m.messages), std::cmp::Reverse(m.last_at)));
        let silent = members.iter().filter(|m| m.messages == 0).count();
        let from_former = wrote.values().map(|(count, _)| count).sum();
        Ok(GroupStats { id: group.id, name: group.name, since, members, silent, from_former })
    }
}

/// The beginning of every day or hour from `first` until now.
fn periods(first: &ZonedDateTime, until: i64, each: Each) -> Result<Vec<Period>, jiff::Error> {
    let mut all = Vec::new();
    for n in 0i64.. {
        // From the first one each time, so that a day with 23 or 25 hours moves nothing.
        let begins = match each {
            Each::Day => first.checked_add(Span::new().days(n))?,
            Each::Hour => first.checked_add(Span::new().hours(n))?,
        };
        let at = begins.timestamp().as_second();
        if at > until {
            break;
        }
        all.push(Period { at, ..Period::default() });
    }
    Ok(all)
}

fn sum(
    counted: Vec<Counted>,
    zone: &TimeZone,
    first: &ZonedDateTime,
    until: i64,
    each: Each,
) -> Result<Stats, jiff::Error> {
    let mut all = Stats { since: first.timestamp().as_second(), hours: vec![0; 24], ..Stats::default() };
    all.times = periods(first, until, each)?;
    let mut hour_of = HashMap::new();
    for one in counted {
        all.failed += one.failed;
        all.chats += one.chats;
        all.busiest.extend(one.busiest);
        all.writers.extend(one.writers);
        for (quarter, from_me, kind, n) in one.parts {
            let at = quarter * QUARTER;
            *all.kinds.entry(kind).or_default() += n;
            let hour = match hour_of.get(&quarter) {
                Some(hour) => *hour,
                None => {
                    let hour = usize::try_from(Timestamp::from_second(at)?.to_zoned_datetime(zone.clone()).hour())
                        .unwrap_or(0);
                    hour_of.insert(quarter, hour);
                    hour
                }
            };
            all.hours[hour] += n;
            *if from_me { &mut all.sent } else { &mut all.received } += n;
            // What the clock of a phone put into the future belongs to the last one.
            let place = all.times.partition_point(|p| p.at <= at).saturating_sub(1);
            if let Some(period) = all.times.get_mut(place) {
                *if from_me { &mut period.sent } else { &mut period.received } += n;
            }
        }
    }
    all.busiest.sort_by_key(|b| std::cmp::Reverse(b.messages));
    all.busiest.truncate(SHOWN);
    Ok(all)
}

impl Core {
    pub async fn stats(&self, devices: Vec<String>, wanted: Wanted) -> Result<Stats, ApiError> {
        let wrong = |text: String| ApiError::new(400, "VALIDATION_ERROR", text);
        let days = wanted.days.unwrap_or(30);
        let most = if wanted.each == Each::Hour { 31 } else { 366 };
        if days == 0 || days > most {
            return Err(wrong(format!("days: a number from 1 to {most}.")));
        }
        let zone = crate::schedule::zone(wanted.time_zone.as_deref())?;
        let failed = |e: jiff::Error| ApiError::from(anyhow::Error::from(e));
        let until = now();
        let today = Timestamp::from_second(until).map_err(failed)?.to_zoned_datetime(zone.clone());
        let first = today
            .checked_sub(Span::new().days(i64::from(days) - 1))
            .and_then(|day| day.start_of_day())
            .map_err(failed)?;
        let since = first.timestamp().as_second();
        let mut questions = Vec::with_capacity(devices.len());
        for device in devices {
            let chat = wanted.chat.as_ref().map(|c| self.known_as(&device, c.0.clone())).transpose()?;
            questions.push((device, chat));
        }
        let counted = self
            .store
            .read(move |c| questions.iter().map(|(device, chat)| count(c, device, since, chat.as_deref())).collect())
            .await?;
        sum(counted, &zone, &first, until, wanted.each).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_begins_at_midnight_of_the_place_also_when_the_clock_changes() {
        let zone = TimeZone::get("Europe/Berlin").unwrap();
        // The clock went forward on 29 March 2026, so that day has 23 hours.
        let first: ZonedDateTime = "2026-03-28T00:00:00[Europe/Berlin]".parse().unwrap();
        let until = "2026-03-30T12:00:00[Europe/Berlin]".parse::<ZonedDateTime>().unwrap().timestamp().as_second();
        let at = |text: &str| text.parse::<ZonedDateTime>().unwrap().timestamp().as_second();
        let part = |text: &str, mine| (at(text) / QUARTER, mine, "text".to_owned(), 2);
        let parts = vec![
            part("2026-03-28T23:45:00[Europe/Berlin]", true),
            part("2026-03-29T23:45:00[Europe/Berlin]", false),
            part("2026-03-30T00:00:00[Europe/Berlin]", false),
        ];
        let one = Counted { parts, failed: 1, chats: 1, busiest: Vec::new(), writers: Vec::new() };
        let all = sum(vec![one], &zone, &first, until, Each::Day).unwrap();
        let days: Vec<_> = all.times.iter().map(|p| (p.sent, p.received)).collect();
        assert_eq!(days, [(2, 0), (0, 2), (0, 2)]);
        assert_eq!((all.times[1].at - all.times[0].at, all.times[2].at - all.times[1].at), (86_400, 82_800));
        assert_eq!((all.hours[23], all.hours[0], all.sent, all.received, all.failed), (4, 2, 2, 4, 1));
        assert_eq!(sum(Vec::new(), &zone, &first, until, Each::Hour).unwrap().times.len(), 24 + 23 + 13);
    }
}

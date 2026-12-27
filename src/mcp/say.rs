//! What a model reads: times as a person writes them, no secrets, pictures as pictures, and never more than fits.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};
use serde_json::{Map, Value, json};

use crate::core::{ApiError, Core};

/// About 20,000 tokens. Clients cut or refuse a longer answer, and a model loses its thread in it.
const ROOM: usize = 60_000;
/// Models refuse a picture above 5 MB, and base64 makes a file a third longer.
const SEEN: u64 = 3_500_000;
const HIDDEN: &str = "not shown to a model";

/// The fields that hold a moment in seconds since 1970. A model easily reckons those wrong.
fn is_time(name: &str) -> bool {
    matches!(name, "at" | "since" | "timestamp" | "until") || name.ends_with("_at") || name.ends_with("_until")
}

fn is_secret(name: &str) -> bool {
    matches!(name, "secret" | "token") || name.ends_with("_token")
}

fn written(seconds: i64, zone: &TimeZone) -> Option<String> {
    let at = Timestamp::from_second(seconds).ok().filter(|_| (100_000_000..100_000_000_000).contains(&seconds))?;
    if *zone == TimeZone::UTC {
        return Some(at.to_string());
    }
    Some(at.to_zoned_datetime(zone.clone()).strftime("%Y-%m-%dT%H:%M:%S%:z").to_string())
}

/// An answer for a model.
pub(super) fn plain(value: &mut Value, zone: &TimeZone) {
    match value {
        Value::Object(object) => {
            for (name, value) in object {
                if is_secret(name) && value.is_string() {
                    *value = HIDDEN.into();
                } else if let Some(text) = value.as_i64().filter(|_| is_time(name)).and_then(|at| written(at, zone)) {
                    *value = text.into();
                } else {
                    plain(value, zone);
                }
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|value| plain(value, zone)),
        _ => {}
    }
}

fn read(text: &str, zone: &TimeZone) -> Option<i64> {
    if let Ok(at) = text.parse::<Timestamp>() {
        return Some(at.as_second());
    }
    let local = text.parse::<civil::DateTime>().ok()?;
    local.to_zoned_datetime(zone.clone()).ok().map(|at| at.timestamp().as_second())
}

/// The times in a request, back to seconds. Numbers stay what they are.
pub(super) fn times(input: &mut Map<String, Value>, zone: &TimeZone) {
    for (name, value) in input {
        match value {
            Value::String(text) if is_time(name) => {
                if let Some(at) = read(text.trim(), zone) {
                    *value = at.into();
                }
            }
            Value::Object(object) => times(object, zone),
            Value::Array(list) => list.iter_mut().filter_map(Value::as_object_mut).for_each(|o| times(o, zone)),
            _ => {}
        }
    }
}

/// Says in the description of a tool that a moment is written, not counted.
pub(super) fn describe_times(schema: &mut Value) {
    if let Some(fields) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        for (name, field) in fields.iter_mut().filter(|(name, _)| is_time(name)) {
            let kind = field.get("type").cloned().unwrap_or_default();
            let holds = |word: &str| kind == word || kind.as_array().is_some_and(|all| all.contains(&word.into()));
            if !holds("integer") {
                continue;
            }
            let about = field.get("description").and_then(Value::as_str).unwrap_or(name);
            let about = format!("{} Written as 2026-12-27T09:00:00+07:00.", about.trim_end());
            let kind = if holds("null") { json!(["string", "null"]) } else { json!("string") };
            *field = json!({ "type": kind, "description": about });
        }
    }
    match schema {
        Value::Object(object) => object.values_mut().for_each(describe_times),
        Value::Array(list) => list.iter_mut().for_each(describe_times),
        _ => {}
    }
}

/// Shortens the longest list, or the longest text when there is no list, by about `over` letters.
fn cut(value: &mut Value, over: usize, place: &str) -> Option<String> {
    match value {
        Value::Array(list) if list.len() > 1 => {
            let (total, mut gone) = (list.len(), 0);
            while list.len() > 1 && gone < over {
                gone += list.pop().map_or(0, |last| last.to_string().len() + 1);
            }
            Some(format!("{place}: only the first {} of {total} are here.", list.len()))
        }
        Value::Array(list) => cut(list.first_mut()?, over, place),
        Value::Object(object) => {
            let (name, value) = object.iter_mut().max_by_key(|(_, value)| value.to_string().len())?;
            cut(value, over, &name.clone())
        }
        Value::String(text) if text.len() > 1000 => {
            text.truncate(text.floor_char_boundary(text.len().saturating_sub(over).max(900)));
            Some(format!("{place}: only the beginning is here."))
        }
        _ => None,
    }
}

/// Makes an answer short enough to be read, and says what is missing.
pub(super) fn fit(value: &mut Value) -> Option<String> {
    let mut said = Vec::new();
    for _ in 0..20 {
        let long = value.to_string().len();
        if long <= ROOM {
            break;
        }
        let Some(note) = cut(value, long - ROOM, "The list") else { break };
        said.push(note);
    }
    said.dedup();
    let more = "This answer was too long. Ask for less at a time, with `limit` or a search where the tool takes them.";
    (!said.is_empty()).then(|| format!("{more} {}", said.join(" ")))
}

/// A file a model can look at or listen to, the words of a text, and for everything else a link that needs no key.
pub(super) async fn file(core: &Core, home: &str, about: &Value) -> Result<Vec<Value>, ApiError> {
    let text = |name: &str| about.get(name).and_then(Value::as_str).unwrap_or_default();
    let (id, name, mime) = (text("id"), text("name"), text("mime"));
    let size = about.get("size").and_then(Value::as_u64).unwrap_or_default();
    let link = core.file_link(home, id, name, mime).await?;
    let kind = mime.split(';').next().unwrap_or_default().trim();
    let known = json!({ "name": name, "mime": mime, "size": size, "link": link, "link_works_for": "24 hours" });
    let mut said = vec![json!({ "type": "text", "text": known.to_string() })];
    let seen = matches!(kind, "image/png" | "image/jpeg" | "image/gif" | "image/webp");
    let words = kind.starts_with("text/") || matches!(kind, "application/json" | "application/xml");
    if size > SEEN || !(seen || words || kind.starts_with("audio/")) {
        let name = if name.is_empty() { "file" } else { name };
        said.push(json!({ "type": "resource_link", "uri": link, "name": name, "mimeType": kind, "size": size }));
        return Ok(said);
    }
    let Some(path) = core.media.here(id).await? else { return Ok(said) };
    let bytes = tokio::fs::read(path).await.map_err(anyhow::Error::from)?;
    if words {
        let mut text = Value::from(String::from_utf8_lossy(&bytes).into_owned());
        let note = fit(&mut text);
        said.push(json!({ "type": "text", "text": text }));
        said.extend(note.map(|note| json!({ "type": "text", "text": note })));
    } else {
        let kind = kind.to_owned();
        let shape = if seen { "image" } else { "audio" };
        said.push(json!({ "type": shape, "data": BASE64_STANDARD.encode(&bytes), "mimeType": kind }));
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written_and_read_in_the_zone_of_the_person() {
        let zone = TimeZone::get("Asia/Jakarta").unwrap();
        let mut answer = json!({
            "created_at": 1_798_336_800, "items": [{ "at": 1_798_336_800, "until": null }], "size": 1_798_336_800,
            "hours": { "until": "17:00" }, "secret": "x", "audio_token": "y", "has_token": true, "ms_at": 5
        });
        plain(&mut answer, &zone);
        assert_eq!(answer["created_at"], "2026-12-27T09:00:00+07:00");
        assert_eq!(answer["items"][0], json!({ "at": "2026-12-27T09:00:00+07:00", "until": null }));
        assert_eq!((&answer["size"], &answer["ms_at"]), (&json!(1_798_336_800), &json!(5)));
        assert_eq!((&answer["secret"], &answer["audio_token"]), (&json!(HIDDEN), &json!(HIDDEN)));
        assert_eq!((&answer["has_token"], &answer["hours"]["until"]), (&json!(true), &json!("17:00")));
        for (text, seconds) in [
            ("2026-12-27T09:00:00+07:00", 1_798_336_800),
            ("2026-12-27T02:00:00Z", 1_798_336_800),
            ("2026-12-27T09:00", 1_798_336_800),
            ("2026-12-27 09:00:00", 1_798_336_800),
        ] {
            let mut input = json!({ "content": { "send_at": text } }).as_object().unwrap().clone();
            times(&mut input, &zone);
            assert_eq!(input["content"]["send_at"], seconds, "{text}");
        }
        let mut hours = json!({ "until": "17:00", "since": 5 }).as_object().unwrap().clone();
        times(&mut hours, &zone);
        assert_eq!(Value::Object(hours), json!({ "until": "17:00", "since": 5 }));
    }

    #[test]
    fn a_long_answer_is_cut_where_it_is_longest() {
        let mut short = json!([1, 2, 3]);
        assert_eq!(fit(&mut short), None);
        let person = json!({ "id": "6281200000001@s.whatsapp.net", "name": "Ana", "role": "member" });
        let group = json!({ "name": "Shop", "participants": vec![person; 1024] });
        let mut groups = json!(vec![group.clone(); 30]);
        let note = fit(&mut groups).unwrap();
        assert!(groups.to_string().len() <= ROOM, "{}", groups.to_string().len());
        assert!(note.contains("of 30 are here") && note.contains("participants: only the first"), "{note}");
        let mut one = group;
        assert!(fit(&mut one).unwrap().contains("of 1024 are here"));
        assert_eq!(one["name"], "Shop", "the rest of the answer stays");
        let mut text = json!({ "text": "é".repeat(80_000) });
        fit(&mut text).unwrap();
        assert!(text.to_string().len() <= ROOM);
    }
}

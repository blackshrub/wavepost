//! WhatsApp's own form of a message as JSON, both ways. The names are those of WhatsApp's protocol, such as
//! `extendedTextMessage`, so what other programs write for a raw message works here too. Bytes are base64.

use std::collections::HashMap;
use std::sync::LazyLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value};

struct Field {
    number: u32,
    many: bool,
    /// The number that protobuf gives this kind of value.
    kind: u8,
    name: &'static str,
    /// The form or the list of words that stands in it.
    form: &'static str,
}

struct Form {
    fields: Vec<Field>,
    names: HashMap<&'static str, usize>,
    numbers: HashMap<u32, usize>,
}

struct Forms {
    forms: HashMap<&'static str, Form>,
    words: HashMap<&'static str, Vec<(i64, &'static str)>>,
}

const MESSAGE: &str = ".whatsapp.Message";

static FORMS: LazyLock<Forms> = LazyLock::new(|| {
    let (mut forms, mut words) = (HashMap::new(), HashMap::new());
    for line in include_str!(concat!(env!("OUT_DIR"), "/forms.txt")).lines() {
        let mut parts = line.split(' ');
        let name = parts.next().unwrap_or_default();
        if let Some(name) = name.strip_prefix('=') {
            let one = |p: &'static str| p.split_once(':').and_then(|(n, word)| Some((n.parse().ok()?, word)));
            words.insert(name, parts.filter_map(one).collect());
            continue;
        }
        let one = |part: &'static str| {
            let mut p = part.split(':');
            let mut next = || p.next().unwrap_or_default();
            let (number, many, kind) = (next().parse().ok()?, next() == "1", next().parse().ok()?);
            Some(Field { number, many, kind, name: next(), form: next() })
        };
        let fields: Vec<Field> = parts.filter_map(one).collect();
        let names = fields.iter().enumerate().map(|(i, f)| (f.name, i)).collect();
        let numbers = fields.iter().enumerate().map(|(i, f)| (f.number, i)).collect();
        forms.insert(name, Form { fields, names, numbers });
    }
    Forms { forms, words }
});

fn varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 128 {
        out.push(value as u8 | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

fn bytes(number: u32, inside: &[u8], out: &mut Vec<u8>) {
    varint(u64::from(number) << 3 | 2, out);
    varint(inside.len() as u64, out);
    out.extend_from_slice(inside);
}

/// A whole number, also one written as a text, because 64 bits do not fit in every JSON.
fn whole(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n.as_i64().or_else(|| n.as_u64().map(|n| n as i64)),
        Value::String(s) => s.parse::<i64>().ok().or_else(|| s.parse::<u64>().ok().map(|n| n as i64)),
        _ => None,
    }
}

fn write_one(field: &Field, value: &Value, at: &str, out: &mut Vec<u8>) -> Result<(), String> {
    let wrong = |what: &str| format!("{at}: this has to be {what}.");
    let key = |kind: u64| u64::from(field.number) << 3 | kind;
    match field.kind {
        9 => bytes(field.number, value.as_str().ok_or_else(|| wrong("a text"))?.as_bytes(), out),
        12 => {
            let text = value.as_str().ok_or_else(|| wrong("base64"))?;
            bytes(field.number, &STANDARD.decode(text).map_err(|_| wrong("base64"))?, out);
        }
        11 => {
            let mut inside = Vec::new();
            write_form(field.form, value, at, &mut inside)?;
            bytes(field.number, &inside, out);
        }
        8 => {
            varint(key(0), out);
            out.push(u8::from(value.as_bool().ok_or_else(|| wrong("true or false"))?));
        }
        14 => {
            let words = FORMS.words.get(field.form).map(Vec::as_slice).unwrap_or_default();
            let known = || words.iter().map(|w| w.1).collect::<Vec<_>>().join(", ");
            let number = match value.as_str() {
                Some(word) => words.iter().find(|w| w.1.eq_ignore_ascii_case(word)).map(|w| w.0),
                None => whole(value),
            };
            varint(key(0), out);
            varint(number.ok_or_else(|| wrong(&format!("one of {}", known())))? as u64, out);
        }
        1 | 2 => {
            let number = value.as_f64().ok_or_else(|| wrong("a number"))?;
            if field.kind == 1 {
                varint(key(1), out);
                out.extend_from_slice(&number.to_le_bytes());
            } else {
                varint(key(5), out);
                out.extend_from_slice(&(number as f32).to_le_bytes());
            }
        }
        kind => {
            let number = whole(value).ok_or_else(|| wrong("a whole number"))?;
            match kind {
                6 | 16 => {
                    varint(key(1), out);
                    out.extend_from_slice(&number.to_le_bytes());
                }
                7 | 15 => {
                    varint(key(5), out);
                    out.extend_from_slice(&(number as u32).to_le_bytes());
                }
                17 | 18 => {
                    varint(key(0), out);
                    varint(((number << 1) ^ (number >> 63)) as u64, out);
                }
                _ => {
                    varint(key(0), out);
                    varint(number as u64, out);
                }
            }
        }
    }
    Ok(())
}

fn write_form(form: &str, value: &Value, at: &str, out: &mut Vec<u8>) -> Result<(), String> {
    let object = value.as_object().ok_or_else(|| format!("{at}: this has to be an object."))?;
    let form = FORMS.forms.get(form).ok_or_else(|| format!("{at}: this form is not known."))?;
    for (name, value) in object.iter().filter(|(_, v)| !v.is_null()) {
        let at = format!("{at}.{name}");
        let Some(field) = form.names.get(name.as_str()).map(|i| &form.fields[*i]) else {
            let near = form.fields.iter().map(|f| f.name).find(|f| f.eq_ignore_ascii_case(&name.replace('_', "")));
            let hint = near.map(|n| format!(" Did you mean {n}?")).unwrap_or_default();
            return Err(format!("{at}: WhatsApp has no such field.{hint}"));
        };
        if field.many {
            let list = value.as_array().ok_or_else(|| format!("{at}: this has to be a list."))?;
            for (i, one) in list.iter().enumerate() {
                write_one(field, one, &format!("{at}[{i}]"), out)?;
            }
        } else {
            write_one(field, value, &at, out)?;
        }
    }
    Ok(())
}

/// The bytes of a message that is written as JSON.
pub fn write(message: &Value) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    write_form(MESSAGE, message, "message", &mut out)?;
    if out.is_empty() {
        return Err("message: this message is empty.".into());
    }
    Ok(out)
}

fn read_varint(from: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (byte, rest) = from.split_first()?;
        *from = rest;
        value |= u64::from(byte & 127) << shift;
        if *byte < 128 {
            return Some(value);
        }
    }
    None
}

fn take<'a>(from: &mut &'a [u8], size: usize) -> Option<&'a [u8]> {
    let (one, rest) = from.split_at_checked(size)?;
    *from = rest;
    Some(one)
}

/// A number as JSON, or as a text when a browser would round it.
fn number(value: i128) -> Value {
    let safe = value.abs() < 1 << 53;
    if safe { Value::from(value as i64) } else { Value::from(value.to_string()) }
}

fn read_number(field: &Field, value: u64) -> Value {
    match field.kind {
        8 => Value::from(value != 0),
        14 => {
            let words = FORMS.words.get(field.form).map(Vec::as_slice).unwrap_or_default();
            let word = words.iter().find(|w| w.0 == value as i64);
            word.map_or_else(|| number(i128::from(value as i64)), |w| Value::from(w.1))
        }
        4 | 13 => number(i128::from(value)),
        5 => number(i128::from(value as i32)),
        17 | 18 => number(i128::from((value >> 1) as i64 ^ -((value & 1) as i64))),
        _ => number(i128::from(value as i64)),
    }
}

/// The fixed kinds, whose bytes have no length in front of them.
fn read_fixed(field: &Field, raw: &[u8]) -> Option<Value> {
    if let Ok(eight) = <[u8; 8]>::try_from(raw) {
        return Some(match field.kind {
            1 => Value::from(f64::from_le_bytes(eight)),
            6 => number(i128::from(u64::from_le_bytes(eight))),
            _ => number(i128::from(i64::from_le_bytes(eight))),
        });
    }
    let four = <[u8; 4]>::try_from(raw).ok()?;
    Some(match field.kind {
        2 => Value::from(f32::from_le_bytes(four)),
        7 => Value::from(u32::from_le_bytes(four)),
        _ => Value::from(i32::from_le_bytes(four)),
    })
}

fn read_form(form: &str, mut from: &[u8], depth: usize) -> Option<Value> {
    let form = FORMS.forms.get(form)?;
    let mut out = Map::new();
    while !from.is_empty() {
        let key = read_varint(&mut from)?;
        let field = u32::try_from(key >> 3).ok().and_then(|n| form.numbers.get(&n)).map(|i| &form.fields[*i]);
        let mut found = Vec::new();
        match key & 7 {
            0 => {
                let value = read_varint(&mut from)?;
                found.extend(field.map(|f| read_number(f, value)));
            }
            1 => {
                let raw = take(&mut from, 8)?;
                found.extend(field.and_then(|f| read_fixed(f, raw)));
            }
            5 => {
                let raw = take(&mut from, 4)?;
                found.extend(field.and_then(|f| read_fixed(f, raw)));
            }
            2 => {
                let size = usize::try_from(read_varint(&mut from)?).ok()?;
                let mut raw = take(&mut from, size)?;
                match field {
                    Some(f) if f.kind == 11 && depth < 60 => found.push(read_form(f.form, raw, depth + 1)?),
                    Some(f) if f.kind == 9 => found.push(Value::from(String::from_utf8_lossy(raw))),
                    Some(f) if f.kind == 12 => found.push(Value::from(STANDARD.encode(raw))),
                    // Many numbers in one piece.
                    Some(f) if !matches!(f.kind, 11) => {
                        while !raw.is_empty() {
                            found.extend(match f.kind {
                                1 | 6 | 16 => read_fixed(f, take(&mut raw, 8)?),
                                2 | 7 | 15 => read_fixed(f, take(&mut raw, 4)?),
                                _ => Some(read_number(f, read_varint(&mut raw)?)),
                            });
                        }
                    }
                    _ => {}
                }
            }
            _ => return None,
        }
        let Some(field) = field else { continue };
        if field.many {
            let list = out.entry(field.name).or_insert_with(|| Value::Array(Vec::new()));
            list.as_array_mut()?.extend(found);
        } else if let Some(last) = found.pop() {
            out.insert(field.name.into(), last);
        }
    }
    Some(Value::Object(out))
}

/// A message as JSON. Nothing when the bytes are no message. A field that this version does not know is left out.
pub fn read(message: &[u8]) -> Option<Value> {
    read_form(MESSAGE, message, 0)
}

/// A name the way whatsmeow writes it: its short words stand in capitals.
fn go_name(name: &str) -> String {
    if matches!(name, "url" | "id" | "jid" | "ptt") {
        return name.to_ascii_uppercase();
    }
    let mut out = String::with_capacity(name.len());
    let mut from = 0;
    let ends = name.char_indices().skip(1).filter(|(_, c)| c.is_ascii_uppercase()).map(|(at, _)| at);
    for end in ends.chain([name.len()]) {
        out.push_str(match &name[from..end] {
            "Id" => "ID",
            "Ids" => "IDs",
            "Url" => "URL",
            "Urls" => "URLs",
            "Jid" => "JID",
            "Jids" => "JIDs",
            "Json" => "JSON",
            "Sha256" => "SHA256",
            "Ms" => "MS",
            "Ts" => "TS",
            "Iv" => "IV",
            "Cdn" => "CDN",
            "Mms" => "MMS",
            "jpeg" => "JPEG",
            other => other,
        });
        from = end;
    }
    out
}

fn go_form(form: &str, value: &Value) -> Value {
    let (Some(form), Some(fields)) = (FORMS.forms.get(form), value.as_object()) else { return value.clone() };
    let one = |field: &Field, value: &Value| match field.kind {
        1 | 2 | 8 | 9 | 12 => value.clone(),
        11 => go_form(field.form, value),
        14 => {
            let words = FORMS.words.get(field.form).map(Vec::as_slice).unwrap_or_default();
            let number = value.as_str().and_then(|word| words.iter().find(|w| w.1 == word)).map(|w| w.0);
            number.map_or_else(|| value.clone(), Value::from)
        }
        4 | 6 => whole(value).map_or_else(|| value.clone(), |n| Value::from(n as u64)),
        _ => whole(value).map_or_else(|| value.clone(), Value::from),
    };
    let told = fields.iter().map(|(name, value)| {
        let told = match (form.names.get(name.as_str()).map(|i| &form.fields[*i]), value) {
            (Some(field), Value::Array(all)) if field.many => all.iter().map(|v| one(field, v)).collect(),
            (Some(field), value) => one(field, value),
            (None, value) => value.clone(),
        };
        (go_name(name), told)
    });
    Value::Object(told.collect())
}

/// A message of `read` the way programs around whatsmeow write it: other names, and numbers in place of words.
pub fn go(message: &Value) -> Value {
    go_form(MESSAGE, message)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_message_goes_to_bytes_and_back() {
        let message = json!({
            "extendedTextMessage": {
                "text": "Tea?",
                "backgroundArgb": 4278190335u32,
                "font": "SYSTEM_BOLD",
                "contextInfo": {
                    "stanzaId": "3EB0AA",
                    "mentionedJid": ["6281@s.whatsapp.net", "6282@s.whatsapp.net"],
                    "quotedMessage": { "conversation": "Coffee?" },
                    "isForwarded": true,
                },
            },
            "messageContextInfo": { "messageSecret": STANDARD.encode([7u8; 32]) },
        });
        assert_eq!(read(&write(&message).unwrap()).unwrap(), message);
        let place =
            json!({ "liveLocationMessage": { "degreesLatitude": -6.25, "speedInMps": 1.5, "sequenceNumber": 9 } });
        assert_eq!(read(&write(&place).unwrap()).unwrap(), place);
        // 64 bits, also as a text, and a number that is too large for a browser.
        let event = |start: Value| json!({ "eventMessage": { "name": "Lunch", "startTime": start } });
        assert_eq!(read(&write(&event(json!("1800000000"))).unwrap()).unwrap(), event(json!(1_800_000_000)));
        assert_eq!(read(&write(&event(json!("9007199254740993"))).unwrap()).unwrap(), event(json!("9007199254740993")));
        assert_eq!(read(&write(&event(json!(-5))).unwrap()).unwrap(), event(json!(-5)));
    }

    #[test]
    fn a_mistake_is_named_with_its_place() {
        let said = |message: Value| write(&message).unwrap_err();
        assert_eq!(said(json!({})), "message: this message is empty.");
        let text = said(json!({ "extended_text_message": {} }));
        assert_eq!(
            text,
            "message.extended_text_message: WhatsApp has no such field. Did you mean extendedTextMessage?"
        );
        let text = said(json!({ "extendedTextMessage": { "font": "COMIC" } }));
        assert!(text.starts_with("message.extendedTextMessage.font: this has to be one of SYSTEM"), "{text}");
        let text = said(json!({ "buttonsMessage": { "buttons": [{ "buttonId": 1 }] } }));
        assert_eq!(text, "message.buttonsMessage.buttons[0].buttonId: this has to be a text.");
        assert!(read(b"\x0a\xff").is_none() && read(&[0xff; 12]).is_none());
    }

    #[test]
    fn programs_around_whatsmeow_get_their_own_names() {
        let told = go(&json!({
            "imageMessage": { "url": "https://x", "fileSha256": "AA==", "fileLength": "9007199254740993", "jpegThumbnail": "AA==",
                              "contextInfo": { "stanzaId": "3EB0", "mentionedJid": ["a"], "remoteJid": "b" } },
            "protocolMessage": { "key": { "remoteJid": "c", "fromMe": true, "id": "3EB1" }, "type": "MESSAGE_EDIT" },
        }));
        let picture = json!({ "URL": "https://x", "fileSHA256": "AA==", "fileLength": 9_007_199_254_740_993u64, "JPEGThumbnail": "AA==",
                              "contextInfo": { "stanzaID": "3EB0", "mentionedJID": ["a"], "remoteJID": "b" } });
        assert_eq!(told["imageMessage"], picture);
        assert_eq!(
            told["protocolMessage"],
            json!({ "key": { "remoteJID": "c", "fromMe": true, "ID": "3EB1" }, "type": 14 })
        );
    }
}

//! What a bot says, in one form for every service, and how it is read from the many forms they answer in.

use serde_json::Value;

use crate::chatwoot::words;
use crate::content::Content;
use crate::ops::types::Media;

/// One thing a bot wants to happen in the chat, in the order it said them.
#[derive(Debug, Clone)]
pub enum Say {
    /// Words as the service wrote them, with Markdown.
    Text(String),
    /// Words that are already in WhatsApp's own form.
    Plain(String),
    File {
        url: String,
        /// `image`, `video`, `audio` or `document`. The name of the file decides when it is empty.
        kind: &'static str,
        caption: Option<String>,
    },
    /// Any kind of message, in the form of `messages.send`.
    Content(Box<Content>),
    /// A question with answers to pick from.
    Pick {
        text: String,
        options: Vec<Pick>,
    },
    Wait(f64),
    /// A person takes over.
    Person,
    End,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Pick {
    pub label: String,
    /// What the service wants to hear when it is picked.
    pub value: Value,
}

impl Pick {
    pub fn new(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self { label: label.into(), value: value.into() }
    }
}

pub fn text_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The kind of a file by the end of its address.
pub fn kind_of(url: &str) -> &'static str {
    let path = url.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    match path.rsplit('.').next().unwrap_or_default() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" => "image",
        "mp4" | "mov" | "webm" | "3gp" => "video",
        "mp3" | "ogg" | "oga" | "opus" | "m4a" | "wav" | "aac" => "audio",
        _ => "document",
    }
}

pub fn file(url: &str, kind: &str, caption: Option<String>) -> Say {
    let kind = match kind {
        "image" => "image",
        "video" => "video",
        "audio" | "voice" => "audio",
        "document" | "file" => "document",
        _ => kind_of(url),
    };
    Say::File { url: url.into(), kind, caption: caption.filter(|c| !c.trim().is_empty()) }
}

/// Splits a text at the pictures that Markdown puts into it.
pub fn with_pictures(text: &str) -> Vec<Say> {
    let mut all = Vec::new();
    let mut words = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("![") {
        let picture = rest[at + 2..].split_once("](").and_then(|(label, after)| {
            let (link, _) = after.split_once(')')?;
            let link_only = link.split_whitespace().next().unwrap_or_default();
            let web = link_only.starts_with("https://") || link_only.starts_with("http://");
            (web && !label.contains('\n')).then(|| (label, link_only, at + 2 + label.len() + 2 + link.len() + 1))
        });
        let Some((label, link, end)) = picture else {
            words.push_str(&rest[..at + 2]);
            rest = &rest[at + 2..];
            continue;
        };
        words.push_str(&rest[..at]);
        if !words.trim().is_empty() {
            all.push(Say::Text(std::mem::take(&mut words).trim().into()));
        }
        words.clear();
        let kind = if kind_of(link) == "document" { "image" } else { kind_of(link) };
        all.push(file(link, kind, Some(label.to_owned())));
        rest = &rest[end..];
    }
    words.push_str(rest);
    if !words.trim().is_empty() {
        all.push(Say::Text(words.trim().into()));
    }
    all
}

/// Names under which programs put their answer, the usual ones first.
const WORDS: [&str; 9] =
    ["output", "answer", "text", "message", "reply", "response", "content", "result", "fulfillmentText"];

/// Reads an answer that has no fixed form: a text, one object, a list of them, or messages as `messages.send` takes them.
pub fn read(v: &Value) -> Vec<Say> {
    let object = match v {
        Value::Array(list) => return list.iter().flat_map(read).collect(),
        Value::Object(object) => object,
        other => return text_of(other).filter(|t| !t.trim().is_empty()).map(Say::Text).into_iter().collect(),
    };
    let flag = |names: &[&str]| names.iter().any(|n| object.get(*n) == Some(&Value::Bool(true)));
    let mut all = Vec::new();
    let kind = object.get("type").and_then(Value::as_str).unwrap_or_default();
    if kind == "wait" || kind == "delay" {
        all.extend(object.get("seconds").and_then(Value::as_f64).map(Say::Wait));
    } else if let Some(content) = content(v) {
        all.push(Say::Content(Box::new(content)));
    } else if let Some(list) = ["messages", "answers", "replies"].iter().find_map(|n| object.get(*n)?.as_array()) {
        all.extend(list.iter().flat_map(read));
    } else {
        let link = ["file", "media", "url", "image", "video", "audio", "document", "media_url", "mediaUrl"]
            .iter()
            .find_map(|n| Some((*n, object.get(*n)?)))
            .and_then(|(n, v)| Some((n, v.as_str().or_else(|| v.get("url")?.as_str())?)))
            .filter(|(_, link)| link.starts_with("http") || link.starts_with("data:"));
        let words = WORDS.iter().find_map(|n| object.get(*n).filter(|v| !v.is_null()));
        match (link, words) {
            (Some((name, link)), words) => {
                let named = if kind.is_empty() { name } else { kind };
                let caption = object.get("caption").or(words).and_then(text_of);
                all.push(file(link, named, caption));
            }
            (None, Some(words)) => all.extend(read(words)),
            (None, None) => {}
        }
    }
    if let Some(options) =
        ["options", "choices", "quick_replies", "suggestions"].iter().find_map(|n| object.get(*n)?.as_array())
        && !matches!(all.last(), Some(Say::Content(_)))
    {
        let options: Vec<_> = options
            .iter()
            .filter_map(|o| {
                let of = |names: &[&str]| names.iter().find_map(|n| text_of(o.get(*n)?));
                let label = text_of(o).or_else(|| of(&["label", "title", "text", "name"]))?;
                Some(Pick::new(label.clone(), of(&["value", "payload", "id"]).unwrap_or(label)))
            })
            .collect();
        if !options.is_empty() {
            let text = match all.pop() {
                Some(Say::Text(text)) => text,
                other => {
                    all.extend(other);
                    String::new()
                }
            };
            all.push(Say::Pick { text, options });
        }
    }
    if flag(&["pass_to_person", "handoff", "handover"]) {
        all.push(Say::Person);
    }
    if flag(&["end", "ended", "finish"]) {
        all.push(Say::End);
    }
    all
}

/// The same object as `messages.send` takes, without its address.
fn content(v: &Value) -> Option<Content> {
    let kind = v.get("type")?.as_str()?;
    if !crate::content::KINDS.contains(&kind) || matches!(kind, "choice" | "order") {
        return None;
    }
    let mut v = v.clone();
    // A web address in place of the object that a file is.
    if let Some(link) =
        v["file"].as_str().or_else(|| v["url"].as_str().filter(|_| kind != "link" && kind != "location"))
    {
        v["file"] = serde_json::json!({ "url": link });
    }
    serde_json::from_value(v).ok()
}

pub fn media(url: String) -> Media {
    match url.strip_prefix("data:") {
        Some(_) => Media { base64: Some(url), ..Media::default() },
        None => Media { url: Some(url), ..Media::default() },
    }
}

/// The words as WhatsApp shows them. A model writes Markdown, and a program often writes the marks of WhatsApp already.
/// One star is bold there and slanted in Markdown, so it only changes in a text that is Markdown for sure.
pub fn as_shown(text: &str) -> String {
    const STAR: &str = "\u{E000}";
    let heading = |line: &str| {
        let words = line.trim_start().trim_start_matches('#');
        let depth = line.trim_start().len() - words.len();
        ((1..=6).contains(&depth) && words.starts_with(' ')).then(|| words.trim().trim_matches('*').to_owned())
    };
    let sure = text.contains("**") || text.contains("\\*") || text.lines().any(|l| heading(l).is_some());
    if !sure {
        return words::from_markdown(&text.replace('*', STAR)).replace(STAR, "*");
    }
    let mut code = false;
    let lines = text.split('\n').map(|line| {
        code ^= line.trim_start().starts_with("```");
        match heading(line).filter(|h| !code && !h.is_empty()) {
            Some(words) => format!("**{words}**"),
            None => line.to_owned(),
        }
    });
    words::from_markdown(&lines.collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn short(all: &[Say]) -> Vec<String> {
        all.iter()
            .map(|s| match s {
                Say::Text(t) | Say::Plain(t) => t.clone(),
                Say::File { url, kind, caption } => format!("{kind} {url} {}", caption.as_deref().unwrap_or("-")),
                Say::Content(c) => format!("content {}", c.kind()),
                Say::Pick { text, options } => {
                    format!(
                        "{text}? {}",
                        options.iter().map(|o| format!("{}={}", o.label, o.value)).collect::<Vec<_>>().join(" ")
                    )
                }
                Say::Wait(s) => format!("wait {s}"),
                Say::Person => "person".into(),
                Say::End => "end".into(),
            })
            .collect()
    }

    #[test]
    fn an_answer_is_read_in_every_form_that_programs_use() {
        let read = |v: Value| short(&read(&v));
        assert_eq!(read(json!("Hi")), ["Hi"]);
        assert_eq!(read(json!([{ "output": "One" }, { "answer": "Two" }])), ["One", "Two"]);
        assert_eq!(read(json!({ "text": null, "message": { "content": "Deep" } })), ["Deep"], "nothing says \"null\"");
        assert_eq!(
            read(json!({ "messages": ["A", { "type": "wait", "seconds": 2 }, { "text": "B" }] })),
            ["A", "wait 2", "B"]
        );
        assert_eq!(read(json!({ "image": "https://a.id/x", "caption": "Look" })), ["image https://a.id/x Look"]);
        assert_eq!(read(json!({ "url": "https://a.id/price.pdf" })), ["document https://a.id/price.pdf -"]);
        assert_eq!(
            read(json!({ "type": "location", "latitude": -6.2, "longitude": 106.8 })),
            ["content location"],
            "every kind of message"
        );
        assert_eq!(read(json!({ "type": "image", "file": "https://a.id/x.png", "caption": "Hi" })), ["content image"]);
        assert_eq!(
            read(json!({ "text": "Which?", "options": ["Red", { "title": "Blue", "payload": "/blue" }] })),
            ["Which?? Red=\"Red\" Blue=\"/blue\""]
        );
        assert_eq!(read(json!({ "output": "One moment", "pass_to_person": true })), ["One moment", "person"]);
        assert_eq!(read(json!({ "output": "Bye", "end": true })), ["Bye", "end"]);
        assert_eq!(read(json!({ "ok": true })), Vec::<String>::new(), "a program that answers later says nothing now");
    }

    #[test]
    fn pictures_in_markdown_become_pictures() {
        let text = "Here it is:\n![The shop](https://a.id/shop.jpg)\nOpen until 5. ![no link]";
        let all = short(&with_pictures(text));
        assert_eq!(all, ["Here it is:", "image https://a.id/shop.jpg The shop", "Open until 5. ![no link]"]);
    }

    #[test]
    fn markdown_and_the_marks_of_whatsapp_both_stay_what_they_mean() {
        for (written, shown) in [
            ("Hello *you*", "Hello *you*"),
            ("**Hello** *you*", "*Hello* _you_"),
            ("### Prices\n* One\n* Two", "*Prices*\n* One\n* Two"),
            ("*Open* [here](https://a.id)", "*Open* here (https://a.id)"),
            ("Room #5 is free\n#5", "Room #5 is free\n#5"),
            ("```\n# a remark\n```\n## **End**", "```\n# a remark\n```\n*End*"),
        ] {
            assert_eq!(as_shown(written), shown);
        }
    }
}

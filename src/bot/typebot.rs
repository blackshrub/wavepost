//! Flows of Typebot: its chat API, and its rich text in the form of WhatsApp.

use std::time::Duration;

use reqwest::Client;
use serde_json::{Map, Value, json};

use super::say::{Pick, Say, file, text_of};
use super::service::{Answer, Turn};

/// A flow that waits for longer than this goes on at once.
const LONGEST: f64 = 60.0;

async fn call(http: &Client, url: &str, body: &Value) -> Result<Value, String> {
    let request = http.post(url).header("content-type", "application/json").body(body.to_string());
    super::service::ask_json(request).await
}

pub async fn answer(http: &Client, url: &str, typebot: &str, memory: &mut Map<String, Value>, turn: &Turn) -> Answer {
    let url = super::service::base(url, &["/api/v1", "/api"]);
    // Somebody may have copied the whole address of the flow.
    let name = typebot.trim_end_matches('/').rsplit('/').next().unwrap_or(typebot);
    let url = url.strip_suffix(name).map_or(url, |u| u.trim_end_matches('/'));
    let files: Vec<_> = turn.files.iter().filter_map(|f| f.link.clone()).collect();
    let message = || {
        // A flow can listen to a voice message itself.
        if let ("", Some(voice)) =
            (turn.text.as_str(), turn.files.iter().find(|f| f.kind == "audio" && f.link.is_some()))
        {
            return json!({ "message": { "type": "audio", "url": voice.link } });
        }
        let mut message = json!({ "type": "text", "text": turn.text });
        if !files.is_empty() {
            message["attachedFileUrls"] = json!(files);
        }
        if let Some(id) = turn.picked.as_ref().and_then(|p| p["reply"].as_str()) {
            message["metadata"] = json!({ "replyId": id });
        }
        json!({ "message": message })
    };
    let step = |session: &Value| format!("{url}/api/v1/sessions/{}/continueChat", session.as_str().unwrap_or_default());
    let mut all = Vec::new();
    let mut answer = Value::Null;
    if let Some(session) = memory.get("session") {
        match call(http, &step(session), &message()).await {
            Ok(v) => answer = v,
            // Typebot keeps a session for some days only. The flow then begins again.
            Err(e) if e.starts_with("404") => _ = memory.remove("session"),
            Err(e) => return Err(e),
        }
    }
    if answer.is_null() {
        let mut about = turn.about.clone();
        super::service::other_names(&mut about);
        about.entry("message").or_insert_with(|| json!(turn.text));
        let body = json!({ "prefilledVariables": about });
        answer = call(http, &format!("{url}/api/v1/typebots/{name}/startChat"), &body).await?;
        let session = answer["sessionId"].clone();
        if session.is_null() {
            return Err("Typebot gave no session. Is the flow published?".into());
        }
        // A flow that begins with a question takes the first message as its answer, so nobody has to write twice.
        let silent = answer["messages"].as_array().is_none_or(Vec::is_empty) && answer["input"].is_object();
        if silent && !(turn.text.is_empty() && files.is_empty()) {
            answer = call(http, &step(&session), &message()).await?;
        }
        memory.insert("session".into(), session);
    }
    // Each round is a wait in the flow, after which it goes on by itself.
    for _ in 0..20 {
        let mut actions: Vec<Value> = answer["clientSideActions"].as_array().cloned().unwrap_or_default();
        let mut run = |all: &mut Vec<Say>, after: Option<&Value>| {
            actions.retain(|a| {
                if a.get("lastBubbleBlockId") != after {
                    return true;
                }
                match a["type"].as_str().unwrap_or_default() {
                    "wait" => all.push(Say::Wait(a["wait"]["secondsToWaitFor"].as_f64().unwrap_or(0.0).min(LONGEST))),
                    "redirect" => all.extend(a["redirect"]["url"].as_str().map(|u| Say::Text(u.into()))),
                    _ => {}
                }
                false
            });
        };
        let goes_on = answer["clientSideActions"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|a| a["expectsDedicatedReply"] == true && a["type"] != "listenForWebhook");
        run(&mut all, None);
        for m in answer["messages"].as_array().into_iter().flatten() {
            let c = &m["content"];
            match m["type"].as_str().unwrap_or_default() {
                "text" => {
                    let words = match c["markdown"].as_str() {
                        Some(text) => Say::Text(text.into()),
                        None => Say::Plain(rich(&c["richText"])),
                    };
                    all.extend(
                        Some(words).filter(|w| !matches!(w, Say::Text(t) | Say::Plain(t) if t.trim().is_empty())),
                    );
                }
                kind @ ("image" | "audio" | "video") => {
                    let link = c["url"].as_str().map(str::to_owned).or_else(|| {
                        let id = c["id"].as_str()?;
                        Some(match c["type"].as_str()? {
                            "youtube" => format!("https://youtu.be/{id}"),
                            "vimeo" => format!("https://vimeo.com/{id}"),
                            _ => return None,
                        })
                    });
                    let own = c["type"].is_null() || c["type"] == "url";
                    all.extend(link.map(|link| if own { file(&link, kind, None) } else { Say::Text(link) }));
                }
                "embed" => all.extend(c["url"].as_str().map(|u| Say::Text(u.into()))),
                _ => {}
            }
            run(&mut all, m.get("id"));
        }
        // An action after a block that said nothing here.
        let left: Vec<_> = answer["clientSideActions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a.get("lastBubbleBlockId"))
            .cloned()
            .collect();
        for after in left {
            run(&mut all, Some(&after));
        }
        if !goes_on {
            break;
        }
        // The flow stands still until this is answered, as its web page does it after the wait.
        let wait: f64 = all.iter().rev().map_while(|s| if let Say::Wait(s) = s { Some(*s) } else { None }).sum();
        tokio::time::sleep(Duration::from_secs_f64(if all.len() == 1 { wait.min(LONGEST) } else { 0.0 })).await;
        answer = call(http, &step(&memory["session"]), &json!({})).await?;
    }
    match input(&answer["input"]) {
        Some(pick) => all.extend(pick),
        None => all.push(Say::End),
    }
    Ok(all)
}

/// What the flow asks for. `None` when it asks nothing more, which is its end.
fn input(v: &Value) -> Option<Option<Say>> {
    let kind = v["type"].as_str()?;
    let items = v["items"].as_array().into_iter().flatten();
    let options: Vec<_> = match kind {
        "choice input" => items.filter_map(|i| Some(Pick::new(text_of(&i["content"])?, Value::Null))).collect(),
        "picture choice input" => items.filter_map(|i| Some(Pick::new(text_of(&i["title"])?, Value::Null))).collect(),
        "cards input" => items
            .flat_map(|i| {
                let title = i["title"].as_str().unwrap_or_default().to_owned();
                let paths = i["paths"].as_array().cloned().unwrap_or_default();
                paths.into_iter().filter_map(move |p| {
                    let label = format!("{title}: {}", p["text"].as_str()?);
                    Some(Pick::new(label.trim_start_matches(": "), json!({ "reply": p["id"] })))
                })
            })
            .collect(),
        "rating input" => {
            let most = v["options"]["length"].as_u64().unwrap_or(10).min(10);
            let first =
                v["options"]["startsAt"].as_u64().unwrap_or(u64::from(v["options"]["buttonType"] == "Numbers") ^ 1);
            (first..=most).map(|n| Pick::new(n.to_string(), Value::Null)).collect()
        }
        "payment input" => {
            let link = v["runtimeOptions"]["paymentUrl"].as_str();
            return Some(link.map(|l| Say::Text(l.into())));
        }
        _ => Vec::new(),
    };
    Some((!options.is_empty()).then(|| Say::Pick { text: String::new(), options }))
}

/// Typebot's own text, which every version sends. Variables stand in it already filled in.
pub fn rich(v: &Value) -> String {
    let blocks: Vec<_> = v.as_array().into_iter().flatten().map(|b| block(b, 0)).collect();
    blocks.join("\n").trim_end().to_owned()
}

fn block(v: &Value, deep: usize) -> String {
    let children = || v["children"].as_array().into_iter().flatten();
    match v["type"].as_str().unwrap_or_default() {
        kind @ ("ul" | "ol") => {
            let rows = children().enumerate().map(|(n, row)| {
                let mark = if kind == "ol" { format!("{}. ", n + 1) } else { "- ".into() };
                let parts = row["children"].as_array().cloned().unwrap_or_default();
                let (lists, words): (Vec<_>, Vec<_>) =
                    parts.iter().partition(|p| p["type"] == "ul" || p["type"] == "ol");
                let mut text =
                    format!("{}{mark}{}", "  ".repeat(deep), words.iter().map(|w| line(w)).collect::<String>());
                for list in lists {
                    text = format!("{text}\n{}", block(list, deep + 1));
                }
                text
            });
            rows.collect::<Vec<_>>().join("\n")
        }
        "h1" | "h2" | "h3" => marked(&line(v), "*"),
        "blockquote" => line(v).lines().map(|l| format!("> {l}")).collect::<Vec<_>>().join("\n"),
        "code-block" | "code_block" => format!("```{}```", line(v)),
        // A variable that holds many lines comes as paragraphs inside a paragraph.
        _ if children().any(|c| c["type"] == "p") && children().count() > 1 => {
            children().map(|c| block(c, deep)).collect::<Vec<_>>().join("\n")
        }
        _ => line(v),
    }
}

/// Marks around the words and not around the blanks at their ends, where WhatsApp would show the marks themselves.
fn marked(text: &str, mark: &str) -> String {
    let inner = text.trim();
    if inner.is_empty() {
        return text.into();
    }
    let start = text.len() - text.trim_start().len();
    format!("{}{mark}{inner}{mark}{}", &text[..start], &text[start + inner.len()..])
}

fn line(v: &Value) -> String {
    if let Some(text) = v.get("text") {
        let mut text = text_of(text).unwrap_or_default();
        for (name, mark) in [("code", "`"), ("bold", "*"), ("italic", "_"), ("strikethrough", "~")] {
            if v[name] == true {
                text = marked(&text, mark);
            }
        }
        return text;
    }
    let inner: String = v["children"].as_array().into_iter().flatten().map(line).collect();
    match v["url"].as_str().filter(|_| v["type"] == "a") {
        Some(url) if inner.trim().is_empty() || inner.trim() == url => url.into(),
        Some(url) => format!("{inner} ({url})"),
        None => inner,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rich_text_of_typebot_reads_as_a_message() {
        let text = |t: &str| json!({ "text": t });
        let v = json!([
            { "type": "p", "children": [text("Hi "), { "text": "Ana ", "bold": true }, text("welcome")] },
            { "type": "p", "children": [text("See "), { "type": "a", "url": "https://a.id/x", "children": [text("our page")] }, text(".")] },
            { "type": "p", "children": [text("")] },
            { "type": "ol", "children": [
                { "type": "li", "children": [{ "type": "lic", "children": [text("Bread")] }] },
                { "type": "li", "children": [{ "type": "lic", "children": [text("Milk")] },
                    { "type": "ul", "children": [{ "type": "li", "children": [{ "type": "lic", "children": [text("cold")] }] }] }] },
            ] },
            { "type": "p", "children": [{ "type": "inline-variable", "children": [
                { "type": "p", "children": [text("one")] }, { "type": "p", "children": [text("two")] }] }] },
            { "type": "p", "children": [{ "text": null }, { "text": 5 }] },
        ]);
        let read = "Hi *Ana* welcome\nSee our page (https://a.id/x).\n\n1. Bread\n2. Milk\n  - cold\nonetwo\n5";
        assert_eq!(rich(&v), read, "and never the word undefined");
    }
}

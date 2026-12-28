//! What can be done with a chat, its history, and the files of its messages.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde_json::{Value, json};

use super::{Answer, Ask, done, need, ready, word, wrong};
use crate::core::ApiError;
use crate::evolution_api::address;
use crate::evolution_api::chats::gathered;
use crate::gowa::known;
use crate::webhook::rfc3339;

async fn mark(ask: Ask, op: &str, kind: &str) -> Answer {
    let ids = ask.list("id");
    if ask.text("chatphone").or_else(|| ask.text("chat")).is_none() {
        return Err(wrong("missing ChatPhone in Payload"));
    }
    if ids.is_empty() {
        return Err(wrong("missing Id in Payload"));
    }
    ready(&ask)?;
    for id in ids {
        match ask.call(op, json!({ "id": id })).await {
            // One that is not in the history has nothing to mark.
            Err(e) if e.status != 404 => return Err(e),
            _ => {}
        }
    }
    Ok(done(&format!("Message(s) marked as {kind}")))
}

pub(super) async fn read(ask: Ask) -> Answer {
    mark(ask, "messages.read", "read").await
}

pub(super) async fn played(ask: Ask) -> Answer {
    mark(ask, "messages.played", "played").await
}

pub(super) async fn presence(ask: Ask) -> Answer {
    let (chat, state) = (need(&ask, "Phone")?, need(&ask, "State")?);
    ready(&ask)?;
    let state = match (state.as_str(), ask.text("media").as_deref()) {
        ("composing", Some("audio")) => "recording",
        ("composing", _) => "typing",
        _ => "stopped",
    };
    ask.call("chats.typing", json!({ "chat": address(&chat), "state": state })).await?;
    Ok(done("Chat presence set successfuly"))
}

pub(super) async fn archive(ask: Ask) -> Answer {
    let chat = ask.text("jid").ok_or_else(|| wrong("missing jid in Payload"))?;
    ready(&ask)?;
    let (op, text) = match ask.is("archive") {
        true => ("chats.archive", "Chat archived successfully"),
        false => ("chats.unarchive", "Chat unarchived successfully"),
    };
    ask.call(op, json!({ "chat": address(&chat) })).await?;
    Ok(json!({ "success": true, "message": text }))
}

/// The newest messages of one chat, or with `chat_jid=index` the chats there are.
pub(super) async fn history(ask: Ask) -> Answer {
    let device = ask.device()?;
    let chat = ask.text("chat_jid").ok_or_else(|| wrong("chat_jid is required"))?;
    let take = ask.number("limit")?.map_or(50, |n| n.clamp(1, 1000) as usize);
    let user = super::session::id_of(&ask.core, &device);
    if chat == "index" {
        let found = gathered(&ask, "chats.list", "chats", json!({}), 0, 1000).await?;
        let one = |c: &Value| {
            let at = c["last_at"].as_i64().map(rfc3339).unwrap_or_default();
            json!({ "chat_jid": c["id"], "last_updated": at })
        };
        return Ok(json!({ user: found.iter().map(one).collect::<Vec<_>>() }));
    }
    let own = ask.core.device(&device).await?.jid.unwrap_or_default();
    let found = gathered(&ask, "messages.list", "messages", json!({ "chat": address(&chat) }), 0, take).await?;
    let one = |(at, m): (usize, &Value)| {
        let content = &m["content"];
        let text = content["text"].as_str().or(content["caption"].as_str()).unwrap_or_default();
        let sender = if m["from_me"] == true { own.as_str() } else { m["sender"].as_str().unwrap_or(word(&m["chat"])) };
        json!({
            "id": at + 1, "user_id": user, "chat_jid": m["chat"], "sender_jid": sender, "message_id": m["id"],
            "timestamp": rfc3339(m["created_at"].as_i64().unwrap_or(0)), "message_type": content["type"], "text_content": text,
            "media_link": "", "quoted_message_id": m["reply_to"].as_str().unwrap_or_default(),
            "data_json": "",
        })
    };
    Ok(found.iter().enumerate().map(one).collect())
}

/// The file behind the keys that stood in an event.
async fn download(ask: Ask, kind: &str) -> Answer {
    let device = ready(&ask)?;
    ask.caller.may(crate::ops::Scope::Read)?;
    let failed = |why: String| ApiError::new(500, "DOWNLOAD_FAILED", format!("failed to download {kind}: {why}"));
    let file = known(json!({
        "url": ask.text("url"), "directPath": ask.text("directpath"), "mediaKey": ask.text("mediakey"),
        "mimetype": ask.text("mimetype"), "fileEncSha256": ask.text("fileencsha256"), "fileSha256": ask.text("filesha256"),
        "fileLength": ask.number("filelength")?,
    }));
    let path = ask.core.file_behind(&device, &json!({ format!("{kind}Message"): file })).await;
    let bytes = tokio::fs::read(path.map_err(|e| failed(e.message))?).await.map_err(|e| failed(e.to_string()))?;
    let mime = ask.text("mimetype").unwrap_or_else(|| "application/octet-stream".into());
    Ok(json!({ "Mimetype": mime, "Data": format!("data:{mime};base64,{}", BASE64_STANDARD.encode(bytes)) }))
}

pub(super) async fn image(ask: Ask) -> Answer {
    download(ask, "image").await
}

pub(super) async fn video(ask: Ask) -> Answer {
    download(ask, "video").await
}

pub(super) async fn audio(ask: Ask) -> Answer {
    download(ask, "audio").await
}

pub(super) async fn document(ask: Ask) -> Answer {
    download(ask, "document").await
}

pub(super) async fn sticker(ask: Ask) -> Answer {
    download(ask, "sticker").await
}

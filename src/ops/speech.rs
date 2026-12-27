//! Speaking and listening, and the files that go with it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::types::{Facts, Media};
use super::{Context, DONE, Nothing, Op, Scope, Verb, op};
use crate::core::ApiError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Say {
    /// At most 4096 characters.
    text: String,
    /// One of `speech.voices`. The one of the server's settings when left out.
    voice: Option<String>,
    /// From 0.25 to 4. 1 is normal.
    speed: Option<f64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MessageWords {
    id: String,
    /// The language that is spoken, such as `id`. Found by itself when left out.
    language: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WordsOfCall {
    call: String,
    /// The language that is spoken, such as `id`. Found by itself when left out.
    language: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Convert {
    file: Media,
    to: crate::convert::Fit,
}

/// A stored file. Use its id as `{"id": ...}` wherever an operation takes a file.
#[derive(Debug, Serialize, JsonSchema)]
struct Ready {
    id: String,
    mime: String,
    #[serde(flatten)]
    facts: Facts,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneFile {
    id: String,
}

async fn ready(cx: &Context, media: Media) -> Result<Ready, ApiError> {
    let id = media.id.unwrap_or_default();
    let path = cx.core.media.path(&id).unwrap_or_default();
    let size = tokio::fs::metadata(path).await.map_err(anyhow::Error::from)?.len();
    let facts = Facts { size, ..media.facts.unwrap_or_default() };
    Ok(Ready { id, mime: media.mime.unwrap_or_default(), facts })
}

/// A file, or the words that become one.
pub(super) async fn sound(
    cx: &Context,
    field: &str,
    file: Option<Media>,
    say: Option<String>,
    voice: Option<String>,
) -> Result<Option<Media>, ApiError> {
    match (file, say) {
        (Some(_), Some(_)) => {
            Err(ApiError::new(400, "VALIDATION_ERROR", format!("{field}: choose a file or words to say, not both.")))
        }
        (None, Some(text)) => cx.core.say(&text, voice.as_deref(), None).await.map(Some),
        (file, None) => Ok(file),
    }
}

pub fn ops() -> Vec<Op> {
    use Scope::{Delete as Remove, Read, Send};
    use Verb::{Delete, Get, Post};
    vec![
        op(
            "speech.say",
            Post,
            "/speech",
            Send,
            "Speak a text into a file, to send as a voice message or to play in a call. It needs a speech server in the settings.",
            |cx, i: Say| async move {
                let media = cx.core.say(&i.text, i.voice.as_deref(), i.speed).await?;
                ready(&cx, media).await
            },
        )
        .status(201),
        op(
            "speech.voices",
            Get,
            "/speech/voices",
            Read,
            "List the voices of the speech server.",
            |cx, _: Nothing| async move { cx.core.voices().await },
        ),
        op(
            "messages.words",
            Post,
            "/devices/{device}/messages/{id}/words",
            Read,
            "Write down what somebody says in a voice message or a video. The words stay with the message, as `transcript` in its metadata.",
            |cx, i: MessageWords| async move { cx.core.message_words(&cx.device, &i.id, i.language.as_deref()).await },
        ),
        op(
            "calls.words",
            Post,
            "/devices/{device}/calls/{call}/words",
            Read,
            "Write down what was said in a recorded call, each side for itself.",
            |cx, i: WordsOfCall| async move { cx.core.call_words(&cx.device, &i.call, i.language.as_deref()).await },
        ),
        op(
            "media.convert",
            Post,
            "/media/convert",
            Send,
            "Make a file fit for WhatsApp without sending it, such as any sound into a voice message. `server.info` says whether sound and video work here.",
            |cx, i: Convert| async move {
                let mut media = i.file;
                crate::convert::fit(&cx.core.media, &mut media, i.to).await?;
                ready(&cx, media).await
            },
        )
        .status(201),
        op(
            "media.delete",
            Delete,
            "/media/{id}",
            Remove,
            "Delete a stored file for good. The messages that hold it stay, without it.",
            |cx, i: OneFile| async move {
                cx.core.delete_file(&cx.core.limits_of(&cx.caller), &i.id).await?;
                Ok::<_, ApiError>(DONE)
            },
        ),
    ]
}

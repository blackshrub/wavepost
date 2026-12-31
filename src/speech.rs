//! Text into speech and speech into text, by a server that speaks the way OpenAI's does: OpenAI, Groq, Kokoro,
//! openai-edge-tts, a Whisper of your own. Speech into text also works without one, see [`crate::inside`].

use std::path::Path;
use std::time::Duration;

use futures_util::StreamExt;
use rusqlite::params;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Value, json};

use crate::bot::service;
use crate::convert::{self, Side};
use crate::core::{ApiError, Core};
use crate::inside;
use crate::ops::types::Media;

/// What OpenAI takes at once.
const LONGEST: usize = 4096;
/// An hour of speech takes a server a while to write down.
const PATIENCE: Duration = Duration::from_secs(600);

/// Where the server is, and what it is asked for when a request does not say it.
#[derive(Debug, Clone, Default)]
pub struct Place {
    pub url: String,
    pub key: Option<String>,
    pub model: String,
    pub voice: String,
    pub listens_with: String,
}

impl Place {
    /// False when only the model inside is set, which listens and never speaks.
    pub fn speaks(&self) -> bool {
        !self.url.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Voice {
    /// What to give as `voice`.
    pub id: String,
    pub name: Option<String>,
    /// Such as `id-ID`.
    pub language: Option<String>,
    pub gender: Option<String>,
}

/// What each side of a recorded call said.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CallWords {
    /// This number.
    pub ours: String,
    /// The other person.
    pub theirs: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Words {
    pub text: String,
}

/// The voices of OpenAI, which has no list to ask for.
const OPENAI: &[&str] =
    &["alloy", "ash", "ballad", "cedar", "coral", "echo", "fable", "marin", "nova", "onyx", "sage", "shimmer", "verse"];

fn failed(what: String) -> ApiError {
    ApiError::new(502, "SPEECH_FAILED", format!("The speech server: {what}"))
}

/// One voice, in the words that this server uses for it.
fn voice(v: &Value) -> Option<Voice> {
    if let Some(id) = v.as_str() {
        return Some(Voice { id: id.to_owned(), name: None, language: None, gender: None });
    }
    let text = |names: &[&str]| names.iter().find_map(|n| v[*n].as_str()).map(str::to_owned);
    Some(Voice {
        id: text(&["id", "voice_id", "voice", "name"])?,
        name: text(&["name", "display_name"]),
        language: text(&["language", "locale", "lang"]),
        gender: text(&["gender"]),
    })
}

/// A file to write down, and how.
pub struct Listen<'a> {
    pub url: &'a str,
    pub key: Option<&'a String>,
    pub model: &'a str,
    pub language: Option<&'a str>,
}

impl Listen<'_> {
    pub async fn hear(&self, http: &reqwest::Client, bytes: &[u8], name: &str, mime: &str) -> Result<String, String> {
        if let Some(model) = inside::model(self.model) {
            let heard =
                inside::hear(http, &crate::cluster::whole(&crate::cli::data()), model, bytes, self.language).await;
            return heard.map_err(|e| format!("{e:#}"));
        }
        // The server goes by the ending, and WhatsApp's own is not known to all of them.
        let name = if mime.starts_with("audio/ogg") { "voice.ogg" } else { name };
        let kind = mime.split(';').next().unwrap_or("audio/ogg");
        let mut fields = vec![("model", self.model), ("response_format", "json")];
        fields.extend(self.language.map(|language| ("language", language)));
        let url = service::base(self.url, &["/audio/transcriptions"]);
        let request = http.post(format!("{url}/audio/transcriptions")).timeout(PATIENCE);
        let request = service::with_form(request, &fields, (name, kind, bytes));
        let v = service::ask_json(service::with_key(request, self.key)).await?;
        let text = v["text"].as_str().ok_or("its answer has no text")?;
        Ok(text.trim().to_owned())
    }
}

impl Core {
    fn speech(&self) -> Result<&Place, ApiError> {
        self.settings.speech.as_ref().ok_or_else(|| {
            let text = "No speech server is set. Put its address into WAVEPOST_SPEECH_URL, or an OpenAI key into WAVEPOST_SPEECH_KEY. To write down voice notes without a server, set WAVEPOST_TRANSCRIPT_MODEL to inside.";
            ApiError::new(501, "SPEECH_NOT_SET", text)
        })
    }

    /// The server that speaks. The model inside only listens.
    fn speaker(&self) -> Result<&Place, ApiError> {
        self.speech().ok().filter(|place| place.speaks()).ok_or_else(|| {
            let text = "No server that speaks is set. Put its address into WAVEPOST_SPEECH_URL, or an OpenAI key into WAVEPOST_SPEECH_KEY.";
            ApiError::new(501, "SPEECH_NOT_SET", text)
        })
    }

    /// Speaks a text into a stored file.
    pub async fn say(&self, text: &str, voice: Option<&str>, speed: Option<f64>) -> Result<Media, ApiError> {
        let place = self.speaker()?;
        let text = text.trim();
        if text.is_empty() || text.chars().count() > LONGEST {
            return Err(ApiError::new(400, "VALIDATION_ERROR", format!("text: 1 to {LONGEST} characters.")));
        }
        if speed.is_some_and(|s| !(0.25..=4.0).contains(&s)) {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "speed: 0.25 to 4, and 1 is normal."));
        }
        let voice = voice.map(str::trim).filter(|v| !v.is_empty()).unwrap_or(&place.voice);
        let mut wish = json!({ "model": place.model, "input": text, "voice": voice, "response_format": "mp3" });
        if let Some(speed) = speed {
            wish["speed"] = json!(speed);
        }
        let url = service::base(&place.url, &["/audio/speech"]);
        let request = service::post(self.bots.http(), &format!("{url}/audio/speech"), &wish);
        let answer = service::with_key(request, place.key.as_ref()).send().await;
        let answer = answer.map_err(|e| failed(service::unreachable(&e)))?;
        if !answer.status().is_success() {
            return Err(failed(service::refused(answer).await));
        }
        let pieces = answer.bytes_stream().map(|piece| piece.map_err(|e| failed(service::unreachable(&e))));
        let (part, id) = self.media.receive_part(pieces).await?;
        let kind = crate::media::kind(&part.0).await?.filter(|k| k.starts_with("audio/"));
        let Some(mime) = kind else {
            return Err(failed("it answered with something that is no sound".into()));
        };
        let id = self.media.keep(part, id).await?;
        let path = self.media.path(&id).unwrap_or_default();
        Ok(Media { id: Some(id), mime: Some(mime.into()), file: Some(path), ..Media::default() })
    }

    /// The voices the server offers.
    pub async fn voices(&self) -> Result<Vec<Voice>, ApiError> {
        let place = self.speaker()?;
        let url = service::base(&place.url, &["/audio/speech"]);
        if url.contains("//api.openai.com/") {
            return Ok(OPENAI.iter().filter_map(|id| voice(&json!(id))).collect());
        }
        let mut why = String::new();
        for path in ["/audio/voices", "/voices"] {
            let request = self.bots.http().get(format!("{url}{path}"));
            match service::ask_json(service::with_key(request, place.key.as_ref())).await {
                Ok(v) => {
                    let all = v.as_array().or_else(|| v["voices"].as_array()).or_else(|| v["data"].as_array());
                    return Ok(all.into_iter().flatten().filter_map(voice).collect());
                }
                Err(e) => why = e,
            }
        }
        Err(failed(format!("it gives no list of its voices. {why}")))
    }

    async fn hear(&self, bytes: &[u8], name: &str, mime: &str, language: Option<&str>) -> Result<String, ApiError> {
        let place = self.speech()?;
        let listen = Listen { url: &place.url, key: place.key.as_ref(), model: &place.listens_with, language };
        let own = inside::model(listen.model).is_some();
        let wrong = |what: String| {
            if own { ApiError::new(502, "SPEECH_FAILED", format!("Voice to text: {what}")) } else { failed(what) }
        };
        listen.hear(self.bots.http(), bytes, name, mime).await.map_err(wrong)
    }

    /// A file as the listener wants it. The one inside knows what WhatsApp sends, and anything else is converted first.
    pub(crate) async fn to_hear(&self, path: &Path, mime: &str, model: &str) -> Result<Vec<u8>, ApiError> {
        let bytes = read(path).await?;
        if inside::model(model).is_none() || bytes.starts_with(b"OggS") {
            return Ok(bytes);
        }
        convert::spoken(&self.media, path, mime).await
    }

    /// The words of a voice message, kept next to it.
    pub async fn message_words(&self, device: &str, id: &str, language: Option<&str>) -> Result<Words, ApiError> {
        self.speech()?;
        let media = self.message_file(device, id).await?;
        let (path, mime) = (media.file.unwrap_or_default(), media.mime.unwrap_or_default());
        if !mime.starts_with("audio/") && !mime.starts_with("video/") {
            return Err(ApiError::new(415, "NOTHING_TO_HEAR", "This message has no sound."));
        }
        let bytes = self.to_hear(&path, &mime, &self.speech()?.listens_with).await?;
        let text = self.hear(&bytes, &format!("sound.{}", crate::media::extension(&mime)), &mime, language).await?;
        self.keep_words(device, id, None, &text).await?;
        Ok(Words { text })
    }

    pub(crate) async fn keep_words(
        &self,
        device: &str,
        id: &str,
        chat: Option<&str>,
        text: &str,
    ) -> anyhow::Result<()> {
        let sql = "UPDATE messages SET metadata = json_set(coalesce(metadata, '{}'), '$.transcript', ?4)
            WHERE device_id = ?1 AND id = ?2 AND (?3 IS NULL OR chat = ?3)";
        let (row, id, chat, text) = (device.to_owned(), id.to_owned(), chat.map(str::to_owned), text.to_owned());
        self.store.write(move |c| c.execute(sql, params![row, id, chat, text])).await?;
        Ok(())
    }

    /// What was said in a recorded call. Each side is heard alone, so nobody has to guess who spoke.
    pub async fn call_words(&self, device: &str, call: &str, language: Option<&str>) -> Result<CallWords, ApiError> {
        self.speech()?;
        let gone = || ApiError::new(404, "NO_RECORDING", "This call has no finished recording.");
        let id = self.call(device, call)?.recording_id.ok_or_else(gone)?;
        let path = self.media.here(&id).await?.ok_or_else(gone)?;
        let one = async |side: Side| {
            let bytes = convert::side(&self.media, &path, side).await?;
            self.hear(&bytes, "call.ogg", "audio/ogg", language).await
        };
        let (ours, theirs) = tokio::try_join!(one(Side::Left), one(Side::Right))?;
        Ok(CallWords { ours, theirs })
    }
}

async fn read(path: &Path) -> Result<Vec<u8>, ApiError> {
    Ok(tokio::fs::read(path).await.map_err(anyhow::Error::from)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_is_read_the_way_each_server_writes_it() {
        for (given, id, language) in [
            (json!("af_heart"), "af_heart", None),
            (json!({ "id": "alloy", "name": "Alloy" }), "alloy", None),
            (
                json!({ "name": "id-ID-ArdiNeural", "gender": "Male", "language": "id-ID" }),
                "id-ID-ArdiNeural",
                Some("id-ID"),
            ),
        ] {
            let read = voice(&given).unwrap();
            assert_eq!((read.id.as_str(), read.language.as_deref()), (id, language));
        }
        assert!(voice(&json!({ "gender": "Male" })).is_none());
    }
}

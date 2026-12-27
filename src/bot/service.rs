//! The programs that can answer: how each one is asked, and what its answer means.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use reqwest::{Client, RequestBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::say::{Pick, Say, file, kind_of, read, text_of};
use crate::core::now;

/// The program that answers. `type` says which one.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Service {
    /// Lives in the gateway itself and shows what a bot can do. It needs no address and no key.
    Practice {},
    /// Your own program. It gets a POST with the message as JSON, and answers with a text, or with JSON such as
    /// `{"text": "Hello"}` or `{"messages": [...]}` with any kind of message in it.
    Http {
        url: String,
        /// Sent as `Authorization: Bearer`. Never shown again.
        #[serde(default)]
        key: Option<String>,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
    /// A workflow of n8n: the address of its Chat Trigger or of a Webhook node.
    N8n {
        url: String,
        /// For basic authentication.
        #[serde(default)]
        user: Option<String>,
        /// The password for basic authentication, or a bearer token when there is no `user`. Never shown again.
        #[serde(default)]
        key: Option<String>,
    },
    /// A flow of Typebot.
    Typebot {
        /// Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`.
        url: String,
        /// The public name of the flow: the last part of its address.
        typebot: String,
    },
    /// An app of Dify.
    Dify {
        /// Such as `https://api.dify.ai/v1`.
        url: String,
        /// The API key of the app. Never shown again.
        #[serde(default)]
        key: Option<String>,
        #[serde(default)]
        app: DifyApp,
        /// The input of a workflow or completion app that takes the message. `query` when left out.
        #[serde(default)]
        input: Option<String>,
        /// The output of a workflow that holds the answer. Its first text when left out.
        #[serde(default)]
        output: Option<String>,
    },
    /// A chatflow or agentflow of Flowise.
    Flowise {
        /// The address of the prediction: `https://…/api/v1/prediction/…`.
        url: String,
        #[serde(default)]
        key: Option<String>,
    },
    /// OpenAI, and every server that speaks like it: Azure, Gemini, Groq, Mistral, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio.
    Openai {
        /// `https://api.openai.com/v1` when left out.
        #[serde(default)]
        url: Option<String>,
        #[serde(default)]
        key: Option<String>,
        #[serde(default)]
        model: String,
        /// Who the bot is and what it knows. Places such as `{{name}}` are filled in.
        #[serde(default)]
        instructions: String,
        #[serde(default)]
        api: OpenaiApi,
        /// How many earlier messages of the conversation it reads each time. 20 when left out.
        #[serde(default)]
        remember: Option<u32>,
        /// Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`.
        #[serde(default)]
        more: Map<String, Value>,
        /// What the bot may ask your programs while it thinks of an answer.
        #[serde(default)]
        tools: Vec<Tool>,
        /// Let the bot hand the chat to a person by itself.
        #[serde(default)]
        may_call_person: bool,
    },
    /// A flow of Langflow.
    Langflow {
        /// The address of the run: `https://…/api/v1/run/…`.
        url: String,
        #[serde(default)]
        key: Option<String>,
    },
    /// An agent that speaks the Agent2Agent protocol (A2A), such as one of Evo AI.
    A2a {
        url: String,
        /// Sent as `x-api-key` and as a bearer token. Never shown again.
        #[serde(default)]
        key: Option<String>,
    },
    /// An agent of Dialogflow, ES or CX.
    Dialogflow {
        /// The key file of a service account, as text. Never shown again.
        #[serde(default)]
        key: Option<String>,
        /// For CX: `projects/…/locations/…/agents/…`. Leave it out for ES.
        #[serde(default)]
        agent: Option<String>,
        /// Such as `en` or `id`. `en` when left out.
        #[serde(default)]
        language: Option<String>,
        /// Another address of the API.
        #[serde(default)]
        url: Option<String>,
    },
    /// An agent of Voiceflow.
    Voiceflow {
        #[serde(default)]
        key: Option<String>,
        /// `production` when left out.
        #[serde(default)]
        version: Option<String>,
        #[serde(default)]
        url: Option<String>,
    },
    /// A bot of Botpress, through its Chat integration.
    Botpress {
        /// The webhook address of the Chat integration: `https://chat.botpress.cloud/…`.
        url: String,
    },
    /// A bot of Rasa, through its REST channel.
    Rasa {
        /// Such as `https://rasa.example.com`.
        url: String,
        /// The token of the server, when it has one.
        #[serde(default)]
        key: Option<String>,
    },
    /// A bot of the Microsoft Bot Framework or Copilot Studio, through Direct Line.
    DirectLine {
        /// The secret of the Direct Line channel. Never shown again.
        #[serde(default)]
        key: Option<String>,
        #[serde(default)]
        url: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DifyApp {
    /// A chatbot, an agent or a chatflow.
    #[default]
    Chat,
    Workflow,
    Completion,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OpenaiApi {
    /// `/chat/completions`, which every such server has.
    #[default]
    Chat,
    /// `/responses`, for the tools and saved prompts of OpenAI.
    Responses,
}

/// A question the bot may ask one of your programs.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// Letters, digits and `_`, such as `find_order`.
    pub name: String,
    /// When to use it, for the bot.
    pub description: String,
    /// JSON Schema of what the bot has to fill in.
    #[serde(default)]
    pub parameters: Map<String, Value>,
    /// Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot.
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

impl Default for Service {
    fn default() -> Self {
        Self::Http { url: String::new(), key: None, headers: BTreeMap::new() }
    }
}

/// A file somebody sent to the bot.
#[derive(Debug, Clone)]
pub struct Given {
    /// `image`, `video`, `audio` or `document`.
    pub kind: &'static str,
    pub name: String,
    pub mime: String,
    pub path: PathBuf,
    pub size: u64,
    /// Where the service can fetch it.
    pub link: Option<String>,
}

/// Larger files are named to the bot and not sent along.
const MOST: u64 = 20 * 1024 * 1024;

impl Given {
    pub async fn data(&self) -> Option<String> {
        if self.size > MOST {
            return None;
        }
        Some(format!("data:{};base64,{}", self.mime, STANDARD.encode(tokio::fs::read(&self.path).await.ok()?)))
    }
}

/// What somebody wrote, ready for a service.
#[derive(Debug, Clone, Default)]
pub struct Turn {
    /// Names this conversation. A new one starts when the last one ended.
    pub talk: String,
    /// The first words of a conversation.
    pub first: bool,
    pub text: String,
    /// What the service gave with the answer that was picked.
    pub picked: Option<Value>,
    pub files: Vec<Given>,
    /// Who writes, from which number, and your own variables.
    pub about: Map<String, Value>,
    /// Earlier messages of this conversation, the oldest first: whether it was our side, and the words.
    pub before: Vec<(bool, String)>,
}

pub type Answer = Result<Vec<Say>, String>;

/// What a service said that is not an answer.
pub async fn refused(answer: reqwest::Response) -> String {
    let status = answer.status();
    let text = answer.text().await.unwrap_or_default();
    let found = serde_json::from_str::<Value>(&text).ok().and_then(|v| {
        let inner = if v["error"].is_object() { &v["error"] } else { &v };
        ["message", "detail", "error", "description"].iter().find_map(|n| inner[*n].as_str().map(str::to_owned))
    });
    let why: String = found.unwrap_or(text).trim().chars().take(300).collect();
    format!("{status}{}{why}", if why.is_empty() { "" } else { ": " })
}

/// What went wrong, for a person. The code itself looks at the status in front.
pub fn plainly(why: String) -> String {
    if why.starts_with(|c: char| c.is_ascii_digit()) {
        return format!("The program of the bot answered with an error, {why}");
    }
    why
}

pub fn unreachable(e: &reqwest::Error) -> String {
    let place = e.url().and_then(|u| Some((u.host_str()?.to_owned(), u.port())));
    let place = place.map_or("there".into(), |(host, port)| match port {
        Some(port) => format!("at {host}:{port}"),
        None => format!("at {host}"),
    });
    if e.is_timeout() {
        return format!("No answer came {place} in time. Look whether the program of the bot is busy or stuck.");
    }
    let why = crate::webhook::cause(e);
    let Some(why) = why.strip_prefix("The receiver could not be reached: ") else { return why };
    let why = why.split(" (os error").next().unwrap_or(why);
    format!("Nothing answers {place}. Check that the program of the bot runs and that the address is right. ({why})")
}

pub async fn ask(request: RequestBuilder) -> Result<String, String> {
    let answer = request.send().await.map_err(|e| unreachable(&e))?;
    if !answer.status().is_success() {
        return Err(refused(answer).await);
    }
    answer.text().await.map_err(|e| unreachable(&e))
}

pub async fn ask_json(request: RequestBuilder) -> Result<Value, String> {
    let text = ask(request).await?;
    serde_json::from_str(&text).map_err(|_| {
        let start: String = text.trim().chars().take(80).collect();
        format!("This is no JSON, so the address is probably not the one of the API. It begins with \"{start}\".")
    })
}

pub fn post(http: &Client, url: &str, body: &Value) -> RequestBuilder {
    http.post(url).header("content-type", "application/json").body(body.to_string())
}

pub fn with_key(request: RequestBuilder, key: Option<&String>) -> RequestBuilder {
    match key {
        Some(key) => request.bearer_auth(key),
        None => request,
    }
}

/// A form with one file in it, as a browser sends it.
pub fn with_form(
    request: RequestBuilder,
    fields: &[(&str, &str)],
    (name, mime, bytes): (&str, &str, &[u8]),
) -> RequestBuilder {
    let edge = format!("wavepost-{}", uuid::Uuid::new_v4().simple());
    let mut form = Vec::with_capacity(bytes.len() + 1024);
    for (name, value) in fields {
        let part = format!("--{edge}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n");
        form.extend_from_slice(part.as_bytes());
    }
    let name = name.replace(['"', '\r', '\n'], "_");
    let head = format!(
        "--{edge}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: {mime}\r\n\r\n"
    );
    form.extend_from_slice(head.as_bytes());
    form.extend_from_slice(bytes);
    form.extend_from_slice(format!("\r\n--{edge}--\r\n").as_bytes());
    request.header("content-type", format!("multipart/form-data; boundary={edge}")).body(form)
}

/// The address of the API, also when somebody copied it with a slash or a path at its end.
pub fn base<'a>(url: &'a str, ends: &[&str]) -> &'a str {
    let mut url = url.trim().trim_end_matches('/');
    for end in ends {
        url = url.strip_suffix(end).unwrap_or(url).trim_end_matches('/');
    }
    url
}

fn safe(part: &str) -> String {
    percent_encoding::utf8_percent_encode(part, percent_encoding::NON_ALPHANUMERIC).to_string()
}

impl Service {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Practice {} => "practice",
            Self::Http { .. } => "http",
            Self::N8n { .. } => "n8n",
            Self::Typebot { .. } => "typebot",
            Self::Dify { .. } => "dify",
            Self::Flowise { .. } => "flowise",
            Self::Openai { .. } => "openai",
            Self::Langflow { .. } => "langflow",
            Self::A2a { .. } => "a2a",
            Self::Dialogflow { .. } => "dialogflow",
            Self::Voiceflow { .. } => "voiceflow",
            Self::Botpress { .. } => "botpress",
            Self::Rasa { .. } => "rasa",
            Self::DirectLine { .. } => "direct_line",
        }
    }

    pub fn key(&mut self) -> Option<&mut Option<String>> {
        match self {
            Self::Practice {} | Self::Botpress { .. } | Self::Typebot { .. } => None,
            Self::Http { key, .. }
            | Self::N8n { key, .. }
            | Self::Dify { key, .. }
            | Self::Flowise { key, .. }
            | Self::Openai { key, .. }
            | Self::Langflow { key, .. }
            | Self::A2a { key, .. }
            | Self::Dialogflow { key, .. }
            | Self::Voiceflow { key, .. }
            | Self::Rasa { key, .. }
            | Self::DirectLine { key, .. } => Some(key),
        }
    }

    /// Where the service is.
    pub fn url(&self) -> String {
        match self {
            Self::Practice {} => String::new(),
            Self::Http { url, .. }
            | Self::N8n { url, .. }
            | Self::Typebot { url, .. }
            | Self::Dify { url, .. }
            | Self::Flowise { url, .. }
            | Self::Langflow { url, .. }
            | Self::A2a { url, .. }
            | Self::Botpress { url }
            | Self::Rasa { url, .. } => url.clone(),
            Self::Openai { url, .. } => url.clone().unwrap_or_else(|| "https://api.openai.com/v1".into()),
            Self::Voiceflow { url, .. } => {
                url.clone().unwrap_or_else(|| "https://general-runtime.voiceflow.com".into())
            }
            Self::DirectLine { url, .. } => url.clone().unwrap_or_else(|| "https://directline.botframework.com".into()),
            Self::Dialogflow { url, agent, .. } => url.clone().unwrap_or_else(|| {
                let place = agent.as_deref().and_then(|a| a.split("/locations/").nth(1)?.split('/').next());
                match place.filter(|p| *p != "global") {
                    Some(place) => format!("https://{place}-dialogflow.googleapis.com"),
                    None => "https://dialogflow.googleapis.com".into(),
                }
            }),
        }
    }

    /// Headers of your own, for the program and for the tools of a model, with the place where each stands.
    pub fn header_values(&mut self) -> impl Iterator<Item = ((String, String), &mut String)> {
        let (own, tools) = match self {
            Self::Http { headers, .. } => (Some(headers), None),
            Self::Openai { tools, .. } => (None, Some(tools)),
            _ => (None, None),
        };
        let own = own.into_iter().flatten().map(|(name, v)| ((String::new(), name.clone()), v));
        let tools = tools.into_iter().flatten().flat_map(|t| {
            let tool = t.name.clone();
            t.headers.iter_mut().map(move |(name, v)| ((tool.clone(), name.clone()), v))
        });
        own.chain(tools)
    }

    pub fn header_names(&self) -> impl Iterator<Item = &String> {
        let (own, tools) = match self {
            Self::Http { headers, .. } => (Some(headers), None),
            Self::Openai { tools, .. } => (None, Some(tools)),
            _ => (None, None),
        };
        own.into_iter().flat_map(BTreeMap::keys).chain(tools.into_iter().flatten().flat_map(|t| t.headers.keys()))
    }

    /// How many earlier messages it wants to read each time.
    pub fn remembers(&self) -> Option<u32> {
        match self {
            Self::Openai { remember, .. } => Some(remember.unwrap_or(20).min(200)),
            _ => None,
        }
    }

    /// Whether it can begin a conversation without a word from the person.
    pub fn speaks_first(&self) -> bool {
        matches!(
            self,
            Self::Typebot { .. }
                | Self::Voiceflow { .. }
                | Self::Http { .. }
                | Self::N8n { .. }
                | Self::DirectLine { .. }
        )
    }

    /// Whether its address can be one.
    pub fn check_url(&self) -> Result<(), String> {
        let url = self.url();
        if !reqwest::Url::parse(&url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host()) {
            return Err(format!("service.url: \"{url}\" is not a web address. It begins with https:// or http://."));
        }
        Ok(())
    }

    pub fn check(&self) -> Result<(), String> {
        if matches!(self, Self::Practice {}) {
            return Ok(());
        }
        self.check_url()?;
        match self {
            Self::Typebot { typebot, .. } if typebot.trim().is_empty() => {
                Err("service.typebot: the public name of the flow, the last part of its address.".into())
            }
            Self::Openai { model, more, .. } if model.is_empty() && !more.contains_key("prompt") => {
                Err("service.model: name the model that answers.".into())
            }
            Self::Openai { tools, .. } => tools.iter().try_for_each(|t| {
                let plain =
                    !t.name.is_empty() && t.name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
                let web = t.url.starts_with("http://") || t.url.starts_with("https://");
                if plain && web {
                    Ok(())
                } else {
                    Err(format!("service.tools: \"{}\" needs a plain name and a web address.", t.name))
                }
            }),
            Self::Dialogflow { key: Some(key), .. } => account(key).map(drop),
            _ => Ok(()),
        }
    }

    /// The models a service like OpenAI lists, without those that make only pictures, sound or numbers.
    pub async fn models(&self, http: &Client) -> Result<Vec<String>, String> {
        const OTHERS: [&str; 9] =
            ["embed", "whisper", "tts", "dall-e", "image", "moderation", "transcribe", "realtime", "sora"];
        let Self::Openai { key, .. } = self else { return Ok(Vec::new()) };
        let url = self.url();
        let url = base(&url, &["/chat/completions", "/responses", "/models"]);
        let v = ask_json(with_key(http.get(format!("{url}/models")), key.as_ref())).await?;
        let list = v["data"].as_array().or_else(|| v.as_array()).into_iter().flatten();
        let mut names: Vec<String> = list
            .filter_map(|m| m["id"].as_str())
            .filter(|id| !OTHERS.iter().any(|o| id.to_ascii_lowercase().contains(o)))
            .map(str::to_owned)
            .collect();
        names.sort_unstable();
        names.dedup();
        Ok(names)
    }

    /// Asks the service. `memory` is what it needs to know next time, and lives as long as the conversation.
    pub async fn answer(&self, http: &Client, memory: &mut Map<String, Value>, turn: &Turn) -> Answer {
        match self {
            Self::Practice {} => Ok(practice(turn)),
            Self::Http { url, key, headers } => {
                let mut request = with_key(post(http, url, &asked(turn).await), key.as_ref());
                for (name, value) in headers {
                    request = request.header(name, value);
                }
                Ok(loose(&ask(request).await?))
            }
            Self::N8n { url, user, key } => {
                let mut body = asked(turn).await;
                body["action"] = json!("sendMessage");
                body["sessionId"] = json!(turn.talk);
                body["chatInput"] = json!(turn.text);
                let request = post(http, url, &body);
                let request = match user {
                    Some(user) => request.basic_auth(user, key.as_ref()),
                    None => with_key(request, key.as_ref()),
                };
                Ok(loose(&ask(request).await?))
            }
            Self::Typebot { url, typebot } => super::typebot::answer(http, url, typebot, memory, turn).await,
            Self::Dify { url, key, app, input, output } => {
                dify(
                    http,
                    base(url, &["/chat-messages", "/workflows/run"]),
                    key.as_ref(),
                    *app,
                    (input, output),
                    memory,
                    turn,
                )
                .await
            }
            Self::Flowise { url, key } => {
                let mut uploads = Vec::new();
                for f in &turn.files {
                    uploads.extend(
                        f.data()
                            .await
                            .map(|data| json!({ "data": data, "type": "file", "name": f.name, "mime": f.mime })),
                    );
                }
                let mut body = json!({
                    "question": turn.text,
                    "chatId": turn.talk,
                    "overrideConfig": { "sessionId": turn.talk, "vars": turn.about },
                });
                if !uploads.is_empty() {
                    body["uploads"] = json!(uploads);
                }
                Ok(loose(&ask(with_key(post(http, url, &body), key.as_ref())).await?))
            }
            Self::Openai { .. } => super::model::answer(self, http, turn).await,
            Self::Langflow { url, key } => {
                let body = json!({ "input_value": turn.text, "input_type": "chat", "output_type": "chat", "session_id": turn.talk });
                let mut request = post(http, url, &body);
                if let Some(key) = key {
                    request = request.header("x-api-key", key);
                }
                let v = ask_json(request).await?;
                let runs = v["outputs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|o| o["outputs"].as_array().into_iter().flatten());
                let said = runs.filter_map(|o| {
                    let places = [
                        "/results/message/text",
                        "/results/message/data/text",
                        "/outputs/message/message",
                        "/artifacts/message",
                    ];
                    places.iter().find_map(|p| o.pointer(p)?.as_str().map(str::to_owned))
                });
                Ok(said.map(Say::Text).collect())
            }
            Self::A2a { url, key } => a2a(http, url, key.as_ref(), memory, turn).await,
            Self::Dialogflow { key, agent, language, .. } => {
                let key = key.as_deref().ok_or("service.key: the key file of the service account is missing.")?;
                dialogflow(http, &self.url(), key, agent.as_deref(), language.as_deref().unwrap_or("en"), turn).await
            }
            Self::Voiceflow { key, version, .. } => {
                let url = format!("{}/state/user/{}/interact", base(&self.url(), &[]), safe(&turn.talk));
                let send = |action: Value| {
                    let mut request =
                        post(http, &url, &json!({ "action": action, "state": { "variables": turn.about } }));
                    request = request.header("versionID", version.as_deref().unwrap_or("production"));
                    if let Some(key) = key {
                        request = request.header("authorization", key);
                    }
                    ask_json(request)
                };
                let mut all = Vec::new();
                if turn.first {
                    all = voiceflow(&send(json!({ "type": "launch" })).await?);
                    // The greeting ends in a question that the first message may already answer.
                    if turn.text.is_empty() || all.iter().any(|s| matches!(s, Say::Pick { .. } | Say::End)) {
                        return Ok(all);
                    }
                }
                let action = turn.picked.clone().filter(|p| p["type"].is_string());
                all.extend(voiceflow(
                    &send(action.unwrap_or_else(|| json!({ "type": "text", "payload": turn.text }))).await?,
                ));
                Ok(all)
            }
            Self::Botpress { url } => botpress(http, base(url, &[]), memory, turn).await,
            Self::Rasa { url, key } => {
                let url = format!("{}/webhooks/rest/webhook", base(url, &["/webhooks/rest/webhook"]));
                let message = turn.picked.as_ref().and_then(text_of).unwrap_or_else(|| turn.text.clone());
                let url = key.as_ref().map_or(url.clone(), |key| format!("{url}?token={}", safe(key)));
                let request =
                    post(http, &url, &json!({ "sender": turn.talk, "message": message, "metadata": turn.about }));
                let v = ask_json(request).await?;
                Ok(v.as_array().into_iter().flatten().flat_map(rasa).collect())
            }
            Self::DirectLine { key, .. } => {
                direct_line(http, base(&self.url(), &["/v3/directline"]), key.as_ref(), memory, turn).await
            }
        }
    }
}

/// The answers of the practice bot. No service stands behind them.
fn practice(turn: &Turn) -> Vec<Say> {
    let text = turn.text.trim();
    let say = |text: String| vec![Say::Text(text)];
    match text.to_lowercase().as_str() {
        "menu" => vec![Say::Pick {
            text: "What do you want to know?".into(),
            options: ["Opening hours", "Prices", "Talk to a person"].map(|l| super::say::Pick::new(l, l)).into(),
        }],
        "opening hours" => say("We are open from 7 to 5. This is a sample, your own bot gives your hours.".into()),
        "prices" => say("A cake is 150,000 rupiah. This is a sample, your own bot knows your prices.".into()),
        "person" | "talk to a person" => {
            vec![Say::Text("One moment, a person takes over. The bot is quiet from here on.".into()), Say::Person]
        }
        _ if turn.first => {
            let name = turn.about.get("name").and_then(Value::as_str).unwrap_or_default().trim();
            let hello = if name.is_empty() { "Hello!".into() } else { format!("Hello {name}!") };
            say(format!(
                "{hello} I am a practice bot. Write **menu** to pick an answer, or **person** to ask for a person."
            ))
        }
        _ => say(format!(
            "You wrote: {text}\n\nYour own bot would answer here. Write **menu** or **person** to see more."
        )),
    }
}

/// What an own program and n8n get: the words, who writes, and the files.
async fn asked(turn: &Turn) -> Value {
    let mut turn = turn.clone();
    other_names(&mut turn.about);
    let mut files = Vec::new();
    for f in &turn.files {
        let mut one = json!({ "type": f.kind, "name": f.name, "mime": f.mime, "size": f.size, "url": f.link });
        if let Some((_, data)) = f.data().await.as_deref().and_then(|d| d.split_once(',')) {
            one["base64"] = json!(data);
        }
        files.push(one);
    }
    let mut body = turn.about.clone();
    body.extend([
        ("text".to_owned(), json!(turn.text)),
        ("conversation".to_owned(), json!(turn.talk)),
        ("first".to_owned(), json!(turn.first)),
        ("picked".to_owned(), json!(turn.picked)),
        ("files".to_owned(), json!(files)),
    ]);
    Value::Object(body)
}

/// The names Evolution API gave these values, so that a flow made for it runs here unchanged.
pub fn other_names(about: &mut Map<String, Value>) {
    for (theirs, ours) in [
        ("remoteJid", "chat"),
        ("pushName", "name"),
        ("instanceName", "device"),
        ("keyId", "message_id"),
        ("messageType", "message_type"),
    ] {
        if let Some(value) = about.get(ours).cloned() {
            about.entry(theirs).or_insert(value);
        }
    }
}

/// JSON, the lines of a stream, or plain words.
fn loose(text: &str) -> Vec<Say> {
    let text = text.trim();
    if let Ok(v) = serde_json::from_str::<Value>(text) {
        return read(&v);
    }
    // n8n writes one JSON object for each piece when a workflow answers as a stream.
    let lines: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l.trim()).ok()).collect();
    if lines.iter().any(|l| l["type"] == "item") {
        let whole: String =
            lines.iter().filter(|l| l["type"] == "item").filter_map(|l| l["content"].as_str()).collect();
        return loose(&whole);
    }
    if text.is_empty() || text.starts_with("<!") || text.starts_with("<html") {
        return Vec::new();
    }
    vec![Say::Text(text.into())]
}

/// The events of a stream that ended.
fn events(text: &str) -> impl Iterator<Item = Value> {
    text.lines().filter_map(|l| serde_json::from_str(l.strip_prefix("data:")?.trim()).ok())
}

async fn dify(
    http: &Client,
    url: &str,
    key: Option<&String>,
    app: DifyApp,
    (input, output): (&Option<String>, &Option<String>),
    memory: &mut Map<String, Value>,
    turn: &Turn,
) -> Answer {
    let user = turn.about.get("phone").and_then(text_of).unwrap_or_else(|| turn.talk.clone());
    let mut files = Vec::new();
    for f in turn.files.iter().filter(|f| f.size <= MOST) {
        let Ok(bytes) = tokio::fs::read(&f.path).await else { continue };
        let request =
            with_form(http.post(format!("{url}/files/upload")), &[("user", &user)], (&f.name, &f.mime, &bytes));
        // An app that takes no files still gets the words.
        if let Ok(kept) = ask_json(with_key(request, key)).await {
            files.push(json!({ "type": f.kind, "transfer_method": "local_file", "upload_file_id": kept["id"] }));
        }
    }
    let mut inputs = turn.about.clone();
    let words = if turn.text.is_empty() { "…" } else { &turn.text };
    let mut body = json!({ "user": user, "response_mode": "streaming" });
    if !files.is_empty() {
        body["files"] = json!(files);
    }
    let path = match app {
        DifyApp::Chat => {
            body["query"] = json!(words);
            if let Some(id) = memory.get("conversation") {
                body["conversation_id"] = id.clone();
            }
            "chat-messages"
        }
        DifyApp::Workflow | DifyApp::Completion => {
            inputs.insert(input.clone().unwrap_or_else(|| "query".into()), json!(words));
            if app == DifyApp::Workflow { "workflows/run" } else { "completion-messages" }
        }
    };
    body["inputs"] = Value::Object(inputs);
    let to = format!("{url}/{path}");
    let stream = match ask(with_key(post(http, &to, &body), key)).await {
        // Dify forgets a conversation that somebody deleted there.
        Err(e) if e.starts_with("404") && body.get("conversation_id").is_some() => {
            body.as_object_mut().map(|b| b.remove("conversation_id"));
            ask(with_key(post(http, &to, &body), key)).await?
        }
        other => other?,
    };
    let (mut words, mut all, mut outputs) = (String::new(), Vec::new(), Value::Null);
    // A server that does not stream answers with one object.
    let single = serde_json::from_str::<Value>(&stream).ok().map(|mut v| {
        if v["event"].is_null() || v["event"] == "message" {
            v["event"] = json!(if v["data"]["outputs"].is_object() { "workflow_finished" } else { "message" });
        }
        v
    });
    for e in single.into_iter().chain(events(&stream)) {
        if let Some(id) = e["conversation_id"].as_str().filter(|id| !id.is_empty()) {
            memory.insert("conversation".into(), json!(id));
        }
        match e["event"].as_str().unwrap_or_default() {
            "message" | "agent_message" => words.push_str(e["answer"].as_str().unwrap_or_default()),
            "message_replace" => words = e["answer"].as_str().unwrap_or_default().into(),
            "message_file" if e["belongs_to"] != "user" => {
                if let Some(link) = e["url"].as_str() {
                    // Dify leaves out its own host.
                    let host = reqwest::Url::parse(url).ok().and_then(|u| u.join(link).ok());
                    all.push(file(
                        host.as_ref().map_or(link, reqwest::Url::as_str),
                        e["type"].as_str().unwrap_or("image"),
                        None,
                    ));
                }
            }
            "workflow_finished" => {
                if let Some(why) = e["data"]["error"].as_str().filter(|e| !e.is_empty()) {
                    return Err(why.into());
                }
                outputs = e["data"]["outputs"].clone();
            }
            "error" => return Err(e["message"].as_str().unwrap_or("Dify could not answer.").into()),
            _ => {}
        }
    }
    if app == DifyApp::Workflow {
        let found = match output {
            Some(name) => outputs.get(name).cloned(),
            None => outputs.as_object().and_then(|o| {
                let named = ["answer", "output", "text", "result"].iter().find_map(|n| o.get(*n));
                named.or_else(|| o.values().find(|v| v.is_string())).cloned()
            }),
        };
        all.extend(found.iter().flat_map(read));
    } else if !words.trim().is_empty() {
        all.insert(0, Say::Text(words));
    }
    Ok(all)
}

async fn a2a(http: &Client, url: &str, key: Option<&String>, memory: &mut Map<String, Value>, turn: &Turn) -> Answer {
    let mut parts = vec![json!({ "kind": "text", "type": "text", "text": turn.text })];
    for f in &turn.files {
        if let Some((_, data)) = f.data().await.as_deref().and_then(|d| d.split_once(',')) {
            let one = json!({ "name": f.name, "mimeType": f.mime, "bytes": data });
            parts.push(json!({ "kind": "file", "type": "file", "file": one }));
        }
    }
    let context = memory.get("context").cloned().unwrap_or_else(|| json!(turn.talk));
    let call = |method: &str, params: Value, version: Option<&str>| {
        let body =
            json!({ "jsonrpc": "2.0", "id": uuid::Uuid::new_v4().to_string(), "method": method, "params": params });
        let mut request = post(http, url, &body);
        if let Some(key) = key {
            request = request.header("x-api-key", key).bearer_auth(key);
        }
        if let Some(version) = version {
            request = request.header("A2A-Version", version);
        }
        ask_json(request)
    };
    let id = uuid::Uuid::new_v4().to_string();
    let mut message =
        json!({ "kind": "message", "role": "user", "messageId": id, "contextId": context, "parts": parts });
    if let Some(task) = memory.remove("task") {
        message["taskId"] = task;
    }
    let mut answer =
        call("message/send", json!({ "contextId": context, "message": message, "metadata": turn.about }), None).await?;
    let new = answer["error"]["code"] == -32601 || answer["error"]["code"] == -32009;
    if new {
        // Version 1.0 of the protocol has other names for the same things.
        let slim: Vec<_> = parts
            .iter()
            .map(|p| match p["file"].as_object() {
                Some(f) => json!({ "raw": f["bytes"], "filename": f["name"], "mediaType": f["mimeType"] }),
                None => json!({ "text": p["text"] }),
            })
            .collect();
        let message = json!({ "role": "ROLE_USER", "messageId": id, "contextId": context, "parts": slim });
        answer = call("SendMessage", json!({ "message": message, "metadata": turn.about }), Some("1.0")).await?;
    }
    for _ in 0..60 {
        if let Some(why) = answer["error"]["message"].as_str() {
            return Err(why.into());
        }
        let mut result = answer["result"].take();
        for wrap in ["task", "message"] {
            if result[wrap].is_object() && result["status"].is_null() && result["parts"].is_null() {
                result = result[wrap].take();
            }
        }
        if let Some(id) = result["contextId"].as_str() {
            memory.insert("context".into(), json!(id));
        }
        let state = result["status"]["state"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .replace("task_state_", "")
            .replace('_', "-");
        if matches!(state.as_str(), "submitted" | "working") {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let (method, version) = if new { ("GetTask", Some("1.0")) } else { ("tasks/get", None) };
            answer = call(method, json!({ "id": result["id"] }), version).await?;
            continue;
        }
        if state == "input-required" {
            memory.insert("task".into(), result["id"].clone());
        }
        let said = |parts: &Value| -> Vec<Say> {
            let parts = parts.as_array().into_iter().flatten();
            parts
                .filter_map(|p| {
                    let link = p["file"]["uri"].as_str().or_else(|| p["url"].as_str());
                    let mime = p["file"]["mimeType"].as_str().or_else(|| p["mediaType"].as_str()).unwrap_or_default();
                    let data = p["file"]["bytes"].as_str().or_else(|| p["raw"].as_str());
                    let kind = mime.split('/').next().unwrap_or_default();
                    match (p["text"].as_str(), link, data) {
                        (Some(text), _, _) => Some(Say::Text(text.into())),
                        (_, Some(link), _) => Some(file(link, kind, None)),
                        (_, _, Some(data)) => Some(file(
                            &format!("data:{mime};base64,{data}"),
                            if kind.is_empty() { "document" } else { kind },
                            None,
                        )),
                        _ => None,
                    }
                })
                .collect()
        };
        let made: Vec<_> =
            result["artifacts"].as_array().into_iter().flatten().flat_map(|a| said(&a["parts"])).collect();
        let all = [made, said(&result["parts"]), said(&result["status"]["message"]["parts"])]
            .into_iter()
            .find(|a| !a.is_empty());
        if state == "failed" || state == "rejected" {
            let why = all.into_iter().flatten().find_map(|s| if let Say::Text(t) = s { Some(t) } else { None });
            return Err(why.unwrap_or_else(|| "The agent could not do it.".into()));
        }
        return Ok(all.unwrap_or_default());
    }
    Err("The agent is still working after a minute.".into())
}

struct Account {
    project: String,
    email: String,
    key: Vec<u8>,
    token_url: String,
}

fn account(text: &str) -> Result<Account, String> {
    let bad = |what: &str| format!("service.key: this is not the key file of a service account. {what}");
    let v: Value = serde_json::from_str(text).map_err(|_| bad("It has to be the whole JSON file."))?;
    let of = |name: &str| v[name].as_str().map(str::to_owned).ok_or_else(|| bad(&format!("\"{name}\" is missing.")));
    let pem = of("private_key")?;
    let body: String = pem.lines().filter(|l| !l.starts_with("-----")).collect();
    let key = STANDARD.decode(body.trim()).map_err(|_| bad("Its private key cannot be read."))?;
    let token_url = v["token_uri"].as_str().unwrap_or("https://oauth2.googleapis.com/token").to_owned();
    Ok(Account { project: of("project_id")?, email: of("client_email")?, key, token_url })
}

async fn google(http: &Client, account: &Account) -> Result<String, String> {
    use aws_lc_rs::{rand::SystemRandom, rsa::KeyPair, signature::RSA_PKCS1_SHA256};
    let at = now();
    let part = |v: Value| URL_SAFE_NO_PAD.encode(v.to_string());
    let claims = json!({
        "iss": account.email, "aud": account.token_url, "iat": at, "exp": at + 3600,
        "scope": "https://www.googleapis.com/auth/dialogflow https://www.googleapis.com/auth/cloud-platform",
    });
    let mut token = format!("{}.{}", part(json!({ "alg": "RS256", "typ": "JWT" })), part(claims));
    let pair = KeyPair::from_pkcs8(&account.key).map_err(|_| "service.key: its private key cannot be used.")?;
    let mut signature = vec![0; pair.public_modulus_len()];
    pair.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), token.as_bytes(), &mut signature)
        .map_err(|_| "service.key: its private key cannot sign.")?;
    token = format!("{token}.{}", URL_SAFE_NO_PAD.encode(signature));
    let form = [("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"), ("assertion", &token)];
    let body = serde_urlencoded::to_string(form).map_err(|e| e.to_string())?;
    let request = http.post(&account.token_url).header("content-type", "application/x-www-form-urlencoded").body(body);
    let v = ask_json(request).await?;
    v["access_token"].as_str().map(str::to_owned).ok_or_else(|| "Google gave no access token.".into())
}

async fn dialogflow(http: &Client, url: &str, key: &str, agent: Option<&str>, language: &str, turn: &Turn) -> Answer {
    let account = account(key)?;
    let token = google(http, &account).await?;
    let url = base(url, &[]);
    // Dialogflow cuts a text at 256 letters by refusing it.
    let words: String = turn.text.chars().take(256).collect();
    let (to, body) = match agent {
        Some(agent) => (
            format!("{url}/v3/{}/sessions/{}:detectIntent", agent.trim_matches('/'), safe(&turn.talk)),
            json!({ "queryInput": { "text": { "text": words }, "languageCode": language }, "queryParams": { "parameters": turn.about } }),
        ),
        None => (
            format!("{url}/v2/projects/{}/agent/sessions/{}:detectIntent", account.project, safe(&turn.talk)),
            json!({ "queryInput": { "text": { "text": words, "languageCode": language } }, "queryParams": { "payload": turn.about } }),
        ),
    };
    let v = ask_json(post(http, &to, &body).bearer_auth(token)).await?;
    let result = &v["queryResult"];
    let mut all = Vec::new();
    for m in
        result["responseMessages"].as_array().or_else(|| result["fulfillmentMessages"].as_array()).into_iter().flatten()
    {
        // Messages for another channel, such as Slack.
        if m["platform"].as_str().is_some_and(|p| p != "PLATFORM_UNSPECIFIED") {
            continue;
        }
        let words =
            m["text"]["text"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|t| !t.is_empty());
        all.extend(words.map(|t| Say::Text(t.into())));
        if let Some(link) = m["image"]["imageUri"].as_str() {
            all.push(file(link, "image", m["image"]["accessibilityText"].as_str().map(str::to_owned)));
        }
        let quick = m["quickReplies"]["quickReplies"].as_array().into_iter().flatten().filter_map(Value::as_str);
        let mut options: Vec<_> = quick.map(|t| Pick::new(t, t)).collect();
        for rich in m["payload"]["richContent"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|r| r.as_array().into_iter().flatten())
        {
            options.extend(
                rich["options"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|o| o["text"].as_str())
                    .map(|t| Pick::new(t, t)),
            );
            if let Some(link) = rich["rawUrl"].as_str() {
                all.push(file(link, "image", rich["accessibilityText"].as_str().map(str::to_owned)));
            }
        }
        if !options.is_empty() {
            all.push(Say::Pick { text: m["quickReplies"]["title"].as_str().unwrap_or_default().into(), options });
        }
        if m["payload"].is_object() && m["payload"]["richContent"].is_null() {
            all.extend(read(&m["payload"]));
        }
        if m["liveAgentHandoff"].is_object() {
            all.push(Say::Person);
        }
        if m["endInteraction"].is_object() {
            all.push(Say::End);
        }
    }
    if all.is_empty() {
        all.extend(result["fulfillmentText"].as_str().filter(|t| !t.is_empty()).map(|t| Say::Text(t.into())));
    }
    Ok(all)
}

fn voiceflow(traces: &Value) -> Vec<Say> {
    let mut all = Vec::new();
    let buttons = |list: &Value| -> Vec<Pick> {
        let list = list.as_array().into_iter().flatten();
        list.filter_map(|b| {
            let label = b["name"].as_str().or_else(|| b["request"]["payload"]["label"].as_str())?;
            Some(Pick::new(label, b["request"].clone()))
        })
        .collect()
    };
    for t in traces.as_array().or_else(|| traces["trace"].as_array()).into_iter().flatten() {
        let p = &t["payload"];
        match t["type"].as_str().unwrap_or_default() {
            "text" | "speak" => {
                all.extend(p["message"].as_str().filter(|m| !m.trim().is_empty()).map(|m| Say::Text(m.into())))
            }
            "visual" => all.extend(p["image"].as_str().map(|link| file(link, "image", None))),
            "audio" => all.extend(p["src"].as_str().map(|link| file(link, "audio", None))),
            "cardV2" | "carousel" => {
                let cards = p["cards"].as_array().cloned().unwrap_or_else(|| vec![p.clone()]);
                for card in cards {
                    let about = card["description"]["text"].as_str().unwrap_or_default();
                    let text = format!("**{}**\n{about}", card["title"].as_str().unwrap_or_default()).trim().to_owned();
                    match card["imageUrl"].as_str().filter(|l| !l.is_empty()) {
                        Some(link) => all.push(file(link, "image", Some(text))),
                        None => all.push(Say::Text(text)),
                    }
                    let options = buttons(&card["buttons"]);
                    if !options.is_empty() {
                        all.push(Say::Pick { text: String::new(), options });
                    }
                }
            }
            "choice" => {
                let options = buttons(&p["buttons"]);
                if !options.is_empty() {
                    all.push(Say::Pick { text: String::new(), options });
                }
            }
            "end" => all.push(Say::End),
            _ => {}
        }
    }
    all
}

fn rasa(m: &Value) -> Vec<Say> {
    let mut all = Vec::new();
    if let Some(link) = m["image"].as_str() {
        all.push(file(link, "image", None));
    }
    if let Some(link) = m["attachment"].as_str().or_else(|| m["attachment"]["payload"]["src"].as_str()) {
        all.push(file(link, m["attachment"]["type"].as_str().unwrap_or_default(), None));
    }
    let text = m["text"].as_str().unwrap_or_default().to_owned();
    let options: Vec<_> = m["buttons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| Some(Pick::new(b["title"].as_str()?, b["payload"].as_str().unwrap_or(b["title"].as_str()?))))
        .collect();
    if !options.is_empty() {
        all.push(Say::Pick { text, options });
    } else if !text.is_empty() {
        all.push(Say::Text(text));
    }
    if m["custom"].is_object() {
        all.extend(read(&m["custom"]));
    }
    all
}

/// Services that answer whenever they are ready: looks for new messages until it is quiet after the first one.
async fn listen<F: Future<Output = Result<Vec<Value>, String>>>(
    mut look: impl FnMut() -> F,
) -> Result<Vec<Value>, String> {
    let (mut all, mut quiet, mut seen) = (Vec::new(), 0, HashSet::new());
    for turn in 0..120_u32 {
        tokio::time::sleep(Duration::from_millis(if turn < 10 { 300 } else { 750 })).await;
        let mut new = look().await?;
        new.retain(|m| seen.insert(m["id"].to_string()));
        quiet = if new.is_empty() { quiet + 1 } else { 0 };
        all.extend(new);
        if !all.is_empty() && quiet >= 4 {
            break;
        }
    }
    Ok(all)
}

async fn botpress(http: &Client, url: &str, memory: &mut Map<String, Value>, turn: &Turn) -> Answer {
    let user = |request: RequestBuilder, key: &Value| request.header("x-user-key", key.as_str().unwrap_or_default());
    if !memory.contains_key("key") {
        let name = turn.about.get("name").cloned().unwrap_or_default();
        let made = ask_json(post(http, &format!("{url}/users"), &json!({ "name": name }))).await?;
        let key = made["key"].clone();
        let talk = ask_json(user(post(http, &format!("{url}/conversations"), &json!({})), &key)).await?;
        memory.insert("user".into(), made["user"]["id"].clone());
        memory.insert("conversation".into(), talk["conversation"]["id"].clone());
        memory.insert("key".into(), key);
    }
    let (me, talk, key) = (memory["user"].clone(), memory["conversation"].clone(), memory["key"].clone());
    let words = turn.picked.as_ref().and_then(text_of).unwrap_or_else(|| turn.text.clone());
    let body = json!({ "conversationId": talk, "payload": { "type": "text", "text": words } });
    let sent = ask_json(user(post(http, &format!("{url}/messages"), &body), &key)).await?;
    let own = sent["message"]["id"].clone();
    let since = sent["message"]["createdAt"].as_str().unwrap_or_default().to_owned();
    let to = format!("{url}/conversations/{}/messages", talk.as_str().unwrap_or_default());
    let found = listen(|| {
        let request = user(http.get(&to), &key);
        let (me, since, own) = (me.clone(), since.clone(), own.clone());
        async move {
            let v = ask_json(request).await?;
            let mut new: Vec<Value> = v["messages"].as_array().cloned().unwrap_or_default();
            new.retain(|m| {
                m["userId"] != me && m["createdAt"].as_str().unwrap_or("~") >= since.as_str() && m["id"] != own
            });
            // The newest comes first.
            new.reverse();
            Ok(new)
        }
    });
    let mut all = Vec::new();
    for m in found.await? {
        let p = &m["payload"];
        let one = match p["type"].as_str().unwrap_or_default() {
            "text" | "markdown" => read(&json!({ "text": p["text"].as_str().or_else(|| p["markdown"].as_str()) })),
            kind @ ("image" | "audio" | "video" | "file") => {
                let link = ["imageUrl", "audioUrl", "videoUrl", "fileUrl"]
                    .iter()
                    .find_map(|n| p[*n].as_str())
                    .unwrap_or_default();
                vec![file(link, kind, p["title"].as_str().map(str::to_owned))]
            }
            "choice" | "dropdown" => read(&json!({ "text": p["text"], "options": p["options"] })),
            "location" => vec![Say::Content(Box::new(crate::content::Content::Location {
                latitude: p["latitude"].as_f64().unwrap_or_default(),
                longitude: p["longitude"].as_f64().unwrap_or_default(),
                name: p["title"].as_str().map(str::to_owned),
                address: p["address"].as_str().map(str::to_owned),
                url: None,
                picture: None,
            }))],
            _ => read(p),
        };
        all.extend(one);
    }
    Ok(all)
}

async fn direct_line(
    http: &Client,
    url: &str,
    key: Option<&String>,
    memory: &mut Map<String, Value>,
    turn: &Turn,
) -> Answer {
    let key = key.ok_or("service.key: the secret of the Direct Line channel is missing.")?;
    let api = format!("{url}/v3/directline/conversations");
    let from = turn.about.get("phone").and_then(text_of).unwrap_or_else(|| turn.talk.clone());
    if !memory.contains_key("conversation") {
        let made = ask_json(post(http, &api, &json!({})).bearer_auth(key)).await?;
        memory.insert("conversation".into(), made["conversationId"].clone());
    }
    let to = format!("{api}/{}/activities", memory["conversation"].as_str().unwrap_or_default());
    let person = json!({ "id": from, "name": turn.about.get("name") });
    let mut body = if turn.text.is_empty() {
        json!({ "type": "event", "name": "startConversation", "from": person })
    } else {
        json!({ "type": "message", "text": turn.text, "from": person, "channelData": turn.about })
    };
    let mut files = Vec::new();
    for f in &turn.files {
        files.extend(f.data().await.map(|data| json!({ "contentType": f.mime, "contentUrl": data, "name": f.name })));
    }
    if !files.is_empty() {
        body["attachments"] = json!(files);
    }
    ask(post(http, &to, &body).bearer_auth(key)).await?;
    let mark = parking_lot::Mutex::new(memory.get("watermark").and_then(text_of));
    let found = listen(|| {
        let since = mark.lock().as_ref().map_or(String::new(), |mark| format!("?watermark={}", safe(mark)));
        let request = http.get(format!("{to}{since}")).bearer_auth(key);
        let (mark, from) = (&mark, &from);
        async move {
            let v = ask_json(request).await?;
            *mark.lock() = v["watermark"].as_str().map(str::to_owned);
            let mut new: Vec<Value> = v["activities"].as_array().cloned().unwrap_or_default();
            new.retain(|a| {
                a["from"]["id"] != from.as_str()
                    && matches!(a["type"].as_str(), Some("message" | "endOfConversation" | "handoff"))
            });
            Ok(new)
        }
    });
    let found = found.await?;
    memory.insert("watermark".into(), json!(mark.into_inner()));
    let mut all = Vec::new();
    for a in found {
        match a["type"].as_str() {
            Some("endOfConversation") => all.push(Say::End),
            Some("handoff") => all.push(Say::Person),
            _ => {
                let actions = a["suggestedActions"]["actions"].as_array().into_iter().flatten();
                let mut options: Vec<_> = actions
                    .filter_map(|b| {
                        Some(Pick::new(b["title"].as_str()?, b["value"].as_str().unwrap_or(b["title"].as_str()?)))
                    })
                    .collect();
                let mut words = a["text"].as_str().unwrap_or_default().to_owned();
                for card in a["attachments"].as_array().into_iter().flatten() {
                    match card["contentUrl"].as_str() {
                        Some(link) => {
                            let kind =
                                card["contentType"].as_str().and_then(|t| t.split('/').next()).unwrap_or_default();
                            all.push(file(
                                link,
                                kind,
                                card["name"].as_str().filter(|_| kind_of(link) == "document").map(str::to_owned),
                            ));
                        }
                        None => {
                            let c = &card["content"];
                            for part in [&c["title"], &c["subtitle"], &c["text"]].into_iter().filter_map(|p| p.as_str())
                            {
                                words = format!("{words}\n{part}").trim().to_owned();
                            }
                            all.extend(c["images"][0]["url"].as_str().map(|link| file(link, "image", None)));
                            let buttons = c["buttons"].as_array().into_iter().flatten();
                            options.extend(
                                buttons.filter_map(|b| Some(Pick::new(b["title"].as_str()?, b["value"].clone()))),
                            );
                        }
                    }
                }
                if !options.is_empty() {
                    all.push(Say::Pick { text: words, options });
                } else if !words.trim().is_empty() {
                    all.push(Say::Text(words));
                }
            }
        }
    }
    Ok(all)
}

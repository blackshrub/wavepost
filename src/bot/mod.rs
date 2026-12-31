//! Bots: programs that hold a conversation with the people who write. This says whom a bot talks with, when it stays
//! silent for a person, and what becomes of its answers. How each program is asked is in `service`.

mod model;
pub mod say;
pub mod service;
mod typebot;

use std::collections::HashMap;
use std::sync::{OnceLock, Weak};
use std::time::Duration;

use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension, Row, params};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tokio::sync::Notify;

use crate::chatwoot::words;
use crate::content::{Button, Content, Extras, ListRow, ListSection};
use crate::core::{ApiError, Core, now};
use crate::engine::Inbound;
use crate::ops::types::{Address, Origin, Typing};
use crate::ops::whatsapp::ChatTyping;
use crate::outbox::NewMessage;
use crate::people::number;
use crate::rules::{FRESH, Hours, Match, Where, hears};
use crate::{guard, webhook};
use say::{Pick, Say};
pub use service::Service;
use service::{Given, Turn};

/// A pause without an end.
const EVER: i64 = 253_402_300_799;
/// A bot may wait this long between two messages, and a person this long for its answer.
const LONGEST_WAIT: f64 = 60.0;
const PATIENCE: Duration = Duration::from_secs(180);
const YEAR_OF_MINUTES: i64 = 525_600;

/// How the answers to pick from look in the chat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Choices {
    /// A numbered list in the text. The person writes the number or the words. It works on every phone.
    #[default]
    Numbers,
    /// Buttons for up to three answers, a list for up to ten, numbers for more.
    Buttons,
    List,
    Poll,
}

/// Turns voice messages into text before the bot gets them.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Listen {
    /// A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left
    /// out.
    #[serde(default)]
    pub url: Option<String>,
    /// Never shown again. Left out, the key of the bot counts when both are the same server.
    #[serde(default)]
    pub key: Option<String>,
    /// `whisper-1` when left out.
    #[serde(default)]
    pub model: Option<String>,
    /// Such as `id`. Found by itself when left out.
    #[serde(default)]
    pub language: Option<String>,
}

/// What happens when the person does not answer.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Nudge {
    pub after_minutes: i64,
    /// Sent to the person.
    pub text: Option<String>,
    /// Given to the bot as if the person had written it, so that a flow goes on.
    pub tell_bot: Option<String>,
}

/// A program that answers the people who write to this number.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Wish {
    pub name: String,
    /// The program that answers.
    pub service: Service,
    pub paused: bool,
    /// Words that start it. Empty means every message. Bots with words come before bots without.
    pub words: Vec<String>,
    #[serde(rename = "match")]
    pub how: Match,
    pub chats: Where,
    /// In a group, answer only when somebody mentions this number or replies to it.
    pub only_when_named: bool,
    /// Only these people and groups.
    pub only: Vec<Address>,
    /// Never these people and groups.
    pub except: Vec<Address>,
    /// Stay silent where your side wrote the first message of the last 24 hours.
    pub only_when_they_start: bool,
    pub hours: Option<Hours>,
    /// Give emoji reactions to the bot too.
    pub reactions: bool,
    /// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
    pub collect_seconds: u64,
    /// Show "typing" while the bot thinks.
    pub typing: bool,
    /// Show "typing" for so many seconds before each message of the answer. At most 30.
    pub typing_seconds: u32,
    /// Every paragraph becomes its own message.
    pub split: bool,
    pub choices: Choices,
    pub listen: Option<Listen>,
    /// Whoever writes exactly one of these ends the conversation.
    pub stop_words: Vec<String>,
    /// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
    pub person_words: Vec<String>,
    /// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
    pub pause_words: Vec<String>,
    /// When your side writes exactly one of these in a chat, the bot answers there again.
    pub resume_words: Vec<String>,
    /// Sent when a conversation ends by a word or by silence.
    pub goodbye: Option<String>,
    /// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
    pub ends_after_minutes: i64,
    pub nudge: Option<Nudge>,
    /// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it
    /// goes on at once, -1 means until it is resumed.
    pub quiet_minutes_after_person: i64,
    /// A new conversation starts no sooner than so many minutes after the last one ended.
    pub restart_after_minutes: i64,
    /// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
    pub person_mark: Option<String>,
    /// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
    pub end_mark: Option<String>,
    /// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes
    /// quiet there for an hour. 100 when left out, 0 means no limit.
    pub most_answers_per_hour: i64,
    /// Sent when the bot cannot answer.
    pub on_failure: Option<String>,
    /// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to
    /// the files people send. They work for a day and need no key.
    pub gateway_url: Option<String>,
    /// Your own values for the bot, next to what it knows about the person.
    pub variables: Map<String, Value>,
}

impl Default for Wish {
    fn default() -> Self {
        Self {
            name: String::new(),
            service: Service::default(),
            paused: false,
            words: Vec::new(),
            how: Match::default(),
            chats: Where::default(),
            only_when_named: true,
            only: Vec::new(),
            except: Vec::new(),
            only_when_they_start: false,
            hours: None,
            reactions: false,
            collect_seconds: 0,
            typing: true,
            typing_seconds: 0,
            split: false,
            choices: Choices::default(),
            listen: None,
            stop_words: Vec::new(),
            person_words: Vec::new(),
            pause_words: Vec::new(),
            resume_words: Vec::new(),
            goodbye: None,
            ends_after_minutes: 1440,
            nudge: None,
            quiet_minutes_after_person: 60,
            restart_after_minutes: 0,
            person_mark: None,
            end_mark: None,
            most_answers_per_hour: 100,
            on_failure: None,
            gateway_url: None,
            variables: Map::new(),
        }
    }
}

/// A bot of a device. Its keys are never shown.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Bot {
    pub id: String,
    #[serde(flatten)]
    pub wish: Wish,
    /// Whether a key for the program is kept here.
    pub has_key: bool,
    /// Whether a key for `listen` is kept here.
    pub listen_has_key: bool,
    /// How many times it answered.
    pub answers: i64,
    pub last_at: Option<i64>,
    /// What went wrong the last time. Empty again after the next answer.
    pub last_error: Option<String>,
    pub last_error_at: Option<i64>,
    pub created_at: i64,
}

/// Where a bot and one chat stand.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Talk {
    pub chat: String,
    /// The name of the person or group, when one is known.
    pub name: Option<String>,
    /// The bot that answers. Empty when none does and the chat is only paused.
    pub bot: Option<String>,
    pub bot_name: Option<String>,
    /// Names this conversation towards the program. The next one gets another.
    pub conversation: String,
    pub paused: bool,
    /// When the pause ends, in unix seconds. Empty when it lasts until somebody ends it.
    pub paused_until: Option<i64>,
    /// `person` when your side wrote, `request` for the API, `word` for a word, `bot` when the bot called a person, `ended`
    /// for the time between two conversations, `too_many` when two robots seem to talk.
    pub paused_by: Option<String>,
    /// The answers the bot waits for, when it gave some to pick from.
    pub choices: Vec<String>,
    pub variables: Map<String, Value>,
    pub started_at: i64,
    pub last_at: i64,
}

/// One step of an answer, as the person will see it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Message {
        content: Box<Content>,
    },
    Wait {
        seconds: f64,
    },
    /// The bot calls a person and is quiet from here on.
    Person,
    /// The conversation ends here.
    End,
}

/// What somebody writes to a bot to see its answer.
#[derive(Debug, Clone, Default)]
pub struct Trial {
    pub text: String,
    pub conversation: Option<String>,
    pub variables: Map<String, Value>,
    /// Also when the bot would leave the message alone.
    pub anyway: bool,
}

/// What a bot answered to a test.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Tried {
    /// Send it with the next text to go on with this conversation.
    pub conversation: String,
    pub steps: Vec<Step>,
    pub took_ms: u64,
    /// Set when the bot would leave such a message alone, and why. Nothing was asked then. Send `anyway` to ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent: Option<Silent>,
}

/// Why a bot leaves a message alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Silent {
    /// None of the words that start it is in the message.
    Words,
    /// It is outside its hours.
    Hours,
}

#[derive(Clone)]
struct Stay {
    bot: Option<String>,
    talk: String,
    memory: Map<String, Value>,
    options: Vec<Pick>,
    variables: Map<String, Value>,
    quiet_until: i64,
    why: Option<String>,
    started_at: i64,
    last_at: i64,
    nudge_at: Option<i64>,
    ends_at: Option<i64>,
    counted_from: i64,
    counted: i64,
}

/// A message that a bot may answer.
#[derive(Debug, Clone)]
pub struct Heard {
    id: String,
    chat: String,
    sender: String,
    name: String,
    /// The kind of message, `reaction` or `poll_vote`.
    kind: String,
    content: Content,
    mentions: Vec<String>,
    reply_to: Option<String>,
    origin: Option<Origin>,
    at: i64,
}

impl Heard {
    fn of(m: &Inbound) -> Self {
        Self {
            id: m.id.clone(),
            chat: m.chat.clone(),
            sender: m.sender.clone(),
            name: m.name.clone(),
            kind: m.content.kind().to_owned(),
            content: m.content.clone(),
            mentions: m.mentions.iter().map(|a| a.0.clone()).collect(),
            reply_to: m.reply_to.clone(),
            origin: m.origin.clone(),
            at: m.at,
        }
    }

    /// A reaction or a vote, which is no message but can be an answer.
    pub(crate) fn sign(m: &Inbound, kind: &str, target: &str, text: String) -> Self {
        let content = Content::Choice { id: text.clone(), text, description: None, from: kind.into() };
        Self { kind: kind.into(), content, reply_to: Some(target.into()), ..Self::of(m) }
    }

    fn words(&self) -> String {
        match &self.content {
            Content::Choice { text, .. } => text.clone(),
            c => match c.text().filter(|t| !t.trim().is_empty()) {
                Some(text) if !matches!(c, Content::Poll { .. } | Content::LiveLocation { .. }) => {
                    text.trim().to_owned()
                }
                _ => words::about(c).trim().to_owned(),
            },
        }
    }
}

enum Job {
    Heard(Box<Heard>),
    /// Somebody asked for it through the API.
    Begin {
        talk: String,
        text: String,
    },
    /// The person did not answer in time.
    Nudge,
    /// Nobody wrote for so long that the conversation ends.
    Silence,
}

/// When it was last used, what the service remembers, and the answers to pick from.
type Test = (i64, Map<String, Value>, Vec<Pick>);

/// What the bots of all devices are doing now.
#[derive(Default)]
pub struct Desk {
    /// Chats somebody works on, with the messages that wait there. Each chat is answered in order.
    lanes: Mutex<HashMap<(String, String), Vec<Job>>>,
    due: Notify,
    http: OnceLock<reqwest::Client>,
    guard: crate::media::Guard,
    /// Conversations of the test window, which never reach WhatsApp.
    tests: Mutex<HashMap<String, Test>>,
}

impl Desk {
    pub fn new(guard: crate::media::Guard) -> Self {
        Self { guard, ..Self::default() }
    }

    pub(crate) fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| {
            let client = crate::tls::client(crate::tls::trusting());
            self.guard
                .put_on(client)
                .connect_timeout(Duration::from_secs(10))
                .timeout(PATIENCE)
                .build()
                .expect("the HTTP client starts")
        })
    }
}

fn bad(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn is_one_of(text: &str, words: &[String]) -> bool {
    let text = text.trim().to_lowercase();
    !text.is_empty() && words.iter().any(|w| w.trim().to_lowercase() == text)
}

impl Wish {
    fn check(&self) -> Result<(), ApiError> {
        self.service.check().map_err(bad)?;
        self.hours.as_ref().map_or(Ok(()), Hours::check)?;
        if self.how == Match::Pattern {
            for word in &self.words {
                regex::Regex::new(word).map_err(|e| bad(format!("words: {e}")))?;
            }
        }
        if self.collect_seconds > 60 {
            return Err(bad("collect_seconds: at most 60."));
        }
        if self.typing_seconds > 30 {
            return Err(bad("typing_seconds: at most 30."));
        }
        for (name, minutes, least) in [
            ("ends_after_minutes", self.ends_after_minutes, 0),
            ("restart_after_minutes", self.restart_after_minutes, 0),
            ("quiet_minutes_after_person", self.quiet_minutes_after_person, -1),
            ("nudge.after_minutes", self.nudge.as_ref().map_or(1, |n| n.after_minutes), 1),
            ("most_answers_per_hour", self.most_answers_per_hour, 0),
        ] {
            if !(least..=YEAR_OF_MINUTES).contains(&minutes) {
                return Err(bad(format!("{name}: {least} to {YEAR_OF_MINUTES}.")));
            }
        }
        if self.nudge.as_ref().is_some_and(|n| n.text.is_none() && n.tell_bot.is_none()) {
            return Err(bad("nudge: say what happens then, with text or tell_bot."));
        }
        for (name, url) in
            [("gateway_url", &self.gateway_url), ("listen.url", &self.listen.as_ref().and_then(|l| l.url.clone()))]
        {
            if url.as_deref().is_some_and(|u| !(u.starts_with("https://") || u.starts_with("http://"))) {
                return Err(bad(format!("{name}: a web address begins with https:// or http://.")));
            }
        }
        if let Some(name) = self.service.header_names().find(|n| reqwest::header::HeaderName::try_from(*n).is_err()) {
            return Err(bad(format!("headers: \"{name}\" cannot be used.")));
        }
        Ok(())
    }

    /// What was left out because it is never shown stays as it was, as long as it goes to the same server.
    fn keep_secrets(&mut self, old: &mut Self) {
        let same = |a: &str, b: &str| {
            let origin = |u: &str| reqwest::Url::parse(u).ok().map(|u| u.origin());
            origin(a).is_some_and(|o| origin(b) == Some(o))
        };
        let there = self.service.name() == old.service.name() && same(&self.service.url(), &old.service.url());
        if there {
            if let (Some(new), Some(old)) = (self.service.key(), old.service.key())
                && new.is_none()
            {
                *new = old.take();
            }
            let known: Vec<_> = old.service.header_values().map(|(place, v)| (place, v.clone())).collect();
            for (place, value) in self.service.header_values() {
                if value == HIDDEN
                    && let Some((_, old)) = known.iter().find(|(p, _)| *p == place)
                {
                    value.clone_from(old);
                }
            }
        }
        if let (Some(new), Some(old)) = (&mut self.listen, &mut old.listen)
            && new.key.is_none()
            && same(new.url(), old.url())
        {
            new.key = old.key.take();
        }
    }

    fn place_fits(&self, chat: &str, sender: Option<&str>) -> bool {
        let group = chat.ends_with("@g.us");
        let place = match self.chats {
            Where::Direct => !group,
            Where::Groups => group,
            Where::Everywhere => true,
        };
        let named = |list: &[Address]| list.iter().any(|a| a.0 == chat || Some(a.0.as_str()) == sender);
        !self.paused && place && (self.only.is_empty() || named(&self.only)) && !named(&self.except)
    }

    fn open_now(&self) -> bool {
        self.hours.as_ref().is_none_or(|h| h.allow(now()).unwrap_or(false))
    }

    fn quiet_until(&self, from: i64) -> i64 {
        match self.quiet_minutes_after_person {
            ..0 => EVER,
            minutes => from + minutes * 60,
        }
    }

    /// What the service said, as messages for WhatsApp, and the answers to pick from.
    fn steps(&self, said: Vec<Say>) -> (Vec<Step>, Vec<Pick>) {
        let (mut steps, mut picks, mut last) = (Vec::new(), Vec::new(), None);
        let put = |steps: &mut Vec<Step>, text: &str| {
            let parts: Vec<&str> = if self.split { text.split("\n\n").collect() } else { vec![text] };
            for part in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
                let content = Content::Text { text: part.into(), link_preview: true };
                steps.push(Step::Message { content: Box::new(content) });
            }
        };
        for one in said {
            match one {
                Say::Text(text) | Say::Plain(text) if text.trim().is_empty() => {}
                Say::Text(mut text) => {
                    for (mark, step) in [(&self.person_mark, Step::Person), (&self.end_mark, Step::End)] {
                        let Some(mark) = mark.as_deref().filter(|m| !m.trim().is_empty()) else { continue };
                        if text.contains(mark) {
                            text = text.replace(mark, "");
                            last = Some(step);
                        }
                    }
                    put(&mut steps, &say::as_shown(&text));
                }
                Say::Plain(text) => put(&mut steps, &text),
                Say::File { url, kind, caption } => {
                    let (file, caption) = (say::media(url), caption.map(|c| say::as_shown(&c)));
                    let content = match kind {
                        "image" => Content::Image { file, caption, view_once: false, compress: false },
                        "video" => Content::Video { file, caption, view_once: false, compress: false },
                        "audio" => Content::Voice { file, view_once: false },
                        _ => Content::Document { file, caption },
                    };
                    steps.push(Step::Message { content: Box::new(content) });
                }
                Say::Content(content) => steps.push(Step::Message { content }),
                Say::Pick { text, options } => {
                    let mut text = say::as_shown(&text);
                    // The question often comes as the message before its answers.
                    if text.trim().is_empty()
                        && let Some(Step::Message { content }) = steps.last()
                        && let Content::Text { text: before, .. } = &**content
                    {
                        text.clone_from(before);
                        steps.pop();
                    }
                    steps.push(Step::Message { content: Box::new(self.question(&text, &options)) });
                    picks = options;
                }
                Say::Wait(seconds) => steps.push(Step::Wait { seconds: seconds.clamp(0.0, LONGEST_WAIT) }),
                Say::Person => last = Some(Step::Person),
                // A person who was called matters more than the end.
                Say::End => last = last.or(Some(Step::End)),
            }
        }
        steps.extend(last);
        (steps, picks)
    }

    fn question(&self, text: &str, options: &[Pick]) -> Content {
        let labels = || options.iter().map(|o| o.label.trim().to_owned());
        let ids = || (1..).map(|n: usize| n.to_string());
        // Something has to stand above the answers, and this needs no translation.
        let above = if text.trim().is_empty() { "👇".to_owned() } else { text.trim().to_owned() };
        let shown = match self.choices {
            Choices::Numbers => None,
            Choices::Buttons if options.len() <= 3 => Some(Content::Buttons {
                text: above,
                buttons: ids().zip(labels()).map(|(id, text)| Button::Reply { id, text }).collect(),
                title: None,
                footer: None,
                file: None,
            }),
            Choices::Buttons | Choices::List => {
                let rows = ids().zip(labels()).map(|(id, title)| ListRow { id, title, description: None }).collect();
                let sections = vec![ListSection { title: String::new(), rows }];
                Some(Content::List { text: above, button: "≡".into(), sections, title: None, footer: None })
            }
            Choices::Poll => Some(Content::Poll {
                question: above,
                options: labels().collect(),
                choices: 1,
                ends_at: None,
                hidden_voters: false,
            }),
        };
        // WhatsApp cuts long labels, so those go out as numbers.
        if let Some(shown) = shown.filter(|s| s.check().is_ok()) {
            return shown;
        }
        let list: Vec<_> = ids().zip(labels()).map(|(n, label)| format!("{n}. {label}")).collect();
        let text = format!("{}\n\n{}", text.trim(), list.join("\n")).trim().to_owned();
        Content::Text { text, link_preview: false }
    }
}

const HIDDEN: &str = "hidden";

impl Listen {
    fn url(&self) -> &str {
        self.url.as_deref().unwrap_or("https://api.openai.com/v1")
    }
}

/// Which of the answers was meant: by its button, its number or its words.
fn picked(options: &[Pick], heard: &Heard, text: &str) -> Option<(String, Value)> {
    if options.is_empty() {
        return None;
    }
    let by_number =
        |n: &str| n.trim_end_matches(['.', ')']).parse::<usize>().ok().and_then(|n| options.get(n.checked_sub(1)?));
    if let Content::Choice { id, .. } = &heard.content
        && let Some(one) = by_number(id)
    {
        return Some((one.label.clone(), one.value.clone()));
    }
    let low = text.trim().to_lowercase();
    if let Some(one) = options.iter().find(|o| o.label.trim().to_lowercase() == low).or_else(|| by_number(&low)) {
        return Some((one.label.clone(), one.value.clone()));
    }
    // "1, 3" for a question with several answers.
    let several: Option<Vec<_>> = low.split([',', ' ', '+']).filter(|p| !p.is_empty()).map(by_number).collect();
    let several = several.filter(|s| s.len() > 1)?;
    Some((several.iter().map(|o| o.label.as_str()).collect::<Vec<_>>().join(", "), Value::Null))
}

fn bot(r: &Row) -> rusqlite::Result<Bot> {
    let wish: Wish = serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or(Wish { paused: true, ..Wish::default() });
    Ok(Bot {
        id: r.get(0)?,
        has_key: false,
        listen_has_key: false,
        wish,
        answers: r.get(2)?,
        last_at: r.get(3)?,
        last_error: r.get(4)?,
        last_error_at: r.get(5)?,
        created_at: r.get(6)?,
    })
}

impl Bot {
    fn shown(mut self) -> Self {
        if let Some(key) = self.wish.service.key() {
            self.has_key = key.take().is_some();
        }
        self.wish.service.header_values().for_each(|(_, v)| *v = HIDDEN.into());
        if let Some(listen) = &mut self.wish.listen {
            self.listen_has_key = listen.key.take().is_some();
        }
        self
    }
}

/// The name of a chat: as it was saved, as the group has it, or as the person wrote it.
fn name_of(c: &Connection, device: &str, chat: &str) -> rusqlite::Result<Option<String>> {
    let sql = "SELECT coalesce((SELECT saved_name FROM people WHERE device_id = ?1 AND id = ?2),
        (SELECT name FROM chats WHERE device_id = ?1 AND chat = ?2),
        (SELECT own_name FROM people WHERE device_id = ?1 AND id = ?2))";
    c.prepare_cached(sql)?.query_row([device, chat], |r| r.get(0))
}

fn bot_name(c: &Connection, id: &str) -> rusqlite::Result<Option<String>> {
    let sql = "SELECT coalesce(nullif(unseal(config) ->> 'name', ''), unseal(config) ->> '$.service.type') FROM bots WHERE id = ?1";
    c.prepare_cached(sql)?.query_row([id], |r| r.get(0)).optional()
}

fn stay(c: &Connection, device: &str, chat: &str) -> rusqlite::Result<Option<Stay>> {
    let sql =
        "SELECT bot_id, talk, memory, options, variables, quiet_until, why, started_at, last_at, nudge_at, ends_at,
        counted_from, counted FROM bot_talks WHERE device_id = ?1 AND chat = ?2";
    let object = |t: String| serde_json::from_str(&t).unwrap_or_default();
    c.prepare_cached(sql)?
        .query_row([device, chat], |r| {
            Ok(Stay {
                bot: r.get(0)?,
                talk: r.get(1)?,
                memory: object(r.get(2)?),
                options: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(),
                variables: object(r.get(4)?),
                quiet_until: r.get(5)?,
                why: r.get(6)?,
                started_at: r.get(7)?,
                last_at: r.get(8)?,
                nudge_at: r.get(9)?,
                ends_at: r.get(10)?,
                counted_from: r.get(11)?,
                counted: r.get(12)?,
            })
        })
        .optional()
}

impl Stay {
    fn new(bot: Option<String>, variables: Map<String, Value>) -> Self {
        Self {
            bot,
            talk: uuid::Uuid::new_v4().to_string(),
            memory: Map::new(),
            options: Vec::new(),
            variables,
            quiet_until: 0,
            why: None,
            started_at: now(),
            last_at: now(),
            nudge_at: None,
            ends_at: None,
            counted_from: 0,
            counted: 0,
        }
    }

    fn quiet(&self) -> bool {
        self.quiet_until > now()
    }

    /// Something happened just now, so its end moves on.
    fn lives(&mut self, wish: &Wish) {
        self.last_at = now();
        self.ends_at = Some(wish.ends_after_minutes).filter(|m| *m > 0).map(|m| self.last_at + m * 60);
    }

    fn keep(&self, c: &Connection, device: &str, chat: &str) -> rusqlite::Result<()> {
        let text = |v: &Map<String, Value>| Value::Object(v.clone()).to_string();
        c.prepare_cached(
            "INSERT OR REPLACE INTO bot_talks (device_id, chat, bot_id, talk, memory, options, variables, quiet_until, why,
                started_at, last_at, nudge_at, ends_at, counted_from, counted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        )?
        .execute(params![
            device,
            chat,
            self.bot,
            self.talk,
            text(&self.memory),
            serde_json::to_string(&self.options).unwrap_or_default(),
            text(&self.variables),
            self.quiet_until,
            self.why,
            self.started_at,
            self.last_at,
            self.nudge_at,
            self.ends_at,
            self.counted_from,
            self.counted,
        ])
        .map(drop)
    }

    fn shown(self, c: &Connection, device: &str, chat: &str) -> rusqlite::Result<Talk> {
        let paused = self.quiet();
        Ok(Talk {
            chat: chat.into(),
            name: name_of(c, device, chat)?,
            bot_name: self.bot.as_ref().map(|id| bot_name(c, id)).transpose()?.flatten(),
            bot: self.bot,
            conversation: self.talk,
            paused,
            paused_until: Some(self.quiet_until).filter(|at| paused && *at < EVER),
            paused_by: self.why.filter(|_| paused),
            choices: self.options.into_iter().map(|o| o.label).collect(),
            variables: self.variables,
            started_at: self.started_at,
            last_at: self.last_at,
        })
    }
}

/// Two rows of one person, when the number behind a hidden id comes out.
pub(crate) const SAME_PERSON: [&str; 2] = [
    "UPDATE OR IGNORE bot_talks SET chat = ?2 WHERE device_id = ?1 AND chat = ?3",
    "UPDATE OR IGNORE bot_waiting SET chat = ?2 WHERE device_id = ?1 AND chat = ?3",
];

impl Core {
    fn all_bots(&self, device: &str) -> Result<Vec<Bot>, ApiError> {
        let sql =
            "SELECT id, unseal(config) AS config, answers, last_at, last_error, last_error_at, created_at FROM bots
            WHERE device_id = ?1 ORDER BY created_at, rowid";
        Ok(self.store.read_now(|c| c.prepare_cached(sql)?.query_map([device], bot)?.collect())?)
    }

    fn whole_bot(&self, device: &str, id: &str) -> Result<Bot, ApiError> {
        let found = self.all_bots(device)?.into_iter().find(|b| b.id == id);
        found.ok_or_else(|| ApiError::new(404, "BOT_NOT_FOUND", format!("There is no bot \"{id}\".")))
    }

    pub fn bots(&self, device: &str) -> Result<Vec<Bot>, ApiError> {
        Ok(self.all_bots(device)?.into_iter().map(Bot::shown).collect())
    }

    pub fn bot(&self, device: &str, id: &str) -> Result<Bot, ApiError> {
        self.whole_bot(device, id).map(Bot::shown)
    }

    /// The addresses of a bot must be ones that WavePost may call.
    async fn guard_bot(&self, wish: &Wish) -> Result<(), ApiError> {
        self.bots.guard.allows(&wish.service.url()).await?;
        let listens = wish.listen.as_ref().and_then(|l| l.url.as_deref());
        self.bots.guard.allows(listens.unwrap_or_default()).await
    }

    pub async fn save_bot(&self, device: &str, id: Option<String>, mut wish: Wish) -> Result<Bot, ApiError> {
        self.line(device)?;
        if let Some(id) = &id {
            wish.keep_secrets(&mut self.whole_bot(device, id)?.wish);
        }
        wish.check()?;
        self.guard_bot(&wish).await?;
        for one in wish.only.iter_mut().chain(&mut wish.except) {
            one.0 = self.known_as(device, std::mem::take(&mut one.0))?;
        }
        let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let text = serde_json::to_string(&wish).map_err(anyhow::Error::from)?;
        let (row, owner) = (id.clone(), device.to_owned());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO bots (id, device_id, config, created_at) VALUES (?1, ?2, seal(?3), ?4)
                     ON CONFLICT DO UPDATE SET config = ?3",
                    params![row, owner, text, now()],
                )
            })
            .await?;
        self.bot(device, &id)
    }

    pub async fn remove_bot(&self, device: &str, id: &str) -> Result<(), ApiError> {
        self.whole_bot(device, id)?;
        let id = id.to_owned();
        self.store.write(move |c| c.execute("DELETE FROM bots WHERE id = ?1", [id])).await?;
        Ok(())
    }

    fn stay(&self, device: &str, chat: &str) -> Result<Option<Stay>, ApiError> {
        Ok(self.store.read_now(|c| stay(c, device, chat))?)
    }

    /// The id under which a chat is filed, from what somebody wrote.
    async fn bot_chat(&self, device: &str, chat: &str) -> Result<String, ApiError> {
        self.line(device)?;
        self.person_behind(device, chat).await
    }

    pub async fn bot_talk(&self, device: &str, chat: &str) -> Result<Talk, ApiError> {
        let chat = self.bot_chat(device, chat).await?;
        let none = || ApiError::new(404, "NO_CONVERSATION", "No bot talks in this chat, and none is paused there.");
        let found = self.store.read_now(|c| stay(c, device, &chat)?.map(|s| s.shown(c, device, &chat)).transpose())?;
        found.ok_or_else(none)
    }

    pub async fn bot_talks(
        &self,
        device: &str,
        bot: Option<String>,
        chat: Option<String>,
        paused: Option<bool>,
        limit: i64,
    ) -> Result<Vec<Talk>, ApiError> {
        self.line(device)?;
        let chat = match chat {
            Some(chat) => Some(self.bot_chat(device, &chat).await?),
            None => None,
        };
        let device = device.to_owned();
        let found = self.store.read(move |c| {
            let sql = "SELECT chat FROM bot_talks WHERE device_id = ?1 AND (?3 IS NULL OR bot_id = ?3)
                AND (?4 IS NULL OR (quiet_until > ?5) = ?4) AND (?6 IS NULL OR chat = ?6) ORDER BY last_at DESC LIMIT ?2";
            let chats: Vec<String> = c
                .prepare_cached(sql)?
                .query_map(params![device, limit, bot, paused, now(), chat], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            let mut all = Vec::new();
            for chat in chats {
                all.extend(stay(c, &device, &chat)?.map(|s| s.shown(c, &device, &chat)).transpose()?);
            }
            Ok(all)
        });
        Ok(found.await?)
    }

    /// Changes where a chat stands in one step. A pause and an answer often come at the same moment, and both count.
    async fn change_stay<T: Send + 'static>(
        &self,
        device: &str,
        chat: &str,
        change: impl FnOnce(&mut Option<Stay>) -> T + Send + 'static,
    ) -> Result<T, ApiError> {
        let (device, chat) = (device.to_owned(), chat.to_owned());
        let done = self.store.write(move |c| {
            let mut s = stay(c, &device, &chat)?;
            let done = change(&mut s);
            match s {
                Some(s) => s.keep(c, &device, &chat)?,
                None => {
                    let sql = "DELETE FROM bot_talks WHERE device_id = ?1 AND chat = ?2";
                    c.prepare_cached(sql)?.execute([device, chat])?;
                }
            }
            Ok(done)
        });
        let done = done.await?;
        self.bots.due.notify_one();
        Ok(done)
    }

    /// Writes down where the bot is. False when somebody paused it, ended it or started another one since `was` was read.
    async fn keep_stay(&self, device: &str, chat: &str, s: Stay, was: Option<String>) -> Result<bool, ApiError> {
        self.change_stay(device, chat, move |there| {
            let ours = there.as_ref().map(|t| &t.talk) == was.as_ref() && !there.as_ref().is_some_and(Stay::quiet);
            if ours {
                *there = Some(s);
            }
            ours
        })
        .await
    }

    /// Tells your programs what a bot did in a chat.
    async fn tell_of_bot(&self, event: &'static str, device: &str, chat: &str, bot: Option<&Bot>, more: Value) {
        let mut payload = json!({ "chat_id": chat, "bot": bot.map(|b| &b.id), "bot_name": bot.map(|b| b.name()) });
        if let (Value::Object(all), Value::Object(more)) = (&mut payload, more) {
            all.extend(more);
        }
        let (hooks, row, told) = (self.webhooks.clone(), device.to_owned(), payload.clone());
        if self.store.write(move |c| webhook::enqueue(c, &hooks, &row, event, &told)).await.is_ok() {
            self.tell(event, device, Vec::new(), payload);
            self.hooks_due.notify_one();
        }
    }

    /// Makes the bots of a chat quiet. A pause that lasts longer stays, unless somebody asks for exactly this one.
    async fn hush(&self, device: &str, chat: &str, until: i64, why: &'static str) -> Result<(), ApiError> {
        let changed = self.change_stay(device, chat, move |there| {
            let s = there.get_or_insert_with(|| Stay::new(None, Map::new()));
            let before = s.quiet();
            if before && until <= s.quiet_until && why != "request" {
                return None;
            }
            (s.quiet_until, s.why, s.nudge_at, s.ends_at, s.last_at) = (until, Some(why.into()), None, None, now());
            (!before).then(|| s.bot.clone())
        });
        if let Some(bot) = changed.await? {
            let bot = bot.and_then(|id| self.whole_bot(device, &id).ok());
            let until = Some(until).filter(|u| *u < EVER);
            self.tell_of_bot("bot.paused", device, chat, bot.as_ref(), json!({ "reason": why, "until": until })).await;
        }
        Ok(())
    }

    pub async fn pause_bot(&self, device: &str, chat: &str, minutes: Option<i64>) -> Result<Talk, ApiError> {
        if minutes.is_some_and(|m| !(1..=YEAR_OF_MINUTES).contains(&m)) {
            return Err(bad(format!("minutes: 1 to {YEAR_OF_MINUTES}.")));
        }
        let chat = self.bot_chat(device, chat).await?;
        self.hush(device, &chat, minutes.map_or(EVER, |m| now() + m * 60), "request").await?;
        self.bot_talk(device, &chat).await
    }

    /// The bot answers in this chat again, from where it was.
    pub(crate) async fn unhush(&self, device: &str, chat: &str, why: &str) -> Result<(), ApiError> {
        let Some(s) = self.stay(device, chat)?.filter(Stay::quiet) else { return Ok(()) };
        let bot = s.bot.as_deref().and_then(|id| self.whole_bot(device, id).ok());
        let wish = bot.as_ref().map(|b| b.wish.clone());
        let changed = self.change_stay(device, chat, move |there| {
            let Some(s) = there.as_mut().filter(|s| s.quiet()) else { return false };
            (s.quiet_until, s.why) = (0, None);
            match &wish {
                Some(wish) => s.lives(wish),
                None => *there = None,
            }
            true
        });
        if changed.await? {
            self.tell_of_bot("bot.resumed", device, chat, bot.as_ref(), json!({ "reason": why })).await;
        }
        Ok(())
    }

    pub async fn resume_bot(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let chat = self.bot_chat(device, chat).await?;
        self.unhush(device, &chat, "request").await
    }

    /// Ends the conversation, and with it a pause.
    pub(crate) async fn end_talk(&self, device: &str, chat: &str, why: &str) -> Result<(), ApiError> {
        let bot = self.stay(device, chat)?.and_then(|s| s.bot).and_then(|id| self.whole_bot(device, &id).ok());
        let rest = bot.as_ref().map_or(0, |b| b.wish.restart_after_minutes) * i64::from(why != "request");
        let ended = self.change_stay(device, chat, move |there| {
            let ended = there.take();
            if rest > 0 {
                let mut s = Stay::new(None, Map::new());
                (s.quiet_until, s.why) = (now() + rest * 60, Some("ended".into()));
                *there = Some(s);
            }
            ended
        });
        if let (Some(s), Some(bot)) = (ended.await?, &bot) {
            let more = json!({ "reason": why, "conversation": s.talk });
            self.tell_of_bot("bot.ended", device, chat, Some(bot), more).await;
        }
        Ok(())
    }

    pub async fn finish_bot(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let chat = self.bot_chat(device, chat).await?;
        self.end_talk(device, &chat, "request").await
    }

    /// Somebody of our side wrote in a chat, on the phone, in Chatwoot or in the dashboard. The bot leaves it to them.
    pub(crate) async fn person_wrote(&self, device: &str, chat: &str, text: &str, at: i64) -> Result<(), ApiError> {
        if !(chat.ends_with("@s.whatsapp.net") || chat.ends_with("@lid") || chat.ends_with("@g.us")) {
            return Ok(());
        }
        let bots = self.all_bots(device)?;
        let found = self.stay(device, chat)?;
        let open = found.as_ref().and_then(|s| s.bot.as_ref()).and_then(|id| bots.iter().find(|b| b.id == *id));
        let Some(bot) = open.or_else(|| bots.iter().find(|b| b.wish.place_fits(chat, None))) else { return Ok(()) };
        if is_one_of(text, &bot.wish.resume_words) {
            return self.unhush(device, chat, "word").await;
        }
        if is_one_of(text, &bot.wish.pause_words) {
            return self.hush(device, chat, EVER, "word").await;
        }
        let until = bot.wish.quiet_until(at);
        if until > now() && bot.wish.quiet_minutes_after_person != 0 {
            self.hush(device, chat, until, "person").await?;
        }
        Ok(())
    }

    /// Offers a message to the bots, after it is on disk and after the rules.
    pub(crate) async fn bots_hear(&self, device: &str, m: &Inbound) -> Result<(), ApiError> {
        let person = m.chat.ends_with("@s.whatsapp.net") || m.chat.ends_with("@lid");
        if !(person || m.chat.ends_with("@g.us")) || self.all_bots(device)?.is_empty() {
            return Ok(());
        }
        if m.from_me {
            return self.person_wrote(device, &m.chat, m.content.text().unwrap_or_default(), m.at).await;
        }
        self.bot_hears(device, Heard::of(m)).await
    }

    /// A reaction or a vote. A vote counts when a bot sent the poll, a reaction when a bot wants them.
    pub(crate) async fn bots_see(&self, device: &str, sign: Heard) -> Result<(), ApiError> {
        let bots = self.all_bots(device)?;
        let ours = match sign.kind.as_str() {
            "poll_vote" => {
                let sql = "SELECT metadata ->> '$.bot' FROM messages WHERE device_id = ?1 AND id = ?2 AND from_me = 1";
                let id: Option<Option<String>> = self
                    .store
                    .read_now(|c| c.query_row(sql, params![device, sign.reply_to], |r| r.get(0)).optional())?;
                id.flatten().is_some_and(|id| bots.iter().any(|b| b.id == id))
            }
            _ => bots.iter().any(|b| b.wish.reactions && !b.wish.paused),
        };
        if ours { self.bot_hears(device, sign).await } else { Ok(()) }
    }

    async fn bot_hears(&self, device: &str, heard: Heard) -> Result<(), ApiError> {
        if heard.at < now() - FRESH {
            return Ok(());
        }
        let (row, chat, id, at) = (device.to_owned(), heard.chat.clone(), heard.id.clone(), heard.at);
        // Kept until it is answered, so a restart in between loses nothing.
        let sql = "INSERT OR IGNORE INTO bot_waiting (device_id, chat, message, at) VALUES (?1, ?2, ?3, ?4)";
        self.store.write(move |c| c.execute(sql, params![row, chat, id, at])).await?;
        self.bot_queue(device, &heard.chat.clone(), Job::Heard(Box::new(heard)));
        Ok(())
    }

    /// Whether every bot is done with what it heard. For tests, which would have to guess otherwise.
    #[doc(hidden)]
    pub fn bots_at_rest(&self) -> bool {
        self.bots.lanes.lock().is_empty()
    }

    fn bot_queue(&self, device: &str, chat: &str, job: Job) {
        let mut closing = self.closing.subscribe();
        if *closing.borrow() {
            return;
        }
        let lane = (device.to_owned(), chat.to_owned());
        let mut lanes = self.bots.lanes.lock();
        if let Some(waiting) = lanes.get_mut(&lane) {
            waiting.push(job);
            return;
        }
        lanes.insert(lane.clone(), vec![job]);
        drop(lanes);
        let core = self.arc();
        tokio::spawn(async move {
            // Pending messages stay in bot_waiting until a reply finishes. A slow service
            // must not change a chat after the next gateway took over.
            let work = async {
                while let Some(jobs) = core.next_jobs(&lane).await {
                    if guard::task(core.do_jobs(&lane.0, &lane.1, jobs)).await.is_err() {
                        tracing::error!(device = lane.0, "a bot stopped at a fault");
                    }
                }
            };
            tokio::select! {
                biased;
                _ = closing.wait_for(|stop| *stop) => { core.bots.lanes.lock().remove(&lane); }
                () = work => {}
            }
        });
    }

    /// The next thing to do in a chat, or several messages that belong together. The lane ends when nothing is left.
    async fn next_jobs(&self, lane: &(String, String)) -> Option<Vec<Job>> {
        let bots = self.all_bots(&lane.0).unwrap_or_default();
        let open = self.stay(&lane.0, &lane.1).ok().flatten().and_then(|s| s.bot);
        let own = bots.iter().find(|b| Some(&b.id) == open.as_ref());
        let collect = own
            .or_else(|| bots.iter().find(|b| b.wish.place_fits(&lane.1, None)))
            .map_or(0, |b| b.wish.collect_seconds);
        let waiting = |lanes: &HashMap<_, Vec<Job>>| lanes.get(lane).map_or(0, Vec::len);
        if collect > 0 && matches!(self.bots.lanes.lock().get(lane).and_then(|l| l.first()), Some(Job::Heard(_))) {
            let mut seen = 0;
            // Somebody who never stops writing gets an answer after a while too.
            for _ in 0..10 {
                let there = waiting(&self.bots.lanes.lock());
                if there == seen {
                    break;
                }
                seen = there;
                tokio::time::sleep(Duration::from_secs(collect)).await;
            }
        }
        let mut lanes = self.bots.lanes.lock();
        let all = lanes.get_mut(lane)?;
        if all.is_empty() {
            lanes.remove(lane);
            return None;
        }
        let first = if let Job::Heard(h) = &all[0] { Some(h.sender.clone()) } else { None };
        let together = |job: &&Job| matches!(job, Job::Heard(h) if collect > 0 && Some(&h.sender) == first.as_ref());
        let count = all.iter().take_while(together).count().max(1);
        Some(all.drain(..count).collect())
    }

    async fn do_jobs(&self, device: &str, chat: &str, jobs: Vec<Job>) {
        let (mut heard, mut other) = (Vec::new(), None);
        for job in jobs {
            match job {
                Job::Heard(h) => heard.push(*h),
                job => other = Some(job),
            }
        }
        let ids: Vec<_> = heard.iter().map(|h| h.id.clone()).collect();
        let result = match other {
            Some(Job::Begin { talk, text }) => self.bot_begins(device, chat, &talk, text).await,
            Some(Job::Nudge) => self.bot_nudges(device, chat).await,
            Some(Job::Silence) => self.bot_ends(device, chat).await,
            _ => self.bot_thinks(device, chat, heard).await,
        };
        if let Err(e) = result {
            tracing::warn!(device, error = e.message, "a bot could not finish");
        }
        if !ids.is_empty() {
            let (device, chat) = (device.to_owned(), chat.to_owned());
            let sql = "DELETE FROM bot_waiting WHERE device_id = ?1 AND chat = ?2 AND message = ?3";
            let done = self.store.write(move |c| {
                ids.iter().try_for_each(|id| c.prepare_cached(sql)?.execute([&device, &chat, id]).map(drop))
            });
            let _ = done.await;
        }
    }

    /// Whether a message in a group is for this number.
    fn names_us(&self, device: &str, h: &Heard) -> Result<bool, ApiError> {
        let own = self.store.read_now(|c| crate::person::own_ids(c, device))?;
        if h.mentions.iter().any(|m| own.contains(m)) {
            return Ok(true);
        }
        let Some(target) = &h.reply_to else { return Ok(false) };
        let sql = "SELECT from_me FROM messages WHERE device_id = ?1 AND id = ?2 AND chat = ?3";
        let ours: Option<bool> =
            self.store.read_now(|c| c.query_row(sql, [device, target, &h.chat], |r| r.get(0)).optional())?;
        Ok(ours == Some(true))
    }

    /// Whether our side wrote first in the last 24 hours, by hand.
    fn we_wrote_first(&self, device: &str, chat: &str) -> Result<bool, ApiError> {
        let sql = "SELECT from_me AND metadata ->> '$.bot' IS NULL AND metadata ->> '$.rule' IS NULL FROM messages
            WHERE device_id = ?1 AND chat = ?2 AND created_at > ?3 ORDER BY created_at, seq LIMIT 1";
        let first: Option<bool> = self
            .store
            .read_now(|c| c.query_row(sql, params![device, chat, now() - 86_400], |r| r.get(0)).optional())?;
        Ok(first == Some(true))
    }

    async fn bot_thinks(&self, device: &str, chat: &str, heard: Vec<Heard>) -> Result<(), ApiError> {
        let Some(last) = heard.last() else { return Ok(()) };
        let bots = self.all_bots(device)?;
        let mut stay = self.stay(device, chat)?;
        let fits = |b: &Bot| -> Result<bool, ApiError> {
            let wanted = last.kind != "reaction" || b.wish.reactions;
            let group = chat.ends_with("@g.us") && b.wish.only_when_named && last.kind != "poll_vote";
            Ok(wanted && b.wish.place_fits(chat, Some(&last.sender)) && (!group || self.names_us(device, last)?))
        };
        let open = stay.as_ref().and_then(|s| s.bot.as_ref()).and_then(|id| bots.iter().find(|b| b.id == *id));
        let words = last.words();
        // These work during a pause too: whoever wants out has to get out.
        if let Some(bot) = open
            && is_one_of(&words, &bot.wish.stop_words)
        {
            self.end_talk(device, chat, "word").await?;
            if let Some(text) = &bot.wish.goodbye {
                self.bot_sends(device, chat, bot, &last.id, 0, plain_text(text)).await?;
            }
            return Ok(());
        }
        if let Some(s) = &stay
            && s.quiet_until > 0
        {
            if s.quiet() {
                return Ok(());
            }
            // The pause is over, and what was said before it belongs to the past.
            self.pause_is_over(device, chat).await?;
            stay = None;
        }
        let was = stay.as_ref().map(|s| s.talk.clone());
        let open = stay.as_ref().and_then(|s| s.bot.as_ref()).and_then(|id| bots.iter().find(|b| b.id == *id));
        let all_words: Vec<_> = heard.iter().map(Heard::words).filter(|w| !w.is_empty()).collect();
        let text = all_words.join("\n");
        let mut chosen = None;
        match open {
            Some(bot) if fits(bot)? => chosen = Some(bot),
            // A bot that may not talk here any more leaves the chat to the others.
            _ => {
                for worded in [true, false] {
                    for bot in bots.iter().filter(|b| b.wish.words.is_empty() != worded) {
                        let starts = !worded || hears(&bot.wish.words, bot.wish.how, &text);
                        if chosen.is_none() && starts && bot.wish.open_now() && fits(bot)? {
                            chosen = Some(bot);
                        }
                    }
                }
                if let Some(bot) = chosen
                    && bot.wish.only_when_they_start
                    && self.we_wrote_first(device, chat)?
                {
                    return Ok(());
                }
                stay = None;
            }
        }
        let Some(bot) = chosen else { return Ok(()) };
        if is_one_of(&words, &bot.wish.person_words) {
            let mut s = stay.unwrap_or_else(|| Stay::new(Some(bot.id.clone()), Map::new()));
            s.lives(&bot.wish);
            self.keep_stay(device, chat, s, was).await?;
            return self.call_person(device, chat, bot).await;
        }
        let first = stay.is_none();
        let mut s = stay.unwrap_or_else(|| Stay::new(Some(bot.id.clone()), Map::new()));
        if first {
            // The history of a model begins with this message.
            s.started_at = heard.first().map_or(s.started_at, |h| h.at.min(s.started_at));
        }
        let (at, limit) = (now(), bot.wish.most_answers_per_hour);
        if at - s.counted_from >= 3600 {
            (s.counted_from, s.counted) = (at, 0);
        }
        s.counted += 1;
        if limit > 0 && s.counted > limit {
            self.keep_stay(device, chat, s, was).await?;
            return self.hush(device, chat, at + 3600, "too_many").await;
        }
        s.nudge_at = None;
        s.lives(&bot.wish);
        if !self.keep_stay(device, chat, s.clone(), was).await? {
            return Ok(());
        }
        if first {
            self.tell_of_bot("bot.started", device, chat, Some(bot), json!({ "conversation": s.talk })).await;
        }
        let mut turn = Turn { talk: s.talk.clone(), first, text, ..Turn::default() };
        if let Some((label, value)) = picked(&s.options, last, &turn.text) {
            (turn.text, turn.picked) = (label, Some(value).filter(|v| !v.is_null()));
        }
        let typing = bot.wish.typing.then(|| {
            let wish = ChatTyping { chat: Address(chat.into()), state: Typing::Typing, seconds: Some(180) };
            self.keep_typing(device, wish);
        });
        for h in &heard {
            if h.content.file().is_some() {
                self.take_file(device, bot, h, &mut turn).await;
            }
        }
        if turn.text.is_empty() && turn.files.is_empty() {
            return Ok(());
        }
        turn.about = self.about_person(device, bot, &s, Some(last)).await;
        if let Some(count) = bot.wish.service.remembers() {
            turn.before = self.said_before(device, chat, s.started_at, count, &heard)?;
        }
        let quiet = self.converse(device, chat, bot, s, turn, &last.id).await?;
        if quiet && typing.is_some() {
            let stop = ChatTyping { chat: Address(chat.into()), state: Typing::Stopped, seconds: None };
            let _ = self.act(device, stop).await;
        }
        Ok(())
    }

    /// Asks the bot and sends what it says. True when nothing was sent.
    async fn converse(
        &self,
        device: &str,
        chat: &str,
        bot: &Bot,
        mut s: Stay,
        turn: Turn,
        cause: &str,
    ) -> Result<bool, ApiError> {
        let asked = bot.wish.service.answer(self.bots.http(), &mut s.memory, &turn);
        let answer = match tokio::time::timeout(PATIENCE, asked).await {
            Ok(answer) => answer.map_err(service::plainly),
            Err(_) => Err("It took longer than three minutes.".into()),
        };
        // Somebody may have taken over while the bot was thinking.
        let still_ours = || -> Result<bool, ApiError> {
            Ok(self.stay(device, chat)?.is_some_and(|there| there.talk == s.talk && !there.quiet()))
        };
        let said = match answer {
            Ok(said) => said,
            Err(why) => {
                self.bot_failed(device, chat, bot, &why).await?;
                return match &bot.wish.on_failure {
                    Some(text) if still_ours()? => {
                        self.bot_sends(device, chat, bot, cause, 0, plain_text(text)).await?;
                        Ok(false)
                    }
                    _ => Ok(true),
                };
            }
        };
        let (steps, options) = bot.wish.steps(said);
        s.options = options;
        let ends = matches!(steps.last(), Some(Step::End | Step::Person));
        s.lives(&bot.wish);
        let nudge = bot.wish.nudge.as_ref().filter(|_| !ends && !steps.is_empty());
        s.nudge_at = nudge.map(|n| s.last_at + n.after_minutes * 60);
        let talk = s.talk.clone();
        if !self.keep_stay(device, chat, s, Some(talk.clone())).await? {
            return Ok(true);
        }
        let id = bot.id.clone();
        let sql = "UPDATE bots SET answers = answers + 1, last_at = ?2, last_error = NULL, last_error_at = NULL WHERE id = ?1";
        self.store.write(move |c| c.execute(sql, params![id, now()])).await?;
        let mut sent = 0;
        for (n, step) in steps.into_iter().enumerate() {
            let there = self.stay(device, chat)?;
            if there.is_none_or(|there| there.talk != talk || there.quiet()) {
                break;
            }
            match step {
                Step::Message { content } => {
                    let source = format!("{cause}:{talk}");
                    if let Err(e) = self.bot_sends(device, chat, bot, &source, n, *content).await {
                        self.bot_failed(device, chat, bot, &e.message).await?;
                        continue;
                    }
                    sent += 1;
                }
                Step::Wait { seconds } => {
                    if bot.wish.typing {
                        let state = Typing::Typing;
                        let wish =
                            ChatTyping { chat: Address(chat.into()), state, seconds: Some(seconds.ceil() as u32 + 2) };
                        self.keep_typing(device, wish);
                    }
                    tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
                }
                Step::Person => self.call_person(device, chat, bot).await?,
                Step::End => self.end_talk(device, chat, "bot").await?,
            }
        }
        Ok(sent == 0)
    }

    async fn call_person(&self, device: &str, chat: &str, bot: &Bot) -> Result<(), ApiError> {
        // A bot that never waits for a person still has to be quiet once it called one.
        let minutes = Some(bot.wish.quiet_minutes_after_person).filter(|m| *m > 0);
        self.hush(device, chat, minutes.map_or(EVER, |m| now() + m * 60), "bot").await?;
        self.open_in_chatwoot(device, chat).await;
        Ok(())
    }

    async fn bot_failed(&self, device: &str, chat: &str, bot: &Bot, why: &str) -> Result<(), ApiError> {
        tracing::warn!(device, bot = bot.id, error = why, "a bot could not answer");
        let (id, text) = (bot.id.clone(), why.to_owned());
        let sql = "UPDATE bots SET last_error = ?2, last_error_at = ?3 WHERE id = ?1";
        self.store.write(move |c| c.execute(sql, params![id, text, now()])).await?;
        self.tell_of_bot("bot.failed", device, chat, Some(bot), json!({ "error": why })).await;
        Ok(())
    }

    async fn bot_sends(
        &self,
        device: &str,
        chat: &str,
        bot: &Bot,
        cause: &str,
        n: usize,
        mut content: Content,
    ) -> Result<(), ApiError> {
        for file in content.files() {
            if let Some(url) = file.url.take_if(|u| !u.contains("{{")) {
                // The file of a bot may be next to it, inside your own network.
                let id = self.media.fetch_from(&bot.wish.service.url(), &url).await?;
                if file.name.is_none() {
                    let end = url.split(['?', '#']).next().unwrap_or_default().rsplit('/').next().unwrap_or_default();
                    let end = percent_encoding::percent_decode_str(end).decode_utf8_lossy();
                    file.name = Some(end.into_owned()).filter(|n| n.contains('.'));
                }
                file.id = Some(id);
            }
        }
        let typing_seconds = Some(bot.wish.typing_seconds).filter(|s| *s > 0);
        self.send(NewMessage {
            id: None,
            device: device.into(),
            chat: chat.into(),
            content,
            extras: Extras { any_hour: true, typing_seconds, ..Extras::default() },
            reply_to: None,
            idempotency_key: Some(format!("bot:{}:{cause}:{n}", bot.id)),
            send_at: None,
            metadata: Some(json!({ "bot": bot.id })),
        })
        .await?;
        Ok(())
    }

    /// A file somebody sent: its words when it is a voice message, the file itself for everything else.
    async fn take_file(&self, device: &str, bot: &Bot, h: &Heard, turn: &mut Turn) {
        let media = match self.message_file(device, &h.id).await {
            Ok(media) => media,
            Err(e) => {
                tracing::warn!(device, message = h.id, error = e.message, "a file did not reach the bot");
                turn.text = format!("{}\n({})", turn.text, h.kind).trim().to_owned();
                return;
            }
        };
        let Some(path) = media.file.clone() else { return };
        let mime = media.mime.clone().unwrap_or_else(|| "application/octet-stream".into());
        let kind = match h.kind.as_str() {
            "voice" | "audio" => "audio",
            "video" | "video_note" | "gif" => "video",
            "image" | "sticker" => "image",
            _ => "document",
        };
        let end = crate::media::extension(&mime);
        let name = media.name.clone().unwrap_or_else(|| format!("{}.{end}", h.kind));
        if kind == "audio"
            && let Some(listen) = &bot.wish.listen
        {
            match self.transcript(bot, listen, &path, &name, &mime).await {
                Ok(text) => {
                    turn.text = format!("{}\n{text}", turn.text).trim().to_owned();
                    // Next to the message, so that people and later turns can read it too.
                    let _ = self.keep_words(device, &h.id, Some(&h.chat), &text).await;
                    return;
                }
                Err(why) => {
                    _ = self
                        .bot_failed(device, &h.chat, bot, &format!("The voice message was not understood: {why}"))
                        .await
                }
            }
        }
        let size = tokio::fs::metadata(&path).await.map_or(0, |m| m.len());
        let link = match (&bot.wish.gateway_url, &media.id) {
            (Some(home), Some(id)) => self.file_link(home, id, &name, &mime).await.ok(),
            _ => None,
        };
        turn.files.push(Given { kind, name, mime, path, size, link });
    }

    async fn transcript(
        &self,
        bot: &Bot,
        listen: &Listen,
        path: &std::path::Path,
        name: &str,
        mime: &str,
    ) -> Result<String, String> {
        let url = service::base(listen.url(), &["/audio/transcriptions"]);
        let same = matches!(&bot.wish.service, Service::Openai { .. }) && bot.wish.service.url().starts_with(url);
        let key = listen.key.clone().or_else(|| bot.wish.service.clone().key().cloned().flatten().filter(|_| same));
        let model = listen.model.as_deref().unwrap_or("whisper-1");
        let bytes = self.to_hear(path, mime, model).await.map_err(|e| e.to_string())?;
        let ear = crate::speech::Listen { url, key: key.as_ref(), model, language: listen.language.as_deref() };
        let text = ear.hear(self.bots.http(), &bytes, name, mime).await?;
        if text.is_empty() { Err("no words in it".into()) } else { Ok(text) }
    }

    /// What a bot may want to know, with your own values over it.
    async fn about_person(&self, device: &str, bot: &Bot, s: &Stay, heard: Option<&Heard>) -> Map<String, Value> {
        let own = self.device(device).await.ok().and_then(|d| d.jid);
        let mut all = Map::from_iter([
            ("device".to_owned(), json!(device)),
            ("device_phone".to_owned(), json!(own.as_deref().map(number))),
            ("time".to_owned(), json!(webhook::rfc3339(now()))),
        ]);
        let mut put = |name: &str, v: Value| all.insert(name.into(), v);
        if let Some(h) = heard {
            let group = h.chat.ends_with("@g.us");
            let hidden = h.sender.ends_with("@lid");
            let known = self.name_of(device, &h.sender).or_else(|| Some(h.name.clone()).filter(|n| !n.is_empty()));
            put("phone", if hidden { Value::Null } else { json!(number(&h.sender)) });
            put("name", json!(known.unwrap_or_else(|| number(&h.sender))));
            put("chat", json!(h.chat));
            put("sender", json!(h.sender));
            put("group", json!(group));
            if group {
                let sql = "SELECT name FROM chats WHERE device_id = ?1 AND chat = ?2";
                let name = self.store.read_now(|c| c.query_row(sql, [device, &h.chat], |r| r.get(0)).optional());
                put("group_name", json!(name.ok().flatten().flatten().unwrap_or(None::<String>)));
            }
            put("message_id", json!(h.id));
            put("message_type", json!(h.kind));
            if let Some(ad) = h.origin.as_ref().filter(|o| !o.referral.is_empty()) {
                put("ad", json!(ad.referral));
            }
            if let Some(target) = &h.reply_to {
                let quoted = self.message(device, target).await.ok().and_then(|m| m.text);
                put("reply_to", json!({ "id": target, "text": quoted }));
            }
            let fields = self.store.read_now(|c| crate::person::fields(c, device, &h.sender)).unwrap_or_default();
            if !fields.is_empty() {
                put("fields", Value::Object(fields));
            }
        }
        all.extend(bot.wish.variables.clone());
        all.extend(s.variables.clone());
        all
    }

    /// The conversation so far, for a model that keeps nothing itself.
    fn said_before(
        &self,
        device: &str,
        chat: &str,
        since: i64,
        count: u32,
        now: &[Heard],
    ) -> Result<Vec<(bool, String)>, ApiError> {
        let sql = "SELECT id, from_me, content, metadata ->> '$.transcript', sender FROM messages
            WHERE device_id = ?1 AND chat = ?2 AND created_at >= ?3 AND deleted_at IS NULL
            ORDER BY created_at DESC, seq DESC LIMIT ?4";
        type Found = (String, bool, Option<String>, Option<String>, Option<String>);
        let found: Vec<Found> = self.store.read_now(|c| {
            let more = i64::from(count) + now.len() as i64;
            c.prepare_cached(sql)?
                .query_map(params![device, chat, since, more], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })?
                .collect()
        })?;
        let group = chat.ends_with("@g.us");
        let mut all = Vec::new();
        for (id, ours, content, transcript, sender) in found {
            if now.iter().any(|h| h.id == id) {
                continue;
            }
            let content = content.and_then(|t| serde_json::from_str::<Content>(&t).ok());
            let said = transcript.or_else(|| {
                let content = content?;
                let words = words::about(&content);
                Some(if words.trim().is_empty() { format!("({})", content.kind()) } else { words })
            });
            let Some(mut said) = said else { continue };
            if let Some(sender) = sender.filter(|_| group && !ours) {
                said = format!("{}: {said}", self.shown(device, &sender));
            }
            all.push((ours, said));
        }
        all.truncate(count as usize);
        all.reverse();
        Ok(all)
    }

    /// Starts a bot in a chat without waiting for a message there.
    pub async fn start_bot(
        &self,
        device: &str,
        id: &str,
        chat: &str,
        text: Option<String>,
        variables: Map<String, Value>,
        talk: Option<String>,
    ) -> Result<Talk, ApiError> {
        self.start_bot_when(device, id, chat, text, variables, talk, None).await
    }

    #[expect(clippy::too_many_arguments)]
    pub(crate) async fn start_bot_when(
        &self,
        device: &str,
        id: &str,
        chat: &str,
        text: Option<String>,
        variables: Map<String, Value>,
        talk: Option<String>,
        due: Option<crate::schedule::Due>,
    ) -> Result<Talk, ApiError> {
        self.bot_can_begin(device, id, text.as_deref())?;
        let bot = self.whole_bot(device, id)?;
        let chat = self.bot_chat(device, chat).await?;
        let text = text.unwrap_or_default();
        let mut s = Stay::new(Some(bot.id.clone()), variables);
        s.talk = talk.unwrap_or(s.talk);
        s.lives(&bot.wish);
        let (talk, row, to) = (s.talk.clone(), device.to_owned(), chat.clone());
        let shown = self
            .store
            .write(move |c| {
                if let Some(due) = due
                    && !due(c)?
                {
                    return Ok(None);
                }
                s.keep(c, &row, &to)?;
                s.shown(c, &row, &to).map(Some)
            })
            .await?
            .ok_or_else(crate::schedule::changed)?;
        self.bots.due.notify_one();
        self.tell_of_bot("bot.started", device, &chat, Some(&bot), json!({ "conversation": talk })).await;
        self.bot_queue(device, &chat, Job::Begin { talk, text });
        Ok(shown)
    }

    pub fn bot_can_begin(&self, device: &str, id: &str, text: Option<&str>) -> Result<(), ApiError> {
        let bot = self.whole_bot(device, id)?;
        if text.is_none_or(|t| t.trim().is_empty()) && !bot.wish.service.speaks_first() {
            let what = "This bot only answers. Say in \"text\" what it should answer, as if the person had written it.";
            return Err(bad(what));
        }
        Ok(())
    }

    async fn bot_begins(&self, device: &str, chat: &str, talk: &str, text: String) -> Result<(), ApiError> {
        // Another start or a message may have come first.
        let Some(s) = self.stay(device, chat)?.filter(|s| s.talk == talk && !s.quiet()) else { return Ok(()) };
        self.speak(device, chat, s, text, true, talk).await
    }

    /// Something happens in a conversation without a message of the person.
    async fn speak(
        &self,
        device: &str,
        chat: &str,
        s: Stay,
        text: String,
        first: bool,
        cause: &str,
    ) -> Result<(), ApiError> {
        let Some(bot) = s.bot.as_deref().and_then(|id| self.whole_bot(device, id).ok()) else { return Ok(()) };
        let mut about = self.about_person(device, &bot, &s, None).await;
        let known = [
            ("chat", json!(chat)),
            ("sender", json!(chat)),
            ("phone", if chat.ends_with("@s.whatsapp.net") { json!(number(chat)) } else { Value::Null }),
            ("name", json!(self.shown(device, chat))),
            ("group", json!(chat.ends_with("@g.us"))),
        ];
        for (name, value) in known {
            about.entry(name).or_insert(value);
        }
        let before = match bot.wish.service.remembers() {
            Some(count) => self.said_before(device, chat, s.started_at, count, &[])?,
            None => Vec::new(),
        };
        let turn = Turn { talk: s.talk.clone(), first, text, about, before, ..Turn::default() };
        self.converse(device, chat, &bot, s, turn, cause).await.map(drop)
    }

    async fn bot_nudges(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let taken = self.change_stay(device, chat, |there| {
            let s = there.as_mut().filter(|s| !s.quiet() && s.nudge_at.is_some_and(|at| at <= now()))?;
            let at = s.nudge_at.take()?;
            Some((s.clone(), at))
        });
        let Some((s, at)) = taken.await? else { return Ok(()) };
        let Some(bot) = s.bot.as_deref().and_then(|id| self.whole_bot(device, id).ok()) else { return Ok(()) };
        let Some(nudge) = bot.wish.nudge.clone() else { return Ok(()) };
        let cause = format!("nudge:{}:{at}", s.talk);
        if let Some(text) = &nudge.text {
            self.bot_sends(device, chat, &bot, &format!("{cause}:text"), 0, plain_text(text)).await?;
        }
        match nudge.tell_bot {
            Some(text) => self.speak(device, chat, s, text, false, &cause).await,
            None => Ok(()),
        }
    }

    async fn bot_ends(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let Some(s) = self.stay(device, chat)? else { return Ok(()) };
        if s.quiet() {
            return Ok(());
        }
        if s.quiet_until > 0 {
            // Only the pause is over. The next message starts a new conversation.
            return self.pause_is_over(device, chat).await;
        }
        let Some(bot) = s.bot.as_deref().and_then(|id| self.whole_bot(device, id).ok()) else { return Ok(()) };
        let limit = bot.wish.ends_after_minutes;
        if limit == 0 || s.last_at + limit * 60 > now() {
            return Ok(());
        }
        self.end_talk(device, chat, "silence").await?;
        if let Some(text) = &bot.wish.goodbye {
            self.bot_sends(device, chat, &bot, &format!("silence:{}", s.talk), 0, plain_text(text)).await?;
        }
        Ok(())
    }

    async fn pause_is_over(&self, device: &str, chat: &str) -> Result<(), ApiError> {
        let over = self.change_stay(device, chat, |there| there.take_if(|s| s.quiet_until > 0 && !s.quiet()));
        if let Some(s) = over.await? {
            let bot = s.bot.as_deref().and_then(|id| self.whole_bot(device, id).ok());
            self.tell_of_bot("bot.resumed", device, chat, bot.as_ref(), json!({ "reason": "time" })).await;
        }
        Ok(())
    }

    /// The models a service has. With `bot` it is asked with the key that bot has, when it is the same server.
    pub async fn bot_models(&self, device: &str, service: Service, bot: Option<&str>) -> Result<Vec<String>, ApiError> {
        self.line(device)?;
        if !matches!(service, Service::Openai { .. }) {
            return Err(bad("service.type: only openai has a list of models."));
        }
        let mut wish = Wish { service, ..Wish::default() };
        if let Some(id) = bot {
            wish.keep_secrets(&mut self.whole_bot(device, id)?.wish);
        }
        wish.service.check_url().map_err(bad)?;
        let names = wish.service.models(self.bots.http()).await;
        names.map_err(|why| ApiError::new(502, "BOT_FAILED", service::plainly(why)))
    }

    /// Asks a bot without WhatsApp. Nothing is sent, and nobody else sees it.
    pub async fn try_bot(&self, device: &str, id: &str, draft: Option<Wish>, trial: Trial) -> Result<Tried, ApiError> {
        let Trial { text, conversation, variables, anyway } = trial;
        let mut bot = self.whole_bot(device, id)?;
        if let Some(mut wish) = draft {
            wish.keep_secrets(&mut bot.wish);
            wish.check()?;
            self.guard_bot(&wish).await?;
            bot.wish = wish;
        }
        let known = conversation.as_ref().and_then(|c| self.bots.tests.lock().remove(c));
        let first = known.is_none();
        let conversation = conversation.filter(|_| !first).unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let (_, mut memory, options) = known.unwrap_or_default();
        // The rules of the bot count here as they do in a chat.
        let words = text.trim().to_lowercase();
        let tried = |steps, silent| Ok(Tried { conversation: conversation.clone(), steps, took_ms: 0, silent });
        if first && !anyway {
            let starts = bot.wish.words.is_empty() || hears(&bot.wish.words, bot.wish.how, &text);
            let silent = [(!starts, Silent::Words), (!bot.wish.open_now(), Silent::Hours)];
            if let Some((_, why)) = silent.into_iter().find(|(is, _)| *is) {
                return tried(Vec::new(), Some(why));
            }
        }
        if !first && is_one_of(&words, &bot.wish.stop_words) {
            let last = bot.wish.goodbye.as_deref().map(|text| Step::Message { content: Box::new(plain_text(text)) });
            return tried(last.into_iter().chain([Step::End]).collect(), None);
        }
        if is_one_of(&words, &bot.wish.person_words) {
            return tried(vec![Step::Person], None);
        }
        let s = Stay::new(Some(bot.id.clone()), variables);
        let mut about = self.about_person(device, &bot, &s, None).await;
        for (name, value) in [("name", json!("Test")), ("phone", json!("10000000000")), ("message_type", json!("text"))]
        {
            about.entry(name).or_insert(value);
        }
        let mut turn = Turn { talk: conversation.clone(), first, text, about, ..Turn::default() };
        // A model reads the earlier messages. Here they are not in the list of messages.
        let past = memory.remove("past").and_then(|p| serde_json::from_value(p).ok()).unwrap_or_default();
        turn.before = past;
        let as_heard = Heard {
            id: String::new(),
            chat: String::new(),
            sender: String::new(),
            name: String::new(),
            kind: "text".into(),
            content: plain_text(&turn.text),
            mentions: Vec::new(),
            reply_to: None,
            origin: None,
            at: now(),
        };
        if let Some((label, value)) = picked(&options, &as_heard, &turn.text) {
            (turn.text, turn.picked) = (label, Some(value).filter(|v| !v.is_null()));
        }
        let start = std::time::Instant::now();
        let said = bot.wish.service.answer(self.bots.http(), &mut memory, &turn).await;
        let said = said.map_err(|why| ApiError::new(502, "BOT_FAILED", service::plainly(why)))?;
        let took_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        let (steps, options) = bot.wish.steps(said);
        let mut past = turn.before;
        past.push((false, turn.text));
        past.extend(steps.iter().filter_map(|s| match s {
            Step::Message { content } => Some((true, words::about(content))),
            _ => None,
        }));
        memory.insert("past".into(), json!(past));
        if !matches!(steps.last(), Some(Step::End)) {
            let mut tests = self.bots.tests.lock();
            tests.retain(|_, (at, ..)| *at > now() - 3600);
            if tests.len() < 200 {
                tests.insert(conversation.clone(), (now(), memory, options));
            }
        }
        Ok(Tried { conversation, steps, took_ms, silent: None })
    }

    /// Messages that came just before a stop and were not answered yet.
    async fn bots_catch_up(&self) -> anyhow::Result<()> {
        let since = now() - FRESH;
        let left: Vec<(String, String, String)> = self
            .store
            .write(move |c| {
                c.execute("DELETE FROM bot_waiting WHERE at < ?1", [since])?;
                c.prepare("SELECT device_id, chat, message FROM bot_waiting ORDER BY at, rowid")?
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect()
            })
            .await?;
        for (device, chat, id) in left {
            // A vote or a reaction is not in the list of messages.
            let Ok(m) = self.message(&device, &id).await else { continue };
            let (Some(sender), Some(content)) = (m.sender, m.content) else { continue };
            let heard = Heard {
                id,
                name: self.shown(&device, &sender),
                sender,
                kind: m.kind,
                content,
                mentions: m.mentions.into_iter().map(|a| a.0).collect(),
                reply_to: m.reply_to,
                origin: m.origin,
                at: m.created_at,
                chat: chat.clone(),
            };
            self.bot_queue(&device, &chat, Job::Heard(Box::new(heard)));
        }
        Ok(())
    }
}

impl Bot {
    fn name(&self) -> &str {
        if self.wish.name.is_empty() { self.wish.service.name() } else { &self.wish.name }
    }
}

fn plain_text(text: &str) -> Content {
    Content::Text { text: text.into(), link_preview: false }
}

/// Watches for people who do not answer and for pauses that are over.
pub(crate) async fn run(core: Weak<Core>) {
    if let Some(core) = core.upgrade()
        && let Err(e) = core.bots_catch_up().await
    {
        tracing::error!(error = %format!("{e:#}"), "the bots could not go on where they were");
    }
    loop {
        let Some(core) = core.upgrade() else { return };
        type Due = (String, String, bool);
        let found = core.store.read_now(|c| {
            let due = "CASE WHEN quiet_until > 0 THEN quiet_until ELSE min(coalesce(nudge_at, ?2), coalesce(ends_at, ?2)) END";
            let sql = format!(
                "SELECT device_id, chat, quiet_until = 0 AND coalesce(nudge_at, ?2) <= ?1 FROM bot_talks WHERE {due} <= ?1 LIMIT 500"
            );
            let all: Vec<Due> = c
                .prepare_cached(&sql)?
                .query_map([now(), EVER], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?;
            let next: Option<i64> = c.query_row(&format!("SELECT min({due}) FROM bot_talks WHERE ?1 = ?1"), [0, EVER], |r| r.get(0))?;
            Ok((all, next))
        });
        let (due, next) = found.unwrap_or_else(|e| {
            tracing::error!(error = %format!("{e:#}"), "the clock of the bots stopped for a moment");
            (Vec::new(), None)
        });
        let some = !due.is_empty();
        for (device, chat, nudge) in due {
            core.bot_queue(&device, &chat, if nudge { Job::Nudge } else { Job::Silence });
        }
        let pause = next.map_or(60, |at| (at - now()).clamp(1, 60));
        // What was just handed out needs a moment to be done.
        let pause = Duration::from_secs(if some { 1 } else { pause.unsigned_abs() });
        tokio::select! {
            () = core.bots.due.notified() => {}
            () = tokio::time::sleep(pause) => {}
        }
        drop(core);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(steps: &[Step]) -> Vec<String> {
        steps
            .iter()
            .map(|s| match s {
                Step::Message { content } => format!("{}: {}", content.kind(), content.text().unwrap_or("-")),
                Step::Wait { seconds } => format!("wait {seconds}"),
                Step::Person => "person".into(),
                Step::End => "end".into(),
            })
            .collect()
    }

    fn pick(labels: &[&str]) -> Say {
        Say::Pick { text: String::new(), options: labels.iter().map(|l| Pick::new(*l, *l)).collect() }
    }

    #[test]
    fn an_answer_becomes_messages_in_the_order_it_was_said() {
        let wish = Wish { split: true, person_mark: Some("#person".into()), ..Wish::default() };
        let said = vec![
            Say::Text("**Hello**\n\nHow can we help?".into()),
            Say::Wait(900.0),
            Say::File { url: "https://a.id/x.mp3".into(), kind: "audio", caption: None },
            Say::Text("Pick one".into()),
            pick(&["Prices", "Hours"]),
            Say::Text("#person".into()),
        ];
        let (steps, picks) = wish.steps(said);
        let all = texts(&steps);
        assert_eq!(
            all,
            [
                "text: *Hello*",
                "text: How can we help?",
                "wait 60",
                "voice: -",
                "text: Pick one\n\n1. Prices\n2. Hours",
                "person"
            ]
        );
        assert_eq!(picks.len(), 2);
    }

    #[test]
    fn answers_to_pick_from_look_as_wished_and_fall_back_to_numbers() {
        let of = |choices, labels: &[&str]| {
            texts(&Wish { choices, ..Wish::default() }.steps(vec![pick(labels)]).0).remove(0)
        };
        assert_eq!(of(Choices::Buttons, &["A", "B"]), "buttons: 👇");
        assert_eq!(of(Choices::Buttons, &["A", "B", "C", "D"]), "list: 👇");
        assert!(of(Choices::Poll, &["A", "B"]).starts_with("poll"));
        assert_eq!(of(Choices::Poll, &["A"]), "text: 1. A", "a poll needs two answers");
        let long = "A label that is far too long for a button of WhatsApp";
        assert_eq!(of(Choices::Buttons, &[long]), format!("text: 1. {long}"));
    }

    #[test]
    fn a_pick_is_known_by_number_words_and_button() {
        let options = [Pick::new("Red", "/red"), Pick::new("Blue", "/blue"), Pick::new("Green", "/green")];
        let heard = |content| Heard {
            id: "1".into(),
            chat: "c".into(),
            sender: "s".into(),
            name: String::new(),
            kind: "text".into(),
            content,
            mentions: Vec::new(),
            reply_to: None,
            origin: None,
            at: 0,
        };
        let by_text = |t: &str| picked(&options, &heard(plain_text(t)), t);
        assert_eq!(by_text(" blue "), Some(("Blue".into(), json!("/blue"))));
        assert_eq!(by_text("3."), Some(("Green".into(), json!("/green"))));
        assert_eq!(by_text("1, 3"), Some(("Red, Green".into(), Value::Null)));
        assert_eq!(
            (by_text("4"), by_text("0"), by_text("I want red")),
            (None, None, None),
            "these are words for the bot"
        );
        let button = Content::Choice { id: "2".into(), text: "Blue".into(), description: None, from: "buttons".into() };
        assert_eq!(picked(&options, &heard(button), "Blue"), Some(("Blue".into(), json!("/blue"))));
    }

    #[test]
    fn keys_stay_where_they_were_and_never_show() {
        let wish = |v: Value| serde_json::from_value::<Wish>(v).unwrap();
        let http = |url: &str, more: Value| {
            let mut service = json!({ "type": "http", "url": url });
            service.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            wish(json!({ "service": service }))
        };
        let full = || http("https://bot.id/a", json!({ "key": "secret", "headers": { "x-team": "blue" } }));
        let mut new = http("https://bot.id/b", json!({ "headers": { "x-team": "hidden", "x-new": "1" } }));
        new.keep_secrets(&mut full());
        let kept = serde_json::to_value(&new.service).unwrap();
        assert_eq!((&kept["key"], &kept["headers"]), (&json!("secret"), &json!({ "x-team": "blue", "x-new": "1" })));
        let mut elsewhere = http("https://other.id/a", json!({}));
        elsewhere.keep_secrets(&mut full());
        assert!(elsewhere.service.key().unwrap().is_none(), "a key never moves to another server by itself");
    }
}

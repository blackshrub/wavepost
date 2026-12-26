//! Operations for bots: programs that hold a conversation with the people who write.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::patch::{Alone, Id, Patch};
use super::types::{Address, Destination};
use super::{DONE, Nothing, Op, Scope, Verb, op};
use crate::bot::{Service, Trial, Wish};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct One {
    id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Try {
    id: String,
    /// What the person writes.
    text: String,
    /// From the answer before, to go on with that conversation.
    #[serde(default)]
    conversation: Option<String>,
    /// Your own values for this conversation.
    #[serde(default)]
    variables: Map<String, Value>,
    /// Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is.
    #[serde(default)]
    changes: Option<Patch<Wish, Alone>>,
    /// Ask also when the bot would leave this message alone because of its words or its hours.
    #[serde(default)]
    anyway: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Offer {
    /// A service of the type `openai`. Its `model` may be left out.
    service: Service,
    /// Use the saved key of this bot, when you leave the key out.
    #[serde(default)]
    bot: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Start {
    id: String,
    chat: Destination,
    /// What the bot answers first, as if the person had written it. A flow that greets by itself needs none.
    #[serde(default)]
    text: Option<String>,
    /// Your own values for this conversation, such as an order number.
    #[serde(default)]
    variables: Map<String, Value>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Talks {
    /// Only the chats of this bot.
    #[serde(default)]
    bot: Option<String>,
    /// Only this chat. The answer is empty when no bot was there.
    #[serde(default)]
    chat: Option<Address>,
    /// `true` gives the chats that wait for a person, `false` those where a bot talks.
    #[serde(default)]
    paused: Option<bool>,
    /// 1 to 500, 100 when left out. The latest come first.
    #[serde(default)]
    limit: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct InChat {
    chat: Destination,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Pause {
    chat: Destination,
    /// How long. Until somebody resumes it when left out.
    #[serde(default)]
    minutes: Option<i64>,
}

pub fn ops() -> Vec<Op> {
    use Scope::{Manage, Read, Send};
    use Verb::{Delete, Get, Patch as Change, Post};
    vec![
        op("bots.list", Get, "/devices/{device}/bots", Read, "List the bots of a device.", |cx, _: Nothing| async move {
            cx.core.bots(&cx.device)
        }),
        op(
            "bots.create",
            Post,
            "/devices/{device}/bots",
            Manage,
            "Let a program answer the people who write: your own, n8n, Typebot, Dify, Flowise, OpenAI, Langflow, Dialogflow and more.",
            |cx, i: Wish| async move { cx.core.save_bot(&cx.device, None, i).await },
        )
        .status(201),
        op("bots.get", Get, "/devices/{device}/bots/{id}", Read, "Read one bot.", |cx, i: One| async move {
            cx.core.bot(&cx.device, &i.id)
        }),
        op(
            "bots.update",
            Change,
            "/devices/{device}/bots/{id}",
            Manage,
            "Change a bot. Only the fields you send change, and a key you leave out stays.",
            |cx, i: Patch<Wish, Id>| async move {
                let id = i.beside.clone().unwrap_or_default();
                let wish = i.apply(&cx.core.bot(&cx.device, &id)?.wish)?;
                cx.core.save_bot(&cx.device, Some(id), wish).await
            },
        ),
        op(
            "bots.delete",
            Delete,
            "/devices/{device}/bots/{id}",
            Manage,
            "Remove a bot and its conversations. The messages stay.",
            |cx, i: One| async move {
                cx.core.remove_bot(&cx.device, &i.id).await?;
                Ok(DONE)
            },
        ),
        op(
            "bots.models",
            Post,
            "/devices/{device}/bots/models",
            Manage,
            "List the models of OpenAI or a service that speaks like it, to choose one for a bot.",
            |cx, i: Offer| async move { cx.core.bot_models(&cx.device, i.service, i.bot.as_deref()).await },
        ),
        op(
            "bots.test",
            Post,
            "/devices/{device}/bots/{id}/test",
            Manage,
            "Ask a bot something and read its answer here. Nothing goes to WhatsApp.",
            |cx, i: Try| async move {
                let draft = i.changes.map(|c| c.apply(&cx.core.bot(&cx.device, &i.id)?.wish)).transpose()?;
                let Try { id, text, conversation, variables, anyway, .. } = i;
                cx.core.try_bot(&cx.device, &id, draft, Trial { text, conversation, variables, anyway }).await
            },
        ),
        op(
            "bots.start",
            Post,
            "/devices/{device}/bots/{id}/start",
            Send,
            "Start a bot in a chat without waiting for a message there. It ends a pause and the conversation before.",
            |cx, i: Start| async move {
                if let Some(by) = &cx.caller.bound {
                    by.allows(&[&i.chat.0], crate::core::now())?;
                }
                cx.core.start_bot(&cx.device, &i.id, &i.chat.0, i.text, i.variables, None).await
            },
        )
        .status(202),
        op(
            "bots.conversations",
            Get,
            "/devices/{device}/bot-conversations",
            Read,
            "List the chats that a bot talks in, or is paused in.",
            |cx, i: Talks| async move { {
                cx.core.bot_talks(&cx.device, i.bot, i.chat.map(|c| c.0), i.paused, i.limit.unwrap_or(100).clamp(1, 500)).await
            } },
        ),
        op(
            "bots.conversation",
            Get,
            "/devices/{device}/bot-conversations/{chat}",
            Read,
            "Read where a bot and one chat stand.",
            |cx, i: InChat| async move { cx.core.bot_talk(&cx.device, &i.chat.0).await },
        ),
        op(
            "bots.pause",
            Post,
            "/devices/{device}/bot-conversations/{chat}/pause",
            Send,
            "Make the bots of a device quiet in one chat, also in one where no bot talked yet.",
            |cx, i: Pause| async move { cx.core.pause_bot(&cx.device, &i.chat.0, i.minutes).await },
        ),
        op(
            "bots.resume",
            Post,
            "/devices/{device}/bot-conversations/{chat}/resume",
            Send,
            "Let the bot answer in a chat again, from where it was.",
            |cx, i: InChat| async move {
                cx.core.resume_bot(&cx.device, &i.chat.0).await?;
                Ok(DONE)
            },
        ),
        op(
            "bots.end",
            Delete,
            "/devices/{device}/bot-conversations/{chat}",
            Send,
            "End a conversation, and a pause with it. The next message starts a new one.",
            |cx, i: InChat| async move {
                cx.core.finish_bot(&cx.device, &i.chat.0).await?;
                Ok(DONE)
            },
        ),
    ]
}

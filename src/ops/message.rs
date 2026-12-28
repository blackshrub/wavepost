//! What can be done with one message besides sending it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::gateway::{deliver, note, question, target};
use super::types::{Address, PaymentAnswer, Reported, Sent};
use super::whatsapp::{AnswerPayment, AskAgain, CallOffCall, CallOffEvent, Comment, LabelMessage};
use super::{Context, DONE, Done, Op, Scope, Verb, op};
use crate::content::{Content, Extras};
use crate::core::{ApiError, Message, NewMessage, STATUS};
use crate::engine::Change;
use crate::relay::RelayMessage;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Press {
    id: String,
    /// The id or the text of the button or the row.
    option: String,
    /// Wait up to this many seconds for WhatsApp's answer.
    #[serde(default)]
    wait_seconds: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct One {
    id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ToPayment {
    id: String,
    /// `decline` says no to somebody's request, `cancel` takes back your own.
    answer: PaymentAnswer,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WriteComment {
    id: String,
    text: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Labelled {
    /// The id of the label, from `labels.list`.
    label: String,
    id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OneGroup {
    group: Address,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SendMore {
    id: String,
    /// The people who should see the status too, by phone number.
    audience: Vec<Address>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Debug, Serialize, JsonSchema)]
struct NewId {
    id: String,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Whole {
    id: String,
    /// The message in WhatsApp's own form, with its names for every field. Bytes are base64.
    message: Value,
}

fn wrong(code: &'static str, text: impl Into<String>) -> ApiError {
    ApiError::new(400, code, text)
}

async fn press(cx: &Context, i: Press) -> Result<Message, ApiError> {
    let m = cx.core.message(&cx.device, &i.id).await?;
    if m.from_me {
        return Err(wrong(
            "OWN_MESSAGE",
            "This number sent the message itself. Only the other side can press its buttons.",
        ));
    }
    let content = m.content.as_ref();
    let choices = content.map(Content::choices).unwrap_or_default();
    if choices.is_empty() {
        return Err(wrong("NOTHING_TO_PRESS", "This message has no button or row that answers."));
    }
    let same = |a: &str| a.trim().to_lowercase() == i.option.trim().to_lowercase();
    let found = choices.iter().find(|c| c.0 == i.option).or_else(|| choices.iter().find(|c| same(c.1)));
    let Some((id, text, description)) = found else {
        let all: Vec<String> = choices.iter().map(|c| format!("\"{}\"", c.1)).collect();
        return Err(wrong("VALIDATION_ERROR", format!("option: choose one of {}.", all.join(", "))));
    };
    let from = if matches!(content, Some(Content::List { .. })) { "list" } else { "buttons" };
    let content = Content::Choice {
        id: (*id).into(),
        text: (*text).into(),
        description: description.cloned(),
        from: from.into(),
    };
    let new = NewMessage {
        device: cx.device.clone(),
        chat: m.chat.clone(),
        content,
        extras: Extras::default(),
        reply_to: Some(i.id),
        idempotency_key: cx.idempotency_key.clone(),
        send_at: None,
        metadata: None,
        id: None,
    };
    deliver(cx, new, i.wait_seconds).await
}

async fn call_off(cx: &Context, id: String) -> Result<Sent, ApiError> {
    let (question, content) = question(cx, &id).await?;
    let canceled = match &content {
        Some(Content::Event { canceled, .. } | Content::ScheduledCall { canceled, .. }) => *canceled,
        _ => return Err(wrong("NOTHING_TO_CALL_OFF", "This message is not an event or a planned call.")),
    };
    if !question.key.from_me {
        return Err(ApiError::new(403, "NOT_YOUR_MESSAGE", "Only the number that made the plan can call it off."));
    }
    if canceled {
        return Err(ApiError::new(409, "ALREADY_CALLED_OFF", "This was called off already."));
    }
    let (_, m) = target(cx, &id).await?;
    let sent = match content {
        Some(Content::Event { .. }) => cx.core.act(&cx.device, CallOffEvent { question }).await?,
        _ => cx.core.act(&cx.device, CallOffCall { key: question.key }).await?,
    };
    note(cx, &sent, &m, Change::CalledOff { target: id }).await?;
    Ok(sent)
}

async fn answer_payment(cx: &Context, i: ToPayment) -> Result<Sent, ApiError> {
    let (key, m) = target(cx, &i.id).await?;
    if !matches!(m.content, Some(Content::PaymentRequest { .. })) {
        return Err(wrong("NOT_A_PAYMENT_REQUEST", "This message does not ask for money."));
    }
    let own = i.answer == PaymentAnswer::Cancel;
    if own != key.from_me {
        let text =
            if own { "Only your own request can be taken back." } else { "Your own request can only be taken back." };
        return Err(wrong("VALIDATION_ERROR", format!("answer: {text}")));
    }
    cx.core.act(&cx.device, AnswerPayment { key, answer: i.answer }).await
}

async fn label(cx: &Context, i: Labelled, on: bool) -> Result<Done, ApiError> {
    let (key, _) = target(cx, &i.id).await?;
    cx.core.act(&cx.device, LabelMessage { label: i.label, chat: key.chat, id: key.id, on }).await
}

pub fn ops() -> Vec<Op> {
    use Scope::{Manage, Read, Send};
    use Verb::{Delete, Get, Post};
    vec![
        op(
            "messages.practice",
            Post,
            "/devices/{device}/messages/practice",
            Send,
            "Write to a practice number as one of its people, to try your webhook or bot without a phone. Real numbers refuse it.",
            |cx, i: RelayMessage| async move { cx.core.practice_receive(&cx.device, i).await },
        )
        .not_a_tool(),
        op(
            "messages.press",
            Post,
            "/devices/{device}/messages/{id}/press",
            Send,
            "Press a button or choose a row in a message that came in, as a person would.",
            |cx, i: Press| async move { press(&cx, i).await },
        )
        .keeps_limits()
        .status(202),
        op(
            "messages.call_off",
            Post,
            "/devices/{device}/messages/{id}/call-off",
            Send,
            "Call off an event or a planned call that this number sent. Everybody in the chat sees it.",
            |cx, i: One| async move { call_off(&cx, i.id).await },
        ),
        op(
            "messages.answer_payment",
            Post,
            "/devices/{device}/messages/{id}/payment-answer",
            Send,
            "Say no to a request for money, or take back your own.",
            |cx, i: ToPayment| async move { answer_payment(&cx, i).await },
        ),
        op(
            "messages.comment",
            Post,
            "/devices/{device}/messages/{id}/comments",
            Send,
            "Comment on a post in the announcement group of a community.",
            |cx, i: WriteComment| async move {
                if i.text.trim().is_empty() {
                    return Err(wrong("VALIDATION_ERROR", "text: write something."));
                }
                let (key, _) = target(&cx, &i.id).await?;
                if !key.chat.ends_with("@g.us") {
                    return Err(wrong("NOT_A_GROUP", "Comments exist only in the announcement group of a community."));
                }
                cx.core.act(&cx.device, Comment { key, text: i.text }).await
            },
        ),
        op(
            "messages.ask_again",
            Post,
            "/devices/{device}/messages/{id}/ask-again",
            Manage,
            "Ask your phone for a message that could not be read here. Its words take the place of the empty one when they come.",
            |cx, i: One| async move {
                let (key, m) = target(&cx, &i.id).await?;
                if !matches!(m.content, Some(Content::Unreadable { .. })) {
                    return Err(ApiError::new(409, "READABLE", "This message was read. There is nothing to ask for."));
                }
                cx.core.act(&cx.device, AskAgain { key, at: m.created_at }).await
            },
        ),
        op(
            "messages.report",
            Post,
            "/devices/{device}/messages/{id}/report",
            Manage,
            "Report one message or status to WhatsApp. `groups.report` tells the admins of a group instead.",
            |cx, i: One| async move {
                let m = cx.core.message(&cx.device, &i.id).await?;
                let what = if m.chat == STATUS { Reported::Status } else { Reported::Message };
                cx.core.report(&cx.device, m, what).await?;
                Ok::<Done, _>(DONE)
            },
        ),
        op(
            "groups.report_to_whatsapp",
            Post,
            "/devices/{device}/groups/{group}/report-to-whatsapp",
            Manage,
            "Report a group to WhatsApp, with its newest message as the proof.",
            |cx, i: OneGroup| async move {
                cx.core.report_group(&cx.device, i.group.0).await?;
                Ok::<Done, _>(DONE)
            },
        ),
        op(
            "messages.raw",
            Get,
            "/devices/{device}/messages/{id}/raw",
            Read,
            "Read a message in WhatsApp's own form, with everything in it that no other field shows.",
            |cx, i: One| async move {
                let m = cx.core.message(&cx.device, &i.id).await?;
                let message = cx.core.whole_message(&cx.device, &m.id)?;
                let text =
                    "WhatsApp's own form of this message is not stored. It is there once a message came or went out.";
                let message = message.ok_or_else(|| ApiError::new(404, "RAW_NOT_FOUND", text))?;
                Ok(Whole { id: m.id, message })
            },
        ),
        op(
            "messages.new_id",
            Get,
            "/devices/{device}/new-message-id",
            Read,
            "Make a message id before you send. Give it as `id` to a send operation, and your own records know the message first.",
            |_, _: Empty| async move { Ok(NewId { id: crate::outbox::new_message_id() }) },
        ),
        op(
            "labels.add_message",
            Post,
            "/devices/{device}/labels/{label}/messages/{id}",
            Manage,
            "Put a label on one message.",
            |cx, i: Labelled| async move { label(&cx, i, true).await },
        ),
        op(
            "labels.take_message",
            Delete,
            "/devices/{device}/labels/{label}/messages/{id}",
            Manage,
            "Take a label off one message.",
            |cx, i: Labelled| async move { label(&cx, i, false).await },
        ),
        op(
            "status.send_more",
            Post,
            "/devices/{device}/status/{id}/audience",
            Send,
            "Show a status that is out already to more people, for the rest of its 24 hours.",
            |cx, i: SendMore| async move { cx.core.show_status_to(&cx.device, &i.id, i.audience).await },
        ),
    ]
}

//! Operations of a device whose messages a program of the owner carries.

use super::{DONE, Nothing, Op, Scope, Verb, op};
use crate::relay::{RelayMessage, RelayStatus, RelayWish};

pub fn ops() -> Vec<Op> {
    use Scope::{Manage, Send, Session};
    use Verb::{Delete, Get, Post, Put};
    vec![
        op(
            "relay.connect",
            Put,
            "/devices/{device}/relay",
            Session,
            "Hand the messages of a device to a program of yours in place of a linked phone, for a web chat, SMS or any other way to people.",
            |cx, i: RelayWish| async move { cx.core.connect_relay(&cx.device, i).await },
        )
        .not_a_tool(),
        op(
            "relay.get",
            Get,
            "/devices/{device}/relay",
            Manage,
            "Read which program carries the messages of a device.",
            |cx, _: Nothing| async move { cx.core.relay(&cx.device) },
        ),
        op(
            "relay.disconnect",
            Delete,
            "/devices/{device}/relay",
            Session,
            "Stop handing the messages of a device to a program. Its chats stay, and it can be linked to a phone afterwards.",
            |cx, _: Nothing| async move { cx.core.disconnect_relay(&cx.device).await.map(|()| DONE) },
        ),
        op(
            "relay.receive",
            Post,
            "/devices/{device}/relay/messages",
            Send,
            "Your program hands in a message that somebody wrote. Webhooks, bots and Chatwoot get it like one from WhatsApp.",
            |cx, i: RelayMessage| async move { cx.core.relay_receive(&cx.device, i).await },
        )
        .not_a_tool(),
        op(
            "relay.status",
            Post,
            "/devices/{device}/relay/status",
            Send,
            "Your program tells that messages were delivered, read or played, or that they failed.",
            |cx, i: RelayStatus| async move { cx.core.relay_status(&cx.device, i).await.map(|()| DONE) },
        )
        .not_a_tool(),
    ]
}

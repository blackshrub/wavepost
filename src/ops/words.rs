//! What a field of a request means, for those whose own type has no sentence. Only the description of the API has them:
//! an agent pays for every word in its list of tools, and there the name of the field and of the tool are enough.

/// The operation, or its area, or nothing for everywhere. Then the field, then the sentence.
const WORDS: &[(&str, &str, &str)] = &[
    ("webhooks.resend", "id", "The id of the webhook that should get the events again."),
    ("webhooks", "id", "The id of the webhook, from `webhooks.list`."),
    ("blasts", "id", "The id of the blast, from the answer to `blasts.create`."),
    ("follow_ups", "id", "The id of the follow-up, from `follow_ups.list`."),
    ("bots", "id", "The id of the bot, from `bots.list`."),
    ("plugins", "id", "The id of the plugin, from `plugins.list`."),
    ("incoming", "id", "The id of the incoming webhook, from `incoming.list`."),
    ("rules", "id", "The id of the rule, from `rules.list`."),
    ("templates", "id", "The id of the template. You choose it when you save one."),
    ("schedules", "id", "The id of the schedule, from `schedules.list`."),
    ("quick_replies", "id", "The id of the quick reply, from `quick_replies.list`."),
    ("keys", "id", "The id of the key, from `keys.list`. It is not the key itself."),
    ("media", "id", "The id of the stored file, from `media.upload` or from a message."),
    ("", "id", "The id of the message, from the answer to sending it or from an event."),
    ("blasts", "name", "What you call the blast in lists."),
    ("follow_ups", "name", "What you call the follow-up in lists."),
    ("bots", "name", "What you call the bot in lists. Customers do not see it."),
    ("business.add_product", "name", "The name of the product, as customers see it."),
    ("business.change_product", "name", "The new name of the product."),
    ("business", "name", "The name of the collection, as customers see it."),
    ("channels", "name", "The name of the channel."),
    ("communities", "name", "The name of the community."),
    ("contacts", "name", "The full name for the address book."),
    ("devices", "name", "What you call the device in lists. WhatsApp does not see it."),
    ("groups", "name", "The name of the group."),
    ("keys", "name", "What the key is for, so that you know it again."),
    ("labels", "name", "The name of the label."),
    ("messages.send_template", "name", "The name of the template, from `cloud.templates`."),
    ("cloud.change_flow", "name", "The new name of the flow."),
    ("cloud.create_flow", "name", "What you call the flow. Customers do not see it."),
    ("cloud", "categories", "The new kinds of the flow, such as `SIGN_UP` or `SURVEY`."),
    ("cloud", "by", "Whether the code comes by SMS or in a call."),
    ("cloud", "about", "What to count: messages, conversations or templates."),
    ("cloud", "metric", "Which figure to read."),
    ("cloud", "method", "The verb of the request."),
    ("messages.send_location", "name", "The name of the place, shown above its address."),
    ("messages.send_event", "name", "What the event is called."),
    ("messages.send_group_invite", "name", "The name of the group, shown on the invitation."),
    ("messages.send_channel_admin_invite", "name", "The name of the channel, shown on the invitation."),
    ("profile", "name", "The name people see who have not saved this number."),
    ("rules", "name", "What you call the rule in lists."),
    ("schedules", "name", "What you call the schedule in lists."),
    ("", "call", "The id of the call, from the event `call` or from `calls.start`."),
    ("business.change", "description", "What the business does, as its profile shows it."),
    ("business", "description", "The words under the product."),
    ("channels", "description", "What the channel is about."),
    ("communities", "description", "What the community is about."),
    ("groups", "description", "The words under the name of the group. Empty takes them away."),
    ("messages.send_event", "description", "More about the event."),
    ("messages.send_link", "description", "The line under the title of the preview."),
    ("messages.send_product", "description", "The words under the name of the product."),
    ("groups.create", "participants", "The people to begin with. This number is in it by itself."),
    ("communities", "participants", "The people it is about: phone numbers or ids."),
    ("groups", "participants", "The people it is about: phone numbers or ids."),
    ("messages.edit", "text", "The new words. They replace the old ones."),
    ("messages.request_location", "text", "The words above the button that shares a place."),
    ("profile.set_note", "text", "The note people see at the picture of this number."),
    ("status.post_text", "text", "The words of the status."),
    ("messages.send_text", "text", "The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app."),
    ("messages.send_product", "text", "The words under the product."),
    ("messages", "text", "The words above the buttons, the cards or the list."),
    ("messages.send_group_invite", "caption", "The words under the invitation."),
    ("messages.send_channel_admin_invite", "caption", "The words under the invitation."),
    ("messages.send_live_location", "caption", "The words under the map."),
    ("", "caption", "The words under the file. The marks for bold and italic work here too."),
    ("bots", "paused", "The bot stays and answers nobody."),
    ("chatwoot", "paused", "Nothing goes to Chatwoot or comes from it until you turn this off."),
    ("rules", "paused", "The rule stays and does nothing."),
    ("", "paused", "The webhook stays and gets nothing."),
    ("chatwoot", "skip_groups", "Groups stay out of Chatwoot."),
    ("", "skip_groups", "Nothing from groups."),
    ("", "skip_channels", "Nothing from channels."),
    ("", "skip_statuses", "No statuses of contacts."),
    ("groups.member_label", "label", "The words beside your name in this group. Empty takes them away."),
    ("labels", "label", "The id of the label, from `labels.list`."),
    ("", "footer", "A small grey line at the end."),
    ("bots", "chats", "Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`."),
    ("rules", "chats", "Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`."),
    (
        "",
        "match",
        "`contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.",
    ),
    ("business", "url", "A page about the product."),
    ("messages.send_link", "url", "The address, with `https://`."),
    ("messages.send_location", "url", "A page about the place."),
    ("messages.send_product", "url", "A page about the product."),
    ("", "offset", "How many to leave out from the beginning, for the next page."),
    ("messages.send_link", "title", "The title of the preview. Without it the page is asked for one."),
    ("messages.send_product", "title", "The name of the product."),
    ("messages", "title", "A bold line above the text."),
    ("blasts.recipients", "status", "Only people whose message is in this state."),
    ("blasts", "status", "Only blasts in this state."),
    ("schedules", "status", "Only schedules in this state."),
    ("messages.react", "emoji", "One emoji. Empty takes your reaction back."),
    ("channels.react", "emoji", "One emoji. Empty takes your reaction back."),
    ("profile", "emoji", "One emoji beside the note."),
    ("", "keep_media", "The files stay on the phone. Only the messages go."),
    ("groups.join_private", "expires_at", "When the invitation ends, from the message with it."),
    ("", "expires_at", "When the invitation ends, in Unix seconds."),
    ("", "view_once", "It opens once and is gone."),
    ("business", "address", "The street and town of the business."),
    ("messages", "address", "The street and town, shown under the name of the place."),
    ("", "collection", "The id of the collection, from `business.collections`."),
    ("", "product", "The id of the product, from `business.products`."),
    ("business", "code", "Your own number for the product. Customers can see it."),
    ("groups", "code", "The code of the invitation, from the message with it."),
    ("channels", "invite", "The link of the channel, or the code at its end."),
    ("groups", "invite", "The link of the group, or the code at its end."),
    ("", "server_id", "The number of the post in its channel, from `channels.messages`."),
    ("chats.disappearing", "seconds", "How long new messages stay, such as 86400 for a day. 0 turns it off."),
    ("chats.mute", "seconds", "How long. Without it the chat stays muted until you change it."),
    ("communities", "groups", "The ids of the groups."),
    ("", "small", "The small picture, which arrives faster."),
    ("", "latitude", "Degrees north, below zero for south."),
    ("", "longitude", "Degrees east, below zero for west."),
    ("", "question", "What you ask."),
    ("rules", "mark_read", "The message is marked as read."),
    ("rules", "react", "An emoji the message gets."),
    ("business", "email", "The mail address customers see."),
    ("business", "websites", "The pages of the business."),
    ("business", "sale_price", "The lower price, in the same units as `price`."),
    ("business", "currency", "Three letters, such as `USD` or `EUR`."),
    ("business", "hidden", "The product stays and customers do not see it."),
    ("business", "after", "Where the next page begins, from the answer before."),
    ("business", "order", "The id of the order, from the message with it."),
    ("business", "token", "The token of the order, from the same message."),
    ("calls", "direction", "Only calls that came in, or only those that went out."),
    ("calls", "video", "A link for calls with pictures."),
    ("calls", "muted", "Whether the other side hears nothing from here."),
    ("channels", "categories", "Only channels about these things."),
    ("chats", "keep_starred", "Starred messages stay."),
    ("chats", "state", "What the other side sees: `typing`, `recording` or `stopped`."),
    ("contacts", "first_name", "The short name, which the app uses when it speaks to somebody."),
    ("groups", "message_ids", "The ids of the messages to report."),
    ("groups.settings", "approve_members", "An admin decides about everybody who wants to join."),
    ("groups.settings", "block_frequently_forwarded", "Messages that were forwarded many times cannot be sent here."),
    ("groups.settings", "members_can_add", "Every member may add people, not only admins."),
    ("groups.settings", "members_can_share_link", "Every member may see and share the link."),
    ("groups.settings", "only_admins_edit", "Only admins change the name, the picture and the description."),
    ("groups.settings", "only_admins_send", "Only admins write."),
    ("messages", "buttons", "1 to 10 buttons: a reply, a link, a call or a code to copy."),
    ("messages", "contacts", "1 to 100 people whose cards you send."),
    ("messages", "ends_at", "When the event ends, in Unix seconds."),
    ("messages", "join_link", "Where people join. A link of `calls.link` opens a WhatsApp call."),
    ("messages", "place", "Where it is."),
    ("messages", "sections", "1 to 10 parts of the list, with 10 rows in all."),
    ("messages", "accuracy_meters", "How exact the place is."),
    ("messages", "price", "The price in the currency, such as `125000` or `9.95`."),
    ("messages", "product_id", "The id of the product in your catalog."),
    ("messages", "options", "The answers people choose from, 2 to 12."),
    ("messages", "answer", "Whether this number comes, does not, or may."),
    ("devices", "rawId", "As the browser gives it."),
    ("devices", "response", "As the browser gives it."),
    ("devices", "type", "As the browser gives it: `public-key`."),
    ("privacy", "setting", "What it is about, such as the last time online or the picture."),
    ("privacy", "value", "Who may see it."),
    ("profile", "about", "The line under the name. Empty takes it away."),
    ("profile", "ends_after_seconds", "How long the note stays. Without it, until you remove it."),
    ("profile", "presence", "Whether people see this number as online."),
    ("quick_replies", "keywords", "Other words that find it in the app."),
    ("quick_replies", "message", "The words it writes."),
    ("quick_replies", "shortcut", "What you type after `/`."),
    ("schedules", "repeat", "How often it goes out again. Without it, once."),
    ("devices", "ignore_channels", "Posts in channels are not stored and not told."),
    ("devices", "ignore_statuses", "Statuses of contacts are not stored and not told."),
    ("status", "font", "The letters of the status."),
    ("templates", "template", "The id of the template."),
    ("templates", "variables", "What stands in its open places, each by its name."),
    ("contacts", "username", "The WhatsApp username, with or without `@`."),
    ("contacts", "key", "The key some people ask for before a stranger may write to them."),
    ("messages", "bill", "What is bought, what it costs and how it can be paid."),
    ("messages.send_catalog", "description", "The line under the name of the catalog."),
    ("messages.send_channel_invite", "name", "The name of the channel, as the invitation shows it."),
    ("messages", "note", "A line that goes with it."),
    ("messages", "currency", "Three letters, such as `USD` or `EUR`."),
    ("messages", "amount", "How much, in the currency, such as `125000` or `9.95`."),
    ("messages.plan_call", "video", "A call with pictures."),
    ("business.remove_cover", "photo", "The id that WhatsApp gave the photo."),
    ("whatsapp.query", "variables", "What the document asks for, as JSON."),
    ("privacy.link_previews", "on", "`true` makes previews, `false` stops them."),
];

/// The sentence for a field of an operation.
pub fn of(operation: &str, field: &str) -> Option<&'static str> {
    let area = operation.split('.').next().unwrap_or_default();
    let find = |place: &str| WORDS.iter().find(|(at, name, _)| *at == place && *name == field).map(|found| found.2);
    find(operation).or_else(|| find(area)).or_else(|| find(""))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value;

    use super::*;

    fn whole<'a>(document: &'a Value, mut schema: &'a Value) -> &'a Value {
        while let Some(place) = schema["$ref"].as_str() {
            schema = document.pointer(&place[1..]).unwrap();
        }
        schema
    }

    #[test]
    fn every_field_of_a_request_has_a_sentence() {
        let registry = crate::ops::all();
        let document = crate::ops::openapi::document(&registry, "");
        let (mut silent, mut count) = (BTreeSet::new(), 0);
        let told = |schema: &Value| {
            let more = ["anyOf", "allOf"].iter().filter_map(|of| schema[of].as_array()).flatten();
            std::iter::once(schema)
                .chain(more)
                .any(|s| !s["description"].is_null() || !whole(&document, s)["description"].is_null())
        };
        for (path, verbs) in document["paths"].as_object().unwrap() {
            for (verb, op) in verbs.as_object().unwrap() {
                for one in op["parameters"].as_array().into_iter().flatten().map(|p| whole(&document, p)) {
                    count += 1;
                    if one["description"].is_null() && !told(&one["schema"]) {
                        silent.insert(format!("{verb} {path}: {}", one["name"]));
                    }
                }
                let body = whole(&document, &op["requestBody"]["content"]["application/json"]["schema"]);
                for (name, schema) in body["properties"].as_object().into_iter().flatten() {
                    count += 1;
                    if !told(schema) {
                        silent.insert(format!("{verb} {path}: {name}"));
                    }
                }
            }
        }
        assert!(count > 1000, "only {count} fields were looked at");
        assert!(silent.is_empty(), "without a sentence: {silent:#?}");
        // And no sentence is left behind when its field gets another name.
        let mut used = BTreeSet::new();
        for op in registry.ops() {
            let mut whole = schemars::generate::SchemaSettings::draft2020_12().with(|s| s.inline_subschemas = true);
            whole.meta_schema = None;
            let input = (op.input)(&mut whole.into_generator()).to_value();
            for field in input["properties"].as_object().into_iter().flatten().map(|(name, _)| name) {
                used.extend(of(op.name, field));
            }
        }
        let old: Vec<_> = WORDS.iter().filter(|w| !used.contains(w.2)).collect();
        assert!(old.is_empty(), "nobody asks for {old:?}");
    }
}

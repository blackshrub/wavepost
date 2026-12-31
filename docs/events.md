# Events

WavePost tells your program what happens on WhatsApp. This page lists every event with its fields. The program reads the names
from this page, and every test compares the events it sees with these tables, so the page and the program say the same.

## Ways to get them

**A webhook** calls your address. [How to make one](webhooks.md). The body looks like this:

```json
{ "event": "message", "device_id": "main", "device_jid": "447700900001@s.whatsapp.net", "timestamp": "2026-12-27T09:00:00Z", "payload": { } }
```

**A live stream** stays open, and your program needs no address of its own. Over HTTP it is a stream of server-sent events:

```sh
curl -N 'http://localhost:3000/v1/events?events=message,call.*&device=main' -H "Authorization: Bearer $KEY"
```

Over a WebSocket it is the same address with `ws://`, or `wss://` behind a proxy with a certificate. Send the key in the `Authorization`
header. A browser cannot set headers on a WebSocket, so there the key goes after the word `wavepost` in the list of protocols:

```js
const live = new WebSocket("ws://localhost:3000/v1/events?events=message", ["wavepost", key]);
live.onmessage = ({ data }) => console.log(JSON.parse(data));
```

Your program can also ask over the same WebSocket. Every operation of the API works there under its `operationId`
from the [description](http://localhost:3000/v1/openapi.json), with a dot or with an underscore, and the answer carries your `id`:

```js
live.send(JSON.stringify({ id: 7, call: "messages.send_text", input: { device: "main", to: "+447700900123", text: "Hello" } }));
// { "answer": 7, "ok": true, "result": { "id": "3EB0...", "state": "queued" } }
// { "answer": 7, "ok": false, "error": { "code": "DEVICE_OFFLINE", "message": "..." } }
```

An `idempotency_key` next to `call` keeps a repeated question from sending twice. Up to 16 questions are worked on at the same time.

Both give one object for each event:

```json
{ "id": 1042, "event": "message", "device": "main", "at": 1798361200, "data": { } }
```

`data` holds the fields below, the ones a webhook has in `payload`.

| Part of the address | What it does |
| --- | --- |
| events | Names with commas between them. `message.*` stands for all that begin with `message.`. Everything when left out |
| device | One device. All that the key may use when left out |
| after | Starts after the event with this `id`. After a lost connection, give the last `id` you saw and nothing is missing. A browser does that by itself with `Last-Event-ID` |

**A list**: `GET /v1/events/log?after=1042` answers with what came since, and `wait_seconds=50` waits for the next one. **A queue**:
RabbitMQ, NATS, Kafka, Amazon SQS or Pusher, [with one address](webhooks.md#into-a-queue).

Kinds of field: a **time** is written like `2026-12-27T09:00:00Z`. "Not always" marks a field that is left out when there is nothing to
say. An address ends in `@s.whatsapp.net` for a person, `@lid` for a person whose number is hidden, `@g.us` for a group and `@newsletter`
for a channel.

## Who and where

Events about one message begin with these fields:

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The id of the message this event came with |
| `chat_id` | text | The chat: a person, a group, a channel, or `status@broadcast` for a status |
| `from` | text | Who wrote it. Empty when you did |
| `from_lid` | text, not always | The hidden id of the same person |
| `from_name` | text | The name they gave themselves |
| `from_username` | text, not always | Their WhatsApp username |
| `sender_display_name` | text | The name from your contacts, else their own name, else the number |
| `is_from_me` | yes or no | Whether this number wrote it |
| `timestamp` | time | When it was written |
| `contact_fields` | object, not always | Your own fields of this person, such as `city` |

## Messages

### `message`

A message came in, or somebody wrote one on the phone of this number. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `type` | text | `text`, `image`, `video`, `voice`, `audio`, `document`, `sticker`, `location`, `contacts`, `poll`, `choice`, `order` and others |
| `body` | text, null | The words: the text, or the caption of a file |
| `content` | object | The whole message the way `messages.get` gives it, whatever kind it is |
| `replied_to_id` | text, null | The message it answers |
| `replied_to_sender` | text, not always | Who wrote that one |
| `quoted_body` | text, not always | The words of that one |
| `quoted_type` | text, not always | What kind of message that one is, such as `image` |
| `replied_to_status` | yes or no, not always | Yes when it answers a status |
| `mentions` | list | Everybody named with an @ |
| `mentions_lid` | list | Those of them with a hidden id |
| `mentioned_jids` | list, not always | The same as `mentions`, when there are any |
| `mentions_me` | yes or no, not always | Yes when this number is named |
| `new_chat` | yes or no, not always | Yes for the first message of a chat |
| `source` | text, not always | `phone` when it was written on the phone of this number |
| `forwarded` | yes or no, not always | Whether it was forwarded |
| `forwarding_score` | number, not always | How many times |
| `expiration` | number, not always | Seconds until it disappears |
| `view_once` | yes or no, not always | Yes when it can be opened once |
| `media_info` | object, not always | Type, size, length and hash of the file |
| `file` | object, not always | The file itself as `base64`, with `mime`, `name` and `size`, for a webhook with `embed_files_mb`. `error_code` and `error` instead when it could not be put in. In `message.sent` too |
| `raw` | object, not always | The message as WhatsApp sent it, for a webhook with `embed_raw`. The same JSON that `messages.raw` gives, and missing when that has nothing. `message.sent` has it for a message with a file |
| `image` | text or object, not always | Where to load the picture with your key. With a caption it is an object of `path` and `caption` |
| `video` | text or object, not always | The same for a video |
| `document` | text or object, not always | The same for a document |
| `audio` | text, not always | The same for sound |
| `video_note` | text, not always | The same for a round video |
| `sticker` | text, not always | The same for a sticker |
| `location` | object, not always | Latitude, longitude, name and address |
| `live_location` | object, not always | Where somebody is who shares it live |
| `contact` | object, not always | A card with name, number and vCard |
| `contacts_array` | list, not always | Several of them |
| `poll` | object, not always | Question and answers |
| `list` | object, not always | A menu |
| `buttons` | object, not always | Text and buttons |
| `product` | object, not always | A product of a catalog |
| `order` | object, not always | An order with its total |
| `selection` | object, not always | What somebody picked from a menu or pressed |
| `interactive_reply` | object, not always | The same, in the words GOWA uses |
| `album` | object, not always | How many pictures and videos follow |
| `album_id` | text, not always | The message that opened the album |
| `motion_of` | text, not always | The picture this short video belongs to. A live or motion photo comes as two messages |
| `referral` | object, not always | The ad that led here, with `ctwa_clid` |
| `conversion` | object, not always | The way into the chat |
| `server_id` | number, not always | The number of a post in a channel |
| `group_status` | yes or no, not always | Yes when it stands in the status of the group, not in its chat |
| `complete` | yes or no, not always | On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole |

### `message.sent`

A program or an agent sent a message, and WhatsApp took it. A webhook gets this one only when it asks for it by name. In webhooks and in the log, while the live stream has `message.state` too.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The id of the message |
| `chat_id` | text | Where it went |
| `type` | text | The kind of message |
| `body` | text, null | The words |
| `content` | object | The whole message |
| `replied_to_id` | text, null | The message it answers |
| `source` | text | `api`, `chatwoot` and others |
| `metadata` | object, null | What you gave with it when you sent it |
| `is_from_me` | yes or no | Always yes |
| `timestamp` | time | When it went out |
| `via` | text, not always | The device that carried it, when an important message [went another way](keep-your-number.md) |

### `message.ack`

Somebody got, read or played your messages.

| Field | Kind | What it says |
| --- | --- | --- |
| `ids` | list | The messages |
| `chat_id` | text | The chat |
| `from` | text | Whose phone says so |
| `from_lid` | text, not always | Their hidden id |
| `sender_display_name` | text | Their name |
| `is_group` | yes or no | Whether the chat is a group |
| `receipt_type` | text | `delivered`, `read` or `played` |
| `receipt_type_description` | text | The same in a sentence |
| `at` | time | When |

### `message.state`

A message you sent went a step further. Live stream only, with the messages in `ids` next to `data`.

| Field | Kind | What it says |
| --- | --- | --- |
| `state` | text | `queued`, `sending`, `sent`, `delivered`, `read`, `played` or `failed` |
| `error` | text, not always | Why it failed |
| `error_code` | text, not always | The same as a code |

### `message.failed`

A message could not be sent and is not tried again.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The message |
| `error` | text | Why, in words |
| `error_code` | text | The same as a code |

### `message.edited`

A message has new words. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `original_message_id` | text | The message that changed |
| `body` | text, null | Its new words |
| `content` | object | Its new content |
| `known` | yes or no, not always | No when WavePost never saw that message |
| `complete` | yes or no, not always | On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole |

### `message.revoked`

A message was deleted for everybody. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `revoked_message_id` | text | The deleted message |
| `revoked_chat` | text | Its chat |
| `revoked_from_me` | yes or no | Whether this number had written it |

### `message.deleted`

Somebody deleted a message on the phone of this number, only for themselves.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `deleted_message_id` | text | The deleted message |
| `original_content` | text, null | Its words |
| `original_sender` | text, null | Who wrote it |
| `original_timestamp` | time | When it was written |
| `was_from_me` | yes or no | Whether this number wrote it |
| `from` | text, null | The same as `original_sender` |
| `sender_display_name` | text, null | Their name |
| `timestamp` | time | When it was deleted |

### `message.reaction`

Somebody put an emoji on a message or took it away. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `reacted_message_id` | text | The message |
| `reaction` | text | The emoji. Empty when it was taken away |

### `message.poll_vote`

Somebody voted in a poll or changed the vote. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `poll_message_id` | text | The poll |
| `options` | list, null | What they picked now. Nothing when the vote cannot be read |
| `body` | text, not always | The same in a sentence |
| `poll` | object, not always | The question with every answer |
| `reason` | text, not always | Why the vote cannot be read |

### `message.event_answer`

Somebody said whether they come to an event. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `event_message_id` | text | The event |
| `answer` | text, null | `going`, `not_going` or `maybe`, and nothing when it cannot be read |
| `reason` | text, not always | Why the answer cannot be read |

### `message.pinned`

Somebody pinned a message for everybody or took it down. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `pinned_message_id` | text | The message |
| `pinned` | yes or no | No when it was taken down |

### `message.starred`

A message got a star or lost it, on the phone or here.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The message |
| `chat_id` | text | The chat |
| `starred` | yes or no | Whether it has one now |

### `message.unreadable`

A message came that could not be opened. When the phone hands over its copy, `message` follows with the same `id`. With the fields of [who and where](#who-and-where).

| Field | Kind | What it says |
| --- | --- | --- |
| `reason` | text | Why |

### `message.needs_approval`

A key that may not send alone wrote a message, and a person has to let it go. Webhooks and the log.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The message |
| `chat` | text | Where it wants to go |
| `kind` | text | The kind of message |
| `text` | text, null | The words |
| `key` | text | The name of the key |

### `message.refused`

An agent in Chatwoot wrote something that could not be sent. Webhooks and the log.

| Field | Kind | What it says |
| --- | --- | --- |
| `conversation` | number | The conversation in Chatwoot |
| `message` | number | The message there |
| `error` | text | Why, in words |
| `error_code` | text | The same as a code |

## Calls

### `call.offer`

Somebody calls.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id for answering, refusing and ending it |
| `from` | text | Who calls |
| `sender_display_name` | text | Their name |
| `group_jid` | text, not always | The group, for a call in one |
| `video` | yes or no | Whether it has a picture |
| `state` | text | Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` |
| `timestamp` | time | When it happened |
| `auto_rejected` | yes or no | Whether a rule of yours refused it |
| `reason` | text, not always | Why it ended before it rang |
| `remote_platform` | text, not always | The kind of phone on the other side |
| `remote_version` | text, not always | Its version of WhatsApp |

### `call.accept`

A call was taken, here or on the phone.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id for answering, refusing and ending it |
| `from` | text | Who calls |
| `sender_display_name` | text | Their name |
| `group_jid` | text, not always | The group, for a call in one |
| `video` | yes or no | Whether it has a picture |
| `state` | text | Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` |
| `timestamp` | time | When it happened |
| `by` | text | Who did it |
| `reason` | text, not always | Why it ended |
| `remote_platform` | text, not always | The kind of phone on the other side |
| `remote_version` | text, not always | Its version of WhatsApp |

### `call.reject`

A call was refused, here or on the phone.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id for answering, refusing and ending it |
| `from` | text | Who calls |
| `sender_display_name` | text | Their name |
| `group_jid` | text, not always | The group, for a call in one |
| `video` | yes or no | Whether it has a picture |
| `state` | text | Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` |
| `timestamp` | time | When it happened |
| `by` | text | Who did it |
| `reason` | text, not always | Why it ended |
| `remote_platform` | text, not always | The kind of phone on the other side |
| `remote_version` | text, not always | Its version of WhatsApp |

### `call.terminate`

A call is over.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id for answering, refusing and ending it |
| `from` | text | Who calls |
| `sender_display_name` | text | Their name |
| `group_jid` | text, not always | The group, for a call in one |
| `video` | yes or no | Whether it has a picture |
| `state` | text | Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` |
| `timestamp` | time | When it happened |
| `by` | text | Who did it |
| `reason` | text, not always | Why it ended |
| `remote_platform` | text, not always | The kind of phone on the other side |
| `remote_version` | text, not always | Its version of WhatsApp |

### `call.logged`

A call was made or taken on the phone itself, and is over. `GET /v1/devices/{device}/calls` lists them all, also those from before the link.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id of the call |
| `from` | text | The person on the other side |
| `sender_display_name` | text | Their name |
| `direction` | text | `incoming` or `outgoing` |
| `group_jid` | text, null | The group, for a call in one |
| `video` | yes or no | Whether it had a picture |
| `state` | text | How it ended: `ended`, `declined`, `missed` or `unanswered` |
| `seconds` | number | How long it was |
| `timestamp` | time | When it began |

### `call.connected`

A call that WavePost takes part in has sound.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id of the call |
| `peer` | text | The person on the other side |
| `direction` | text | `incoming` or `outgoing` |
| `video` | yes or no | Whether it has a picture |

### `call.recording`

The recording of a call is ready.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The call |
| `media_id` | text | The file, for `media.get` |
| `seconds` | number | How long it is |

### `call.ended`

A call that WavePost took part in is over.

| Field | Kind | What it says |
| --- | --- | --- |
| `call_id` | text | The id of the call |
| `peer` | text | The person on the other side |
| `direction` | text | `incoming` or `outgoing` |
| `video` | yes or no | Whether it has a picture |
| `seconds` | number | How long it was |
| `reason` | text | Why it ended |

## Chats and people

### `chat.changed`

A chat was read, archived, pinned, muted, cleared or deleted, on the phone or here. Only what changed is told.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `changes` | list | The names of the fields that changed |
| `read` | yes or no, not always | Whether it counts as read |
| `archived` | yes or no, not always | Whether it is archived |
| `pinned` | yes or no, not always | Whether it is pinned |
| `muted_until` | number, null, not always | Until when it is silent, in Unix seconds |
| `cleared` | yes or no, not always | Yes when its messages were removed |
| `deleted` | yes or no, not always | Yes when it was deleted |
| `disappearing_seconds` | number, null, not always | How long new messages stay |

### `chat_presence`

Somebody writes, records or stopped.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `from` | text | Who |
| `from_lid` | text, not always | Their hidden id |
| `sender_display_name` | text | Their name |
| `state` | text | `composing` or `paused` |
| `media` | text | `audio` while they record, else empty |
| `is_group` | yes or no | Whether the chat is a group |

### `presence`

Somebody you watch came online or left.

| Field | Kind | What it says |
| --- | --- | --- |
| `from` | text | Who |
| `from_lid` | text, not always | Their hidden id |
| `state` | text | `available` or `unavailable` |
| `last_seen` | time, not always | When they were last here, if they show it |

### `contact.picture`

Somebody has a new picture.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | Who |
| `removed` | yes or no | Yes when they have none now |

### `contact.about`

Somebody wrote something new about themselves.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | Who |
| `removed` | yes or no | Yes when it is empty now |

### `contact.number_changed`

Somebody moved to a new number and told WhatsApp.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The new number |
| `old_id` | text | The old one |

### `contact.blocked`

This number blocked somebody.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | Who |

### `contact.unblocked`

This number no longer blocks somebody.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | Who |

### `contact.favorites`

The favourites on the phone changed.

| Field | Kind | What it says |
| --- | --- | --- |
| `ids` | list | All of them now |

### `contact.phone_note`

The note about somebody in WhatsApp Business changed.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | Who |
| `note` | text, null | The note now |

### `contact.opted_out`

Somebody wrote a word such as STOP. Campaigns leave them out from now on. Webhooks and the log.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | Who |

### `contact.opted_in`

Somebody wants to hear from you again. Webhooks and the log.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | Who |

## Groups, communities, channels and labels

### `group.joined`

This number is in a group it was not in before.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The group |
| `by` | text, null | Who added it |

### `group.participants`

People came, left or have another role.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The group |
| `type` | text | `join`, `leave`, `promote`, `demote`, `request` or `request_withdrawn` |
| `jids` | list | Who |
| `by` | text, null, not always | Who did it |

### `group.info`

Something about a group changed. Only that is told.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The group |
| `changes` | list | What changed: `name`, `description`, `picture`, `locked`, `announce`, `join_approval`, `member_add_mode`, `ephemeral`, `invite_link`, `suspended` or `deleted` |
| `changed_by` | text, null, not always | Who did it |
| `name` | text, not always | The new name |
| `name_set_by` | text, null, not always | Who gave it |
| `description` | text, null, not always | The new description |
| `removed` | yes or no, not always | Yes when the picture is gone |
| `locked` | yes or no, not always | Whether only admins change its details |
| `announce` | yes or no, not always | Whether only admins write |
| `join_approval` | yes or no, not always | Whether an admin lets people in |
| `member_add_mode` | text, not always | Who may add people |
| `disappearing_timer` | number, not always | How long messages stay, in seconds |
| `invite_link` | text, null, not always | The new invitation. Nothing when the old one only ended |
| `suspended` | yes or no, not always | Whether WhatsApp closed the group |
| `reason` | text, null, not always | Why it was deleted |

### `community.groups`

Groups came into a community or left it.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The community |
| `groups` | list | The groups |
| `linked` | yes or no | No when they left |
| `reason` | text, null | Why they left |
| `by` | text, null | Who did it |

### `newsletter.message`

Posts in a channel are new, or their reactions changed.

| Field | Kind | What it says |
| --- | --- | --- |
| `newsletter_id` | text | The channel |
| `messages` | list | For each post `server_id`, `forwards_count` and `reaction_counts`. A poll has `votes` too: each `option` with its `count`, and `message_id` when the post is stored here |

### `label.edit`

A label is new, changed or gone.

| Field | Kind | What it says |
| --- | --- | --- |
| `label_id` | text | The label |
| `name` | text, null, not always | Its name |
| `color` | number, null, not always | The number of its colour |
| `deleted` | yes or no | Yes when it is gone |
| `order_index` | number, null, not always | Its place |
| `is_active` | yes or no, null, not always | Whether it is in use |
| `is_immutable` | yes or no, null, not always | Whether it cannot be changed |
| `predefined_id` | text, null, not always | The id of a label WhatsApp made |
| `type` | text, null, not always | What kind it is |
| `mute_end_time_ms` | number, null, not always | Until when it is silent |

### `label.association`

A chat got a label or lost it.

| Field | Kind | What it says |
| --- | --- | --- |
| `label_id` | text | The label |
| `chat_id` | text | The chat |
| `labeled` | yes or no | Whether it has it now |

## Devices

### `device.created`

A device was made here. It has no number yet.

### `device.qr`

A new code to scan. A webhook gets it only when it asks for it by name, with everything below. The live stream says when the code ends, and `GET /v1/devices/{device}/qr` gives the code.

| Field | Kind | What it says |
| --- | --- | --- |
| `expires_at` | number | When it ends, in Unix seconds |
| `code` | text, not always | The text inside the QR code |
| `picture` | text, not always | Where to load it as a PNG, without a key |
| `png` | text, not always | The same picture as a `data:` address |

### `device.qr_expired`

Nobody scanned the code in time. A webhook gets it only when it asks for it by name.

### `device.passkey`

The phone wants a passkey step while linking.

| Field | Kind | What it says |
| --- | --- | --- |
| `status` | text | Which step |
| `code` | text, null | The code that both sides show |
| `error` | text, null | Why it failed |

### `device.link_page`

A link that lets somebody else scan was made or taken back. Live stream only.

### `device.link_failed`

Linking did not work.

| Field | Kind | What it says |
| --- | --- | --- |
| `reason` | text | Why, as a word for programs |
| `message` | text | Why, as a sentence |
| `todo` | text | What to do now |

### `device.connected`

The number is linked and online.

| Field | Kind | What it says |
| --- | --- | --- |
| `jid` | text | The number |
| `name` | text | The name it shows |

### `device.disconnected`

The connection is gone.

| Field | Kind | What it says |
| --- | --- | --- |
| `reason` | text | Why |
| `code` | number, not always | The code WhatsApp gave |
| `message` | text, not always | What that means |
| `auto_reconnect` | yes or no | Whether it comes back by itself |

### `device.logged_out`

The number is no longer linked and has to scan again.

| Field | Kind | What it says |
| --- | --- | --- |
| `reason` | text | Why, as a word for programs |
| `message` | text | Why, as a sentence |
| `code` | number | The code WhatsApp gave |
| `on_connect` | yes or no | Whether it was told while connecting |

### `device.removed`

The device was removed with everything in it. This one is not in the log of deliveries, because that is gone too.

### `device.outdated`

WhatsApp wants a newer version of its web client.

| Field | Kind | What it says |
| --- | --- | --- |
| `retrying` | yes or no | Yes when a newer one was found and is being tried |

### `device.temporary_ban`

WhatsApp shut the number out for a while.

| Field | Kind | What it says |
| --- | --- | --- |
| `code` | number | The code WhatsApp gave |
| `reason` | text | What it means |
| `expires_in_seconds` | number | How long |
| `expires_at` | time | Until when |

### `device.reachout_timelock`

WhatsApp does not let the number start new chats, or lets it again.

| Field | Kind | What it says |
| --- | --- | --- |
| `is_active` | yes or no | No when it may again |
| `ends_at` | time, null | Until when |
| `reason` | text, null | The code WhatsApp gave |

### `device.self_test`

A number that heard nothing for long was tried by itself.

| Field | Kind | What it says |
| --- | --- | --- |
| `ok` | yes or no | Whether it works |
| `error` | text, null | What does not |
| `reconnected` | yes or no | Whether it got a new connection |
| `took_ms` | number | How long the test took |
| `at` | number | When, in Unix seconds |

### `cloud.news`

Meta said something about a number on the official API that is no message: a template was approved or refused, the quality of the number
changed, somebody asked for no more advertising, or a form went wrong. `data` is Meta's own text.

| Field | Kind | What it says |
| --- | --- | --- |
| `about` | text | What it is about, by Meta's name, such as `message_template_status_update` |
| `data` | object, or a text or null | What Meta said |

### `history.received`

The phone sent a part of the old messages.

| Field | Kind | What it says |
| --- | --- | --- |
| `chats` | number | How many chats |
| `messages` | number | How many messages |
| `left_out` | number | How many were older than you want |
| `progress` | number, null | How far it is, in percent |

### `history.failed`

A part of the old messages could not be read or stored. The rest still comes in. The log says why.

## Campaigns and bots

### `blast.completed`

The campaign has finished. No message is waiting for WhatsApp to answer. Check the recipient counts for failures or skipped entries.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The campaign |

### `blast.paused`

A campaign stopped by itself.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The campaign |
| `reason` | text | Why |

### `follow_up.answered`

A person answered, so the rest of a follow-up stays unsent. A reaction and a vote count as answers too.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The follow-up |
| `chat_id` | text | The person |
| `sent` | number | How many messages WhatsApp had accepted by then |

### `follow_up.ended`

A follow-up ended for a person without an answer.

| Field | Kind | What it says |
| --- | --- | --- |
| `id` | text | The follow-up |
| `chat_id` | text | The person |
| `status` | text | `completed` after the last message, `failed` or `opted_out` |
| `sent` | number | How many messages WhatsApp accepted |

### `bot.started`

A bot began to talk with somebody.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `bot` | text | The id of the bot |
| `bot_name` | text | Its name |
| `conversation` | text | The id of this talk |

### `bot.paused`

A person took over, or the bot has to be quiet.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `bot` | text, null | The id of the bot. Nothing when it was removed |
| `bot_name` | text, null | Its name |
| `reason` | text | `person`, `word`, `request`, `chatwoot`, `silence` or `too_many` |
| `until` | number, null | Until when, in Unix seconds. Nothing when somebody has to wake it |

### `bot.resumed`

The bot answers again.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `bot` | text, null | The id of the bot. Nothing when it was removed |
| `bot_name` | text, null | Its name |
| `reason` | text | Why, such as `time` or `request` |

### `bot.ended`

A talk with a bot is over.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `bot` | text | The id of the bot |
| `bot_name` | text | Its name |
| `conversation` | text | The id of this talk |
| `reason` | text | Why, such as `word`, `silence` or `request` |

### `bot.failed`

The service behind a bot gave no answer.

| Field | Kind | What it says |
| --- | --- | --- |
| `chat_id` | text | The chat |
| `bot` | text | The id of the bot |
| `bot_name` | text | Its name |
| `error` | text | Why |

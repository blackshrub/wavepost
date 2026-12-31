# Every feature by name

| Name | What it does |
| --- | --- |
| [**Crash-Proof Queue**](reliability.md) | Every message is on the disk before it goes out. We killed WavePost 100 times during 10,000 messages, and none was lost |
| [**Message Tracking**](words.md) | Each message shows its five stops with the time of each, and the reason when it stops |
| [**Number Guard**](keep-your-number.md) | New chats are paced from the first start, and wait when WhatsApp says so |
| [**No-Scan Move**](move.md) | Numbers and keys of Evolution API, WAHA, GOWA, OpenWA, WuzAPI and Evolution Go come along without a new QR code |
| [**Practice People**](practice.md) | Six pretend people who read, answer, stay silent or refuse |
| [**Ask-First AI**](ai-agents.md) | Agents use WavePost over MCP. With `approval`, a person looks at each message before it goes out |
| [**Bot Handover**](bots.md) | Thirteen kinds of bot answer, and step aside when a person does |
| [**Team Inbox**](dashboard.md) | All chats in the browser, or in Chatwoot |
| [**Zero-Loss Webhooks**](webhooks.md) | A call that fails is made again with the same id. We broke 6,422 of them, and no event was lost |
| [**Phone and Cloud**](official-api.md) | Linked phones and numbers on Meta's Cloud API side by side, with the same requests |
| [**Safe Update**](install.md#update) | A signed release is tried on a copy of your data, and the old one comes back when it does not start |
| [**One-File Server**](install.md) | One program and one folder. Nothing runs beside it |

## Also inside

| Name | What it does |
| --- | --- |
| [**Smart Blasts**](#what-you-can-build-with-it) | A spreadsheet becomes one message for each person, with a preview, pauses and a result per name |
| [**Follow-ups**](follow-ups.md) | A few messages, one after the other. They stop as soon as the person answers |
| [**Login Codes**](login-codes.md) | WavePost makes the code, sends it and checks it. Also from an official number, and for Supabase |
| [**Google Sheets**](google-sheets.md) | Every message becomes a row, and a tab becomes the list of a blast |
| [**Double-Send Shield**](#what-you-can-build-with-it) | A request that comes twice is done once |
| [**Form-to-Message**](webhooks.md#incoming-webhooks) | A shop or a form calls an address, and its data becomes a message |
| [**Plugin Sandbox**](plugins.md) | Small programs in JavaScript that do only what you allow |
| [**Link Page**](#what-you-can-build-with-it) | A customer links their own number from a page you send them |
| [**Limited Keys**](ai-agents.md) | A key for one number, some chats, some hours or reading only |
| [**Kafka and RabbitMQ**](webhooks.md#into-a-queue) | Every event goes to the queue you run already, also NATS, SQS and Pusher |
| [**Live Database Copy**](settings.md#a-copy-in-postgresql-or-mysql) | Messages stand in your PostgreSQL or MySQL as they come |
| [**Gateway Cluster**](several-machines.md#one-gateway-on-several-machines) | Several machines answer as one. When one is lost, the others take its numbers |
| [**Standby Server**](several-machines.md#a-second-server-that-takes-over) | A second server goes on when the first one is lost |
| [**Voice-to-Text**](settings.md#speech) | Voice notes and recorded calls as words, also without a second server |
| [**Call Bridge**](#what-you-can-build-with-it) | Play a file, record both sides, or connect a voice program |
| [**Live Location**](#what-you-can-build-with-it) | A live location that starts, moves and stops |
| [**Old-Chat Import**](move.md#old-chats-from-an-android-phone) | The chats of an Android backup come into a number |
| [**Other Channels**](relay.md) | A program of yours brings SMS or the chat of your page here, with the same bots and webhooks |
| [**Own Brand**](dashboard.md#your-own-name-and-logo) | Your name, logo and colours on the dashboard |

## What you can build with it

439 operations. Each has a route under `/v1` and a line in the OpenAPI file, and 414 of them are tools for AI agents too. Send an
`Idempotency-Key` with anything that writes, and a request that comes twice is done once.
If the gateway stops before saving the result, or WhatsApp leaves a change unconfirmed, a retry with that
key returns `409 REQUEST_OUTCOME_UNKNOWN`. For example, check `groups.list` before creating another group.
Messages keep their own keys with the queued message.

| Area | What is in it |
| --- | --- |
| **Messages** (55) | Text, files, albums, voice notes, stickers, polls, quizzes, events, buttons, lists, carousels, live location, products. Edit, react, forward, star, pin, take back, count votes, search. Send to a phone number or to an `@username`. A location with your own picture. Typing shown before a message, for as long as you ask. Approve or refuse what a key wants to send |
| **Blasts and schedules** (14) | A CSV, a label or a [Google Sheet](google-sheets.md), with `{{name}}` in the text, a preview before sending, a result for each person, a list of people who opted out. Repeats by day, week or month in your time zone. Sending hours for a number: first messages wait for the morning, answers go out at any time |
| **Follow-ups** (8) | [Messages one after the other](follow-ups.md) that stop when the person answers. Start one by hand, after a blast or from an automatic reply |
| **Login codes** (2) | [Send a code and check it](login-codes.md). It works once, and nobody can guess for long |
| **Bots** (13) | [Thirteen services](bots.md) answer the people who write, and step aside when a person does. Try one without WhatsApp, start one by the clock, take a chat over |
| **Plugins** (7) | [One JavaScript file](plugins.md) that runs inside WavePost, hears the events it names and uses only the operations and devices you allow. Three come with it: away calendar, order status and forward to a group |
| **Rules and templates** (11) | Automatic replies by words, by kind of message (a voice note gets its own answer), hours and person. They stop when another robot answers them. Try a text on them and see which one answers, and why the others do not |
| **Groups, communities, channels** (58) | Create, invite, approve, roles, settings. Channels with statistics and live updates |
| **Shop** (11) | Products with pictures, a price, a sale price and your own code. Hide one, sort them into collections, switch the cart on or off, read what somebody ordered |
| **Calls** (15) | Play a file, record both sides, or connect a voice program over a WebSocket |
| **Contacts, chats, labels** (43) | Notes and your own fields on people, which come with every event. Who is blocked, who is online. One person under all their ids. Everything about one person in one answer or erased, as many days of old messages as you want when a number is linked, older ones on request, disappearing messages, unread, archive |
| **The official API** (42) | [Numbers on Meta's Cloud API](official-api.md) beside your linked phones, with the same routes and events. Templates, flows, QR codes, statistics, and any other path of Meta's API |
| **Your own way to people** (5) | [A program of yours carries the messages of a device](relay.md) in place of WhatsApp: the chat of a web page, SMS, anything. Bots, webhooks, blasts and Chatwoot work on it unchanged |
| **Webhooks and events** (18) | [Addresses that turn an order or a form into a message](webhooks.md#incoming-webhooks). Signed deliveries with a log. Send them again one by one, or everything since a moment. A live stream over WebSocket or HTTP that continues where you left. Or straight [into RabbitMQ, NATS, Kafka, SQS or Pusher](webhooks.md#into-a-queue) |
| **Devices and keys** (33) | QR, code or passkey. A proxy per device. Health in words and a test message to the number itself. API keys limited to devices, to kinds of work, in time, to some chats, to a number of messages a day, to hours and to addresses |

**Why did this message not arrive?** `GET /v1/devices/{device}/messages/{id}/story` answers with every step and its time, what your webhooks
were told, and what you can do now.

**Who read it?** `GET /v1/devices/{device}/messages/{id}/receipts` names every person who got, read and played a message, with the times: each
member of a group, each viewer of a status. The event `message.ack` comes once for each of them.

**How much is written?** `GET /v1/server/stats` counts the messages of all your numbers, and `/v1/devices/{device}/stats` those of one number,
one chat or one group: by day or hour in your time zone, by kind, by hour of the day, the busiest chats and who writes most.

**Where was that message?** `GET /v1/messages` searches all your numbers at once. Lists take a chat, a sender, kinds, a time and words, and give
only the starred messages or those with a link when you ask for them.

**A customer links their own number.** `POST /v1/devices/{device}/link-page` gives you a link to send them. The page shows a QR code on a
computer and a code to type on a phone, and says so the moment the number is linked. It needs no key and shows nothing of your gateway. The
link works once, for a day and up to five codes, or for as long and as many as you choose. When WhatsApp asks for a passkey, the page leads
through that step with [a small helper for the browser](passkey.md).

**A customer asks for their data, or to be forgotten.** `contacts.export` hands over everything stored about one person. `contacts.erase`
removes it from the messages, the search index, the event log and the files.

The rest covers status updates, profile, privacy, files and server metrics.

Files arrive in a form WhatsApp can show: WebP becomes JPEG, WebM becomes MP4, and any sound becomes a voice note with its waveform. A file is
converted and uploaded once, however many people get it.

**Only in WavePost.** We read the routes and documents of GOWA, WAHA, Evolution API, Evolution Go, OpenWA, WuzAPI, WPPConnect and waxum
in December 2026. None of them has these:

- live location that starts, moves and stops, for couriers ([asked for at WAHA](https://github.com/devlikeapro/waha/issues/2203))
- your own data on a message, such as an order number, that comes back in every receipt ([WAHA](https://github.com/devlikeapro/waha/issues/557))
- notes on contacts ([WAHA](https://github.com/devlikeapro/waha/issues/1125))
- quizzes, and an opt-out list that blasts respect

## Everything in one file

```sh
wavepost backup /backups          # numbers, messages, settings and files, sealed with a password
wavepost restore /backups/wavepost-2026-12-26-0400.tar.gz.age    # on a new server, without a new QR code
wavepost call messages.send_text to=447700900123 text="Good morning"   # every operation from a shell
wavepost export                   # messages, chats and contacts as JSON Lines, for other programs
```

The gateway keeps running while a backup is made. For one every night, set `WAVEPOST_BACKUP_PASSWORD` and let cron run the first line.
`wavepost restore <file> --look` opens a backup and checks all of it without changing anything.

A backup is an [age](https://age-encryption.org) file with a `tar.gz` inside, so you can open it without WavePost too. What was still
waiting to go out when it was made is not sent by itself after a restore, because the old server may have sent it since. Every
conversation starts with new keys, so no phone takes a message for a repeat and drops it.

## How it fits together

<p align="center">
<picture>
  <source media="(max-width: 600px)" srcset="images/overview-narrow.svg">
  <img src="images/overview.svg" width="100%" alt="Apps, GOWA clients, AI agents, live events and webhooks connect to one WavePost program, which talks to WhatsApp as a linked device">
</picture>
</p>

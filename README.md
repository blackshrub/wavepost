<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/icons/readme-dark.png">
  <img src="brand/icons/readme-light.png" width="100%" alt="WavePost. Your message gets there. A wave line passes the five states of a message: queued, sending, accepted, delivered, read">
</picture>
</p>

<p align="center">
  <a href="https://wavepost.dev"><b>Try it live</b></a> ·
  <a href="#switch-without-starting-over"><b>Switch</b></a> ·
  <a href="#what-you-can-build-with-it"><b>Features</b></a> ·
  <a href="#ai-agents"><b>AI agents</b></a> ·
  <a href="docs/comparison.md"><b>Comparison</b></a> ·
  <a href="docs/roadmap.md"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Help build it</b></a>
</p>

<p align="center">
  <a href="docs/start/id.md">Bahasa Indonesia</a> ·
  <a href="docs/start/es.md">Español</a> ·
  <a href="docs/start/pt.md">Português</a> ·
  <a href="docs/start/zh.md">简体中文</a>
</p>

# The most capable WhatsApp gateway

There are eight other gateways you can run yourself. We took the route list of each and answered every line: 1,392 of their 1,464 routes have
[their answer here](docs/routes.md), and the other 72 are about the insides of those programs. We did the same with [259 features](docs/switch/features.tsv)
from their documentation and with [5,348 issues](docs/complaints.md) of the people who use them. Every "yes" in these lists has a test.

What none of the eight does comes on top. Only WavePost finishes a send after a crash.

## 10,000 messages. 100 crashes. 0 lost.

WavePost is also the lightest of the nine, and the first to answer after a start. We tried to break it:

| What we did to it | What it lost |
| --- | --- |
| Killed it 100 times while 10,000 messages went out | **0 messages.** Each went out under the id it was promised |
| Asked for each of 10,000 messages three times at the same moment, and killed it 20 times | **0 duplicates.** 30,000 requests became 10,000 messages |
| Broke 6,422 webhook calls on purpose and took the receiver away ten times | **0 events.** A repeat has the same id, so your app can tell |

[Repeat it on your machine](docs/comparison.md#we-tried-to-break-it). One line starts each test, on the practice numbers that come with WavePost.

**Your gateway says OK, and your customer gets nothing?** WavePost never says accepted before WhatsApp has answered. It follows each message
until somebody reads it, and gives you the reason when it fails. 100% of your messages are accounted for.

**You keep your numbers.** Those of GOWA, WuzAPI and Evolution Go move in without a new QR code. Your apps get REST, webhooks, live events
and MCP from a single Rust program.

We read the source of the eight other gateways and measured all nine on one machine:

| | WavePost | The other eight |
| --- | --- | --- |
| The server dies during a send | **The message goes out** | Seven lose it, one marks it as failed |
| Memory at rest | **21 MB, the lightest** | 27 to 574 MB |
| First answer after a start | **0.42 s, the fastest** | 0.59 to 26.7 s |
| Moving in from another gateway | **No new QR code**, today from GOWA, WuzAPI and Evolution Go | A new QR code for every number |
| Testing without a phone | **Practice people who read, answer, stay silent or refuse** | None |
| Your app was offline | **The live stream goes on after the last event you saw** | The stream starts at now, or there is none |
| What runs beside it | **Nothing** | Up to PostgreSQL, Redis and a browser |

Every value, and how to measure it yourself, is in [the comparison](docs/comparison.md).

**Try it now.** [wavepost.dev](https://wavepost.dev) gives you a gateway of your own for an hour, with the whole API and [the dashboard](https://wavepost.dev/dashboard/). No account, no phone.

**Plug it into what you run.** [Thirteen kinds of bot](#bots), [n8n](#n8n) for workflows, [Chatwoot](#chatwoot) for a team that answers together, [PostgreSQL or MySQL](#a-copy-in-postgresql-or-mysql) for reports, an S3 bucket for files, and [AI agents](#ai-agents) over MCP.

<p align="center">
<picture>
  <source media="(max-width: 600px)" srcset="docs/images/journey-narrow.svg">
  <img src="docs/images/journey.svg" width="100%" alt="A message goes from queued to sending, accepted, delivered and read. After a power cut it goes on with the same id and arrives once">
</picture>
</p>

> [!NOTE]
> **Version 1.1, December 2026.** Every three hours our build connects to the live WhatsApp servers and makes its protocol tables from the
> WhatsApp Web of that moment, so WavePost keeps up when WhatsApp changes.

## The faults people leave their gateway for, solved

We went through all 5,348 issues that people filed at the eight other gateways and build the answers into WavePost, each with a test. These
are the ones that hurt most. The links are to people who ran into them.

| What goes wrong elsewhere | What WavePost does |
| --- | --- |
| The API said OK, but nothing arrived. [1](https://github.com/evolution-foundation/evolution-api/issues/2404) [2](https://github.com/evolution-foundation/evolution-api/issues/2613) | A message is `queued`, `sending`, `accepted`, `delivered`, `read` or `failed` with a reason. It never says accepted before WhatsApp has answered. |
| The server restarts and messages are lost, or sent twice. | Messages are on disk before you get an answer. After a restart they go out again under the same id, and WhatsApp drops a repeat. |
| My webhook missed messages. [1](https://github.com/devlikeapro/waha/issues/671) | Events wait on disk and are tried again for hours. Each delivery has a log, and you can send them again. |
| The webhook of a picture has no picture in it. [1](https://github.com/evolution-foundation/evolution-api/issues/1803) [2](https://github.com/evolution-foundation/evolution-api/issues/2278) | The event has an address that opens the file. With `embed_files_mb` the file itself is in the event. |
| What we send ourselves never reaches the webhook, or nobody can tell a program from a person. [1](https://github.com/devlikeapro/waha/issues/426) [2](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/91) | `message.sent` tells about each one, and `source` says whether a program, a Chatwoot agent or somebody on the phone wrote it. |
| "Waiting for this message", and the program never hears of it. [1](https://github.com/devlikeapro/waha/issues/554) | `message.unreadable` tells you at once. When the words arrive later, the normal event follows. |
| One message that cannot be read brings the whole server down. | A fault stays with its message, its number or its request. Everything else goes on, and `GET /v1/server/metrics` counts it. |
| After linking, the phone no longer rings for new messages. [1](https://github.com/evolution-foundation/evolution-api/issues/1734) [2](https://github.com/devlikeapro/waha/issues/28) | WhatsApp keeps a phone silent while a linked device shows as online. WavePost stays offline until you ask for the opposite. |
| A number drops after some hours and stays away until somebody restarts it. [1](https://github.com/devlikeapro/waha/issues/1159) [2](https://github.com/rmyndharis/OpenWA/issues/1580) | WavePost looks after every linked number. It checks whether WhatsApp can be reached, connects again, and shows the reason and the time of the next try. |
| After a logout no new QR code comes, and only deleting the session helps. [1](https://github.com/evolution-foundation/evolution-api/issues/271) [2](https://github.com/asternic/wuzapi/issues/133) | The device keeps its name, settings, webhooks and chats, and asks for a new code at once. |
| A session that was stopped starts again by itself. [1](https://github.com/devlikeapro/waha/issues/491) | `POST /v1/devices/{device}/stop` keeps the number linked and stopped, also after a restart. Messages wait until you start it. |
| WhatsApp logs the device out as unused, although it works every day. [1](https://github.com/devlikeapro/waha/issues/1584) | A linked device that never shows as online looks forgotten. WavePost shows each number for a few seconds once a day. |
| It says connected, and nothing goes out or comes in. | `GET /v1/devices/{device}/health` says in words what is wrong and what to do. A number can also send itself a message every few hours, and without an answer WavePost opens a new connection. |
| "Client outdated", and then waiting for a release. [1](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/733) | WavePost reads the version WhatsApp Web serves right now and reconnects by itself. |
| The phone scans the code, and then nothing, without a reason. [1](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/457) [2](https://github.com/devlikeapro/waha/issues/1936) | The dashboard and the event `device.link_failed` say why no link came of it and what to do. |
| Logging out says it worked, and the phone goes on listing the device. [1](https://github.com/devlikeapro/waha/issues/2388) [2](https://github.com/rmyndharis/OpenWA/issues/993) | The answer has `still_on_phone`. It is true when WhatsApp did not confirm, and then it tells where to remove the device by hand. |
| A new number is refused with error 463. [1](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/777) [2](https://github.com/devlikeapro/waha/issues/1904) | New chats are paced from the first message, and a number may start more of them the longer it has been linked. After a 463 it stops by itself and says until when. |
| The number is restricted, and nobody saw it coming. [1](https://github.com/devlikeapro/waha/issues/1536) [2](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/628) | `GET /v1/devices/{device}/new-chat-limit` asks WhatsApp itself how many new chats are allowed, used and left, whether it has warned the number, and until when it refuses. |
| Links to YouTube, Shopee or X arrive without title and picture. [1](https://github.com/evolution-foundation/evolution-api/issues/2812) [2](https://github.com/devlikeapro/waha/issues/302) | WavePost reads the page under a name these sites answer, sends the sharp picture, and reads a page once for a whole blast. |
| Messages from the API stay in a chat where messages should disappear. [1](https://github.com/aldinokemal/go-whatsapp-web-multidevice/issues/142) [2](https://github.com/asternic/wuzapi/issues/459) | What WavePost sends follows the timer of the chat, also when somebody changes it on the phone. |
| The customer reads "Waiting for this message" and never gets the text. [1](https://github.com/evolution-foundation/evolution-api/issues/1548) [2](https://github.com/devlikeapro/waha/issues/1116) | A phone asks again for what it could not open. WavePost keeps each sent message two weeks for that, also after a restart. |
| The bot goes on talking after a person took over. [1](https://github.com/evolution-foundation/evolution-api/issues/873) [2](https://github.com/evolution-foundation/evolution-api/issues/2109) | As soon as somebody on your side writes, the bot leaves them the chat, and an answer it was still working on is not sent. |
| The bot loses the first message, so the customer has to write twice. [1](https://github.com/evolution-foundation/evolution-api/issues/129) [2](https://github.com/evolution-foundation/evolution-api/issues/729) | The first message starts the conversation and gets its answer, also when the gateway restarts in between. |
| Changing gateway means asking every customer to scan again. | `wavepost move` brings the keys, chats, contacts, webhooks and logins here. |

## Try it without a phone

`--demo` starts the complete gateway with a pretend WhatsApp behind it.

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data ghcr.io/blackshrub/wavepost --demo
docker logs wavepost            # shows a link that opens the dashboard
```

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/first-message-dark.webp">
  <img src="docs/images/first-message.webp" width="100%" alt="A short film: the start command, the link from the log, the dashboard, a practice number that links itself, and a first message that is delivered and read">
</picture>
</p>

<details>
<summary>Without Docker</summary>

The [release page](https://github.com/blackshrub/wavepost/releases/latest) has the program for Linux on Intel, AMD and ARM, also for 32-bit ARM such as an older Raspberry Pi, for
[Windows](docs/install.md#windows) and for [macOS](docs/install.md#macos). Unpack it and start `./wavepost --demo`. Voice notes and video need `ffmpeg`.

</details>

<details>
<summary>Build it yourself</summary>

`docker build -t wavepost .` makes the image. For the program alone you need Rust 1.95 or later, CMake, a C++ compiler, and Node.js 22 or later for the dashboard. `ffmpeg` is only used to convert sound
and video.

```sh
git clone https://github.com/blackshrub/wavepost && cd wavepost
./scripts/build.sh            # or: ./scripts/build.sh quick
./target/release/wavepost --demo        # shows a link that opens the dashboard
```

</details>

Open the link from the log. It works once, within an hour; after that you
sign in with the API key.

Ready for a real number? [Install WavePost](docs/install.md) has the compose file, hosting panels, nginx, Caddy, Traefik, updates and a service
for Linux without Docker. [Kubernetes, Swarm and several gateways](docs/several-machines.md) have a page of their own.

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/dashboard-dark.webp">
  <img src="docs/images/dashboard.webp" width="100%" alt="The inbox of WavePost. A chat is open, and next to it stands each step one message took">
</picture>
</p>

The dashboard speaks English, Spanish, Indonesian, Brazilian Portuguese and Simplified Chinese, and carries your own name and logo when you
set them. [Languages, words and logo](docs/dashboard.md).

Everything you do there is a request you can copy as curl, TypeScript, Python, PHP or Go, on its API page. The same from a terminal:

```sh
KEY=$(docker exec wavepost cat /data/api-key)   # without Docker: KEY=$(cat data/api-key)
curl -X POST localhost:3000/v1/devices -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"id": "shop"}'

# With a real number you would scan this code. The pretend phone scans it by itself.
curl localhost:3000/v1/devices/shop/qr -H "Authorization: Bearer $KEY"

curl -X POST localhost:3000/v1/devices/shop/messages/text -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' \
  -d '{"to": "6281200000001", "text": "Your order is ready.",
       "metadata": {"order": 1042}, "wait_seconds": 5}'
```

```json
{
  "id": "3EB0A5D14E9E1BF4493DBF",
  "state": "accepted",
  "chat": "6281200000001@s.whatsapp.net",
  "text": "Your order is ready.",
  "metadata": { "order": 1042 }
}
```

The answer above is shortened. Ask for the message again and `state` has moved on to `read`. Send to a number that ends in 463 to see how a
refused message looks. The full description of the API is on your own server at `/v1/openapi.json`.

[First steps](docs/first-steps.md) goes on from here: a picture, a PDF, a receiver for your messages, a second number. In
[TypeScript](clients/typescript/README.md), [Python](clients/python/README.md), [Go](clients/go/README.md) and [PHP](clients/php/README.md) every
operation is a method with typed answers.

**With a real number**, leave out `--demo`, press "Link a number" in the dashboard and scan the code with WhatsApp under Linked devices. A
code to type and passkeys are there as well. For a program it is `GET /v1/devices/shop/qr`.

## Switch without starting over

A gateway keeps the keys of your numbers. `wavepost move` reads them from a copy, checks that it understands every one, and shows you what
would come along before it changes anything.

| Coming from | Numbers without a new QR code | Your app |
| --- | --- | --- |
| GOWA, with SQLite or PostgreSQL | Today | Change the address. All 146 of its paths answer here with the same fields |
| WuzAPI, with SQLite or PostgreSQL | Today | Tokens and webhook addresses stay. Its requests change to the paths of WavePost |
| Evolution Go | Today | Tokens and webhook addresses stay. Its requests change to the paths of WavePost |
| Evolution API, OpenWA, WAHA | After that, depending on the engine you use | Next |

[Every route of seven gateways](docs/routes.md), 1,318 in all, with the one to call here and the few that have no counterpart.

```sh
wavepost move /path/to/gowa/storages --dry-run    # shows what would come along, changes nothing
wavepost move /path/to/gowa/storages              # then does it
```

Is the old gateway in PostgreSQL? Name the folder that holds its `.env`, or the database itself. Evolution Go has two, and so
has GOWA when `DB_KEYS_URI` is set. WavePost only reads there.

```sh
PGPASSWORD=... wavepost move postgres://user@localhost:5432/evogo_auth postgres://user@localhost:5432/evogo_users --dry-run
```

<details>
<summary>With Docker</summary>

```sh
docker run --rm -it -v /path/to/gowa/storages:/gowa:ro -v wavepost-real:/data ghcr.io/blackshrub/wavepost move /gowa --dry-run
docker run --rm -it -v /path/to/gowa/storages:/gowa:ro -v wavepost-real:/data ghcr.io/blackshrub/wavepost move /gowa
docker run -d --name wavepost-real -p 127.0.0.1:3000:3000 -v wavepost-real:/data ghcr.io/blackshrub/wavepost
```

This uses its own volume, so the demo from above does not get mixed in. Remove that one first with `docker rm -f wavepost`.

</details>

Stop the old gateway first, and never run a number in both. Its folder stays as it was, but once WavePost has used a number, going back
needs a new QR code, so begin with one number. What comes along:

- the keys of every number and the session of every conversation
- chats, contacts and message history
- webhooks with their secrets, logins and device names
- the connection of GOWA with Chatwoot

A move stops when the old gateway is newer than the versions we tested, or when keys cannot be read.

### Old chats from an Android phone

A new link brings only the part of the history that WhatsApp hands over. The rest is in the backup that the phone makes. On the phone,
open Settings, Chats, Chat backup, End-to-end encrypted backup, choose the 64-digit key and write it down. Make a backup, then copy
`Android/media/com.whatsapp/WhatsApp/Databases/msgstore.db.crypt15` to the server. WhatsApp Business keeps
it in `Android/media/com.whatsapp.w4b/WhatsApp Business/Databases`. Stop WavePost and run:

```bash
wavepost history shop msgstore.db.crypt15 --dry-run    # shows what the backup holds, changes nothing
wavepost history shop msgstore.db.crypt15              # puts it into the history of the number "shop"
```

WavePost asks for the key, or reads it from `WAVEPOST_BACKUP_KEY`. It takes over chats with people and groups, and their messages with time,
sender, the message they answer and the caption of a file. The link with WhatsApp stays as it is, and a second run adds nothing twice.

What stays out: the photos, videos and documents themselves, which are not in this file; the names in your address book; reactions, places,
contact cards, polls and calls; stories and channels. A backup with a password or passkey, an older crypt14 file and the backup of an iPhone
cannot be read. The file is opened in memory, so a backup of 1 GB needs about that much free memory, and its messages need room too.

## Everything in one file

```sh
wavepost backup /backups          # numbers, messages, settings and files, sealed with a password
wavepost restore /backups/wavepost-2026-12-26-0400.tar.gz.age    # on a new server, without a new QR code
wavepost call messages.send_text to=6281234567890 text="Good morning"   # every operation from a shell
wavepost export                   # messages, chats and contacts as JSON Lines, for other programs
```

The gateway keeps running while a backup is made. For one every night, set `WAVEPOST_BACKUP_PASSWORD` and let cron run the first line.
`wavepost restore <file> --look` opens a backup and checks all of it without changing anything.

A backup is an [age](https://age-encryption.org) file with a `tar.gz` inside, so you can open it without WavePost too. What was still
waiting to go out when it was made is not sent by itself after a restore, because the old server may have sent it since. Every
conversation starts with new keys, so no phone takes a message for a repeat and drops it.

## The lightest of nine, and the first to answer

<p align="center"><picture><source media="(max-width: 600px)" srcset="docs/images/numbers-narrow.svg"><img src="docs/images/numbers.svg" width="100%" alt="Memory before a number is linked: WavePost 21 MB, WuzAPI 27, waxum 31, GOWA 35, Evolution Go with PostgreSQL 90, WPPConnect Server 148, OpenWA 183, Evolution API with PostgreSQL and Redis 310, WAHA with its GOWS engine 528, WAHA as it comes 574"></picture></p>

Nine gateways, five starts each, on the same busy machine, each with the database it needs. WavePost is ready 0.42 seconds after the start.
The slowest takes 27. Under load WavePost answers more than 112,000 requests a second, 99 of 100 within 1.2 milliseconds, and stays at 22 MB. Every value and all features side by side
are in [docs/comparison.md](docs/comparison.md). Run it yourself with `bench/gateways/field.mjs`.

**The next step is our own storage engine.** In the trial it confirmed 27,043 writes per second, 2.6 times the best of four well-known
engines. It joins the gateway when it has passed every crash test. The trial is in [bench/storage](bench/storage/README.md).

## How it fits together

<p align="center">
<picture>
  <source media="(max-width: 600px)" srcset="docs/images/overview-narrow.svg">
  <img src="docs/images/overview.svg" width="100%" alt="Apps, GOWA clients, AI agents, live events and webhooks connect to one WavePost program, which talks to WhatsApp as a linked device">
</picture>
</p>

## What you can build with it

427 operations. Each has a route under `/v1` and a line in the OpenAPI file, and 403 of them are tools for AI agents too. Send an
`Idempotency-Key` with anything that writes, and a request that comes twice is done once.

| Area | What is in it |
| --- | --- |
| **Messages** (55) | Text, files, albums, voice notes, stickers, polls, quizzes, events, buttons, lists, carousels, live location, products. Edit, react, forward, star, pin, take back, count votes, search. Send to a phone number or to an `@username`. A location with your own picture. Typing shown before a message, for as long as you ask. Approve or refuse what a key wants to send |
| **Blasts and schedules** (14) | A CSV with `{{name}}` in the text, a preview before sending, a result for each person, a list of people who opted out. Repeats by day, week or month in your time zone. Sending hours for a number: first messages wait for the morning, answers go out at any time |
| **Bots** (13) | [Thirteen services](#bots) answer the people who write, and step aside when a person does. Try one without WhatsApp, start one by the clock, take a chat over |
| **Plugins** (7) | [One JavaScript file](docs/plugins.md) that runs inside WavePost, hears the events it names and uses only the operations and devices you allow. Three come with it: away calendar, order status and forward to a group |
| **Rules and templates** (11) | Automatic replies by words, by kind of message (a voice note gets its own answer), hours and person. They stop when another robot answers them. Try a text on them and see which one answers, and why the others do not |
| **Groups, communities, channels** (58) | Create, invite, approve, roles, settings. Channels with statistics and live updates |
| **Shop** (11) | Products with pictures, a price, a sale price and your own code. Hide one, sort them into collections, switch the cart on or off, read what somebody ordered |
| **Calls** (15) | Play a file, record both sides, or connect a voice program over a WebSocket |
| **Contacts, chats, labels** (43) | Notes and your own fields on people, which come with every event. Who is blocked, who is online. One person under all their ids. Everything about one person in one answer or erased, as many days of old messages as you want when a number is linked, older ones on request, disappearing messages, unread, archive |
| **The official API** (42) | [Numbers on Meta's Cloud API](docs/official-api.md) beside your linked phones, with the same routes and events. Templates, flows, QR codes, statistics, and any other path of Meta's API |
| **Your own way to people** (5) | [A program of yours carries the messages of a device](docs/relay.md) in place of WhatsApp: the chat of a web page, SMS, anything. Bots, webhooks, blasts and Chatwoot work on it unchanged |
| **Webhooks and events** (17) | [Addresses that turn an order or a form into a message](#incoming-webhooks). Signed deliveries with a log. Send them again one by one, or everything since a moment. A live stream over WebSocket or HTTP that continues where you left. Or straight [into RabbitMQ, NATS, Kafka, SQS or Pusher](#into-a-queue) |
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
through that step with [a small helper for the browser](docs/passkey.md).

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

## Webhooks

```sh
curl -X POST localhost:3000/v1/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message.*", "device.logged_out"]}'
```

```json
{
  "event": "message.ack",
  "device_id": "shop",
  "timestamp": "2026-12-25T17:02:58Z",
  "payload": {
    "ids": ["3EB0A5D14E9E1BF4493DBF"],
    "chat_id": "6281200000001@s.whatsapp.net",
    "receipt_type": "read"
  }
}
```

[All 67 events](docs/events.md) stand on one page with every field.

`X-Hub-Signature-256` signs the body the way GitHub does. `X-Webhook-Signature-256` signs the time and the body, so your receiver can refuse an
old one that is sent again. `X-Webhook-Request-Id` stays the same when a
delivery is repeated. A failed delivery is tried again after 5 seconds, then with longer waits of up to 8 hours.

Each webhook takes what it needs:

| Setting | What it does |
| --- | --- |
| `events` | Only these events. `message.*` means everything that starts with `message.`. Without a list you get all but `message.sent`, so a bot that answers everything never answers itself |
| `device` | One number. Leave it out for all of them |
| `chats` | Only these chats |
| `skip_direct`, `skip_groups`, `skip_channels`, `skip_statuses` | Leaves out chats with one person, groups, channels, or statuses |
| `kinds` | Only these kinds of message, such as `["text", "image"]` |
| `skip_own` | Leaves out what the number writes itself |
| `embed_files_mb` | Puts the file of a message into the event as base64, up to this size, so the receiver needs no second request |
| `embed_raw` | Puts the message as WhatsApp sent it into the event, in `payload.raw`, the same JSON that `messages.raw` gives |
| `collect_seconds` | Waits this long after a message for more of the same chat and gives them in one event, in `payload.messages`. For people who write one thought in five messages |
| `headers` | Extra headers, for a receiver that wants a login |
| `retries` | How many times an event is sent again when the receiver does not take it, from 0 to 100. Ten times when you leave it out |
| `retry_wait_seconds`, `retry_same_wait` | Seconds before the second try, from 1 to 28800. Each later wait is twice as long, up to eight hours, or always the same |
| `pause_after_failures` | Pause by itself after this many events in a row that failed. New ones wait for up to a week, one is tried again at least every five minutes, and all go on in their order once it is taken |
| `once`, `until` | Takes one event and goes away, or ends at a time. For a program that asks something and waits for the answer |

`message.sent` tells you about every message a program or a Chatwoot agent sent, and `message` about the ones written on the phone. `source` says
which: `api`, `chatwoot` or `phone`. The first message of a chat has `new_chat: true`.

Somebody with a WhatsApp username and no visible number comes with `from_username` and `sender_display_name`, from the first message on.

`message.pinned` tells you that somebody pinned or unpinned a message, with `pinned_message_id` and `pinned`. Call events have `state` and
`video`, and a call that was taken on the phone counts as answered.

### Into a queue

Write the address of a queue server where the address of a webhook stands, also in `WAVEPOST_WEBHOOK`. The events wait on the same disk, in the same
order, with the same log and the same button to send them again. One counts as delivered when the server has confirmed that it holds it.

| Server | Address | Where an event goes |
| --- | --- | --- |
| RabbitMQ | `amqp://user:password@host/vhost?queue=orders` | Into the exchange `wavepost` with the key `{device}.{event}`, and from there into your queue. WavePost makes both when they are missing. `exchange=` and `key=` choose others |
| NATS | `nats://user:password@host/wavepost` | To the subject `wavepost.{device}.{event}`. JetStream keeps it, in a stream that WavePost makes when none takes the subject |
| Kafka, Redpanda | `kafka://user:password@host/topic` | Into the topic, with the chat as its key, so one chat stays in order. Login with SCRAM or PLAIN, chosen by itself |
| Amazon SQS | `sqs://KEYID:SECRET@sqs.eu-west-1.amazonaws.com/ACCOUNT/orders` | Into the queue. One that ends with `.fifo` keeps the order of each number |
| Pusher, Soketi | `pusher://KEY:SECRET@api-eu.pusher.com/APP?channel=wavepost` | To the channel, under the name of the event |

`amqps://`, `nats+tls://` and `kafka+tls://` are the encrypted ways, `sqs+http://` and `pusher+http://` the plain ones for a server of your own. A
wrong password, a missing virtual host or an exchange that no queue listens to comes back in words from `POST /v1/webhooks/{id}/test`. Every
event carries its own id, the same after a repeat, so your program can tell a second one. `scripts/try-queues.sh` starts the real servers in
Docker and sends 200 events through each: 0.7 seconds with NATS, 1.3 with RabbitMQ, 2.3 with Kafka and 3.3 with SQS, one after the other.

## Incoming webhooks

Your shop, form or monitor calls an address, and WavePost sends a WhatsApp message with what stood in the call.

```sh
curl -X POST localhost:3000/v1/devices/shop/incoming -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "{{customer.phone}}", "content": {"type": "text", "text": "Thank you for order {{id}}."}, "once_by": "{{id}}"}'
```

The answer has the `path` of the address, only this once. `POST .../incoming/{id}/address` gives a new one, and the old one stops. The
address takes JSON or a form. `only_when` sends for some calls only.
For Shopify or WooCommerce, add your `secret` and the `signature_header`: `X-Shopify-Hmac-Sha256` or `X-WC-Webhook-Signature`.

To try it, choose **Calls and test** in the dashboard, or send `{"fields": {"customer": {"phone": "6281234567890"}, "id": 7}}` to
`POST .../incoming/{id}/test`. Both send a real message. `GET .../incoming/{id}` shows the newest 10 calls with the fields they brought and
the ones your message missed. A value is cut at 80 characters.

## Chatwoot

Your team can answer from [Chatwoot](https://www.chatwoot.com). Open a number in the dashboard and choose **Connect Chatwoot**, or send
this:

```sh
curl -X PATCH localhost:3000/v1/devices/shop/chatwoot -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://chat.example.com", "account_id": 1, "token": "your access token", "gateway": "https://whatsapp.example.com"}'
```

WavePost makes the inbox and points it at `gateway`, the address where Chatwoot reaches this server. Chatwoot refuses addresses in a private
network unless its own setting `SAFE_FETCH_ALLOW_PRIVATE_NETWORK` is `true`.

- Every person and every group becomes one conversation, with files, replies, edits and deleted messages.
- What an agent writes goes out once, also when Chatwoot asks twice. When WhatsApp refuses it, the agent sees why at that message.
- The ticks of WhatsApp show up in Chatwoot.
- When Chatwoot is away, messages wait and arrive in order.
- `POST /v1/devices/shop/chatwoot/history` brings the messages of up to 365 days, with a line above each day.
- Contacts come with their name, number and picture, and keep up when those change. Brazilian, Mexican and Argentine numbers that are
  written in two ways stay one contact.
- Quotes, forwarded messages, missed calls, pinned messages and the ad a customer came from are all in the conversation.
- An answer marks the chat as read on the phone. When the number is offline, the agent gets a private note that the answer waits.
- When WhatsApp has ended the link of a number, that note can hold a link to link it again, and the agent hears when that worked. You turn
  this on, because everybody who reads the note can use it.
- You choose whether answers carry the name of the agent, links get a preview, and messages from the phone come in as private notes.
- In a group, agents read names instead of numbers, and `@Ana` in an answer mentions Ana on WhatsApp.
- An answer from the phone marks the conversation as read in Chatwoot.
- `language` chooses what the agents read from the gateway itself, such as "This message was deleted on WhatsApp": English, Indonesian,
  Portuguese or Spanish.
- Every message webhook has `chatwoot.conversation_id`, so your bot knows which conversation it is in.

The `CHATWOOT_` settings of GOWA work here too, so an `.env` that you already have can stay as it is.

## Bots

Bring the bot you have. WavePost talks to it in its own form, and it answers the people who write to your number.

| Your bot | How it connects |
| --- | --- |
| [Typebot](https://typebot.io), [Dify](https://dify.ai), [Flowise](https://flowiseai.com), [Langflow](https://www.langflow.org), [n8n](https://n8n.io) | The address of the flow and its key |
| OpenAI and every service that speaks like it, such as Ollama, vLLM, Groq or OpenRouter | A model, your instructions, and tools that call your own system |
| Dialogflow, Voiceflow, Botpress, Rasa, Copilot Studio and Bot Framework over Direct Line, agents that speak A2A | The key or address that the service gives you |
| Your own program | One address. It gets the message as JSON and answers with text, files, choices or any other message |

<p align="center">
  <img src="docs/images/bots.webp" width="100%" alt="The settings of a bakery's bot, and next to them a chat where somebody tries it: the bot offers three cakes as buttons and names the price">
</p>

**Try it before a customer does.** The dashboard has a chat with your bot. It follows the words, hours and choices you set, also the ones you
have not saved yet, and nothing goes out over WhatsApp.

**A person writes, and the bot stops.** An answer from the phone, the dashboard, Chatwoot or your program keeps the bot quiet in that chat for an
hour, or for as long as you choose. An answer the bot was still working on is not sent. The customer can ask for a person with a word, and
the bot can hand over by itself.

**Nobody is left waiting.** The first message gets an answer too, a flow that waits goes on by itself, and a message that came just before a
restart is answered after it. Voice messages become text, pictures reach the bot, and several short messages get one answer. When the
service fails, you see why, and the customer gets the words you wrote for that.

```sh
curl -X POST localhost:3000/v1/devices/shop/bots -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"name": "Bakery", "service": {"type": "typebot", "url": "https://typebot.example.com", "typebot": "bakery"},
       "person_words": ["person"], "quiet_minutes_after_person": 60}'
```

`bots.start` begins a conversation from your side, and a schedule can do it every Monday at nine. Webhooks get `bot.started`, `bot.paused`,
`bot.resumed`, `bot.ended` and `bot.failed`.

## AI agents

WavePost is an MCP server. Point any MCP client at it:

```json
{
  "mcpServers": {
    "wavepost": {
      "url": "http://localhost:3000/mcp",
      "headers": { "Authorization": "Bearer YOUR_KEY" }
    }
  }
}
```

A program that asks for a sign-in, as most chat programs with connectors do, needs only the address `https://wa.example.com/mcp`. It sends
you to the dashboard of your gateway. There you see who asks, choose the numbers and what it may do, and press Allow. It gets a key of its
own, which stands with the others under API keys and stops working the moment you take it away. This is OAuth 2.1 with PKCE, and the gateway
does all of it by itself.

A program that only starts others on the same computer gets the tools with a command. It takes the address and the key of
this installation, or `WAVEPOST_KEY` and the address of another one:

```json
{ "mcpServers": { "wavepost": { "command": "wavepost", "args": ["mcp", "https://wa.example.com"], "env": { "WAVEPOST_KEY": "YOUR_KEY" } } } }
```

Behind the address you choose what the agent gets: `/mcp?areas=messages,contacts` gives it fewer tools, and `&timezone=Asia/Jakarta` writes
every time the way people there read it. It looks at pictures and listens to voice notes with `messages_file`, and `events_list` with
`wait_seconds` waits for the next message. An answer that is too long for a model is cut, and says so.

An agent does not have to get your main key. This one can read and send on a single device, and nothing else:

```sh
curl -X POST localhost:3000/v1/keys -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"name": "agent", "permissions": ["read", "send"], "devices": ["shop"]}'
```

Add `limits` when you do not want to trust it with the whole number:

```json
{
  "name": "agent",
  "permissions": ["read", "send"],
  "limits": {
    "only_to": ["+62 812 0000 0001", "120363025246125486@g.us"],
    "messages_per_day": 50,
    "hours": { "timezone": "Asia/Jakarta", "days": [1, 2, 3, 4, 5], "from": "08:00", "until": "17:00" },
    "approval": true
  }
}
```

`addresses` limits a key to where it may come from, such as `["203.0.113.7", "10.0.0.0/8"]`, and a key with the permission `files` downloads
files and does nothing else. `PATCH /v1/keys/{id}` changes a key that is in use, and its secret stays.

**Who did what?** `GET /v1/server/audit` lists each request that changed something in the last 90 days: when, with which key, from which
address, on which device, and whether it was refused.

With `approval`, each message waits until a person looks at it. Your webhook gets `message.needs_approval`, `GET /v1/approvals` lists what
waits, and `approve` or `refuse` on the message decides. Such a key cannot approve its own messages, start blasts or make calls, and an agent
does not even see those tools.

## Settings

Everything has a default that is safe. Set these in the environment or in `settings.env` in the data folder. A secret can stay in a file of
its own: put `_FILE` behind any name and give the path, the way Docker and Kubernetes hand out secrets.

| Setting | Default | What it does |
| --- | --- | --- |
| `WAVEPOST_LISTEN` | `127.0.0.1:3000` | Address and port. Without it, a `PORT` from a hosting panel is used on every address |
| `WAVEPOST_TLS_CERT`, `WAVEPOST_TLS_KEY` | none | The paths of a certificate and its key, for [HTTPS without a proxy](docs/install.md#https-without-a-proxy) |
| `WAVEPOST_BASE_PATH` | none | A path in front of every address, such as `/whatsapp`, for a server behind a proxy that shares its name |
| `WAVEPOST_CALL_INSIDE` | `yes` | Whether webhooks, bots, Chatwoot and other services may have an address inside your own network. `no` allows public addresses and the hosts in `WAVEPOST_MEDIA_HOSTS`, for a server that others have keys for. Those calls then go out without a proxy from the environment |
| `WAVEPOST_DATA` | `data` | The folder everything is kept in |
| `WAVEPOST_WEBHOOK` | none | Where events go: a web address or [a queue server](#into-a-queue), more than one with commas between them |
| `WAVEPOST_WEBHOOK_EVENTS` | all | Only these events. A name that is no event is reported in the log with the right one |
| `WAVEPOST_WEBHOOK_SECRET` | made at first start | Signs every webhook |
| `WAVEPOST_SEAL_KEY` | none | Seals the secrets in the database, such as the keys of webhooks, the tokens of Chatwoot and Meta, and the passwords of proxies. 12 characters or more. [What to know before you set it](docs/install.md#seal-the-secrets) |
| `WAVEPOST_BASIC_AUTH` | none | `name:password` logins, for programs that cannot send a key. Several with commas between them: `ana:secret,budi:other` |
| `WAVEPOST_NEW_CHATS_PER_MINUTE` | `6` | How fast a number may start new chats. 0 means no limit |
| `WAVEPOST_NEW_CHATS_PER_DAY` | by age of the link | A fixed limit instead. 0 means no limit |
| `WAVEPOST_MEDIA_HOSTS` | none | Hosts in your own network that files may come from, and that webhooks may reach with `WAVEPOST_CALL_INSIDE=no` |
| `WAVEPOST_CORS_ORIGINS` | none | Web pages that may call the API from a browser, such as `https://app.example.com`. A key in a page can be read by everybody who opens it, so give it one that may do little |
| `WAVEPOST_GUESTS` | `0` | With `--demo`: how many visitors may each get a device and key of their own for an hour, from `POST /v1/guests` |
| `WAVEPOST_BRAND_NAME` | `WavePost` | The name on the dashboard, on the page where customers link their number and in the description of the API |
| `WAVEPOST_BRAND_LOGO` | the wave | A picture in the data folder, such as `logo.svg`, or `data:image/png;base64,...`. SVG, PNG, JPEG or WebP, at most 1 MB |
| `WAVEPOST_BRAND_HELP` | our pages | Where the links to help lead, such as `https://example.com/help` |
| `WAVEPOST_LANGUAGE` | `en` | The language of the dashboard and of the page for customers: `en`, `es`, `id`, `pt`, `zh`, one of [your own](docs/dashboard.md#language), or `auto` to follow each browser |
| `WAVEPOST_DEVICE_NAME` | `WavePost` | The name phones show under Linked devices. A device can have its own, `name_on_phone` in its settings |
| `WAVEPOST_PROXY` | none | A proxy for everything that goes to WhatsApp: the connection, the files and the question for its version. A number can have its own. Several with commas between them share the numbers |
| `WAVEPOST_KEEP_EVENTS_DAYS` | `30` | How long events and finished webhook deliveries stay. `0` means forever, here and below |
| `WAVEPOST_KEEP_MESSAGES_DAYS` | `0` | How long messages stay. One that still has to go out is never removed |
| `WAVEPOST_KEEP_FILES_DAYS` | as messages | How long a file stays after its last use. Templates, schedules, rules and blasts keep theirs |
| `WAVEPOST_KEEP_CONTENT` | `yes` | With `no`, texts and files are erased ten minutes after a message was sent or received. Its id, chat and state stay |
| `WAVEPOST_KEEP_CONTACTS` | `yes` | With `no`, names of people and chats are told in events and never stored. Those that were stored are erased at the next start |
| `WAVEPOST_OPEN_REFERENCE` | `yes` | With `no`, the description of the API at `/v1/openapi.json` needs a key |
| `WAVEPOST_BACKUP_KEY` | asked for | The 64-digit key of an Android backup, for `wavepost history` |
| `WAVEPOST_BACKUP_PASSWORD` | asked for | The password of `wavepost backup` and `wavepost restore`, and of the copy that `WAVEPOST_STANDBY` keeps. Keep it outside this server too |
| `WAVEPOST_CA_FILE` | none | A PEM file with the certificates of your own authority. They count for webhooks, files, bots and everything else over HTTPS |
| `WAVEPOST_KEY` | the file `api-key` | The key that `wavepost mcp` and `wavepost call` use. The gateway itself does not read it |
| `WAVEPOST_THREADS` | up to 8 | Worker threads |
| `WAVEPOST_LOG` | `wavepost=info,warn` | How much is logged |
| `WAVEPOST_UPDATE_CHECK` | `yes` | Looks once a day whether a newer version is out. The question goes to GitHub and says nothing about your server. `no` turns it off |

`GET /v1/server/settings` lists what is in use, with every secret left out. `GET /v1/server/log` has the last
warnings and errors, also that the run before was cut off.

There is no default password, and an empty one opens nothing. A key goes in `Authorization: Bearer KEY`. A program made for another gateway
can keep its own header: `X-Api-Key`, `apikey` and `token` work too. A refusal says whether the key is missing, unknown or past its day.
After ten wrong passwords in a minute an address has to wait, while the long keys WavePost makes never do. A key you remove ends its open
streams at once.

The dashboard trades the key for a cookie that scripts cannot read and other sites cannot use. The API key is made at the first start and kept in a file that only you can read. Logs hold no phone
numbers and no message text.

Most settings can also be changed over the API: `PATCH /v1/server/settings` writes them into `settings.env` in the data folder, after it has
tried whether the server would start with them. `POST /v1/server/restart` puts them to work. The process stays the same one, so Docker and
systemd see no end. What stands in the environment is stronger and is changed there.

### Moving a number

`POST /v1/devices/shop/export` packs one number into a file that is locked with your password: the link with WhatsApp, chats, messages,
rules, webhooks and files. `POST /v1/devices/import` on another gateway unpacks it, and the number goes on there without a new QR code.
Stop it on the old one first, because WhatsApp lets only one of them in.

### Watching it

`GET /health` answers without a key, and the image asks it by itself. `GET /metrics` speaks Prometheus to a key that may do everything: the state of every number, its
messages, webhooks, memory and disk, and for each route how many requests came, how they ended and how long they took. No phone number
stands in it. Each answer to a caller with a key names the version in `X-WavePost-Version`.

`GET /v1/server/health` says in words how the server is doing: disk, memory, faults, the bucket, the live copy and its version, each with what to do.
`GET /v1/server` says which version runs and, under `update`, whether a newer one is out. The log, `wavepost doctor` and the dashboard say it too.
The button **Update now** installs it, on Linux and in Docker: a signed release, tried on a copy of your data first. If the new version does not start,
the one before goes on. [How that works](docs/install.md#update).
The page "This server" in the dashboard has the version, memory, disk, the last warnings and the settings in use, and copies them as a report
without secrets for a question.

### Files in a bucket

Files are kept in the data folder. Name a bucket and they go to Amazon S3, or to any server that speaks its language, such as
MinIO, Cloudflare R2, Backblaze B2 or SeaweedFS:

| Setting | What it is |
| --- | --- |
| `WAVEPOST_S3_BUCKET` | The bucket. This one turns it on |
| `WAVEPOST_S3_KEY_ID`, `WAVEPOST_S3_SECRET` | The key that may read, write and delete there |
| `WAVEPOST_S3_ENDPOINT` | The address of the server, such as `https://minio:9000`. Leave it out for Amazon |
| `WAVEPOST_S3_REGION` | `us-east-1` when left out |
| `WAVEPOST_S3_PREFIX` | A folder inside the bucket |
| `WAVEPOST_S3_PATH_STYLE` | With `yes`, the bucket always stands in the path. For a server whose name begins like the bucket |

A file is on your disk first and in the bucket a moment later. The copy on the disk leaves a day after its last use and comes back when it
is needed. If the bucket does not answer, messages go on and the files wait. Files you have already go there at the first start, and what
you delete here is deleted there. `wavepost doctor` tries the bucket and says what is wrong with it. The `S3_` settings of GOWA work too, with
`MEDIA_STORAGE=s3`. A file somebody sends you is fetched from
WhatsApp when it is first opened. When WhatsApp no longer has it, WavePost asks the phone to send it again. Set `fetch_files_mb` on a
number, such as 20, and each file up to that size comes at once. A backup holds the files on the disk. Those in the bucket stay where
they are.

One number can have a bucket of its own, with `PUT /v1/devices/shop/bucket`. Its files go there and nowhere else. The answer to the first
try comes at once, so a wrong key is found before a file is lost.

### Speech

WavePost speaks and listens through a server you name. OpenAI works, and so does every server with the same addresses, such as Speaches,
Kokoro-FastAPI, LocalAI or openedai-speech on your own machine:

| Setting | What it is |
| --- | --- |
| `WAVEPOST_SPEECH_URL` | The address of the server, such as `http://speaches:8000/v1`. OpenAI when left out |
| `WAVEPOST_SPEECH_KEY` | Its key |
| `WAVEPOST_SPEECH_MODEL` | The model that speaks. `tts-1` when left out |
| `WAVEPOST_SPEECH_VOICE` | The voice. `alloy` when left out |
| `WAVEPOST_STANDBY` | `no` | `yes` on two or more servers with the same bucket: one runs, and another takes over with the same numbers and messages when it is lost. Needs the settings of the bucket, from `WAVEPOST_S3_BUCKET` on, and `WAVEPOST_BACKUP_PASSWORD`. [How it works](docs/several-machines.md#a-second-server-that-takes-over) |
| `WAVEPOST_TRANSCRIPT_MODEL` | The model that listens. `whisper-1` when left out |

`POST /v1/speech` turns words into a file that you send as a voice note. `say` on a call speaks the words as soon as the other side answers.
`POST /v1/devices/shop/messages/{id}/words` writes down a voice note, and the same on a recorded call gives the words of each side alone.

### n8n

[`integrations/n8n`](integrations/n8n) has two nodes for n8n: one does everything the API can, the other starts a workflow when something
happens on WhatsApp. **Send and Wait for the Answer** holds a workflow until the person writes back or picks one of your choices. In n8n, open **Settings**, then **Community nodes**, and install
[`n8n-nodes-wavepost`](https://www.npmjs.com/package/n8n-nodes-wavepost).

### A copy in PostgreSQL or MySQL

WavePost keeps its data in its own folder. For reports you can have a live copy in PostgreSQL 12 or later, MySQL 8 or later, or MariaDB 10.6 or later, a second behind the gateway:

| Setting | What it is |
| --- | --- |
| `WAVEPOST_POSTGRES` | The database, as `postgres://user:password@host:5432/database`. Add `?sslmode=verify-full` to insist on a trusted certificate |
| `WAVEPOST_POSTGRES_SCHEMA` | `wavepost` when left out. Each gateway needs a schema of its own |
| `WAVEPOST_MYSQL` | The same copy in MySQL or MariaDB, as `mysql://user:password@host:3306/database`. The database has to be there, and each gateway needs one of its own. Add `?ssl-mode=VERIFY_IDENTITY` to insist on a trusted certificate |

The tables are `messages`, `chats`, `contacts`, `calls`, `reactions`, `votes` and `devices`, with the names the API uses:

```sql
SELECT date_trunc('day', created_at) AS day, state, count(*)
FROM wavepost.messages WHERE from_me AND created_at > now() - interval '30 days'
GROUP BY day, state ORDER BY day;
```

Set one of the two, not both. In MySQL the tables stand in the database itself, so it is `FROM messages` there. Times are in UTC, a chat that is
muted for good has the year 9999, and texts are compared to the letter, so `LIKE '%hello%'` does not find `Hello`.

Everything you have goes there at the first start. If that server stops, messages go on and the changes wait. Read from these tables as much
as you like, but write to WavePost: a change you make there is lost when that row changes here. What you delete here is deleted there.
The table `wavepost_copy` says when the last change arrived, and `wavepost doctor` says what is wrong when nothing does.

The data itself stays in the folder of the gateway on purpose. A message is stored without a trip over the network, and there is no database
server to look after. A [second server](docs/several-machines.md) takes over from a copy of its own.

## What is not there yet

We would rather tell you here than let you find out later.

- **Meta's Cloud API and the relay met pretend servers only.** Our tests use a stand-in for Meta and programs of our own. Nobody has tried
  them with Meta itself yet.
- **The clients for TypeScript, Python, Go and PHP are on no package site.** You take them from [the repository](clients).

Every line of the comparison with the other gateways is in [docs/comparison.md](docs/comparison.md), also the ones where another one is ahead.

## What comes next

- `wavepost move` for Evolution API, OpenWA and WAHA
- Running beside your old gateway for a week, with a report of every difference
- Important messages through the official Cloud API while a number is restricted
- A login with your company account, for the API, the dashboard and agents

The complete list with its order is in [docs/roadmap.md](docs/roadmap.md), and the situations behind it are in [docs/scenarios.md](docs/scenarios.md).

## Help build it

Most gateways are hard to work on because every change needs a phone. Here the tests bring their own WhatsApp, so 500 tests cover
links, messages, calls and crashes on a laptop with no number at all. [CONTRIBUTING.md](CONTRIBUTING.md) has a list of good places to
start.

Questions and ideas are welcome in the [issues](https://github.com/blackshrub/wavepost/issues). If you maintain another gateway, the protocol tables, the benchmarks and the storage engine are here to take. They are MIT.

Who keeps WavePost going, what is checked before a release, and what stays yours if the work ever stops: [docs/upkeep.md](docs/upkeep.md).

## Common questions

**Can my number be banned?**
Yes, that can happen with every program that links as a device, this one too. It breaks WhatsApp's terms. Write only to people who
expect it, start slowly with a new number, and use the official Cloud API for anything your business cannot lose. WavePost paces new
chats and stops them when WhatsApp restricts a number. It has no tricks for hiding automation and will not get any.
[Keep your number](docs/keep-your-number.md) has the limits and what to do after a restriction.

**Which WhatsApp library is inside?**
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), kept in `vendor/` with our changes. The protocol tables are renewed from the live
WhatsApp Web. [The libraries inside](docs/libraries.md) tells how old ones and security notices are found before each release.

**Does it send anything to you?**
No. There is no telemetry and no server of ours that it needs. [What your server connects to](docs/network.md) lists every host, for the rules
of your firewall, and a test compares that list with the source.

**Was it not called Wigwag?** <!-- former-name -->
Yes, up to version 1.2. [The guide](docs/install.md#update) says what to do when you come from there. Your data, your keys and your
links with the phones stay.

## Licence

[MIT](LICENSE). The licences of the libraries in `vendor/` are next to them.

WavePost is not made or approved by WhatsApp or Meta. WhatsApp is their trademark.

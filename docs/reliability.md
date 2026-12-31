# Message recovery after a restart

## 10,000 messages. 100 crashes. 0 lost.

In these tests the process stops without warning and restarts with its original data folder.

| What we did to it | What it lost |
| --- | --- |
| Killed it 100 times while 10,000 messages went out | **0 messages.** Each went out under the id it was promised |
| Asked for each of 10,000 messages three times at the same moment, and killed it 20 times | **0 duplicates.** 30,000 requests became 10,000 messages |
| Broke 7,423 webhook calls on purpose and took the receiver away ten times | **0 events.** A repeat has the same id, so your app can tell |

[Repeat it on your machine](comparison.md#we-tried-to-break-it). One line starts each test, on the practice numbers that come with WavePost.

**What if the disk is lost too?** A [standby server](several-machines.md#a-second-server-that-takes-over)
can recover through the last completed copy. Keep your order number, the request key and the message ID in
your app. A missing ID on the standby does not tell you whether WhatsApp already got the message.

WavePost records a message as accepted only after WhatsApp answers. You can follow it through delivery and
read receipts when they arrive, or see the reason if sending fails.

**You keep your numbers.** Those of Evolution API, WAHA, GOWA, OpenWA, WuzAPI and Evolution Go move in without a new QR code. Your apps get REST, webhooks, live events
and MCP from one program.

We read the source of the eight other gateways and measured all nine on one machine:

| | WavePost | The other eight |
| --- | --- | --- |
| The server dies during a send | **The message goes out** | Seven lose it, one marks it as failed |
| Memory at rest | **30 MB** | 28 to 580 MB |
| First answer after a start | **0.14 s** | 0.13 to 15.2 s |
| Moving in from another gateway | **No new QR code**, today from GOWA, WuzAPI and Evolution Go | A new QR code for every number |
| Testing without a phone | **Practice people who read, answer, stay silent or refuse** | None |
| Your app was offline | **The live stream goes on after the last event you saw** | The stream starts at now, or there is none |
| What runs beside it | **Nothing** | Up to PostgreSQL, Redis and a browser |

Every value, and how to measure it yourself, is in [the comparison](comparison.md).

**Try it now.** [wavepost.dev](https://wavepost.dev) gives you a gateway of your own for an hour, with the whole API and [the dashboard](https://wavepost.dev/dashboard/). No account, no phone.

**Plug it into what you run.** [Thirteen kinds of bot](bots.md), [n8n](n8n.md) for workflows, [Chatwoot](chatwoot.md) for a team that answers together, [PostgreSQL or MySQL](settings.md#a-copy-in-postgresql-or-mysql) for reports, an S3 bucket for files, and [AI agents](ai-agents.md) over MCP.

<p align="center">
<picture>
  <source media="(max-width: 600px)" srcset="images/journey-narrow.svg">
  <img src="images/journey.svg" width="100%" alt="A message goes from queued to sending, accepted, delivered and read. After a power cut it goes on with the same id and arrives once">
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

## 30 MB, and nothing beside it

<p align="center"><picture><source media="(max-width: 600px)" srcset="images/numbers-narrow.svg"><img src="images/numbers.svg" width="100%" alt="Memory before a number is linked: WavePost 30 MB, WuzAPI 28, waxum 32, GOWA 44, Evolution Go with PostgreSQL 92, WPPConnect Server 115, OpenWA 182, Evolution API with PostgreSQL and Redis 311, WAHA, engine GOWS 537, WAHA as it comes 580"></picture></p>

Nine gateways on the same server, each with the database it needs. WavePost answers 0.14 s after the start, the slowest after 15.2 s. Under load it
answered 209,000 requests a second, 99 of 100 within 0.6 milliseconds. Every value and all features side by side
are in [docs/comparison.md](comparison.md). Run it yourself with `bench/gateways/field.mjs`.

**The next step is our own storage engine.** In the trial it confirmed 27,043 writes per second, 2.6 times the best of four well-known
engines. It joins the gateway when it has passed every crash test. The trial is in [bench/storage](../bench/storage/README.md).

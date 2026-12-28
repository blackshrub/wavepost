# WavePost against eight other gateways

WavePost is the first of nine self-hosted WhatsApp gateways to answer after a start, and the only one that finishes a plain
send after a crash. This page is the proof. The facts about the others were read in their source code on 25 and 26 December 2026, and
the numbers were measured on one machine with a script you can run, those of the four lightest again on
28 December. [Every route of seven of them](routes.md) stands next to ours. Something out of date? Open an issue and it gets corrected.

## Only in WavePost

Seven things that none of the other eight has in its source.

1. **Numbers move in without a new QR code.** `wavepost move` reads the folder of another gateway and takes over its keys, chats, contacts,
   webhooks and logins. Which gateways that covers today is in the [README](move.md).
2. **A plain send survives a crash.** The message is on disk before you get an answer, and after a restart it goes out by itself under the
   same id. WhatsApp drops a repeat. The others hand the message to WhatsApp while your request waits. OpenWA also writes it down first,
   and marks it as failed after a crash.
3. **Numbers to test with.** `wavepost --demo` has people who read, answer, stay silent, are switched off or refuse. You can build and test
   an app without a phone.
4. **A live stream that continues where you left.** Say which event you saw last and you get everything after it, over WebSocket or plain
   HTTP, without a message broker beside it.
5. **New chats are paced from the first start.** The limit grows with the age of the link, and a message over the limit waits in the
   queue. OpenWA, GOWA and waxum have limits that you turn on, and a message over the limit is refused.
6. **Your own order number on a message.** What you add to a send comes back in every event about it.
7. **A live location** that you start, move and stop through the API.

## We tried to break it

Two scripts start WavePost with 40 numbers and 32 programs that send at once. `SIGKILL` ends the gateway without a chance to finish anything,
and it starts again at once. A message counts from the moment the API has answered with its id.

| [`bench/crash.mjs`](../bench/crash.mjs) | |
| --- | ---: |
| Messages the API promised | 10,000 |
| Times the gateway was killed | 100 |
| Messages under way at each kill, on average | 2,428 |
| Messages accepted, each under its promised id | 10,000 |
| **Messages lost** | **0** |

| [`bench/storm.mjs`](../bench/storm.mjs) | |
| --- | ---: |
| Requests, three at the same moment for each message | 30,000 |
| Messages they became, each with one id | 10,000 |
| Times the gateway was killed | 20 |
| Webhook calls | 16,425 |
| Calls that failed: the receiver hung up, answered with an error, or took the event and then hung up | 6,422 |
| Times the receiver was gone altogether | 10 |
| **Duplicates** | **0** |
| **Events lost** | **0** |

After a crash WavePost hands a message to WhatsApp again under the same id, and WhatsApp drops the repeat. A webhook that is repeated has the
same `X-Webhook-Request-Id`.

Both use the numbers of `--demo`, so anyone can repeat them. The first one is also in the program, as part of [`wavepost bench`](#check-it-yourself):

```sh
node bench/crash.mjs ./wavepost 10000 100
node bench/storm.mjs ./wavepost 10000 20
```

## Check it yourself

One command measures WavePost on your computer, and another one the gateway you use now. Neither needs a linked number.

```sh
wavepost bench
sudo wavepost bench gowa
```

`wavepost bench` starts a second copy of the program with 40 practice numbers in a folder of its own. It measures the first answer, the
memory at rest, the answers per second and the messages per second into the outbox. Then it takes in 10,000 messages while `kill -9` ends it
20 times, and counts what was lost and what went out twice.

`wavepost bench <gateway>` knows `gowa`, `wuzapi`, `evolution-api`, `evolution-go`, `waha`, `waha-gows`, `openwa`, `waxum` and `wppconnect`.
It starts the gateway in Docker with the settings in [`field.yml`](../bench/gateways/field.yml) and the database it asks for. It measures the
first answer, the memory of all its containers, the answers per second, and whether it answers again after `kill -9`. Then it removes its
containers and volumes. The downloaded images stay. This needs Linux, and root to read the memory. The kill test on messages needs a linked
number, so `wavepost bench` does it for WavePost only and says so.

For a gateway with your own settings, give a copy of its Compose file and one address that needs the key:

```sh
sudo wavepost bench --compose ./copy.yml --url http://127.0.0.1:8080/devices --header "authorization: my-key"
```

It refuses a file that writes into a folder of your computer, or that has a `container_name`, or a volume or network with a name of its own,
because those may belong to the gateway you use every day. It cannot see where a database address leads, so take those out of the copy.

`--json` gives the result to a program. A busy computer changes every number, so run it a few times and compare only what ran on the same one.

## Measured

Five starts of each gateway on an empty folder, middle value, on the same busy machine with 64 cores. Each one ran from its own image with the
settings of its quick start, together with the database it needs. No number was linked. Memory grows with the chats of the numbers you link.

| Gateway | Memory at rest | With one browser open | First answer after | Download |
| --- | ---: | ---: | ---: | ---: |
| **WavePost** | **28 MB** | none needed | **0.48 s** | 115 MB |
| WuzAPI | 27 MB | none needed | 0.54 s | 243 MB |
| waxum | 31 MB | none needed | 0.57 s | 80 MB |
| GOWA | 34 MB | none needed | 0.62 s | 101 MB |
| Evolution Go with PostgreSQL | 90 MB | none needed | 5.2 s | 206 MB |
| WPPConnect Server | 148 MB | 489 MB | 2.2 s | 1,080 MB |
| OpenWA | 183 MB | not measured | 4.6 s | 597 MB |
| Evolution API with PostgreSQL and Redis | 310 MB | none needed | 26.7 s | 679 MB |
| WAHA, engine GOWS | 528 MB | none needed | 7.8 s | 757 MB |
| WAHA as it comes | 574 MB | 939 MB | 7.4 s | 1,070 MB |

- WavePost ran from the image of version 1.3.0. Version 1.2.0 took about 6 MB less.
- The first answers of the four quickest lie close together, so on 28 December each started 24 more times on a busier hour. The middle was
  0.58 s for WavePost, 0.68 s for WuzAPI, 0.71 s for waxum and 0.74 s for GOWA.
- The first answer is the list of devices, asked with a login. The two Evolution gateways refuse every request with
  `503 LICENSE_REQUIRED` until the server is registered online, so for them that refusal is the first answer. Evolution API asks for this
  from the candidates of 2.4 on. Its stable release, 2.3.8, does not.
- Memory is the share of every process the gateway needs, 20 seconds after the first answer. Pages that two processes use count once.
- The browser of WAHA and WPPConnect could not load WhatsApp Web, because the test network has no way out. Their real figure is higher.
  OpenWA's browser did not start without internet, so there is no figure.
- waxum ran with SQLite and without NATS, its lightest way.
- The download is the compressed image with its database.

Repeat it with [`wavepost bench`](#check-it-yourself) for one gateway, or [`bench/gateways/field.mjs`](../bench/gateways/field.mjs) for all. Every single value is in
[`field.json`](../bench/gateways/field.json).

## How many numbers fit

Measured on 27 December 2026 with an earlier build of 1.3.0 on a rented server (Intel Xeon Gold 6336Y, Ubuntu 24.04), all numbers in one
program. Another system counts a little differently, so the first row is not the one of the table above.
Practice numbers go through the same queue, database and webhooks as real ones:

| Practice numbers | Memory | One processor core, at rest | One core, 10 messages a second |
| ---: | ---: | ---: | ---: |
| 0 | 21 MB | | |
| 100 | 31 MB | under 0.1% | 2.7% |
| 300 | 36 MB | 0.1% | 2.6% |
| 1,000 | 46 MB | 1.0% | 2.7% |

A practice number has no connection to WhatsApp. A real one adds an encrypted connection and the keys of the people it writes with, so plan
with more. The real number we test with, one linked phone in a gateway of its own, held 21 MB of memory after five and a half hours with an earlier build, the
gateway included. We have not run a thousand real numbers.

To plan a server: 1 GB of memory and one core is a good start for the first hundred numbers. Look at the memory after a week with your own
traffic, on the page "This server" or at `/v1/server/metrics`, before you add more. The disk fills first, with the pictures and films in `media`, and the
settings say how long to keep them.

Repeat it with [`bench/numbers.mjs`](../bench/numbers.mjs): `node bench/numbers.mjs ./wavepost 100 300 1000`.

## Side by side

| | WavePost | OpenWA | Evolution API | WAHA | GOWA | WuzAPI | WPPConnect Server | Evolution Go | waxum |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Version | 1.3 | 0.42 | 2.4 candidate | 2026.11 | 10.9 | 1.1 | 2.10 | 0.7 | 0.19 |
| On GitHub since | 2026 | 2026 | 2023 | 2020 | 2022 | 2022 | 2021 | 2026 | 2025 |
| Stars | new | 18,069 | 10,423 | 8,164 | 5,354 | 1,088 | 1,075 | 1,028 | 160 |
| Runs beside it | nothing | a browser, or none with the other engine | PostgreSQL or MySQL, Redis | a browser, or none with other engines | nothing | nothing | a browser | PostgreSQL | nothing |
| Works without registering online | yes | yes | up to 2.3.8 | yes | yes | yes | yes | no | yes |
| A plain send after a crash | goes out | marked failed | lost | lost | lost | lost | lost | lost | lost |
| Limit on new chats | on by default, waits | setting, refuses | no | no | setting, refuses | no | no | no | setting, refuses |
| Send with an idempotency key | yes | yes | no | no | yes | no | no | no | no |
| Failed webhook | tries for hours, on disk | tries again, on disk | 10 tries, in memory | 15 tries, in memory | 5 tries, in memory | 2 tries, then a file or queue | 3 tries, in memory | 5 tries, in memory | list of failures on disk |
| Signed webhooks | yes | yes | JWT in a header | yes | yes | yes | no | no | yes |
| Events into a queue | RabbitMQ, NATS, Kafka, SQS, Pusher, each confirmed | no | RabbitMQ, NATS, Kafka, SQS, Pusher | no | no | RabbitMQ | no | RabbitMQ, NATS | NATS |
| Live events | WebSocket and HTTP, continue after any event | WebSocket | WebSocket | WebSocket | WebSocket | no | WebSocket | WebSocket | HTTP |
| Tools for AI agents (MCP) | 387, with OAuth | yes | no | yes | yes, with OAuth | no | no | no | no |
| API keys limited to devices | yes, also by kind of work and time | yes, also by chat, address and time | one per device | yes | for MCP | one per device | one per device | one per device | one per device |
| Voice and video calls | yes | no | rings only | no | yes | no | no | no | yes |
| Blasts with a result for each person | yes | bulk send | no | no | yes | no | no | no | yes |
| Test numbers without a phone | yes | no | no | no | no | no | no | no | no |
| Moves numbers in without a QR code | yes | no | no | no | no | no | no | no | only from waxum |
| Dashboard | yes | yes | yes | yes | yes | yes | no | yes | yes |
| PostgreSQL | yes, as a live copy for reports. The gateway itself needs no database server | yes | yes | yes | yes | yes | no | yes | yes |
| Files on S3 | yes | yes | yes | yes | yes | yes | yes | yes | recordings |
| Chatwoot | yes | yes | yes | yes | yes | no | yes | no | no |
| Official Cloud API too | [yes](official-api.md) | no | yes | no | no | no | no | no | yes |
| Ready-made image | yes, also for ARM | yes | yes | yes | yes | yes | yes | yes | yes |
| Licence | MIT | MIT | Apache 2.0 with conditions | Apache 2.0 | MIT | MIT | Apache 2.0 | Apache 2.0 with conditions | MIT |

The rows with "not yet" are next on the [roadmap](roadmap.md).

## How WavePost keeps up with WhatsApp

WhatsApp changes its web client every few days. A gateway with old tables or an old version number stops connecting until its library is
updated. WavePost reads the version WhatsApp Web serves at that moment and reconnects by itself. Every three hours a program connects to the
live WhatsApp servers, builds the protocol tables from the live WhatsApp Web, runs all tests on them, and puts new tables in this
repository when they pass.

## Under load

Measured on 26 December 2026 with version 1.1.0 against GOWA 10.9, the most direct match in design, with [`bench/gateways/run.mjs`](../bench/gateways/run.mjs):
`GET /devices` with a login from 64 connections, five rounds, middle value.

| | GOWA | WavePost |
| --- | ---: | ---: |
| Requests per second | 129,757 | 112,609 |
| Slowest 1% of requests | 6.55 ms | 1.15 ms |
| Memory after the load | 60.8 MB | 21.6 MB |

WavePost's slowest answers come back 5.7 times sooner, on less than half of the memory. GOWA answers 15% more of these requests per second.

## Coming from GOWA

All 150 paths in GOWA's OpenAPI file answer in WavePost with GOWA's own fields, and a test compares each answer with that file. The full
list is in [parity.md](parity.md).

## Where the facts come from

Versions read: OpenWA e16fa52, Evolution API 43079e4, WAHA 985aa2d, GOWA 10.9.0 (88ccf69), WuzAPI a44a408, WPPConnect Server 00a0e57,
Evolution Go 80d7c72, waxum cc08112. Stars are from 26 December 2026.

- OpenWA: `docs/06-api-specification.md` (delivery state, idempotency, keys), `.env.example` (`SEND_PACING_*`, off by default),
  `src/modules/message/pending-message-reaper.service.ts` (a send after a crash), `docs/24-mcp-integration.md`,
  `src/modules/events/redis-io.adapter.ts` (no replay).
- Evolution API: `README.md` (`LICENSE_REQUIRED`), `env.example` (`WEBHOOK_RETRY_*`), `webhook.controller.ts` (tries and `jwt_key`),
  `whatsapp.baileys.service.ts` (`offerCall`).
- WAHA: `src/structures/webhooks.config.dto.ts` (tries), `src/api/apikeys.controller.ts`, `src/api/calls.controller.ts` (reject only).
- GOWA: `docs/webhook-payload.md` (tries), its OpenAPI file.
- WuzAPI: `README.md` (`WEBHOOK_RETRY_*`), `routes.go`.
- WPPConnect Server: `.env.example` (`WEBHOOK_RETRY_ATTEMPTS`), `package.json`.
- Evolution Go: `README.md` (`LICENSE_REQUIRED`), `pkg/events/webhook/webhook_producer.go` (5 tries, 30 seconds apart).
- waxum: `README.md`, `src/db/webhook_dlq.rs`, `src/api/shared/store/handlers.rs` (live events).

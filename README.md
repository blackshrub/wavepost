<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/icons/readme-dark.png">
  <img src="brand/icons/readme-light.png" width="100%" alt="WavePost. Your message gets there. A wave line passes the five states of a message: queued, sending, accepted, delivered, read">
</picture>
</p>

<p align="center">
  <a href="https://wavepost.dev"><b>Try it live</b></a> ·
  <a href="docs/install.md"><b>Install</b></a> ·
  <a href="docs/features.md"><b>All features</b></a> ·
  <a href="docs/move.md"><b>Switch</b></a> ·
  <a href="docs/comparison.md"><b>Comparison</b></a> ·
  <a href="https://wavepost.dev/today"><b>Does it work today?</b></a> ·
  <a href="https://wavepost.dev/docs"><b>Docs</b></a>
</p>

# The most capable WhatsApp gateway

A free, self-hosted WhatsApp API in one program. It sends, receives and answers messages, for your app and for the people in your shop.

```sh
docker run -p 127.0.0.1:3000:3000 ghcr.io/blackshrub/wavepost --demo
```

Open the link it prints. Two practice people have written already, so you need no phone.

**Install it for real**, on a server or your own computer:

```sh
curl -fsSL https://wavepost.dev/install.sh | sh
```

It asks where you want to open the dashboard, gets the certificate for HTTPS by itself and shows the code for your phone.
[Docker, Windows and hosting panels](docs/install.md) take one step too.

Want a fix before the next release? [Build from the latest source on `main`](CONTRIBUTING.md#build-from-source).

<p align="center">
  <a href="docs/reliability.md"><img src="docs/images/features/crash-proof-queue.svg" width="262" alt="Crash-Proof Queue: 100 crashes, 0 messages lost"></a>
  <a href="docs/words.md"><img src="docs/images/features/message-tracking.svg" width="262" alt="Message Tracking: every stop with its time"></a>
  <a href="docs/keep-your-number.md"><img src="docs/images/features/number-guard.svg" width="262" alt="Number Guard: paces new chats to avoid a ban"></a>
  <a href="docs/move.md"><img src="docs/images/features/no-scan-move.svg" width="262" alt="No-Scan Move: from six other gateways"></a>
  <a href="docs/practice.md"><img src="docs/images/features/practice-people.svg" width="262" alt="Practice People: test everything without a phone"></a>
  <a href="docs/ai-agents.md"><img src="docs/images/features/ask-first-ai.svg" width="262" alt="Ask-First AI: agents wait for your yes"></a>
  <a href="docs/bots.md"><img src="docs/images/features/bot-handover.svg" width="262" alt="Bot Handover: the bot steps aside for a person"></a>
  <a href="docs/dashboard.md"><img src="docs/images/features/team-inbox.svg" width="262" alt="Team Inbox: the whole team on one number"></a>
  <a href="docs/webhooks.md"><img src="docs/images/features/zero-loss-webhooks.svg" width="262" alt="Zero-Loss Webhooks: 6,422 failed tries, 0 events lost"></a>
  <a href="docs/official-api.md"><img src="docs/images/features/phone-and-cloud.svg" width="262" alt="Phone and Cloud: a linked phone or Meta's official API"></a>
  <a href="docs/install.md#update"><img src="docs/images/features/safe-update.svg" width="262" alt="Safe Update: goes back by itself if it fails"></a>
  <a href="docs/install.md"><img src="docs/images/features/one-file-server.svg" width="262" alt="One-File Server: no database, no Redis, no browser"></a>
</p>

**Also inside:** [Smart Blasts](docs/features.md#what-you-can-build-with-it) · [Follow-ups](docs/follow-ups.md) · [Login Codes](docs/login-codes.md) · [Google Sheets](docs/google-sheets.md) · [Double-Send Shield](docs/features.md#what-you-can-build-with-it) · [Form-to-Message](docs/webhooks.md#incoming-webhooks) · [Plugin Sandbox](docs/plugins.md) · [Link Page](docs/features.md#what-you-can-build-with-it) · [Limited Keys](docs/ai-agents.md) · [Kafka and RabbitMQ](docs/webhooks.md#into-a-queue) · [Live Database Copy](docs/settings.md#a-copy-in-postgresql-or-mysql) · [Gateway Cluster](docs/several-machines.md#one-gateway-on-several-machines) · [Standby Server](docs/several-machines.md#a-second-server-that-takes-over) · [Voice-to-Text](docs/settings.md#speech) · [Call Bridge](docs/features.md#what-you-can-build-with-it) · [Live Location](docs/features.md#what-you-can-build-with-it) · [Old-Chat Import](docs/move.md#old-chats-from-an-android-phone) · [Other Channels](docs/relay.md) · [Own Brand](docs/dashboard.md#your-own-name-and-logo)

[What each one does](docs/features.md)

## Next to the other eight

| | WavePost | The other eight |
| --- | --- | --- |
| Server dies during a send | **The message goes out** | Seven lose it |
| Changing gateway | **No new QR code** from Evolution API, WAHA, GOWA, OpenWA, WuzAPI and Evolution Go | New QR code |
| Changing your code | **Only the address** for [Evolution API](docs/evolution-api.md), [WAHA](docs/waha.md), [OpenWA](docs/openwa.md), [WuzAPI](docs/wuzapi.md) and [GOWA](docs/parity.md) | Every request |
| Testing without a phone | **Six practice people** | None |
| First answer after a start | **0.14 s** | 0.13 to 15.2 s |
| Memory at rest | **30 MB** | 28 to 580 MB |
| Runs beside it | **Nothing** | Up to PostgreSQL, Redis and a browser |

It covers [1,392 of their routes](docs/routes.md), [259 features](docs/switch/features.tsv) and [5,348 issues](docs/complaints.md). [How we measured](docs/comparison.md).

## See it

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/dashboard-dark.webp">
  <img src="docs/images/dashboard.webp" width="100%" alt="The inbox of WavePost. A chat is open, and next to it stands each step one message took">
</picture>
</p>

## Build with it

| Start | Connect | Run |
| --- | --- | --- |
| [First steps](docs/first-steps.md) | [Webhooks](docs/webhooks.md) and [events](docs/events.md) | [Settings](docs/settings.md) |
| [Practice people](docs/practice.md) | [Bots](docs/bots.md) and [AI agents](docs/ai-agents.md) | [Several machines](docs/several-machines.md) |
| [Bring your numbers](docs/move.md) | [Chatwoot](docs/chatwoot.md) and [n8n](docs/n8n.md) | [Keep your number](docs/keep-your-number.md) |
| [Try every request](https://wavepost.dev/console) | [Python, TypeScript, PHP and Go](clients) | [Common questions](docs/questions.md) |

## Join in

The tests bring their own WhatsApp, so you can change anything without a phone. Start with [CONTRIBUTING.md](CONTRIBUTING.md), or look at [what comes next](docs/roadmap.md).

**Open source, and free for your business too.** Run it, change it, and set it up for your customers. An app that talks to WavePost stays yours, and the [client libraries](clients) are under MIT, so they fit into any app. Whoever passes on a changed WavePost shares that change, under the same [LGPL v3](LICENSE). Copyright 2026 blackshrub. The licences of the libraries in `vendor/` and `libraries/` are next to them.

WavePost is not made or approved by WhatsApp or Meta. WhatsApp is their trademark.

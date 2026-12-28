# Roadmap

Ticked means built and covered by a test. The order is the order of work. Reasons are in [scenarios.md](scenarios.md),
how WavePost stands beside the other gateways is in [comparison.md](comparison.md).

## Moving here without risk

- [x] Every GOWA path answers
- [x] `wavepost move` for GOWA with SQLite: numbers without a new QR code, history, contacts, webhooks, logins
- [ ] The diary of a moved number in daily use, with every step and what happened
- [x] `wavepost move` for WuzAPI with SQLite: numbers without a new QR code, history, contacts, webhooks, tokens
- [x] `wavepost move` for GOWA with PostgreSQL, also with its keys in a database of their own, and its text messages for later
- [x] `wavepost move` for WuzAPI with PostgreSQL
- [x] `wavepost move` for Evolution Go: numbers without a new QR code, contacts, webhooks, tokens, proxies
- [x] `wavepost move` for Evolution API with PostgreSQL, with its keys in files or in Redis: numbers without a new QR code, contacts, webhooks, tokens, proxies
- [x] Baileys keys of OpenWA and WAHA
- [x] One QR code and the rest by itself, for [gateways that run a browser](move.md#from-a-browser)
- [x] The routes most apps use of [Evolution API](evolution-api.md), [WAHA](waha.md), [OpenWA](openwa.md) and [WuzAPI](wuzapi.md), with their webhook payloads
- [ ] Run beside the old gateway for a week, with a report of the differences
- [x] [Does your app fit?](https://wavepost.dev/fit) reads an access log or your code and says what each request becomes
- [x] `wavepost move` stops and says so when the old gateway is newer than what we tested, or a key cannot be read
- [x] Folders of old GOWA versions: the 32 different storages since 3.9.0, each kept as a test
- [x] A watch on new GOWA releases: each one is started, filled with test keys and moved here
- [x] Export of everything to one file, at any time

## Building faster

- [x] Test mode with numbers that deliver, read, stay silent, are restricted or do not exist
- [x] The story of a message: each step, its time, the next thing to do
- [x] Send all events again since a moment
- [x] A public playground: every visitor of a `--demo` server gets an own device and key for an hour
- [x] A page your customer opens to link their own number, without an account on your server
- [x] Events to NATS, Kafka, RabbitMQ, SQS and Pusher
- [x] Every request in the dashboard as curl, TypeScript, Python, PHP and Go

## Keeping a business running

- [x] Number health in words, with the facts behind it
- [x] A test message to yourself on a timer, so a session that looks connected and is dead is found and started again
- [x] One person, one chat: phone number and hidden id merged in history, mentions and events
- [x] Usernames in place of phone numbers
- [ ] Old media of a chat fetched and kept before WhatsApp deletes it
- [x] Important messages through the official Cloud API, or a program of yours, while a number is restricted or logged out
- [x] One encrypted backup file, restored elsewhere without a QR code
- [x] Files in a bucket on S3, with a copy on the disk for a day
- [x] A live copy of messages, chats and contacts in PostgreSQL
- [x] Nodes for n8n, one for every operation and one that starts a workflow
- [x] An update that goes back by itself when the new version does not start
- [x] When WhatsApp changes, a running gateway follows by itself, and goes back when its numbers do not connect again
- [x] A second server that takes over
- [x] One gateway on several machines, where the others take the numbers of one that is lost
- [x] Rules for how long messages, events and files stay
- [x] A path in front of every address, for a server behind a shared proxy
- [x] Log of who did what, and metrics
- [x] Request limits

## AI agents that can be trusted

- [x] A person approves what an agent wants to send
- [x] Limits per key: chats, messages a day, hours
- [x] Events over MCP, small answers
- [x] Voice notes as text, made on your own server, so agents and search can use them

## Privacy

- [x] Export or delete everything about one person
- [x] A mode that keeps states and no message text
- [x] Signed releases with a list of parts

## Very easy to start

- [x] Dashboard: link, inbox, send, blast, schedules, webhooks, keys, calls, settings
- [x] `setup`
- [x] `wavepost doctor` looks at an installation and says what to repair
- [x] Docker image and program files for Linux on Intel, AMD and ARM, also 32-bit
- [x] Program file for Windows
- [x] Program file for macOS

## Speed

- [x] A journal of our own in place of SQLite: measured first, then dropped. Keeping every message through a crash costs 4% with SQLite, and one
  machine takes in 3,100 messages a second
- [x] Where the time goes, measured: reading answers 18 times as many calls. A different HTTP server or JSON library would change nothing you
  can notice, they take less than 1% of a send
- [x] `bench` and the kill test as commands that anyone can run, for other gateways too

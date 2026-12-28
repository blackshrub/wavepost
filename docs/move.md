# Bring your numbers along

A gateway keeps the keys of your numbers. `wavepost move` reads them from a copy, checks that it understands every one, and shows you what
would come along before it changes anything.

| Coming from | Numbers without a new QR code | Your app |
| --- | --- | --- |
| GOWA, with SQLite or PostgreSQL | Today | Change the address. All 150 of its paths answer here with the same fields |
| WuzAPI, with SQLite or PostgreSQL | Today | Change only the address in your app. Tokens, webhooks and user ids stay, and [its most used paths](wuzapi.md) answer here |
| Evolution API, with PostgreSQL | Today | Change only the address in your app. Tokens, webhooks and settings stay, and [its most used paths](evolution-api.md) answer here |
| Evolution Go | Today | Tokens and webhook addresses stay. Its requests change to the paths of WavePost |
| WAHA, with the engine NOWEB or GOWS | Today | Change only the address in your app. Session keys, webhooks and metadata stay, and [its most used paths](waha.md) answer here |
| OpenWA, with the engine Baileys | Today | Put `/openwa` behind the new address and make a new API key. Webhooks and session ids stay, and [its most used paths](openwa.md) answer there |
| WAHA or OpenWA, with an engine that runs a browser | [One QR code](#from-a-browser) | The same as above, with names, webhooks and settings |
| WPPConnect Server | [One QR code](#from-a-browser) | Names, webhook addresses and proxies come along. Its requests change to the [paths of WavePost](switch/wppconnect.md) |

**Does your app fit?** Paste a log or your code on [wavepost.dev/fit](https://wavepost.dev/fit) and see what each request becomes.

[Every route of seven gateways](routes.md), 1,318 in all, with the one to call here and the few that have no counterpart.

```sh
wavepost move /path/to/gowa/storages --dry-run    # shows what would come along, changes nothing
wavepost move /path/to/gowa/storages              # then does it
```

Is the old gateway in PostgreSQL? Name the folder that holds its `.env`, or the database itself. Evolution Go has two, and so
has GOWA when `DB_KEYS_URI` is set. WavePost only reads there.

```sh
PGPASSWORD=... wavepost move postgres://user@localhost:5432/evogo_auth postgres://user@localhost:5432/evogo_users --dry-run
```

Evolution API keeps the first part of its keys in PostgreSQL and the others in Redis or in its folder `instances`. Name the folder that
holds its `.env` and WavePost finds all three. Does it run in Docker on this machine? Then `wavepost move --dry-run` finds it by itself.
Stop Evolution API before the move and leave PostgreSQL and Redis on.

<details>
<summary>With Docker</summary>

```sh
docker run --rm -it -v /path/to/gowa/storages:/gowa:ro -v wavepost-real:/data ghcr.io/blackshrub/wavepost move /gowa --dry-run
docker run --rm -it -v /path/to/gowa/storages:/gowa:ro -v wavepost-real:/data ghcr.io/blackshrub/wavepost move /gowa
docker run -d --name wavepost-real -p 127.0.0.1:3000:3000 -v wavepost-real:/data ghcr.io/blackshrub/wavepost
```

This uses its own volume, so the demo from above does not get mixed in. Remove that one first with `docker rm -f wavepost`.

</details>

Stop the old gateway first, and never run a number in both. Its folder stays as it was. Once WavePost has used a number, the keys in that
folder are out of date, so do not start the number there again by itself: see [Going back](#going-back). What comes along:

- the keys of every number and the session of every conversation
- chats, contacts and message history
- webhooks with their secrets, logins and device names
- the connection of GOWA with Chatwoot

A move stops when the old gateway is newer than the versions we tested, or when keys cannot be read.

## From a browser

Some gateways run WhatsApp Web in a browser, and a browser keeps its keys to itself. WAHA does that with WEBJS and WPP, OpenWA with
whatsapp-web.js, and WPPConnect Server always. `wavepost move` brings everything around such a number, and one QR code links it.

```sh
wavepost move /path/to/.sessions --dry-run
```

```text
Found WAHA in /path/to/.sessions

  Number           Name                   Chats   Messages  Without a new QR code
  447700900005     Shop                       0          0  one QR code

Also comes along: 1 token, now an API key for its own number, 1 webhook of its own numbers.
```

The old gateway may go on meanwhile, because the number gets a second link here. Start WavePost, open the dashboard, choose **Link it now**
and scan the code. Then stop the old gateway, or your app hears of every message twice. The phone hands over its latest chats by itself.

## Old chats from an Android phone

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

## Going back

A number that came from GOWA or WuzAPI with SQLite can return without a new QR code. Stop WavePost and the old gateway, then run:

```sh
wavepost move back shop /path/to/gowa --dry-run    # shows what would go back, changes nothing
wavepost move back shop /path/to/gowa
```

`shop` is the device in WavePost. Its current keys replace the old ones of that number in the folder, and other numbers there stay as they
are. A copy of the file as it was lies beside it, for example `whatsapp.before-1798416000.db`. It holds keys, so delete it once the number
works. In WavePost the number stays, stopped. Do not start it there again while the old gateway uses it.

Messages, contacts and settings from WavePost do not go along. A new QR code is needed when the old gateway keeps its keys in PostgreSQL or
in a second database (`DB_KEYS_URI`), as Evolution Go does with PostgreSQL, when it is Evolution API, or when the number was linked again
after the move.

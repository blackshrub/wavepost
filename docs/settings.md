# Settings

Everything has a default that is safe. Set these in the environment or in `settings.env` in the data folder. A secret can stay in a file of
its own: put `_FILE` behind any name and give the path, the way Docker and Kubernetes hand out secrets.

| Setting | Default | What it does |
| --- | --- | --- |
| `WAVEPOST_LISTEN` | `127.0.0.1:3000` | Address and port. Without it, a `PORT` from a hosting panel is used on every address |
| `WAVEPOST_HTTPS` | none | The name that people open, such as `wa.example.com`, or the public address of this server. WavePost gets the certificate for it and renews it. `yes` finds the address by itself. [HTTPS by itself](install.md#https-by-itself) |
| `WAVEPOST_HTTPS_LISTEN` | `[::]:443` | Where it answers with that certificate. `WAVEPOST_LISTEN` stays beside it for programs on this computer |
| `WAVEPOST_HTTPS_CA` | Let's Encrypt | The directory of another authority that speaks ACME |
| `WAVEPOST_TLS_CERT`, `WAVEPOST_TLS_KEY` | none | The paths of a certificate that you have and its key, for [HTTPS with your own certificate](install.md#https-with-your-own-certificate) |
| `WAVEPOST_BASE_PATH` | none | A path in front of every address, such as `/whatsapp`, for a server behind a proxy that shares its name |
| `WAVEPOST_CALL_INSIDE` | `yes` | Whether webhooks, bots, Chatwoot and other services may have an address inside your own network. `no` allows public addresses and the hosts in `WAVEPOST_MEDIA_HOSTS`, for a server that others have keys for. Those calls then go out without a proxy from the environment |
| `WAVEPOST_DATA` | `data` | The folder everything is kept in |
| `WAVEPOST_WEBHOOK` | none | Where events go: a web address or [a queue server](webhooks.md#into-a-queue), more than one with commas between them |
| `WAVEPOST_WEBHOOK_EVENTS` | all | Only these events. A name that is no event is reported in the log with the right one |
| `WAVEPOST_WUZAPI_FORMAT` | `form` | `json` sends new webhooks of [WuzAPI](wuzapi.md) as JSON instead of a form. `WEBHOOK_FORMAT` works too |
| `WAVEPOST_WEBHOOK_SECRET` | made at first start | Signs every webhook |
| `WAVEPOST_SEAL_KEY` | none | Seals the secrets in the database, such as the keys of webhooks, the tokens of Chatwoot and Meta, and the passwords of proxies. 12 characters or more. [What to know before you set it](install.md#seal-the-secrets) |
| `WAVEPOST_BASIC_AUTH` | none | `name:password` logins, for programs that cannot send a key. Several with commas between them: `ana:secret,budi:other` |
| `WAVEPOST_NEW_CHATS_PER_MINUTE` | `6` | How fast a number may start new chats. 0 means no limit |
| `WAVEPOST_NEW_CHATS_PER_DAY` | by age of the link | A fixed limit instead. 0 means no limit |
| `WAVEPOST_MEDIA_HOSTS` | none | Hosts in your own network that files may come from, and that webhooks may reach with `WAVEPOST_CALL_INSIDE=no` |
| `WAVEPOST_CORS_ORIGINS` | none | Web pages that may call the API from a browser, such as `https://app.example.com`. A key in a page can be read by everybody who opens it, so give it one that may do little |
| `WAVEPOST_GUESTS` | `0` | With `--demo`: how many visitors may each get a device and key of their own for an hour, from `POST /v1/guests` |
| `WAVEPOST_BRAND_NAME` | `WavePost` | The name on the dashboard, on the page where customers link their number and in the description of the API |
| `WAVEPOST_BRAND_LOGO` | the wave | A picture in the data folder, such as `logo.svg`, or `data:image/png;base64,...`. SVG, PNG, JPEG or WebP, at most 1 MB |
| `WAVEPOST_BRAND_HELP` | our pages | Where the links to help lead, such as `https://example.com/help` |
| `WAVEPOST_LANGUAGE` | `en` | The language of the dashboard and of the page for customers: `en`, `es`, `id`, `pt`, `zh`, one of [your own](dashboard.md#language), or `auto` to follow each browser |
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
| `WAVEPOST_CLUSTER` | `no` | `yes` on every machine of [one gateway on several machines](several-machines.md#one-gateway-on-several-machines), or the address the others reach this one at, such as `10.0.0.11`. Needs the settings of the bucket, from `WAVEPOST_S3_BUCKET` on, and `WAVEPOST_BACKUP_PASSWORD` |
| `WAVEPOST_CLUSTER_SHARDS` | `8` | Into how many parts the numbers are divided, 1 to 99. It counts at the first start of the first machine and stays |
| `WAVEPOST_STANDBY` | `no` | `yes` on two or more servers with the same bucket: one runs, and another takes over with the same numbers and messages when it is lost. Needs the settings of the bucket, from `WAVEPOST_S3_BUCKET` on, and `WAVEPOST_BACKUP_PASSWORD`. [How it works](several-machines.md#a-second-server-that-takes-over) |
| `WAVEPOST_CA_FILE` | none | A PEM file with the certificates of your own authority. They count for webhooks, files, bots and everything else over HTTPS |
| `WAVEPOST_KEY` | the file `api-key` | The key that `wavepost mcp` and `wavepost call` use. The gateway itself does not read it |
| `WAVEPOST_THREADS` | up to 8 | Worker threads |
| `WAVEPOST_LOG` | `wavepost=info,warn` | How much is logged |
| `WAVEPOST_AUTO_UPDATE` | `whatsapp` | Which updates install themselves, at a quiet moment. `whatsapp`: only those that follow a change of WhatsApp. `all`: every update. `no`: none, you press the button. If your numbers do not connect again within five minutes, the version before comes back |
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

## Moving a number

`POST /v1/devices/main/export` packs one number into a file that is locked with your password: the link with WhatsApp, chats, messages,
rules, webhooks and files. `POST /v1/devices/import` on another gateway unpacks it, and the number goes on there without a new QR code.
Stop it on the old one first, because WhatsApp lets only one of them in.

## Watching it

`GET /health` answers without a key, and the image asks it by itself. `GET /metrics` speaks Prometheus to a key that may do everything: the state of every number, its
messages, webhooks, memory and disk, and for each route how many requests came, how they ended and how long they took. No phone number
stands in it. Each answer to a caller with a key names the version in `X-WavePost-Version`.

`GET /v1/server/health` says in words how the server is doing: disk, memory, faults, the bucket, the live copy and its version, each with what to do.
`GET /v1/server` says which version runs and, under `update`, whether a newer one is out. The log, `wavepost doctor` and the dashboard say it too.
The button **Update now** installs it, on Linux and in Docker: a signed release, tried on a copy of your data first. If the new version does not start,
the one before goes on. [How that works](install.md#update).
The page "This server" in the dashboard has the version, memory, disk, the last warnings and the settings in use, and copies them as a report
without secrets for a question.

## Files in a bucket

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

One number can have a bucket of its own, with `PUT /v1/devices/main/bucket`. Its files go there and nowhere else. The answer to the first
try comes at once, so a wrong key is found before a file is lost.

## Speech

WavePost speaks and listens through a server you name. OpenAI works, and so does every server with the same addresses, such as Speaches,
Kokoro-FastAPI, LocalAI or openedai-speech on your own machine:

| Setting | What it is |
| --- | --- |
| `WAVEPOST_SPEECH_URL` | The address of the server, such as `http://speaches:8000/v1`. OpenAI when left out |
| `WAVEPOST_SPEECH_KEY` | Its key |
| `WAVEPOST_SPEECH_MODEL` | The model that speaks. `tts-1` when left out |
| `WAVEPOST_SPEECH_VOICE` | The voice. `alloy` when left out |
| `WAVEPOST_TRANSCRIPT_MODEL` | The model that listens. `inside` needs no server, see below. `whisper-1` when left out |

### Voice to text without a server

Set `WAVEPOST_TRANSCRIPT_MODEL=inside`, and WavePost writes down voice notes by itself. The sound stays on your machine, and nobody sends a bill.
The language is found by itself. Pick the size that fits your machine:

| Value | Download, once | Memory while it listens | A voice note of 11 seconds |
| --- | --- | --- | --- |
| `inside-light` | 145 MB | 0.5 GB | 1 second. Often gets words wrong in languages other than English |
| `inside` | 302 MB | 0.9 GB | 3 seconds |
| `inside-large` | 762 MB | 1.5 GB | 8 seconds. Makes the fewest mistakes |

Measured with 8 threads of a 2 GHz server processor from 2017. WavePost uses half of your processor for it, and 8 threads at most.

The first voice note waits until the model is in the folder `speech` of your data. A download that breaks off goes on where it stopped. Without
internet, put the three files there yourself: the error names the address and the place of the file that is missing. Voice notes are heard one after
the other, and a minute after the last one the memory is free again. Files that are not Ogg, such as MP3 or a video, also need ffmpeg.

A bot can listen the same way: give `inside` as the `model` of its `listen`.

`POST /v1/speech` turns words into a file that you send as a voice note. `say` on a call speaks the words as soon as the other side answers.
`POST /v1/devices/main/messages/{id}/words` writes down a voice note, and the same on a recorded call gives the words of each side alone.

## n8n

[`integrations/n8n`](../integrations/n8n) has two nodes for n8n: one does everything the API can, the other starts a workflow when something
happens on WhatsApp. **Send and Wait for the Answer** holds a workflow until the person writes back or picks one of your choices. In n8n, open **Settings**, then **Community nodes**, and install
[`n8n-nodes-wavepost`](https://www.npmjs.com/package/n8n-nodes-wavepost). [Step by step, with a workflow to copy](n8n.md).

## A copy in PostgreSQL or MySQL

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
server to look after. A [second server](several-machines.md) takes over from a copy of its own.

# Install WavePost

[Bahasa Indonesia](start/id.md) · [Español](start/es.md) · [Português](start/pt.md) · [简体中文](start/zh.md)

One program and one folder. There is no database to set up and no second container.

| Where | How |
| --- | --- |
| Linux and macOS | `curl -fsSL https://wavepost.dev/install.sh \| sh` |
| Windows, in PowerShell | `irm https://wavepost.dev/install.ps1 \| iex` |
| Docker on your own computer | [`compose.yaml`](#with-docker) |
| Docker on a server | [`compose.server.yaml`](#on-a-server), with HTTPS |
| Coolify, Easypanel, CapRover and others | [Five fields](#on-a-hosting-panel) |

Do your numbers live in another gateway? Install WavePost first, then [bring them along](move.md). Only looking around? [The demo](practice.md)
needs no phone.

## With Docker

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose exec wavepost wavepost setup    # shows the code for your phone, then a link that opens the dashboard
```

The link works once, within an hour. After that you sign in with the API key, which `docker compose exec wavepost cat /data/api-key` shows.

Everything WavePost knows is in the volume `wavepost`: the link with your phone, the chats and the settings. Removing the volume means scanning
again.

## On a server

A server that you rent has no browser, so the dashboard opens from yours, with HTTPS. WavePost gets the certificate from Let's Encrypt itself and
renews it. It needs port 443, which must be open at your provider too.

One line asks where you want to open it and does the rest:

```sh
curl -fsSL https://wavepost.dev/install.sh | sh                   # as a program
curl -fsSL https://wavepost.dev/install.sh | sh -s - --docker    # in Docker
```

By hand, with Docker, it goes like this:

```sh
curl -f -o compose.yaml https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.server.yaml
docker compose up -d
docker compose exec wavepost wavepost setup    # shows the code for your phone, then https://203.0.113.5/dashboard/#start=...
```

This takes the public address of the server. For a name, point it to the server and write it into a file `.env` beside `compose.yaml`:

```ini
WAVEPOST_HTTPS=wa.example.com
```

`docker compose up -d` again, and the dashboard is at `https://wa.example.com/dashboard/`. [More about HTTPS](#https-by-itself), also behind a
proxy that you have already.

**To keep it closed to the internet**, use the first `compose.yaml` and look through ssh. Run this on your own computer, leave it open, and the
link of the log works in your browser:

```sh
ssh -L 3000:127.0.0.1:3000 you@your-server
```

## Linux

```sh
curl -fsSL https://wavepost.dev/install.sh | sh
```

This fetches the newest release for your processor, checks our signature on it and starts `sudo wavepost setup`. It runs on any Linux with glibc
2.28 or later, so Debian 10, Ubuntu 20.04 and Rocky 8 are fine and Alpine is not.

It shows what it will do and asks before it changes anything. Then WavePost starts with the computer, the QR code stands in the terminal, and after the scan you get
the link to the dashboard.

| | With `sudo` | Without |
| --- | --- | --- |
| Program | `/usr/local/bin/wavepost` | `~/.local/bin/wavepost` |
| Data | `/var/lib/wavepost` | `~/.local/share/wavepost` |
| Runs as | a user of its own with few rights | you |
| Log | `journalctl -u wavepost` | `journalctl --user -u wavepost` |

- It finds another gateway in Docker or in a folder nearby, and offers to bring its numbers.
- On a server it asks where you want to open the dashboard: at the public address, at a name of yours, or only through ssh.
  [Both get HTTPS](#https-by-itself). In a home or office, `--listen 0.0.0.0:3000` opens it for the other computers.
- To update, press **Update now** in the dashboard or run the line again. The numbers, the messages and the address stay.
- To read the script first, open [wavepost.dev/install.sh](https://wavepost.dev/install.sh). Or take the program from the
  [release page](https://github.com/blackshrub/wavepost/releases/latest) yourself and run `sudo ./wavepost setup` in its folder.
- `sudo wavepost setup --remove` takes the service away and leaves your data.
- Words behind `sh -s -` go to setup, such as `--https wa.example.com`. `--yes` asks nothing, for scripts. You link the number in
  the dashboard then.
- Voice notes and video need `ffmpeg`.

It needs systemd. By hand, or as a start for your own service:

```ini
# /etc/systemd/system/wavepost.service
[Unit]
Description=WavePost
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/wavepost
Environment=WAVEPOST_DATA=/var/lib/wavepost
DynamicUser=yes
StateDirectory=wavepost
Restart=always

[Install]
WantedBy=multi-user.target
```

`systemctl enable --now wavepost`, then `journalctl -u wavepost` shows the link.

## Windows

```powershell
irm https://wavepost.dev/install.ps1 | iex
```

Paste this into PowerShell. Windows asks for an administrator, because WavePost starts with the computer. The script fetches the newest release
and checks our signature on it. It is for Windows 10, Windows Server 2016 and later on Intel and AMD. We try each release on Windows 11.

It copies the program to `C:\Program Files\WavePost`, makes a task with the name WavePost in Task Scheduler, and shows the QR code. The data
lies in `C:\ProgramData\WavePost\data`, which only administrators can open. Paste the line again to update. `wavepost setup --remove` takes the task away.

Windows looks every minute whether WavePost runs, and starts it when it does not. To stop it for longer, switch the task off:
`Disable-ScheduledTask WavePost; Stop-ScheduledTask WavePost`. `Enable-ScheduledTask WavePost` switches it on again.

- To try it without installing, take `wavepost-VERSION-windows-amd64.zip` from the
  [release page](https://github.com/blackshrub/wavepost/releases/latest), unpack it and run `.\wavepost.exe` there. It keeps everything in the
  folder `data` next to it, and Ctrl+C ends it. Windows may ask whether you trust a program from a browser.
  [Check the download](#check-a-download), then choose "More info" and "Run anyway".
- The dashboard says when there is a new version, but it cannot replace the program itself here.
- Then the data folder has the rights of the folder it lies in. Choose a place that other people on this computer cannot open: it
  holds the keys of your numbers.
- Voice notes and video need `ffmpeg.exe` in a folder that `PATH` names.

## macOS

```zsh
curl -fsSL https://wavepost.dev/install.sh | sh
```

This fetches the newest release, checks our signature on it and starts `wavepost setup`. It puts the program and its data into `~/wavepost`,
starts it whenever you log in and shows the QR code. One program is for Apple silicon and Intel, on macOS 13 and later. We tried it on macOS 27.2.

- To update, run the line again. `~/wavepost/wavepost setup --remove` takes it away and leaves your data.
- The program is signed, and Apple has checked it for malware. macOS asks Apple about it at the first start, so be online then.
- To try it without installing, take the zip from the [release page](https://github.com/blackshrub/wavepost/releases/latest), unpack it and run
  `./wavepost` there. It keeps everything in the folder `data` next to it, and Ctrl+C ends it.
- The log is `~/wavepost/wavepost.log`. WavePost runs while you are logged in, and a Mac that sleeps sends nothing.
- `launchctl bootout gui/$(id -u)/wavepost` stops it until you log in again.
- The dashboard says when there is a new version, but it cannot replace the program itself here.
- Voice notes, video and stickers need `ffmpeg`: `brew install ffmpeg-full`. The smaller `ffmpeg` of Homebrew cannot write WebP, so stickers
  fail with it. Homebrew keeps `ffmpeg-full` in a folder of its own, for Apple silicon and Intel and `setup` tells WavePost where that is.
  When you start WavePost in Terminal, run `export PATH="$(brew --prefix ffmpeg-full)/bin:$PATH"` before it.
- To build it from the code on macOS 27, set `CARGO_PROFILE_RELEASE_STRIP=none` and `CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP=none` before
  `cargo build --release`. macOS refuses the libraries of the build otherwise. [scripts/release-macos.sh](../scripts/release-macos.sh) does that
  and makes the file for both processors.

## On a hosting panel

Coolify, Easypanel, CapRover, Dokploy, Portainer, Railway and Render all ask for the same five things:

| They ask for | Give |
| --- | --- |
| Image | `ghcr.io/blackshrub/wavepost:latest` |
| Port | `3000`. WavePost also listens on the port in `PORT` when the panel sets it |
| Volume | `/data`. Without it every restart asks for a new scan |
| Health check | `GET /health` |
| Copies | One. A second copy on the same folder is refused, because WhatsApp allows one connection for each link. [Kubernetes, Swarm and several gateways](several-machines.md) |

A volume that belongs to another user stops the start, and the log names the folder and the user it needs (1000).

Services that let a program sleep, or that lose their disk at a restart, do not fit. Google Cloud Run and shared web hosting are two of them.

## HTTPS by itself

`WAVEPOST_HTTPS` holds the name that people open. WavePost gets a certificate for it from Let's Encrypt, keeps it in the folder `certificates` of
your data and renews it while it runs.

| `WAVEPOST_HTTPS` | What you open |
| --- | --- |
| `wa.example.com` | `https://wa.example.com`. The name has to point to this server. Several names go with commas between them |
| `203.0.113.5` | `https://203.0.113.5`. No name is needed. The certificate lives for six days, and WavePost renews it after three |
| `yes` | The public address of this server. WavePost asks 1.1.1.1 for it when the server does not know it |

It answers on port 443, and Let's Encrypt asks there too, so no port 80 is needed. Programs on the same computer go on using
`http://127.0.0.1:3000`. While there is no certificate, the log and the page "This server" say why, and WavePost goes on trying.

- `WAVEPOST_HTTPS_LISTEN` takes another address than `[::]:443`, for a router that sends port 443 somewhere else.
- `WAVEPOST_HTTPS_CA` names the directory of another authority that speaks ACME, such as one inside your company.

## HTTPS with your own certificate

Two settings name a certificate that you have, and its key:

```sh
WAVEPOST_LISTEN=0.0.0.0:443
WAVEPOST_TLS_CERT=/etc/letsencrypt/live/wa.example.com/fullchain.pem
WAVEPOST_TLS_KEY=/etc/letsencrypt/live/wa.example.com/privkey.pem
```

Both files are PEM, the form that certbot and acme.sh write. The user that runs WavePost has to be able to read them. A renewed certificate is in use
within a minute, without a restart. With Docker, put the folder of the certificate into the container with `-v` and give the port with
`-p 443:443`.

## Behind a proxy

The dashboard needs HTTPS to use the microphone, and your key should not travel without it. When another web server has port 443
already, WavePost speaks plain HTTP on port 3000 and that server stands in front. Three things matter: WebSocket has to pass, answers should not be held back, and files may be up to 512 MB.

**Caddy** gets the certificate by itself:

```caddy
wa.example.com {
    reverse_proxy 127.0.0.1:3000
}
```

**nginx**:

```nginx
map $http_upgrade $connection_upgrade {
    default upgrade;
    ''      '';
}

server {
    listen 443 ssl;
    server_name wa.example.com;
    ssl_certificate     /etc/letsencrypt/live/wa.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/wa.example.com/privkey.pem;
    client_max_body_size 520m;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection $connection_upgrade;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_read_timeout 1h;
    }
}
```

**Traefik**, as labels in `compose.yaml`:

```yaml
    labels:
      - traefik.enable=true
      - traefik.http.routers.wavepost.rule=Host(`wa.example.com`)
      - traefik.http.routers.wavepost.entrypoints=websecure
      - traefik.http.routers.wavepost.tls.certresolver=letsencrypt
      - traefik.http.services.wavepost.loadbalancer.server.port=3000
```

**Cloudflare Tunnel**: let the public name point to `http://localhost:3000`. Cloudflare refuses files above 100 MB on its free plan.

A proxy may ask for a password of its own in front. The dashboard still opens with its link or its key, and a program sends its key in
`X-Api-Key`, because the proxy uses the `Authorization` header for itself.

Does the name already serve something else, or [another gateway](several-machines.md#many-numbers-over-several-gateways)? Set `WAVEPOST_BASE_PATH=/whatsapp` and send only that path here, without cutting it off.

## Update

Press **Update now** on the page "This server", or call `POST /v1/server/update` with the key of the server.

1. WavePost fetches the release from GitHub and checks our signature on it. The key for that is inside your program, not on GitHub.
2. The new version opens a copy of your data. If it cannot, you read why and nothing has changed.
3. WavePost starts again as the new version. Your numbers are away for seconds, and messages that arrive in between are delivered.
4. If the new version does not start, the one before goes on, with the data of before. The dashboard says so.

It works on Linux, in Docker and as a service, and needs free disk space for two copies of your data. The new program lies in the folder
`program` of your data. When you pull a newer image later, that one runs.

By hand it goes like this:

```sh
docker compose exec wavepost wavepost backup /data    # asks for a password
docker compose pull && docker compose up -d
```

To go back, remove the folder `program` and put the older version behind `image:`, such as `ghcr.io/blackshrub/wigwag:1.2.0`.

You hear about a new version by itself: in the log, in the dashboard, from `wavepost doctor` and in `GET /v1/server`. WavePost asks GitHub for it once
a day and tells nothing about your server or your numbers. `WAVEPOST_UPDATE_CHECK=no` turns that off, and the button with it.

Your own programs go on working. Within 1.x no address, field or event goes away, and no request needs a field it did not need
before. A test compares every version with the release before it. New things come with 1.4, 1.5 and so on, repairs with 1.3.1. A 2.0 may
change something, and its notes then say what and how to follow.

Do you come from version 1.2 or before, which had another name? [This page](former-name.md) is for you.

## Back up and restore

```sh
wavepost backup                                   # asks for a password, then writes one file here
wavepost restore wavepost-2026-12-27.tar.gz.age   # on the new server, into an empty data folder
```

One file holds the numbers with their keys, the messages, the settings and the files. WavePost can keep running while you make it. After
`restore` nobody scans a QR code again. Stop the old WavePost for good first, because WhatsApp ends a link that two programs use at once.

If the new server stops while putting the verified files in place, start WavePost or repeat the restore command.
It finishes the interrupted move before opening the numbers. A second backup stays unopened.

Check the restore summary before sending again. The old server may have sent messages after the backup.
WavePost marks those uncertain messages as `RESTORED`, pauses blasts that were under way and skips missed schedule runs.
If a follow-up step was already due, it stops for that person. Future steps for other people keep their dates.
Pending bot requests stay in the chat for you to review. Restoring an old copy never asks the bot to answer them again.
An ordinary restart with the original data folder resumes pending work.

Nobody can open the file without the password, so keep that somewhere else. For a copy every night, put it in `WAVEPOST_BACKUP_PASSWORD` and
run the command from a timer. `wavepost restore FILE --look` opens a backup and only says what is in it. In Docker the same commands go behind
`docker compose exec wavepost`, and what you write to `/data` lies in the volume.

## What lies where

Everything is in the data folder, `/data` in the container:

| Name | What is in it |
| --- | --- |
| `wavepost.db` | Devices, chats, messages, contacts, webhooks, bots, settings and the queue. In a folder of version 1.2 or before it is `wigwag.db` <!-- former-name --> |
| `sessions.db` | The keys that link your numbers with WhatsApp. Whoever has this file can read and write as you |
| `media` | Files, each named after the SHA-256 hash of what is in it |
| `api-key` | The key of the owner. Write another one into it and restart to change it |
| `webhook-secret` | Signs webhooks that have no secret of their own |
| `wavepost.lock` | Empty. It keeps a second WavePost out of the same folder |
| `running` | Empty. It is there while WavePost runs, and one that is left tells the next start that the last run was cut off |

Files that end in `-wal` and `-shm` belong to the database next to them. Copy the folder with `wavepost backup`, or while WavePost is stopped: a
copy of one file from a running server can be broken.

Do not write into the databases yourself. The running program holds part of them in memory, so your change is lost or does harm. For your
own reports there is [a copy in PostgreSQL or MySQL](settings.md#a-copy-in-postgresql-or-mysql), and for changes the API.

In [a bucket](settings.md#files-in-a-bucket) an object has the same name as in `media`. To find the message it belongs to, look for the
name in `content.file.id`. The message also has the chat and the name the sender gave the file.

## Seal the secrets

`WAVEPOST_SEAL_KEY` seals the secrets in `wavepost.db`: the keys, headers and addresses of webhooks, the tokens of Chatwoot and Meta, the service
keys of bots, the login of a bucket, the passwords of proxies and what plugins hold. It takes 12 characters or more, and `openssl rand -hex 32` makes a good one.
`WAVEPOST_SEAL_KEY_FILE` reads it from a file.

- The first start with it seals what is there and writes the database anew once. That needs free space of twice its size, and time when it
  is large.
- Keep the key in a safe place. WavePost does not start with this folder without it, and it cannot be changed or taken away later.
- A backup and a second server hold the sealed rows, so they need the same key. The file of one number does not, because its own password
  seals it.
- Messages are not sealed. The keys of the numbers in `sessions.db` and the two secrets in files of their own are not sealed either.
- Backups of before still have the secrets readable.

## Reach WhatsApp through a proxy

Your server speaks to WhatsApp with its own address. To use another one, give a number a proxy:

```sh
curl -X POST localhost:3000/v1/devices/main/proxy/check -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"proxy": "socks5://name:password@proxy.example.com:1080"}'    # can WhatsApp be reached this way?
curl -X PUT localhost:3000/v1/devices/main/proxy -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"proxy": "socks5://name:password@proxy.example.com:1080"}'
```

`http://`, `https://` and `socks5://` work, with a name or an IPv4 or IPv6 address. `WAVEPOST_PROXY` is for every number without a proxy of its
own. It takes several with commas between them. Each number then goes out through one of them and keeps it: when you take a proxy out of the list,
only the numbers that used it move.

- **All of it goes through**: the connection, the files and the question which version of WhatsApp Web is current. When the proxy is down, the
  number waits for it. It never goes around it
- **Calls do not.** Their sound travels over UDP, which these proxies do not carry, so calls are refused while a number has a proxy
- **Webhooks and files from other sites** come and go from your server as before
- **One address for many numbers** is what a company network does too. WhatsApp sees that they belong together. One proxy for each number keeps
  them apart
- **A proxy that changes its address** or drops the line ends the connection each time. WavePost connects again by itself and what was on its way
  arrives once. The login belongs to the number and not to the address, but a number that moves between countries all day looks odd to WhatsApp,
  so choose "sticky" or "static" in the settings of your provider
- **An address that never changes** comes with most rented servers. In a cloud, book a fixed address for the server or for its NAT gateway, and
  you need no proxy for that

## Check a download

Every release has its checksums in `SHA256SUMS`, signed with a key that is not on GitHub. The public half is
[docs/release-signers](release-signers). In the folder with the files of a release:

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/docs/release-signers
ssh-keygen -Y verify -f release-signers -I wavepost -n file -s SHA256SUMS.sig < SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

`wavepost-VERSION-parts.json` lists every part of others inside, with its version, in the CycloneDX format that scanners read. No release goes out
while one of them has a known hole with a repair.

## When it does not start

`wavepost doctor` looks at the folder, the port, the clock, the disk and the way to WhatsApp, and says what to do for each. In Docker:
`docker compose run --rm wavepost doctor`.

`wavepost bench` measures how fast WavePost is on this computer, how much memory it takes, and whether it loses a message when it is killed.
[It measures other gateways too](comparison.md#check-it-yourself).

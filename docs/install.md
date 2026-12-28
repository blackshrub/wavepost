# Install WavePost

[Bahasa Indonesia](start/id.md) · [Español](start/es.md) · [Português](start/pt.md) · [简体中文](start/zh.md)

One program and one folder. There is no database to set up and no second container.

## With Docker

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose logs wavepost    # shows a link that opens the dashboard
```

Open the link, press **Link a number** and scan the code with the phone. The link works once, within an hour. After that you sign in with the
API key, which `docker compose exec wavepost cat /data/api-key` shows.

Everything WavePost knows is in the volume `wavepost`: the link with your phone, the chats and the settings. Removing the volume means scanning
again.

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

### From Wigwag to WavePost<!-- former-name -->

Up to version 1.2 the program was called Wigwag. WavePost goes on with the same data folder, and nobody scans a code again. <!-- former-name -->
Version 1.2 has no button for updates, so this one goes by hand. In your `compose.yaml` only the image changes:

```diff
-    image: ghcr.io/blackshrub/wigwag:1.2.0
+    image: ghcr.io/blackshrub/wavepost:latest
```

Then run `docker compose pull && docker compose up -d`.

**Keep the old names of the volume and the folder.** The new `compose.yaml` on GitHub calls the volume `wavepost`. A copy of it would start with an
empty folder, without your numbers. The old volume is still there then: put its name back and start again.

- With `docker run`, keep `-v wigwag:/data` and exchange the image. <!-- former-name -->
- In Kubernetes, keep the name of the StatefulSet, its volume and the path in `WIGWAG_DATA`, and exchange the image. The names and the folder <!-- former-name -->
  `/data/wavepost` in [our example](several-machines.md#kubernetes) are for a new gateway.
- Without Docker, put the new program in the place of the old one, or change its path in the service. Leave the data folder and `StateDirectory`
  as they are.

This goes on by itself:

- **Settings.** `WIGWAG_X` counts when `WAVEPOST_X` is not set, and the log names the old ones in use. Version 1.2 knows only the old names, <!-- former-name -->
  so rename them when you are sure that you will not go back.
- **Data.** The database keeps the name `wigwag.db`, and version 1.2.0 can still open the folder. A backup of 1.2 can be restored into a new folder. <!-- former-name -->
- **The image.** `ghcr.io/blackshrub/wigwag` gets every version of 1.x too, with the same tags. Inside, the program has both names, so <!-- former-name -->
  `docker exec -it NAME wigwag backup /data` still works. <!-- former-name -->
- **Your programs.** Keys that begin with `wigwag_` stay good. Answers carry `X-Wigwag-Version` beside `X-WavePost-Version`, and a WebSocket <!-- former-name -->
  takes the word `wigwag` as well as `wavepost`. <!-- former-name -->
- **The copy in PostgreSQL.** One in the schema `wigwag` goes on there. A new one goes to `wavepost`. <!-- former-name -->
- **Webhooks to a queue.** One that names no exchange, topic, subject or channel keeps `wigwag`. A new one gets `wavepost`. <!-- former-name -->

This is for you to do:

- **Dashboard.** Sign in once more.
- **Metrics.** Their names begin with `wavepost_` instead of `wigwag_`. Change them in the dashboards of Grafana and in your alerts. <!-- former-name -->
- **n8n.** Install `n8n-nodes-wavepost` and make a credential for it with the same address and key. Turn the workflow off and download it. In the
  file, replace `n8n-nodes-wigwag.wigwag` with `n8n-nodes-wavepost.wavepost`, which also changes the trigger. Import it as a new workflow, choose the <!-- former-name -->
  new credential in each of these nodes and turn the workflow on. The old package goes on working, so there is no hurry.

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

## HTTPS without a proxy

Two settings name a certificate and its key, and WavePost speaks HTTPS by itself:

```sh
WAVEPOST_LISTEN=0.0.0.0:443
WAVEPOST_TLS_CERT=/etc/letsencrypt/live/wa.example.com/fullchain.pem
WAVEPOST_TLS_KEY=/etc/letsencrypt/live/wa.example.com/privkey.pem
```

Both files are PEM, the form that certbot and acme.sh write. The user that runs WavePost has to be able to read them. A renewed certificate is in use
within a minute, without a restart. With Docker, put the folder of the certificate into the container with `-v` and give the port with
`-p 443:443`.

## Behind a proxy

The dashboard needs HTTPS to use the microphone, and your key should not travel without it. Without the two settings above WavePost speaks plain
HTTP on port 3000, and a proxy with a certificate stands in front. Three things matter: WebSocket has to pass, answers should not be held back, and files may be up to 512 MB.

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

## Reach WhatsApp through a proxy

Your server speaks to WhatsApp with its own address. To use another one, give a number a proxy:

```sh
curl -X POST localhost:3000/v1/devices/shop/proxy/check -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"proxy": "socks5://name:password@proxy.example.com:1080"}'    # can WhatsApp be reached this way?
curl -X PUT localhost:3000/v1/devices/shop/proxy -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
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

## Back up and restore

```sh
wavepost backup                                   # asks for a password, then writes one file here
wavepost restore wavepost-2026-12-27.tar.gz.age   # on the new server, into an empty data folder
```

One file holds the numbers with their keys, the messages, the settings and the files. WavePost can keep running while you make it. After
`restore` nobody scans a QR code again. Stop the old WavePost for good first, because WhatsApp ends a link that two programs use at once.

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

## Without Docker

Take the program for your processor from the [release page](https://github.com/blackshrub/wavepost/releases/latest). It runs on any Linux with
glibc 2.28 or later, so Debian 10, Ubuntu 20.04 and Rocky 8 are fine and Alpine is not. In the folder with the program:

```sh
sudo ./wavepost setup
```

It shows what it will do and asks once. Then WavePost starts with the computer, the QR code stands in the terminal, and after the scan you get
the link to the dashboard.

| | With `sudo` | Without |
| --- | --- | --- |
| Program | `/usr/local/bin/wavepost` | `~/.local/bin/wavepost` |
| Data | `/var/lib/wavepost` | `~/.local/share/wavepost` |
| Runs as | a user of its own with few rights | you |
| Log | `journalctl -u wavepost` | `journalctl --user -u wavepost` |

- It finds another gateway in Docker or in a folder nearby, and offers to bring its numbers.
- Only this computer reaches the dashboard at first. `--listen 0.0.0.0:3000` opens it for others. Put HTTPS in front of it on the internet.
- To update, download the new program and run `sudo ./wavepost setup` again. The numbers, the messages and the address stay.
- `sudo wavepost setup --remove` takes the service away and leaves your data.
- `--yes` asks nothing, for scripts. You link the number in the dashboard then.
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

Take `wavepost-VERSION-windows-amd64.zip` from the [release page](https://github.com/blackshrub/wavepost/releases/latest) and unpack it. It is for
Windows 10, Windows Server 2016 and later on Intel and AMD. We try each release on Windows 11. In PowerShell, in that folder:

```powershell
.\wavepost.exe
```

It prints the link to the dashboard and keeps everything in the folder `data` next to it. Ctrl+C ends it.

To start it with the computer, open PowerShell with "Run as administrator" and run this in the same folder:

```powershell
.\wavepost.exe setup
```

It copies the program to `C:\Program Files\WavePost`, makes a task with the name WavePost in Task Scheduler, and shows the QR code. The data
lies in `C:\ProgramData\WavePost\data`, which only administrators can open. Run it again with a newer program to update, and with `--remove` to
take the task away.

Windows looks every minute whether WavePost runs, and starts it when it does not. To stop it for longer, switch the task off:
`Disable-ScheduledTask WavePost; Stop-ScheduledTask WavePost`. `Enable-ScheduledTask WavePost` switches it on again.

- Windows may ask whether you trust the program, because it carries no signature that Windows knows. [Check the download](#check-a-download)
  first, then choose "More info" and "Run anyway".
- The dashboard says when there is a new version, but it cannot replace the program itself here.
- Without `setup` the data folder has the rights of the folder it lies in. Choose a place that other people on this computer cannot open: it
  holds the keys of your numbers.
- Voice notes and video need `ffmpeg.exe` in a folder that `PATH` names.

## macOS

Take `wavepost-VERSION-macos-universal.zip` from the [release page](https://github.com/blackshrub/wavepost/releases/latest) and unpack it. It holds
one program for Apple silicon and Intel, made for macOS 13 and later. We tried it on macOS 27.2. In Terminal:

```zsh
mkdir -m 700 ~/wavepost
mv ~/Downloads/wavepost-*-macos-universal/wavepost ~/wavepost/
cd ~/wavepost && ./wavepost
```

It prints the link to the dashboard and keeps everything in `~/wavepost/data`. Ctrl+C ends it. Other people on this Mac cannot open the folder,
which holds the keys of your numbers.

The program is signed, and Apple has checked it for malware. macOS asks Apple about it at the first start, so be online then. If macOS refuses
it all the same, [check the download](#check-a-download) before you allow it, with `shasum -a 256` in place of `sha256sum`.

To start it whenever you log in, end it and run this once:

```zsh
~/wavepost/wavepost setup
```

It shows the QR code when no number is linked yet. The same command from a newer download updates it, and `--remove` takes it away.

- The log is `~/wavepost/wavepost.log`. WavePost runs while you are logged in, and a Mac that sleeps sends nothing.
- `launchctl bootout gui/$(id -u)/wavepost` stops it until you log in again.
- The dashboard says when there is a new version, but it cannot replace the program itself here.
- Voice notes, video and stickers need `ffmpeg`: `brew install ffmpeg-full`. The smaller `ffmpeg` of Homebrew cannot write WebP, so stickers
  fail with it. Homebrew keeps `ffmpeg-full` in a folder of its own, for Apple silicon and Intel and `setup` tells WavePost where that is.
  When you start WavePost in Terminal, run `export PATH="$(brew --prefix ffmpeg-full)/bin:$PATH"` before it.
- To build it from the code on macOS 27, set `CARGO_PROFILE_RELEASE_STRIP=none` and `CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP=none` before
  `cargo build --release`. macOS refuses the libraries of the build otherwise. [scripts/release-macos.sh](../scripts/release-macos.sh) does that
  and makes the file for both processors.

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

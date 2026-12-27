# Install Wigwag

One program and one folder. There is no database to set up and no second container.

## With Docker

```sh
curl -O https://raw.githubusercontent.com/blackshrub/wigwag/main/compose.yaml
docker compose up -d
docker compose logs wigwag    # shows a link that opens the dashboard
```

Open the link, press **Link a number** and scan the code with the phone. The link works once, within an hour. After that you sign in with the
API key, which `docker compose exec wigwag cat /data/api-key` shows.

Everything Wigwag knows is in the volume `wigwag`: the link with your phone, the chats and the settings. Removing the volume means scanning
again.

## Update

```sh
docker compose exec wigwag wigwag backup /data/before.wigwag    # asks for a password
docker compose pull && docker compose up -d
```

The numbers stay linked. Messages that arrive in between are delivered when it is back. To go back, put the older version behind `image:`,
such as `ghcr.io/blackshrub/wigwag:1.1.0`.

You hear about a new version by itself: in the log, in the dashboard, from `wigwag doctor` and in `GET /v1/server`. Wigwag asks GitHub for it once
a day and tells nothing about your server or your numbers. `WIGWAG_UPDATE_CHECK=no` turns that off.

Your own programs go on working. Within 1.x no address, field or event goes away, and no request needs a field it did not need
before. A test compares every version with the release before it. New things come with 1.3, 1.4 and so on, repairs with 1.2.1. A 2.0 may
change something, and its notes then say what and how to follow.

## On a hosting panel

Coolify, Easypanel, CapRover, Dokploy, Portainer, Railway and Render all ask for the same five things:

| They ask for | Give |
| --- | --- |
| Image | `ghcr.io/blackshrub/wigwag:latest` |
| Port | `3000`. Wigwag also listens on the port in `PORT` when the panel sets it |
| Volume | `/data`. Without it every restart asks for a new scan |
| Health check | `GET /health` |
| Copies | One. A second copy on the same folder is refused, because WhatsApp allows one connection for each link |

A volume that belongs to another user stops the start, and the log names the folder and the user it needs (1000).

Services that let a program sleep, or that lose their disk at a restart, do not fit. Google Cloud Run and shared web hosting are two of them.

## Behind a proxy

The dashboard needs HTTPS to use the microphone, and your key should not travel without it. Wigwag speaks plain HTTP on port 3000, so a proxy
with a certificate stands in front. Three things matter: WebSocket has to pass, answers should not be held back, and files may be 100 MB.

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
    client_max_body_size 110m;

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
      - traefik.http.routers.wigwag.rule=Host(`wa.example.com`)
      - traefik.http.routers.wigwag.entrypoints=websecure
      - traefik.http.routers.wigwag.tls.certresolver=letsencrypt
      - traefik.http.services.wigwag.loadbalancer.server.port=3000
```

**Cloudflare Tunnel**: let the public name point to `http://localhost:3000`. Cloudflare refuses files above 100 MB on its free plan.

A proxy may ask for a password of its own in front. The dashboard still opens with its link or its key, and a program sends its key in
`X-Api-Key`, because the proxy uses the `Authorization` header for itself.

Does the name already serve something else? Set `WIGWAG_BASE_PATH=/whatsapp` and send only that path here, without cutting it off.

## Without Docker

Take the program for your processor from the [release page](https://github.com/blackshrub/wigwag/releases/latest). It runs on any Linux with
glibc 2.28 or later, so Debian 10, Ubuntu 20.04 and Rocky 8 are fine and Alpine is not. Voice notes and video need `ffmpeg`.

```ini
# /etc/systemd/system/wigwag.service
[Unit]
Description=Wigwag
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/wigwag
Environment=WIGWAG_DATA=/var/lib/wigwag
DynamicUser=yes
StateDirectory=wigwag
Restart=always

[Install]
WantedBy=multi-user.target
```

`systemctl enable --now wigwag`, then `journalctl -u wigwag` shows the link.

## Check a download

Every release has its checksums in `SHA256SUMS`, signed with a key that is not on GitHub. The public half is
[docs/release-signers](release-signers). In the folder with the files of a release:

```sh
curl -O https://raw.githubusercontent.com/blackshrub/wigwag/main/docs/release-signers
ssh-keygen -Y verify -f release-signers -I wigwag -n file -s SHA256SUMS.sig < SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

`wigwag-1.2.0-parts.json` lists every part of others inside, with its version, in the CycloneDX format that scanners read. No release goes out
while one of them has a known hole with a repair.

## When it does not start

`wigwag doctor` looks at the folder, the port, the clock, the disk and the way to WhatsApp, and says what to do for each. In Docker:
`docker compose run --rm wigwag doctor`.

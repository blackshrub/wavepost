# Practice people

`--demo` starts the complete gateway with a pretend WhatsApp behind it.

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data ghcr.io/blackshrub/wavepost --demo
docker logs wavepost            # shows a link that opens the dashboard
```

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/first-message-dark.webp">
  <img src="images/first-message.webp" width="100%" alt="A short film: the start command, the link from the log, the dashboard, a practice number that links itself, and a first message that is delivered and read">
</picture>
</p>

<details>
<summary>Without Docker</summary>

The [release page](https://github.com/blackshrub/wavepost/releases/latest) has the program for Linux on Intel, AMD and ARM, also for 32-bit ARM such as an older Raspberry Pi, for
[Windows](install.md#windows) and for [macOS](install.md#macos). Unpack it and start `./wavepost --demo`. Voice notes and video need `ffmpeg`.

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

Ready for a real number? [Install WavePost](install.md) has the compose file, hosting panels, nginx, Caddy, Traefik, updates and a service
for Linux without Docker. [Kubernetes, Swarm and several gateways](several-machines.md) have a page of their own.

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/dashboard-dark.webp">
  <img src="images/dashboard.webp" width="100%" alt="The inbox of WavePost. A chat is open, and next to it stands each step one message took">
</picture>
</p>

The dashboard speaks English, Spanish, Indonesian, Brazilian Portuguese and Simplified Chinese, and carries your own name and logo when you
set them. [Languages, words and logo](dashboard.md).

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
refused message looks. For 15 seconds your practice number may start no other new chat then. The full description of the API is on your own server at `/v1/openapi.json`.

[First steps](first-steps.md) goes on from here: a picture, a PDF, a receiver for your messages, a second number. In
[TypeScript](../clients/typescript/README.md), [Python](../clients/python/README.md), [Go](../clients/go/README.md) and [PHP](../clients/php/README.md) every
operation is a method with typed answers.

**With a real number**, leave out `--demo`, press "Link a number" in the dashboard and scan the code with WhatsApp under Linked devices. A
code to type and passkeys are there as well. For a program it is `GET /v1/devices/shop/qr`.

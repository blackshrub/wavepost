# What your server connects to

WavePost has no telemetry. It counts nothing for us, sends no report when it fails, and there is no server of ours that it needs. This is
the whole list of what it reaches, so that you can write the rules of a firewall. All of it is HTTPS on port 443 unless something else stands here.

## By itself

| Host | When | Turn it off |
| --- | --- | --- |
| `web.whatsapp.com` | The connection of every number, on port 443 or 5222, and the question which version of WhatsApp Web is current | No |
| `connect.facebook.net` | The same question, when the first host does not answer | No |
| `mmg.whatsapp.net`, `mmg-fallback.whatsapp.net` and other names under `whatsapp.net` | Files, in and out. WhatsApp names the host for your place | No |
| `pps.whatsapp.net` | Profile pictures | No |
| `static.whatsapp.net` | Packs of stickers, when you ask for one | Do not ask |
| `graph.whatsapp.com`, `graph.facebook.com` | The catalog of a business, when you ask for it, and every question of a [number on the official API](official-api.md) | Do not ask, and connect no such number |
| `acme-v02.api.letsencrypt.org` | The certificate for HTTPS of its own, when you turned that on, and again each time it is renewed | Leave that off |
| `1.1.1.1` | Which address this server has on the internet, only with `WAVEPOST_HTTPS=yes` | Write the address or a name there |
| `github.com` | Once a day, whether a newer version is out. The question says nothing about your server | `WAVEPOST_UPDATE_CHECK=no` |

A call sends its sound over UDP to an address WhatsApp names for that call. With a [proxy](install.md#reach-whatsapp-through-a-proxy), everything
for WhatsApp goes through it, and calls are refused.

## When you connect something

| What | Where to |
| --- | --- |
| Webhooks, queues, Chatwoot, a bucket, PostgreSQL | The address you gave. `WAVEPOST_CALL_INSIDE=no` refuses webhooks, queues, Chatwoot, bots and the relay an address inside your own network |
| A bot | The address you gave. `api.openai.com`, `dialogflow.googleapis.com` with `oauth2.googleapis.com`, `general-runtime.voiceflow.com` and `directline.botframework.com` are asked when you choose that service |
| Speech | The address in `WAVEPOST_SPEECH_URL`, or `api.openai.com` when you gave only a key. Texts to speak and voice notes to write down, only when you ask for it |
| Voice to text [without a server](settings.md#voice-to-text-without-a-server) | `huggingface.co`, once, to fetch the model. It sends the file from an address of its own. Your voice notes stay on your server |
| The test of a proxy | `www.cloudflare.com`, through that proxy. The answer names the address the world sees |
| A file you send by its address | That address. Addresses inside your own network are refused, see `WAVEPOST_MEDIA_HOSTS` |
| A link you send with a preview | The page behind the link |

A test reads the source of every release and fails when it names a host that is not on this page.

## What comes in

One port, 3000, for the API, the dashboard, webhooks of Chatwoot and the page where a customer links a number. With HTTPS of its own, people come in on port
443, and 3000 stays for programs on the same computer.

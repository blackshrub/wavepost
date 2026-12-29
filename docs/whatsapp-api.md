# A WhatsApp API without Meta approval

There are two ways to send WhatsApp messages from a program. Meta's own Cloud API needs a business account and approved templates. The other way
links a phone you already have, the same as WhatsApp Web, and works a minute later. WavePost does both, with the same requests.

| | A linked phone | Meta's Cloud API |
| --- | --- | --- |
| To begin | Scan a QR code with the phone | An app and a business account at Meta |
| Your number | The one you have. WhatsApp stays on the phone | One that is registered with Meta |
| First message to somebody | Any text | A template that Meta approved |
| After 24 hours of silence | Any text | A template again |
| Price | Nothing per message | Meta charges for templates |
| Groups and channels | Yes | Not in WavePost |
| Allowed by WhatsApp | No, it is unofficial | Yes |
| Risk of a ban | Yes, more for a number that writes to strangers | Small, within Meta's rules |

**A linked phone fits** order updates to your customers, a team that answers together, alerts to yourself, groups, bots for people who write to
you, and everything you want to try today. **The Cloud API fits** advertising to many people, and a business that would stop when its number is banned.

## Start without an account

```sh
docker run -p 127.0.0.1:3000:3000 ghcr.io/blackshrub/wavepost --demo
```

This one has practice people in place of WhatsApp, so you can build your whole program before you link a number. [Install it for real](install.md),
link a phone, and [send the first message](send.md) with curl, Python, Node.js or PHP.

No sign-up and no licence key: WavePost is free, open source under the [LGPL v3](../LICENSE), and runs on your own server. It
[reports nothing to us](network.md).

## Keep the number safe

No gateway can promise that a linked number is never banned. What lowers the risk is known: people who wrote to you first, a slow start, and a
way to say stop. WavePost holds back new chats from the first day by itself. [What it does and what you do](keep-your-number.md).

## Change your mind later

Your program talks to WavePost and not to WhatsApp. When a number outgrows the linked phone, [give the device a Cloud API account](official-api.md).
The requests, the events and the webhooks stay as they are.

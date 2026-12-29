# What the words mean

## States of a message

| `state` | What happened | Called elsewhere |
| --- | --- | --- |
| `queued` | It is on your disk and waits: for its time, for the connection, for the pace of new chats, or for a person to approve it | `PENDING` |
| `sending` | It is on its way to WhatsApp | |
| `accepted` | WhatsApp's server has it. The phone may be off | `SERVER_ACK`, `SENT`, one tick |
| `delivered` | It is on the phone | `DELIVERY_ACK`, two ticks |
| `read` | The person opened the chat. Somebody who turned read receipts off stays at `delivered` | `READ`, blue ticks |
| `failed` | It did not go out. `error_code` and `error` say why | `ERROR` |

A state only moves forward. `GET .../messages/{id}/story` shows each step with its time, and what to do next.

## Error 463

WhatsApp does not let this number start new chats for now. It answers people who write as before, and groups go on.

1. Do not link again. It does not lift the limit.
2. Answer whoever writes. Those chats stay open.
3. Wait until the time in `restricted_until`, which `GET /v1/devices/{device}` shows when WhatsApp names one. WavePost holds new chats back until then
   and tries one after that.
4. Send what cannot wait, such as a login code, as an [important message](keep-your-number.md#important-messages-go-another-way). It goes another way.
5. Read [Keep your number](keep-your-number.md) before you write to strangers again.

## Addresses

Give a phone number with its country code wherever a request wants a person. The rest is what WhatsApp uses inside:

| Address | What it is |
| --- | --- |
| `447700900001@s.whatsapp.net` | A person |
| `447700900001@c.us` | The same person in the old spelling. WavePost takes it |
| `120363041234567890@g.us` | A group |
| `123456789012345@lid` | A person whose number WhatsApp hides, mostly in groups. The digits are no phone number |
| `120363041234567890@newsletter` | A channel |
| `status@broadcast` | Status updates |

One person can have a number and a hidden id. WavePost keeps both together as soon as it learns that they belong to each other, so a chat does not
split in two.

## Files

| Send it as | What you may give | What people get |
| --- | --- | --- |
| Image | JPEG, PNG, WebP or GIF, up to 100 megapixels | JPEG with a small preview |
| Video, video note, GIF | MP4, MOV, 3GP, WebM or GIF | MP4 with H.264. A note is cut to a square |
| Voice note, audio | OGG, MP3, M4A, WAV, FLAC, AAC or AMR | A voice note as OGG with Opus, with its length and waveform |
| Sticker | A picture or a short video | WebP |
| Document | Anything | The same file, under its own name |

A form takes files up to 512 MB. A JSON request may be 64 MB as a whole, which is a file of about 48 MB in base64. WhatsApp refuses some large files
itself, and the message then fails with `FILE_TOO_LARGE`.

## Device, chat, key

A **device** is one linked number, with a name you choose, such as `main`. A **chat** is one person, group or channel on that device. A **key** opens the API. It
can be limited to one device, to reading, to some people or to some hours.

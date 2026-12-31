# Keep your number

Every program that links as a device can get a number restricted or banned, this one too. WhatsApp publishes no limits, so nobody outside can
tell you how large the risk is. People who did not expect you can report you with two taps, and that is the part you have in your hand.

## Before you send

1. **Let people write first.** Put a link, `https://wa.me/447700900001`, on your page or a QR code on the counter. An answer is never a new chat.
2. **Try with another number.** Build your program with `--demo`, then with a number you can lose. The number of your business comes last.
3. **Start slowly.** WavePost does that by itself, 6 new chats in a minute and this many in a day:

| Linked since | New chats in a day |
| --- | --- |
| today | 20 |
| 1 day | 40 |
| 3 days | 80 |
| 1 week | 160 |
| 2 weeks | 400 |
| 1 month | no limit |

Messages above that wait in the outbox and go out later. `new_chats_per_minute` and `new_chats_per_day` in the settings of a number change it, and so
do `WAVEPOST_NEW_CHATS_PER_MINUTE` and `WAVEPOST_NEW_CHATS_PER_DAY` for all of them. Chats you already have are not counted.

4. **Send at hours people are awake.** With sending hours in the settings of a number, a message to somebody who did not write in the last day waits until the morning.
5. **Let people leave.** Somebody who writes `stop` gets no more blasts, and `start` brings them back. Say so in your first message.
6. **Do not send everybody the same words.** A name and a reason, "your order 1042", is what a person can place.

## When it happens

- **Restricted.** The device shows `restricted_reason`, and new chats wait. What to do stands under [Error 463](words.md#error-463).
- **What cannot wait.** Login codes and order updates go on through another way while the number is restricted or logged out. See below.
- **Logged out.** Somebody removed the device on the phone, or WhatsApp did. The event `device.logged_out` tells you. Link it again once. When it
  happens a second time, stop and wait a day.
- **Banned.** The phone shows it too. Ask for a review in the app. No gateway can lift it.

## Important messages go another way

Mark a message as important, and it does not stop with the number:

```sh
curl -X POST http://localhost:3000/v1/devices/main/messages/text -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"to": "447700900123", "text": "Your code is 1234", "important": true}'
```

As long as the number works, nothing is different. When WhatsApp does not let it start new chats, or its phone is logged out, the message goes through a second
device that you named before. It keeps its id and its place in the chat, receipts and webhooks come as always, and `via` says who carried it. All
other messages are refused or wait, as before.

Name the second device once, in the settings of the number:

```sh
curl -X PATCH http://localhost:3000/v1/devices/main/settings -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"important_via": "official", "important_template": {"name": "notice", "language": "en"}}'
```

| The second device | Good to know |
| --- | --- |
| A number on the [official API](official-api.md) | Meta charges for templates. Somebody who did not write to that number in the last 24 hours gets only a template. Make one at Meta with a single blank, and WavePost puts the whole text in it. [Login codes](login-codes.md#from-a-number-on-the-official-api) that WavePost makes need a template for codes |
| [A program of yours](relay.md), for SMS for example | It gets the message like any other, with the `device` that carries it |

- It works for people, not for groups.
- An answer arrives at the number that the person sees, so at the second device.
- Without a template, the message fails with `NEEDS_TEMPLATE`.
- A second linked number is refused here. Writing on from another number is what makes WhatsApp restrict that one too.

## When to use the official Cloud API

When you write to people who never wrote to you, when a ban would stop your business, or when you need WhatsApp's own templates and its promise. It costs per
message and asks for a verified business. A linked phone is for conversations, for groups and channels, and for the number you already have. [WavePost runs both](official-api.md).

**Bots with AI there.** Since January 2026 the [terms for the Cloud API](https://www.whatsapp.com/legal/business-solution-terms) allow AI that serves the
customers of your business, such as answers about orders and appointments. They forbid an assistant people can ask anything when that assistant is
the product itself. Meta alone decides on which side a bot stands, so read the terms before you build one.

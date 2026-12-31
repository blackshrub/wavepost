# Webhooks

```sh
curl -X POST localhost:3000/v1/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message.*", "device.logged_out"]}'
```

```json
{
  "event": "message.ack",
  "device_id": "main",
  "timestamp": "2026-12-25T17:02:58Z",
  "payload": {
    "ids": ["3EB0A5D14E9E1BF4493DBF"],
    "chat_id": "447700900001@s.whatsapp.net",
    "receipt_type": "read"
  }
}
```

[All 67 events](events.md) stand on one page with every field.

`X-Hub-Signature-256` signs the body the way GitHub does. `X-Webhook-Signature-256` signs the time and the body, so your receiver can refuse an
old one that is sent again. `X-Webhook-Request-Id` stays the same when a
delivery is repeated. A failed delivery is tried again after 5 seconds, then with longer waits of up to 8 hours.

If your HTTP receiver misses the send result for one message, WavePost holds its receipts until that result succeeds or
runs out of retries. Results for other messages can still arrive. Match each receipt to the message by its ID.
Queues and Chatwoot keep deliveries in order for each number and address.

Each webhook takes what it needs:

| Setting | What it does |
| --- | --- |
| `events` | Only these events. `message.*` means everything that starts with `message.`. Without a list you get all but `message.sent`, so a bot that answers everything never answers itself |
| `device` | One number. Leave it out for all of them |
| `chats` | Only these chats |
| `skip_direct`, `skip_groups`, `skip_channels`, `skip_statuses` | Leaves out chats with one person, groups, channels, or statuses |
| `kinds` | Only these kinds of message, such as `["text", "image"]` |
| `skip_own` | Leaves out what the number writes itself |
| `embed_files_mb` | Puts the file of a message into the event as base64, up to this size, so the receiver needs no second request |
| `embed_raw` | Puts the message as WhatsApp sent it into the event, in `payload.raw`, the same JSON that `messages.raw` gives |
| `collect_seconds` | Waits this long after a message for more of the same chat and gives them in one event, in `payload.messages`. For people who write one thought in five messages |
| `headers` | Extra headers, for a receiver that wants a login |
| `form` | `evolution_api` sends every event the way [Evolution API](evolution-api.md) does, with its names in `events`. `waha` does the same for [WAHA](waha.md), `openwa` for [OpenWA](openwa.md), and `wuzapi` or `wuzapi_json` for [WuzAPI](wuzapi.md). For a receiver that was written for one of them |
| `event_in_address` | Puts the name of the event behind the address, such as `/hook/messages-upsert`. Only in that form |
| `retries` | How many times an event is sent again when the receiver does not take it, from 0 to 100. Ten times when you leave it out |
| `retry_wait_seconds`, `retry_same_wait` | Seconds before the second try, from 1 to 28800. Each later wait is twice as long, up to eight hours, or always the same |
| `pause_after_failures` | Pause by itself after this many events in a row that failed. New ones wait for up to a week, one is tried again at least every five minutes, and all go on in their order once it is taken |
| `once`, `until` | Takes one event and goes away, or ends at a time. For a program that asks something and waits for the answer |

`message.sent` tells you about every message a program or a Chatwoot agent sent, and `message` about the ones written on the phone. `source` says
which: `api`, `chatwoot` or `phone`. The first message of a chat has `new_chat: true`.

Somebody with a WhatsApp username and no visible number comes with `from_username` and `sender_display_name`, from the first message on.

`message.pinned` tells you that somebody pinned or unpinned a message, with `pinned_message_id` and `pinned`. Call events have `state` and
`video`, and a call that was taken on the phone counts as answered.

## Into a queue

Write the address of a queue server where the address of a webhook stands, also in `WAVEPOST_WEBHOOK`. The events wait on the same disk, in the same
order, with the same log and the same button to send them again. One counts as delivered when the server has confirmed that it holds it.

| Server | Address | Where an event goes |
| --- | --- | --- |
| RabbitMQ | `amqp://user:password@host/vhost?queue=orders` | Into the exchange `wavepost` with the key `{device}.{event}`, and from there into your queue. WavePost makes both when they are missing. `exchange=` and `key=` choose others |
| NATS | `nats://user:password@host/wavepost` | To the subject `wavepost.{device}.{event}`. JetStream keeps it, in a stream that WavePost makes when none takes the subject |
| Kafka, Redpanda | `kafka://user:password@host/topic` | Into the topic, with the chat as its key, so one chat stays in order. Login with SCRAM or PLAIN, chosen by itself |
| Amazon SQS | `sqs://KEYID:SECRET@sqs.eu-west-1.amazonaws.com/ACCOUNT/orders` | Into the queue. One that ends with `.fifo` keeps the order of each number |
| Pusher, Soketi | `pusher://KEY:SECRET@api-eu.pusher.com/APP?channel=wavepost` | To the channel, under the name of the event |

`amqps://`, `nats+tls://` and `kafka+tls://` are the encrypted ways, `sqs+http://` and `pusher+http://` the plain ones for a server of your own. A
wrong password, a missing virtual host or an exchange that no queue listens to comes back in words from `POST /v1/webhooks/{id}/test`. Every
event carries its own id, the same after a repeat, so your program can tell a second one. `scripts/try-queues.sh` starts the real servers in
Docker and sends 200 events through each: 0.7 seconds with NATS, 1.3 with RabbitMQ, 2.3 with Kafka and 3.3 with SQS, one after the other.

## Into a Google Sheet

Every message becomes a row in a sheet of yours. In the dashboard open **Webhooks**, **Google Sheet**, or
[set it up by hand](google-sheets.md).

## Incoming webhooks

Your shop, form or monitor calls an address, and WavePost sends a WhatsApp message with what stood in the call.

```sh
curl -X POST localhost:3000/v1/devices/main/incoming -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "{{customer.phone}}", "content": {"type": "text", "text": "Thank you for order {{id}}."}, "once_by": "{{id}}"}'
```

The answer has the `path` of the address, only this once. `POST .../incoming/{id}/address` gives a new one, and the old one stops. The
address takes JSON or a form. `only_when` sends for some calls only.
For Shopify or WooCommerce, add your `secret` and the `signature_header`: `X-Shopify-Hmac-Sha256` or `X-WC-Webhook-Signature`.

To try it, choose **Calls and test** in the dashboard, or send `{"fields": {"customer": {"phone": "447700900123"}, "id": 7}}` to
`POST .../incoming/{id}/test`. Both send a real message. `GET .../incoming/{id}` shows the newest 10 calls with the fields they brought and
the ones your message missed. A value is cut at 80 characters.

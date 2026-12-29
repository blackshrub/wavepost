# Your own way to people

A device does not have to be WhatsApp. **Give it the address of a program of yours, and that program carries its messages**: the chat of a web page,
SMS, or the inbox of an app. Bots, rules, webhooks, blasts, schedules and Chatwoot work on such a device as they do on a linked phone, and one
gateway holds both kinds side by side.

## Connect your program

In the dashboard, press **Link a number**, then **Use Meta’s official API or your own program**, and choose **Your own program**. With the API, make a device, then tell it where your program listens and which phone number the device stands for:

```sh
curl -X POST http://localhost:3000/v1/devices -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"id": "webchat"}'

curl -X PUT http://localhost:3000/v1/devices/webchat/relay -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{
    "url": "https://chat.example.com/wavepost",
    "number": "447700900111",
    "name": "Web chat",
    "gateway": "https://wavepost.example.com"
  }'
```

The answer holds `secret`, once. Send your own `secret` if you prefer. When you change the address later and leave the secret out, the old one stays.
`gateway` is the address where your program reaches WavePost. It stands in front of the links to files, and without it a link is only a path.

## What your program gets

Each message is a POST:

```json
{
  "type": "message",
  "device": "webchat",
  "id": "3EB0C431C26A1916E07E",
  "chat": "447700900123@s.whatsapp.net",
  "content": { "type": "text", "text": "Your table is ready" },
  "reply_to": null,
  "mentions": []
}
```

`content` has the form that messages have everywhere in WavePost. A file has a `url` that works for a day without a key.

Check the header `X-Hub-Signature-256` before you believe a request. It is `sha256=` and the HMAC-SHA256 of the body with your secret, as in
webhooks.

| Your program answers | Then the message |
| --- | --- |
| 2xx | is `accepted` |
| 4xx | is `failed`, with the text of your answer as the reason |
| 408, 425, 429, 5xx, or nothing within 30 seconds | goes out again later, with the same `id` |

A message can reach you twice when your answer gets lost, so keep the `id` and pass over one you know.

Four other types arrive the same way: `reaction` (`message`, `emoji`), `read` (`messages`), `typing` (`state`), and `test` when somebody presses the
self test. Answer 2xx to a type you do not use.

## SMS when WhatsApp is closed

Name such a device in the setting `important_via` of a linked number. [Important messages](keep-your-number.md#important-messages-go-another-way) then go to your
program while that number is restricted or logged out.

## What your program sends

Somebody wrote:

```sh
curl -X POST http://localhost:3000/v1/devices/webchat/relay/messages -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{
    "id": "web-1", "from": "447700900123", "name": "Ana",
    "content": { "type": "text", "text": "Do you have a table for two?" }
  }'
```

The answer comes when the message is on the disk. The same `id` is taken once, so send it again when you are not sure. For a file, write
`{"type": "image", "file": {"url": "https://..."}}`, or `base64` in place of `url`.

A message arrived, was read, or got lost:

```sh
curl -X POST http://localhost:3000/v1/devices/webchat/relay/status -H "Authorization: Bearer $KEY" \
  -H 'Content-Type: application/json' -d '{"ids": ["3EB0C431C26A1916E07E"], "state": "read"}'
```

`state` is `delivered`, `read`, `played` or `failed`. With `failed` you can give a `reason`.

Give your program an API key of its own that may only `send`, and only for this device.

## What it cannot do

Making and changing groups, channels, statuses, calls, edits and profiles belong to WhatsApp. A request for one of them is answered with 422 and
`NOT_ON_RELAY`. Messages of a group do work: hand them in with its address as `group`.

`relay.disconnect` ends it. The chats stay, and you can link a phone to the device afterwards.

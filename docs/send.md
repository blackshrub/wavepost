# Send a WhatsApp message from your code

One HTTP request sends a WhatsApp message, from any language. Nothing has to be installed in your program: no library, no browser, no SDK.

You need a running WavePost ([Install](install.md)), its key, and a linked number, here `main` ([First steps](first-steps.md)). With `--demo`
every example works without a phone. Put the key in the environment first:

```sh
export WAVEPOST_KEY=$(docker compose exec wavepost cat /data/api-key)
```

## curl

```sh
curl -X POST http://localhost:3000/v1/devices/main/messages/text \
  -H "Authorization: Bearer $WAVEPOST_KEY" -H 'Content-Type: application/json' \
  -d '{"to": "447700900001", "text": "Your order is ready"}'
```

## Python

```python
import os
import requests

answer = requests.post(
    "http://localhost:3000/v1/devices/main/messages/text",
    headers={"Authorization": f"Bearer {os.environ['WAVEPOST_KEY']}"},
    json={"to": "447700900001", "text": "Your order is ready"},
    timeout=30,
)
answer.raise_for_status()
print(answer.json()["id"], answer.json()["state"])
```

## Node.js

```js
const answer = await fetch('http://localhost:3000/v1/devices/main/messages/text', {
  method: 'POST',
  headers: { Authorization: `Bearer ${process.env.WAVEPOST_KEY}`, 'Content-Type': 'application/json' },
  body: JSON.stringify({ to: '447700900001', text: 'Your order is ready' }),
});
if (!answer.ok) throw new Error(await answer.text());
const message = await answer.json();
console.log(message.id, message.state);
```

## PHP

```php
<?php
$request = curl_init('http://localhost:3000/v1/devices/main/messages/text');
curl_setopt_array($request, [
    CURLOPT_RETURNTRANSFER => true,
    CURLOPT_HTTPHEADER => ['Authorization: Bearer ' . getenv('WAVEPOST_KEY'), 'Content-Type: application/json'],
    CURLOPT_POSTFIELDS => json_encode(['to' => '447700900001', 'text' => 'Your order is ready']),
]);
$message = json_decode(curl_exec($request), true);
echo $message['id'], ' ', $message['state'], "\n";
```

A client with a method for each operation, and with types, is in the repository for
[Python](../clients/python), [TypeScript](../clients/typescript), [PHP](../clients/php) and [Go](../clients/go).

## What comes back

The answer comes at once, with an `id` and the state `queued`. The message is on the disk by then, so a crash or a restart does not lose it. Then
it goes to `sending`, `accepted`, `delivered` and `read`. Ask for it with `GET /v1/devices/main/messages/{id}`, or let
[a webhook](webhooks.md) tell you. [What each state means](words.md).

Is your program likely to ask twice? Add the header `Idempotency-Key: order-1042`, and the message goes out once.

## Send to a group

A group has an address in place of a phone number. List your groups, then use the `id` of one as `to`:

```sh
curl http://localhost:3000/v1/devices/main/groups -H "Authorization: Bearer $WAVEPOST_KEY"
```

## Send a picture, a PDF or a voice note

The same request with another last word: `messages/image`, `messages/document`, `messages/voice`. The file is an address on the web, an upload or
base64. [First steps](first-steps.md#send-a-picture-or-a-pdf) has one of each kind, and [the page about buttons](buttons.md) has lists and cards.

## Send it later

Add `"send_at": "2027-01-15T09:00:00Z"` to any message. It waits in the outbox until then, also when the server restarts.

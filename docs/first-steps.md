# First steps

Only want to send from Python, Node.js or PHP? [The code is here](send.md).

You need a running WavePost ([Install](install.md)) and its key. With `--demo` every line here works without a phone.

```sh
B=http://localhost:3000/v1
KEY=$(docker compose exec wavepost cat /data/api-key)
```

## Link a number

```sh
curl -X POST $B/devices -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"id": "main"}'
curl $B/devices/main/qr -H "Authorization: Bearer $KEY"
```

The second answer holds the code as text and as a picture. On the phone open WhatsApp, Settings, Linked devices, Link a device, and scan it.
A code lives for less than a minute, so ask again when it is old. In the dashboard it renews itself.

No camera at hand? Type a code on the phone instead, under Link with phone number:

```sh
curl -X POST $B/devices/main/pair-code -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"phone": "447700900009"}'
```

`GET /v1/devices/main` says `logged_in` when it is done, and `jid` there is the address of your own number.

## Send a picture or a PDF

WavePost fetches a file from an address, takes it from your disk, or reads it as base64:

```sh
curl -X POST $B/devices/main/messages/image -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "447700900001", "file": {"url": "https://wavepost.dev/og.png"}, "caption": "Our new shop"}'

curl -X POST $B/devices/main/messages/document -H "Authorization: Bearer $KEY" \
  -F to=447700900001 -F file=@offer.pdf -F "caption=The offer"
```

A phone number is written with its country code. Plus signs, spaces and dashes do no harm.

## Receive messages

Name the address of your program once, and every message goes there:

```sh
curl -X POST $B/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message"], "secret": "a long secret"}'
```

A receiver in Node.js that checks the signature:

```js
import { createServer } from 'node:http';
import { createHmac, timingSafeEqual } from 'node:crypto';

createServer(async (request, answer) => {
  const body = Buffer.concat(await request.toArray());
  const right = Buffer.from('sha256=' + createHmac('sha256', 'a long secret').update(body).digest('hex'));
  const given = Buffer.from(request.headers['x-hub-signature-256'] ?? '');
  if (given.length !== right.length || !timingSafeEqual(given, right)) return answer.writeHead(401).end();
  answer.end();
  const { device_id, payload } = JSON.parse(body);
  console.log(device_id, payload.from, payload.body);
}).listen(8080);
```

The same in Python:

```python
import hashlib, hmac, json
from http.server import BaseHTTPRequestHandler, HTTPServer

class Hook(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        right = "sha256=" + hmac.new(b"a long secret", body, hashlib.sha256).hexdigest()
        ok = hmac.compare_digest(right, self.headers.get("X-Hub-Signature-256", ""))
        self.send_response(200 if ok else 401)
        self.end_headers()
        if ok:
            event = json.loads(body)
            print(event["device_id"], event["payload"].get("from"), event["payload"].get("body"))

HTTPServer(("", 8080), Hook).serve_forever()
```

Answer first and work after that. A receiver that takes longer than 15 seconds gets the event again.

No public address? Listen instead. This line stays open and prints each event as it happens:

```sh
curl -N "$B/events?device=main&events=message" -H "Authorization: Bearer $KEY"
```

## Use a second number

Make a second device and put its name in the path. Each number has its own chats, settings and webhooks.

```sh
curl -X POST $B/devices -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' -d '{"id": "support"}'
```

## Search messages

```sh
curl "$B/devices/main/messages/search?query=order" -H "Authorization: Bearer $KEY"
curl "$B/devices/main/messages?chat=447700900001&limit=20" -H "Authorization: Bearer $KEY"
```

## Next

- [Buttons and lists](buttons.md)
- [Events](events.md): what your webhook receives, field by field
- [What the words mean](words.md): the states of a message, error 463, addresses
- [Keep your number](keep-your-number.md): what gets a number restricted, and what to do then
- Every other request stands at `/v1/openapi.json` on your server and on the API page of the dashboard

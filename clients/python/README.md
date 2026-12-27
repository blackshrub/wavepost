# WavePost for Python

Every operation of the gateway as a method, with the types of what goes in and what comes back. It needs Python 3.10 or later and no
other package.

## Install

The package is not on PyPI yet. Install it from the folder of this repository:

```sh
pip install ~/wavepost/clients/python
```

You also need a running gateway, its key, and a linked number, here `shop`. [First steps](../../docs/first-steps.md) shows all three. With `--demo`
the examples work without a phone.

## Send a message

```python
import os
from wavepost import WavePost

wavepost = WavePost("http://localhost:3000", os.environ["WAVEPOST_KEY"])

message = wavepost.messages.send_text(device="shop", to="6281200000001", text="Hello")
print(message["id"], message["state"])
```

The groups and names are those of the API: `messages_send_text` is `wavepost.messages.send_text`. Answers are plain dicts, and your editor and mypy know
their fields. The types are in `wavepost.types`. A name that Python keeps for itself gets a line behind it: `wavepost.devices.import_`.

Give a `Path` or `bytes` wherever a file is asked for, also inside a list: `send_document(device="shop", to="6281200000001", file=Path("offer.pdf"))`.
Methods that answer with a file, such as `messages.file`, return an open response: `with wavepost.messages.file(...) as file: file.read()`.

`idempotency_key="order-1042"` makes a repeated request send the message once.

## Receive messages

`follow` stays open and needs no public address. After a lost connection it goes on where it stopped:

```python
import os
from wavepost import WavePost

wavepost = WavePost("http://localhost:3000", os.environ["WAVEPOST_KEY"])

for event in wavepost.follow(device="shop", events=["message"]):
    if event["event"] == "message":
        print(event["data"].get("from"), event["data"].get("body"))
```

Keep the `id` of the last event you handled and give it as `after` when your program starts again.

With a [webhook](../../README.md#webhooks) the gateway calls you. `read_webhook` returns the event, or `None` when the signature is wrong or older than
five minutes. It needs the body as it arrived, before anything parsed it:

```python
from http.server import BaseHTTPRequestHandler, HTTPServer
from wavepost import read_webhook

class Hook(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        event = read_webhook(body, self.headers, "a long secret")
        self.send_response(200 if event else 401)
        self.end_headers()
        if event and event["event"] == "message":
            print(event["payload"].get("from"), event["payload"].get("body"))

HTTPServer(("", 8080), Hook).serve_forever()
```

## Errors

```python
import os
from wavepost import WavePost, WavePostError

wavepost = WavePost("http://localhost:3000", os.environ["WAVEPOST_KEY"])

try:
    wavepost.chats.list(device="none")
except WavePostError as error:
    print(error.status, error.code, error.message)  # 404 DEVICE_NOT_FOUND ...
```

No answer at all is an `OSError`, as everywhere in Python. The gateway gets 120 seconds for an answer, and `WavePost(..., timeout=300)` changes that.

## Change it

`wavepost/_api.py` and `wavepost/types.py` are made from the description of a running gateway: `node clients/make.mjs http://localhost:3000`.
`clients/try.sh PROGRAM` tests this client and the others.

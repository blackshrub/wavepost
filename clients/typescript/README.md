# WavePost for TypeScript

Every operation of the gateway as a method, with the types of what goes in and what comes back. It runs in Node.js 22 or later and in
browsers, and brings no other package with it.

## Install

The package is not on npm yet. Build it in the folder of this repository, then add that folder to your project:

```sh
cd wavepost/clients/typescript && npm install
cd ~/my-project && npm install ~/wavepost/clients/typescript
```

You also need a running gateway, its key, and a linked number, here `shop`. [First steps](../../docs/first-steps.md) shows all three. With `--demo`
the examples work without a phone.

## Send a message

```js
import { WavePost } from 'wavepost';

const wavepost = new WavePost({ url: 'http://localhost:3000', key: process.env.WAVEPOST_KEY });

const message = await wavepost.messages.sendText({ device: 'shop', to: '6281200000001', text: 'Hello' });
console.log(message.id, message.state);
```

The groups and names are those of the API: `messages_send_text` is `wavepost.messages.sendText`. Fields keep the spelling of the API, such as
`send_at`.

Give a `Blob` or a `File` wherever a file is asked for, also inside a list. In Node.js, `await openAsBlob('offer.pdf')` from `node:fs` makes one:
`sendDocument({ device, to, file: new File([blob], 'offer.pdf') })`. Methods that answer with a file, such as `messages.file`, return a `Response`.

A second argument takes an `idempotencyKey`, so that a repeated request sends the message once, and a `signal` that stops the request.

## Receive messages

`follow` stays open and needs no public address. After a lost connection it goes on where it stopped:

```js
import { WavePost } from 'wavepost';

const wavepost = new WavePost({ url: 'http://localhost:3000', key: process.env.WAVEPOST_KEY });

for await (const event of wavepost.follow({ device: 'shop', events: ['message'] })) {
  if (event.event === 'message') console.log(event.data.from, event.data.body);
}
```

Keep the `id` of the last event you handled and give it as `after` when your program starts again.

With a [webhook](../../README.md#webhooks) the gateway calls you. `readWebhook` returns the event, or `null` when the signature is wrong or older than
five minutes. It needs the body as it arrived, before anything parsed it:

```js
import { createServer } from 'node:http';
import { readWebhook } from 'wavepost';

createServer(async (request, answer) => {
  const body = Buffer.concat(await request.toArray());
  const event = await readWebhook(body, request.headers, 'a long secret');
  answer.writeHead(event ? 200 : 401).end();
  if (event?.event === 'message') console.log(event.payload.from, event.payload.body);
}).listen(8080);
```

## Errors

```js
import { WavePost, WavePostError } from 'wavepost';

const wavepost = new WavePost({ url: 'http://localhost:3000', key: process.env.WAVEPOST_KEY });

try {
  await wavepost.chats.list({ device: 'none' });
} catch (error) {
  if (!(error instanceof WavePostError)) throw error; // no answer at all, for example
  console.log(error.status, error.code, error.message); // 404 DEVICE_NOT_FOUND ...
}
```

## Change it

`src/api.ts` is made from the description of a running gateway: `node clients/make.mjs http://localhost:3000`. `clients/try.sh PROGRAM` tests this client and the
one for Python.

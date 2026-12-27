// Runs against a practice gateway: clients/try.sh starts one and sets WIGWAG_URL and WIGWAG_KEY.
import assert from 'node:assert/strict';
import { createServer, type RequestListener } from 'node:http';
import type { AddressInfo } from 'node:net';
import { after, before, test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { readWebhook, Wigwag, WigwagError } from 'wigwag';

const { WIGWAG_URL: url = 'http://127.0.0.1:3000', WIGWAG_KEY: key = '' } = process.env;
const wigwag = new Wigwag({ url, key });
const [device, to] = ['typescript', '6281200000001'];
const signal = AbortSignal.timeout(20_000);

async function until<T>(ask: () => Promise<T>, right: (value: T) => boolean): Promise<T> {
  for (;;) {
    const value = await ask();
    if (right(value)) return value;
    signal.throwIfAborted();
    await sleep(100);
  }
}

async function listen(answer: RequestListener) {
  const server = createServer(answer).listen(0, '127.0.0.1');
  await new Promise((done) => server.once('listening', done));
  after(() => server.close().closeAllConnections());
  return `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
}

before(async () => {
  await wigwag.devices.create({ id: device });
  assert.ok((await wigwag.devices.qr({ device })).code);
  await until(() => wigwag.devices.get({ device }), (d) => d.state === 'logged_in');
});

test('a text is sent once and read', async () => {
  const text = { device, to, text: 'Hello' };
  const { id } = await wigwag.messages.sendText(text, { idempotencyKey: 'order-1' });
  assert.equal((await wigwag.messages.sendText(text, { idempotencyKey: 'order-1' })).id, id);
  await until(() => wigwag.messages.get({ device, id }), (m) => m.state === 'delivered' || m.state === 'read');
  const { chats } = await wigwag.chats.list({ device, limit: 5 });
  assert.ok(chats.some((chat) => chat.id === `${to}@s.whatsapp.net`));
});

test('a file arrives as it was sent, also inside a list', async () => {
  const file = new File(['The offer'], 'offer.txt', { type: 'text/plain' });
  const { id, kind } = await wigwag.messages.sendDocument({ device, to, file, caption: 'For you' });
  assert.equal(kind, 'document');
  assert.equal(await (await wigwag.messages.file({ device, id })).text(), 'The offer');
  assert.equal((await wigwag.media.upload({ file })).size, 9);
});

test('an error has its status and code', async () => {
  await assert.rejects(wigwag.chats.list({ device: 'none' }), (error) => {
    assert.ok(error instanceof WigwagError);
    assert.deepEqual([error.status, error.code], [404, 'DEVICE_NOT_FOUND']);
    return true;
  });
  await assert.rejects(new Wigwag({ url, key: 'wrong' }).follow().next(), { status: 401, code: 'UNKNOWN_KEY' });
});

test('live events arrive', async () => {
  const live = wigwag.follow({ device, events: ['message'], signal });
  const first = live.next();
  await sleep(300);
  await wigwag.messages.sendText({ device, to, text: 'Live' });
  const { value } = await first;
  assert.ok(value?.event === 'message');
  assert.match(String(value.data.body), /^I read: /);
  await live.return();
});

test('a lost stream goes on after the last event', async () => {
  const asked: Array<string | undefined> = [];
  const place = await listen((request, answer) => {
    asked.push(request.url);
    answer.end(`: ready\n\ndata: {"id": ${asked.length}, "event": "message", "data": {}}\n\n`);
  });
  const ids = [];
  for await (const event of new Wigwag({ url: place, key }).follow({ events: ['message', 'call.*'] })) if (ids.push(event.id) === 2) break;
  assert.deepEqual(ids, [1, 2]);
  assert.deepEqual(asked, ['/v1/events?events=message%2Ccall.*', '/v1/events?events=message%2Ccall.*&after=1']);
});

test('a webhook is believed only with the right signature', async () => {
  const { promise, resolve } = Promise.withResolvers<[Buffer, Record<string, string | string[] | undefined>]>();
  const place = await listen(async (request, answer) => {
    resolve([Buffer.concat(await request.toArray()), request.headers]);
    answer.end();
  });
  await wigwag.webhooks.create({ url: place, device, events: ['message'], secret: 'a long secret' });
  await wigwag.messages.sendText({ device, to, text: 'Hook' });
  const [body, headers] = await promise;
  const event = await readWebhook(body, headers, 'a long secret');
  assert.ok(event?.event === 'message' && event.payload.from);
  assert.equal(await readWebhook(body, headers, 'another secret'), null);
  assert.equal(await readWebhook(`${body} `, headers, 'a long secret'), null);
  assert.equal(await readWebhook(body, { ...headers, 'x-webhook-timestamp': '1700000000' }, 'a long secret'), null);
});

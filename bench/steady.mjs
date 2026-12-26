#!/usr/bin/env node
// The traffic of days in one minute, to see whether anything piles up: memory, open files, threads or processor time.
//
//   node bench/steady.mjs <program> [messages] [parts]
//
// 40 numbers send, get answers and receipts, and every message is told to a webhook. In each part 40 programs listen to
// the events and go away without a word, a number is linked and removed, and lists are read. After each part the program
// rests until its queue is empty, and what it uses is written down. Level means that the last part looks like the second.
import http from 'node:http';
import { begin, call, devices, end, send, sleep, vitals } from './practice.mjs';

const [program, messages = 16000, parts = 6] = [process.argv[2], ...process.argv.slice(3).map(Number)];
const port = 18793, base = 'http://127.0.0.1:18795';
let told = 0;
const receiver = http.createServer((q, r) => q.resume().on('end', () => (told++, r.end()))).listen(port, '127.0.0.1');

await begin(program);
const key = (await call('POST', '/v1/keys', { name: 'listener', permissions: ['read'] })).key;
await call('POST', '/v1/webhooks', { url: `http://127.0.0.1:${port}/`, events: ['*'] });

/** Somebody who listens to the events and is gone in the middle of one. */
async function listener() {
  const gone = new AbortController();
  const stream = await fetch(`${base}/v1/events`, { headers: { authorization: `Bearer ${key}` }, signal: gone.signal });
  await stream.body.getReader().read().catch(() => {});
  setTimeout(() => gone.abort(), 500 * Math.random());
}

/** Waits until nothing is left to send or to tell. */
async function rest() {
  let last = -1;
  while (last !== told || (await call('GET', '/v1/devices')).some((d) => d.waiting)) {
    last = told;
    await sleep(700);
  }
}

const rows = [], began = Date.now();
for (let part = 0; part < parts; part++) {
  let next = Math.round((messages / parts) * part);
  const last = Math.round((messages / parts) * (part + 1));
  const sender = async () => { while (next < last) await send(next++); };
  const reader = async () => {
    for (let d = 0; d < devices; d++) {
      await call('GET', `/v1/devices/d${d}/chats?limit=100`);
      await call('GET', `/v1/devices/d${d}/messages?limit=100&count=true`);
    }
  };
  const visitor = async () => {
    await call('POST', '/v1/devices', { id: `v${part}` });
    await call('GET', `/v1/devices/v${part}/qr`);
    await sleep(500);
    await call('DELETE', `/v1/devices/v${part}`);
  };
  await Promise.all([...Array.from({ length: 48 }, sender), ...Array.from({ length: 40 }, listener), reader(), visitor()]);
  await rest();
  rows.push({ messages: last, ...vitals() });
}
const before = vitals().processor;
await sleep(5000);
const idle = ((vitals().processor - before) / 5) * 100;
await end();
receiver.close();
const [second, final] = [rows[1], rows.at(-1)];
const early = Math.max(...rows.slice(0, Math.ceil(parts / 2)).map((r) => r.handles));
for (const r of rows) console.log(`${r.messages} messages: ${r.memory.toFixed(1)} MB, ${r.handles} open files, ${r.threads} threads, ${r.disk.toFixed(0)} MB on disk`);
const said = {
  messages, webhook_calls: told, memory_second: +second.memory.toFixed(1), memory_last: +final.memory.toFixed(1),
  files_most: Math.max(...rows.map((r) => r.handles)), files_last: final.handles, threads: final.threads, idle_processor_percent: +idle.toFixed(1),
  kb_on_disk_per_message: +(((final.disk - second.disk) * 1024) / (final.messages - second.messages)).toFixed(1),
  seconds: Math.round((Date.now() - began) / 1000),
};
console.log(JSON.stringify(said));
process.exit(final.memory > second.memory * 1.25 + 5 || final.handles > early + 10 || idle > 5 ? 1 : 0);

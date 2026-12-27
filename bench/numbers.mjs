#!/usr/bin/env node
// How much memory and processor more numbers take, on practice numbers.
//
//   node bench/numbers.mjs <program> [100 300 1000]
//
// For each count it links that many numbers, lets them rest, and then sends ten messages a second across all of them.
// A practice number has no connection to WhatsApp, so a real one takes more. docs/comparison.md says how much.
import { begin, end, link, send, sleep, vitals } from './practice.mjs';

const [program, ...counts] = [process.argv[2], ...process.argv.slice(3).map(Number)];
const steps = counts.length ? counts : [100, 300, 1000];
const REST = 8000, SENDING = 8;
await begin(program, 0);
/** Seconds of processor time for each second, in percent of one core. */
async function share(work) {
  const from = vitals(), at = performance.now();
  await work();
  return ((vitals().processor - from.processor) / (performance.now() - at)) * 1e5;
}
const rows = [];
let linked = 0, sent = 0;
await sleep(2000);
rows.push({ numbers: 0, 'MB at rest': Math.round(vitals().memory) });
for (const wanted of steps) {
  const began = performance.now();
  while (linked < wanted) await Promise.all(Array.from({ length: Math.min(20, wanted - linked) }, () => link(linked++)));
  const seconds = (performance.now() - began) / 1000;
  await sleep(3000);
  const rest = await share(() => sleep(REST));
  const { memory, handles, threads } = vitals();
  const busy = await share(async () => {
    for (let i = 0; i < SENDING * 10; i++) await Promise.all([send(sent++, linked), sleep(100)]);
  });
  rows.push({
    numbers: linked, 'MB at rest': Math.round(memory), 'percent of a core at rest': rest.toFixed(1),
    'with 10 messages a second': busy.toFixed(1), 'MB then': Math.round(vitals().memory), 'open files': handles, threads,
    'linked in s': seconds.toFixed(0),
  });
}
console.table(rows);
await end();

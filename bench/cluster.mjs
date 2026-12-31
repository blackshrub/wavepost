#!/usr/bin/env node
// Two machines as one gateway: what a program notices while one joins, leaves and is lost. On practice numbers, with a bucket on this computer.
//
//   docker compose -f scripts/try-servers.yml up -d --wait s3
//   node bench/cluster.mjs <program> [numbers, usual 1000] [messages a second, usual 100]
//
// Every message goes to the next number, through one door, and nothing is sent twice. At the end each one that was accepted is looked for.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const [program, numbers = 1000, rate = 100] = [process.argv[2], ...process.argv.slice(3).map(Number)];
const shards = 8, key = 'a_practice_key_for_every_machine', root = fs.mkdtempSync(path.join(os.tmpdir(), 'wavepost-cluster-'));
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, Math.max(ms, 1)));
const seconds = (from) => (performance.now() - from) / 1000;
const bucket = {
  WAVEPOST_S3_ENDPOINT: process.env.S3 ?? 'http://127.0.0.1:29000', WAVEPOST_S3_BUCKET: 'wavepost', WAVEPOST_S3_PREFIX: `try-${Date.now()}`,
  WAVEPOST_S3_KEY_ID: process.env.S3_KEY_ID ?? 'shop', WAVEPOST_S3_SECRET: process.env.S3_SECRET ?? 'made-up-secret',
};

function run(folder, port, extra, args) {
  const log = fs.openSync(path.join(folder, 'log'), 'a');
  const env = { PATH: process.env.PATH, HOME: folder, WAVEPOST_DATA: folder, WAVEPOST_UPDATE_CHECK: 'no', WAVEPOST_LISTEN: `127.0.0.1:${port}`, ...extra };
  try {
    return spawn(program, args, { env, stdio: ['ignore', log, log] });
  } finally {
    fs.closeSync(log);
  }
}
const gone = (child) => (child.exitCode ?? child.signalCode) !== null || new Promise((resolve) => child.once('exit', resolve));
function checkRunning(child, name) {
  const code = child.exitCode ?? child.signalCode;
  if (code !== null) throw new Error(`${name} stopped (${code}). See ${path.join(root, name, 'log')}`);
}

/** Practice numbers have no keys. A gateway that never had a number makes the empty files for them. */
async function empty() {
  const folder = path.join(root, 'empty');
  fs.mkdirSync(folder);
  const child = run(folder, 18890, {}, []);
  while (!(await fetch('http://127.0.0.1:18890/health').then((r) => r.ok, () => false))) {
    checkRunning(child, 'empty');
    await sleep(50);
  }
  child.kill('SIGTERM');
  await gone(child);
  return fs.readdirSync(folder).filter((f) => f.startsWith('sessions.db')).map((f) => path.join(folder, f));
}

async function call(machine, method, route, body, wait = 90_000) {
  const headers = { authorization: `Bearer ${key}`, 'content-type': 'application/json' };
  const url = `http://127.0.0.1:${machine.port}${route}`;
  const answer = await fetch(url, { method, headers, body: body && JSON.stringify(body), signal: AbortSignal.timeout(wait) });
  const said = await answer.json().catch(() => null);
  if (!answer.ok) throw new Error(`${answer.status} ${said?.code ?? ''}`);
  return said;
}

/** How many shards run as children of this machine. */
const held = (m) => children(m).length;
/** The kernel lists a child under the thread that started it, and that can be any of them. */
function children(m) {
  checkRunning(m.child, m.name);
  const all = `/proc/${m.child.pid}/task`;
  return fs.readdirSync(all).flatMap((t) => { try { return fs.readFileSync(`${all}/${t}/children`, 'utf8').split(' ').filter(Boolean); } catch { return []; } });
}

function begin(name, files) {
  const folder = path.join(root, name), at = { a: 0, b: 1, c: 2 }[name];
  for (let n = 1; n <= shards; n++) {
    const shard = path.join(folder, 'shards', String(n).padStart(2, '0'));
    // On a rejoin the machine keeps its own sessions.
    const fresh = !fs.existsSync(shard);
    fs.mkdirSync(shard, { recursive: true });
    if (fresh) for (const file of files) fs.copyFileSync(file, path.join(shard, path.basename(file)));
  }
  fs.writeFileSync(path.join(folder, 'api-key'), key);
  const cluster = { WAVEPOST_CLUSTER: `127.0.0.1:${18880 + at}`, WAVEPOST_CLUSTER_SHARDS: String(shards), WAVEPOST_BACKUP_PASSWORD: 'a long enough password' };
  const port = 18870 + at;
  return { name, port, child: run(folder, port, { ...bucket, ...cluster }, ['--demo']) };
}
async function answers(m) {
  for (;;) {
    checkRunning(m.child, m.name);
    if (await call(m, 'GET', '/v1/devices').then(() => true, () => false)) return;
    await sleep(50);
  }
}

const accepted = [], open = new Set();
let phase = 'steady', faults = {}, times = {}, stop = false;
/** One message after the other at a steady pace, however long the answers take. */
async function traffic(door) {
  for (let n = 0; !stop; n++) {
    const from = performance.now(), then = phase;
    const one = call(door, 'POST', `/v1/devices/n${n % numbers}/messages/text`, { to: `62812${String(n % 5000).padStart(8, '0')}`, text: `cluster ${n}` })
      .then((sent) => accepted.push({ n, id: sent?.id }), (e) => { (faults[then] ??= []).push(e.message); })
      .finally(() => { (times[then] ??= []).push(performance.now() - from); open.delete(one); });
    open.add(one);
    await sleep(1000 / rate - (performance.now() - from));
  }
  await Promise.all(open);
}
const rows = [];
async function during(name, work) {
  phase = name;
  const from = performance.now();
  await work();
  // Those that wait belong to it as well.
  await Promise.all(open);
  const took = seconds(from), all = (times[name] ?? []).sort((a, b) => a - b);
  const part = (p) => all.length ? Math.round(all[Math.min(all.length - 1, Math.floor(all.length * p))]) : null;
  const why = (faults[name] ?? []).reduce((sum, w) => ({ ...sum, [w]: (sum[w] ?? 0) + 1 }), {});
  rows.push({ during: name, seconds: took.toFixed(1), requests: all.length, failed: (faults[name] ?? []).length, 'half within ms': part(0.5), '99% within ms': part(0.99), 'longest ms': part(1) });
  if (Object.keys(why).length) console.log(name, why);
}
const share = async (a, b) => { while (held(a) !== shards / 2 || held(b) !== shards / 2) await sleep(20); await answers(b); };

const files = await empty();
const a = begin('a', files);
await answers(a);
let from = performance.now(), next = 0;
await Promise.all(Array.from({ length: 20 }, async () => {
  while (next < numbers) {
    const id = `n${next++}`;
    await call(a, 'POST', '/v1/devices', { id });
    // New chats are not paced, that is another promise.
    await call(a, 'PATCH', `/v1/devices/${id}/settings`, { new_chats_per_minute: 0, new_chats_per_day: 0 });
    await call(a, 'GET', `/v1/devices/${id}/qr`);
  }
}));
while ((await call(a, 'GET', '/v1/devices')).some((d) => d.state !== 'logged_in')) await sleep(100);
console.log(`${numbers} numbers linked in ${seconds(from).toFixed(0)} s`);

const sending = traffic(a);
await during('one machine', () => sleep(5_000));
let b = begin('b', files);
await during('a second one joins', () => share(a, b));
await during('two machines', () => sleep(5_000));
await during('the second one is stopped', async () => { b.child.kill('SIGTERM'); await gone(b.child); await answers(a); });
b = begin('b', files);
await during('it comes back', () => share(a, b));
await during('two machines again', () => sleep(5_000));
await during('the second one is killed', async () => {
  // A machine without power takes its shards along.
  for (const pid of [b.child.pid, ...children(b)]) process.kill(Number(pid), 'SIGKILL');
  while (held(a) !== shards) await sleep(20);
  await answers(a);
});
stop = true;
await sending;
console.table(rows);
// A total alone cannot tell a repeated request from a missing message.
let checked = 0, missing = 0, unknown = 0;
const unique = new Set(accepted.map(({ id }) => id)).size;
await Promise.all(Array.from({ length: shards }, async () => {
  while (checked < accepted.length) {
    const { n, id } = accepted[checked++];
    if (!id) { unknown++; continue; }
    try {
      const found = await call(a, 'GET', `/v1/devices/n${n % numbers}/messages/${id}`);
      if (found?.id !== id || !found.from_me || found.text !== `cluster ${n}`) missing++;
    } catch (e) {
      if (e.message.startsWith('404 ')) missing++;
      else unknown++;
    }
  }
}));
// A practice phone can quote the original text when it replies.
const { total } = await call(a, 'GET', '/v1/messages?query=cluster&from_me=true&limit=1&count=true');
console.log(`${accepted.length} messages accepted, ${total} found at the end`);
const failed = Object.values(faults).reduce((n, errors) => n + errors.length, 0);
console.log({ missing, unknown, repeatedIds: accepted.length - unique, failed });
if (!accepted.length || missing || unknown || unique !== accepted.length || total !== accepted.length || failed) process.exitCode = 1;
a.child.kill('SIGTERM');
await gone(a.child);
fs.rmSync(root, { recursive: true });

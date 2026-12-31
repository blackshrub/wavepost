// node scripts/examples.mjs BASE [write]
// Runs the untouched example of every operation the way the console does, each in a clean sandbox of a `--demo` server
// (WAVEPOST_GUESTS=900). It fails when one no longer does what needs.json says; `write` makes needs.json anew.
import { readFileSync, writeFileSync } from 'node:fs';
import { examples } from '../src/scripts/examples.mjs';
const [base = 'http://127.0.0.1:3000', write] = process.argv.slice(2);
const read = (path) => JSON.parse(readFileSync(new URL(path, import.meta.url), 'utf8'));
const all = examples(read('../public/operations.json'));
const by = new Map(all.map((op) => [op.id, op]));

const WHY = {
  DEVICE_NOT_READY: 'number', CALL_NOT_FOUND: 'number', NOT_A_GROUP: 'number', NO_KNOWN_MESSAGE: 'number', OWN_MESSAGE: 'answer', NOT_AN_ORDER: 'answer', NOT_WAITING: 'answer', NOT_A_RELAY: 'relay', READABLE: 'answer',
  NOT_ON_CLOUD_API: 'cloud', ONLY_ON_CLOUD_API: 'cloud', CLOUD_REFUSED: 'cloud', MISSING_PERMISSION: 'admin', DEVICE_NOT_ALLOWED: 'admin', SPEECH_NOT_SET: 'speech',
};
const ask = async (key, verb, path, body) => {
  const stop = new AbortController();
  const late = setTimeout(() => stop.abort(), 20000);
  try {
    const answer = await fetch(base + path, { method: verb, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body && JSON.stringify(body), signal: stop.signal });
    if (/event-stream/.test(answer.headers.get('content-type') ?? '')) return stop.abort(), { status: answer.status };
    const text = await answer.text();
    try { return { status: answer.status, body: JSON.parse(text) }; } catch { return { status: answer.status, body: text }; }
  } catch (e) { return { status: 0, body: String(e) }; } finally { clearTimeout(late); }
};

async function run(op) {
  const guest = (await ask('', 'POST', '/v1/guests')).body;
  if (!guest?.key) throw new Error(`no sandbox: ${JSON.stringify(guest)}`);
  // Before 1.3.0 a practice phone connected a moment after its sandbox was there.
  for (let i = 0; i < 50 && !(await ask(guest.key, 'GET', `/v1/devices/${guest.device}`)).body?.jid; i++) await new Promise((done) => setTimeout(done, 40));
  const go = async (op, values = {}, more = {}) => {
    let path = op.path.replace('{device}', guest.device);
    for (const f of op.in) path = path.replace(`{${f.name}}`, encodeURIComponent(values[f.name] || f.sample || '-'));
    const query = op.query.filter((f) => f.required).map((f) => `${f.name}=${encodeURIComponent(f.sample)}`).join('&');
    const body = op.body && JSON.parse(JSON.stringify({ ...op.body, ...more }).replaceAll('{device}', guest.device));
    return ask(guest.key, op.verb, path + (query && `?${query}`), body);
  };
  const values = {};
  if (op.first) {
    const made = await go(by.get(op.first), {}, op.more);
    values[op.into] = made.body?.id ?? by.get(op.first).in.at(-1)?.sample;
    if (made.body?.state === 'queued' && !op.more?.send_at) for (let i = 0; i < 16; i++) {
      const { body } = await ask(guest.key, 'GET', `/v1/devices/${guest.device}/messages/${made.body.id}`);
      if (['delivered', 'read', 'failed'].includes(body?.state)) break;
      await new Promise((done) => setTimeout(done, 250));
    }
  }
  return go(op, values);
}

const [found, told] = [{}, []];
const queue = [...all];
await Promise.all(Array.from({ length: 24 }, async () => {
  for (let op; (op = queue.shift()); ) {
    const { status, body } = await run(op);
    if (status >= 200 && status < 300 || status === 101) continue;
    const code = body?.error?.code ?? '';
    found[op.id] = WHY[code] ?? 'more';
    if (!WHY[code]) told.push(`${op.id} | ${status} ${code} | ${String(body?.error?.message ?? body).slice(0, 150)}`);
  }
}));
const sorted = Object.fromEntries(Object.entries(found).sort());
const were = read('./needs.json');
console.log(`${all.length - Object.keys(found).length} of ${all.length} run at the first press`);
for (const line of told.sort()) console.log(line);
if (write) writeFileSync(new URL('./needs.json', import.meta.url), `${JSON.stringify(sorted, null, 1)}\n`);
else {
  const changed = all.filter((op) => (were[op.id] ?? '') !== (sorted[op.id] ?? '')).map((op) => `${op.id}: ${were[op.id] ?? 'runs'} became ${sorted[op.id] ?? 'runs'}`);
  for (const line of changed) console.log('CHANGED', line);
  process.exit(changed.length ? 1 : 0);
}

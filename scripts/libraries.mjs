#!/usr/bin/env node
// Are the libraries inside kept up to date? Asks the public registries about every version in the two lock files. Builds nothing.
//
//   node scripts/libraries.mjs
//
//   security        OSV, which holds the notices of RustSec and of npm, for the exact versions in Cargo.lock and web/pnpm-lock.yaml
//   not maintained  crates that RustSec marks so, versions that their author took back, npm packages marked deprecated
//   a major behind  what Cargo.toml, web/package.json and the crates in vendor/ ask for, against the newest stable version
//   vendor/         the version our WhatsApp library is based on, against the newest release of it
//
// Exit 1: a security notice, or a crate nobody maintains, that is not in ACCEPTED. Exit 2: a registry did not answer, so nothing is known.
import fs from 'node:fs';
import https from 'node:https';
import path from 'node:path';

// Notices we looked at and live with for now. From the day in `until` the check fails again, so that somebody looks again.
const ACCEPTED = [
  {
    id: 'RUSTSEC-2026-0173',
    until: '2027-03-27',
    reason: 'proc-macro-error2 stands in Cargo.lock only. libcrux asks for it under cfg(hax), the setting of a proof tool, so no build of ours compiles it',
  },
];

const root = path.resolve(import.meta.dirname, '..');
const read = (file) => fs.readFileSync(path.join(root, file), 'utf8');
const today = new Date().toISOString().slice(0, 10);

// A fixed number of plain connections. With fetch() two of the first four full runs stopped at a timeout.
const agent = new https.Agent({ keepAlive: true, maxSockets: 32 });
const once = (url, body) =>
  new Promise((done, fail) => {
    const options = { agent, method: body ? 'POST' : 'GET', headers: { 'user-agent': 'libraries-check' }, signal: AbortSignal.timeout(15_000) };
    const request = https.request(url, options, async (answer) => {
      try {
        const text = Buffer.concat(await answer.toArray()).toString();
        if (answer.statusCode === 200) done(text);
        else fail(new Error(`answered ${answer.statusCode}`));
      } catch (error) {
        fail(error);
      }
    });
    request.on('error', fail).end(body);
  });
async function ask(url, body) {
  for (let attempt = 1; ; attempt++) {
    try {
      return await once(url, body);
    } catch (error) {
      if (attempt === 3) throw new Error(`${url}: ${error.code ?? error.message}`);
      await new Promise((r) => setTimeout(r, attempt * 500));
    }
  }
}
/** Works through a list, 32 at a time, and keeps the order. */
async function each(list, job) {
  const [out, waiting] = [[], [...list.entries()]];
  const worker = async () => {
    for (let next = waiting.shift(); next; next = waiting.shift()) out[next[0]] = await job(next[1]);
  };
  await Promise.all(Array.from({ length: 32 }, worker));
  return out;
}

const numbers = (version) => version.split(/[-+]/)[0].split('.').map(Number);
const order = (a, b) => {
  const [x, y] = [numbers(a), numbers(b)];
  return x[0] - y[0] || x[1] - y[1] || x[2] - y[2];
};
const stable = (version) => !version.split('+')[0].includes('-');
// Cargo's rule: below 1.0 the second number is the major one.
const major = (version) => {
  const [a, b, c] = numbers(version);
  return a ? `${a}` : b ? `0.${b}` : `0.0.${c}`;
};

// What is inside. A package without a source is ours or lies in vendor/ or libraries/.
const crates = read('Cargo.lock')
  .split('[[package]]\n')
  .slice(1)
  .map((block) => {
    const field = (name) => block.match(new RegExp(`^${name} = "(.+)"`, 'm'))?.[1];
    const needs = [...(block.match(/^dependencies = \[\n([^\]]*)/m)?.[1] ?? '').matchAll(/"([^" ]+)(?: ([^" ]+))?[^"]*"/g)];
    return { kind: 'crates.io', name: field('name'), version: field('version'), here: !field('source'), needs };
  });
const crate = (name, version) => crates.find((c) => c.name === name && (!version || c.version === version));
const own = crate('wavepost');
const copied = crates.filter((c) => c.here && read('Cargo.toml').includes(`\n${c.name} = { path = "libraries/`));
const vendored = crates.filter((c) => c.here && c !== own && !copied.includes(c));
for (const c of crates) c.needs = c.needs.map(([, name, version]) => crate(name, version));

const lock = read('web/pnpm-lock.yaml');
const [importers, packages, snapshots] = [/^importers:\n([^]*?)^\S/m, /^packages:\n([^]*?)^\S/m, /^snapshots:\n([^]*)/m].map(
  (part) => lock.match(part)?.[1] ?? '',
);
const npm = [...packages.matchAll(/^ {2}'?(@?[^@'\s]+)@([^':(]+)'?:$/gm)].map(([, name, version]) => ({ kind: 'npm', name, version, needs: [] }));
const pack = (name, version) => npm.find((p) => p.name === name && p.version === version);
const direct = [...importers.matchAll(/^ {6}'?([^':\s]+)'?:\n {8}specifier: .*\n {8}version: ([^(\s]+)/gm)].map(([, name, version]) =>
  pack(name, version),
);
for (const block of snapshots.split(/\n(?= {2}\S)/)) {
  const [, name, version] = block.match(/^ {2}'?(@?[^@'\s]+)@([^':(\s]+)/m) ?? [];
  const needs = [...block.matchAll(/^ {6}'?([^':\s]+)'?: ([^(\s]+)/gm)].map(([, n, v]) => pack(n, v));
  pack(name, version)?.needs.push(...needs.filter(Boolean));
}
// A lock file in a new form must not pass as one without libraries.
const { dependencies, devDependencies } = JSON.parse(read('web/package.json'));
const asked = Object.keys({ ...dependencies, ...devDependencies });
if (crates.length < 100 || direct.length !== asked.length || direct.includes(undefined)) throw new Error('cannot read the lock files');

/** The way from what we ask for to this library, to see whose version has to be raised. */
function through(target) {
  const queue = target.kind === 'npm' ? [...direct] : [...own.needs];
  const from = new Map(queue.map((p) => [p, null]));
  for (const p of queue) for (const n of p.needs) if (!from.has(n)) from.set(n, p), queue.push(n);
  const way = [];
  for (let p = from.get(target); p; p = from.get(p)) way.unshift(p.name);
  return way.length ? `, through ${way.join(' > ')}` : '';
}

/** Every notice about these versions. Two databases often name the same fault, so the second name is left out. */
async function notices(list) {
  const found = [];
  let open = list.map((p) => ({ p, query: { package: { ecosystem: p.kind, name: p.name }, version: p.version } }));
  while (open.length) {
    const part = open.splice(0, 1000);
    const body = JSON.stringify({ queries: part.map((o) => o.query) });
    const { results } = JSON.parse(await ask('https://api.osv.dev/v1/querybatch', body));
    if (results.length !== part.length) throw new Error('api.osv.dev left out a part of the answer');
    results.forEach(({ vulns = [], next_page_token }, i) => {
      for (const { id } of vulns) found.push({ p: part[i].p, id });
      if (next_page_token) open.push({ p: part[i].p, query: { ...part[i].query, page_token: next_page_token } });
    });
  }
  const full = await each(found, async ({ p, id }) => ({ p, ...JSON.parse(await ask(`https://api.osv.dev/v1/vulns/${id}`)) }));
  // RustSec first: it says whether a crate is unmaintained.
  full.sort((a, b) => b.id.startsWith('RUSTSEC') - a.id.startsWith('RUSTSEC'));
  const seen = new Set();
  return full.filter(({ p, id, aliases = [], withdrawn }) => {
    const names = [id, ...aliases].map((name) => `${p.name} ${p.version} ${name}`);
    const again = withdrawn || names.some((name) => seen.has(name));
    if (!again) for (const name of names) seen.add(name);
    return !again;
  });
}

function solution({ p, affected = [] }) {
  const events = affected.filter((a) => a.package.name === p.name).flatMap((a) => (a.ranges ?? []).flatMap((r) => r.events));
  const fixed = events.flatMap((e) => e.fixed ?? []).filter((v) => order(v, p.version) > 0).sort(order)[0];
  if (!fixed) return 'no fixed version yet';
  if (p.kind === 'npm') return `fixed in ${fixed}`;
  if (major(fixed) === major(p.version)) return `cargo update -p ${p.name}@${p.version} --precise ${fixed}`;
  return `fixed in ${fixed}, which is another major version`;
}

async function check() {
  const others = crates.filter((c) => !c.here);
  const names = [...new Set([...others, ...vendored, ...copied].map((c) => c.name))];
  const place = (n) => (n.length < 4 ? `${n.length}/${n.length === 3 ? `${n[0]}/` : ''}` : `${n.slice(0, 2)}/${n.slice(2, 4)}/`);
  const [index, manifests, latest, all] = await Promise.all([
    each(names, async (n) => (await ask(`https://index.crates.io/${place(n)}${n}`)).trim().split('\n').map((line) => JSON.parse(line))),
    each(npm, async (p) => JSON.parse(await ask(`https://registry.npmjs.org/${p.name}/${p.version}`))),
    each(direct, async (p) => JSON.parse(await ask(`https://registry.npmjs.org/${p.name}/latest`)).version),
    notices([...others, ...vendored, ...copied, ...npm]),
  ]);
  const versions = new Map(names.map((name, i) => [name, index[i]]));
  const newest = (name) => versions.get(name).filter((v) => !v.yanked && stable(v.vers)).map((v) => v.vers).sort(order).at(-1);

  const lines = { bad: [], accepted: [], told: [], behind: [] };
  for (const n of all) {
    const kind = n.affected?.find((a) => a.package.name === n.p.name)?.database_specific?.informational;
    const what = { unmaintained: 'not maintained', unsound: 'can break memory', notice: 'notice' }[kind] ?? 'security';
    const text = `${what}: ${n.p.name} ${n.p.version}, ${n.id}, ${n.summary ?? 'no summary'}${through(n.p)}. ${solution(n)}`;
    const known = ACCEPTED.find((a) => a.id === n.id);
    if (known) known.used = true;
    if (known && today < known.until) lines.accepted.push(`${text}. Accepted until ${known.until}: ${known.reason}`);
    else lines[kind === 'notice' ? 'told' : 'bad'].push(text);
  }
  for (const a of ACCEPTED) if (!a.used) lines.told.push(`${a.id} is in the list of accepted notices and no longer needed there`);
  for (const c of others)
    if (versions.get(c.name).find((v) => v.vers === c.version)?.yanked)
      lines.told.push(`taken back by its author: ${c.name} ${c.version}${through(c)}. Newest: ${newest(c.name)}`);
  npm.forEach((p, i) => manifests[i].deprecated && lines.told.push(`deprecated: ${p.name} ${p.version}${through(p)}, "${manifests[i].deprecated}"`));

  const behind = (list, where) => {
    for (const [c, now] of list) if (order(now, c.version) > 0 && major(now) !== major(c.version)) lines.behind.push(`${c.name} ${c.version}, newest ${now} (${where})`);
  };
  const outside = (list) => [...new Set(list)].filter((c) => !c.here).map((c) => [c, newest(c.name)]);
  behind(outside(own.needs), 'Cargo.toml');
  behind(direct.map((p, i) => [p, latest[i]]), 'web/package.json');
  behind(outside(vendored.flatMap((c) => c.needs)).filter(([c]) => !own.needs.includes(c)), 'vendor/');

  const print = (title, list) => console.log(`${title}: ${list.length || 'none'}${list.map((line) => `\n  ${line}`).join('')}`);
  console.log(`${others.length} crates, ${vendored.length} crates in vendor/, ${npm.length} npm packages`);
  const commit = read('vendor/README.md').match(/commit `(\w{12})/)[1];
  const base = crate('whatsapp-rust').version;
  console.log(`WhatsApp library: whatsapp-rust ${base} at commit ${commit}, newest release ${newest('whatsapp-rust')}`);
  for (const c of vendored) if (c.version !== base || newest(c.name) !== newest('whatsapp-rust')) console.log(`  ${c.name} ${c.version}, newest ${newest(c.name)}`);
  for (const c of copied) console.log(`Our copy with a change: ${c.name} ${c.version}, newest ${newest(c.name)}`);
  print('Has to be solved', lines.bad);
  print('Accepted for now', lines.accepted);
  print('Good to know', lines.told);
  print('A major version behind', lines.behind);
  return lines.bad.length ? 1 : 0;
}

try {
  process.exitCode = await check();
} catch (error) {
  console.error(`could not check: ${error.message}`);
  // The other questions are still open, and their answers change nothing.
  process.exit(2);
}

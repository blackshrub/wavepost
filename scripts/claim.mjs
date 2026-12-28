// Says whether "the most capable self-hosted WhatsApp gateway" is true today. Needs no packages and no network.
//
//   node scripts/claim.mjs TESTLOG...
//
// A TESTLOG holds what `cargo test` printed: lines such as "test people::a_status_goes_to_its_audience ... ok".
// The three conditions:
//   1  docs/complaints.json answers every issue of the other gateways, and no answer is "open"
//   2  the tables of routes (docs/switch/routes, docs/parity.md) and of features (docs/switch/features.tsv) show
//      nothing that WavePost lacks
//   3  each line that WavePost answers has a test that stands as "ok" in the logs, and each table names what was read
// With CLAIM_MAP=1 it also prints which test calls which operation.
// It prints a count for each table, then each line that fails and why. It ends with 1 when anything fails.
// Not checked here: that the release people download is this version. Run it with the logs of the release commit.

import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = new URL('../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const has = (path) => existsSync(new URL(path, root));
const list = (path, end) => readdirSync(new URL(path, root)).filter((name) => name.endsWith(end)).sort();
const ISSUES = 5348;
const GATEWAYS = ['waxum', 'openwa', 'waha', 'evolution', 'wppconnect', 'gowa', 'wuzapi', 'evo-go'];
const failed = [];
const counts = [];
const fail = (table, row, why) => failed.push(`${table}: ${row}: ${why}`);

// The logs. A test that failed in one of them does not count, also when another log has it as ok.
const logs = process.argv.slice(2);
if (!logs.length) {
  console.error('usage: node scripts/claim.mjs TESTLOG...');
  process.exit(2);
}
const results = new Map();
for (const log of logs) {
  for (const [, name, result] of readFileSync(log, 'utf8').matchAll(/^test (\S+)(?: - should panic)? \.\.\. (\w+)/gm)) {
    // A test that needs a server is "ignored" in one log and "ok" in the log of scripts/try-servers.sh.
    if (results.get(name) !== 'FAILED' && !(result === 'ignored' && results.has(name))) results.set(name, result);
  }
}
// A table may leave out the module when the name is unique: a_status_goes_to_its_audience.
const byEnd = Map.groupBy(results.keys(), (name) => name.split('::').at(-1));
const nameOf = (name) => {
  const found = byEnd.get(name.split('::').at(-1))?.filter((full) => full === name || full.endsWith(`::${name}`)) ?? [];
  return found.length === 1 ? found[0] : undefined;
};
const ok = (name) => results.get(name) === 'ok';
// An answer to a complaint carries only the name of its test. When two tests share that name, both have to pass.
const bothOk = (name) => byEnd.get(name)?.every(ok) ?? false;

// The operations, under the names that the program and its tests use: messages.send_text.
const { areas } = JSON.parse(read('site/public/operations.json'));
const words = Object.keys(areas).sort((a, b) => b.length - a.length);
const ops = new Map(Object.values(areas).flat().map((op) => {
  const area = words.find((word) => op.id.startsWith(`${word}_`));
  const shape = new RegExp(`^${op.path.replace(/[.+]/g, '\\$&').replace(/\{\w+\}/g, '[^/]+')}$`);
  return [`${area}.${op.id.slice(area.length + 1)}`, { ...op, shape }];
}));

// What a piece of test code calls: by name, in a loop, through MCP, or by verb and route.
const called = (text) => {
  const found = new Set();
  const route = (verb, path) => {
    for (const [name, op] of ops) if (op.verb === verb && op.shape.test(path)) found.add(name);
  };
  for (const [, helper, name] of text.matchAll(/\b(\w+)\(\s*"(\w+\.\w+)"/g)) {
    if (!['insert', 'contains', 'find'].includes(helper) && ops.has(name)) found.add(name);
  }
  for (const [, id] of text.matchAll(/"name":\s*"(\w+)"/g)) {
    for (const [name, op] of ops) if (op.id === id) found.add(name);
  }
  const loop = (at) => [...text.slice(text.slice(0, at).lastIndexOf('for '), at).matchAll(/"(\w+)"/g)].map(([, word]) => word);
  for (const each of text.matchAll(/\bcall\(\s*&format!\("(\w+)\.\{(\w+)\}"\)/g)) {
    for (const word of loop(each.index)) if (ops.has(`${each[1]}.${word}`)) found.add(`${each[1]}.${word}`);
  }
  for (const each of text.matchAll(/"(\/v1\/[^"\s]*\/)\{\w*\}"/g)) {
    const verb = text.slice(each.index, each.index + 200).match(/"(GET|POST|PUT|PATCH|DELETE)", &path/)?.[1];
    for (const word of loop(each.index)) route(verb, each[1] + word.replaceAll('_', '-'));
  }
  for (const each of text.matchAll(/"[^"\s]*?(\/v1\/[^"\s?]*)[^"\n]*"/g)) {
    const before = text.slice(Math.max(0, each.index - 160), each.index);
    const verb = [...before.matchAll(/"(GET|POST|PUT|PATCH|DELETE)"|\.(get|post|put|patch|delete)\(/g)].at(-1);
    if (verb) route(verb[1] ?? verb[2].toUpperCase(), each[1].replace(/\{[^}]*\}/g, 'x'));
  }
  return found;
};

// The tests in tests/it, each with the helpers that it uses, also those of another file: automation::every_operation(...).
const functions = new Map();
for (const file of list('tests/it/', '.rs')) {
  const text = read(`tests/it/${file}`).replace(/^\s*\/\/.*$/gm, '');
  for (const [body, marks, name] of text.matchAll(/((?:^#\[.*\]\n)*)^(?:pub(?:\(\w+\))? )?(?:async )?fn (\w+)[\s\S]*?^\}/gm)) {
    functions.set(`${file.slice(0, -3)}::${name}`, { body, isTest: /^#\[(tokio::)?test\b/m.test(marks) });
  }
}
const tests = new Map();
for (const [name, { isTest }] of functions) {
  if (!isTest) continue;
  const used = new Set([name]);
  for (const one of used) {
    const here = one.split('::')[0];
    for (const [, there, helper] of functions.get(one).body.matchAll(/(?:\b(\w+)::)?\b(\w+)\(/g)) {
      const full = `${there ?? here}::${helper}`;
      if (functions.has(full) && !functions.get(full).isTest) used.add(full);
    }
  }
  const body = [...used].map((one) => functions.get(one).body).join('\n');
  tests.set(name, { body, calls: called(body) });
}
const provenBy = (want) => {
  const all = [...tests].filter(([name, test]) => want(test, name)).map(([name]) => name);
  if (!all.length) return 'no test calls it';
  return all.some(ok) ? '' : `no "ok" in the logs for ${all.slice(0, 3).join(', ')}`;
};
const opProof = new Map([...ops.keys()].map((name) => [name, provenBy(({ calls }) => calls.has(name))]));

// A setting, an address, a command or a page.
const settings = new Set(`${read('src/settings.rs')}\n${read('docs/settings.md')}`.match(/WAVEPOST_[A-Z0-9_]+/g));
const addresses = new Set([...['http', 'web', 'oauth', 'mcp/mod', 'gowa/devices'].map((file) => read(`src/${file}.rs`)).join('\n').matchAll(/"(\/[^"\s]*)"/g)].map(([, path]) => path));
for (const { path } of ops.values()) addresses.add(path);
const commands = read('src/cli.rs') + read('src/main.rs');
const exists = (way) => {
  if (way === 'always') return true; // WavePost does it by itself, without a setting.
  if (way.startsWith('WAVEPOST_')) return settings.has(way);
  if (way.startsWith('/')) return addresses.has(way) || addresses.has(way.replace(/(.)\/$/, '$1'));
  if (way.startsWith('wavepost ')) return commands.includes(`"${way.split(' ')[1]}"`);
  return /^(docs|integrations|clients)\//.test(way) && has(way.split('#')[0]);
};
const wayProof = (way) => {
  // tests/it/backup.rs calls what these commands call.
  const inside = { 'wavepost backup': /\bmake\(/, 'wavepost restore': /\brestore\(/ }[way];
  if (inside) return provenBy(({ body }, name) => name.startsWith('backup::') && inside.test(body));
  if (way.startsWith('wavepost ')) return provenBy(({ body }) => body.includes(`"${way.split(' ')[1]}"`));
  // A test may join the address from parts: "shop/bridge?token=...".
  const path = way.replace(/[.+]/g, '\\$&').replace(/\{\w+\}/g, '[^/"\\s]+').replace(/^\/v1\/devices\//, '["/]');
  const shape = new RegExp(`${path}["?#/]`);
  return provenBy(({ body }) => shape.test(body));
};

if (process.env.CLAIM_MAP) for (const [name, { calls }] of tests) for (const one of calls) console.log(`map ${one} ${name} ${results.get(name)}`);

// 1. The complaints.
if (!has('docs/complaints.json')) fail('docs/complaints.json', 'the file', 'is not there yet');
else {
  const { projects, troubles } = JSON.parse(read('docs/complaints.json'));
  const issues = Object.values(projects).reduce((sum, project) => sum + project.read, 0);
  const answered = new Set(troubles.flatMap(({ issues: of }) => Object.entries(of).flatMap(([project, ids]) => ids.map((id) => `${project} ${id}`))));
  const states = Map.groupBy(troubles, ({ state }) => state);
  counts.push(`docs/complaints.json: ${troubles.length} answers for ${answered.size} issues (${[...states].map(([state, all]) => `${state} ${all.length}`).join(', ')}), ${issues} issues read`);
  if (issues < ISSUES) fail('docs/complaints.json', 'the issues', `${issues} read, not ${ISSUES}`);
  for (const { id, state, answer, tests: named = [] } of troubles) {
    if (state !== 'done' && state !== 'outside') fail('docs/complaints.json', id, `is ${state}`);
    else if (!answer) fail('docs/complaints.json', id, `is ${state} without a reason`);
    for (const name of named) if (!bothOk(name)) fail('docs/complaints.json', id, `no "ok" in the logs for ${name}`);
  }
}

// 2 and 3. The routes. scripts/routes.mjs knows what a good table is, so it looks first.
const checked = spawnSync(process.execPath, [fileURLToPath(new URL('scripts/routes.mjs', root)), '--check'], { encoding: 'utf8' });
for (const line of checked.stdout.split('\n')) if (/^(wrong|no test): /.test(line)) fail('scripts/routes.mjs --check', ...line.split(/: (.*)/));
if (checked.status && !failed.length) fail('scripts/routes.mjs --check', 'the script', checked.stderr.trim().split('\n').at(-1));
for (const file of list('docs/switch/routes/', '.tsv')) {
  const kinds = {};
  let bad = 0;
  for (const line of read(`docs/switch/routes/${file}`).split('\n')) {
    const [route, kind, answer = '', note = ''] = line.split('\t');
    if (!line || line.startsWith('# ') || route === 'route') continue;
    kinds[kind] = (kinds[kind] ?? 0) + 1;
    const ours = answer.split(',').filter(Boolean);
    let why = [];
    if (kind === 'op') why = ours.map((one) => [one, opProof.has(one) ? opProof.get(one) : 'is no operation']);
    else if (kind === 'way') why = ours.map((one) => [one, wayProof(one)]);
    else if (kind === 'forbidden' || kind === 'inner') why = note ? [] : [[kind, 'needs a reason']];
    else why = [[kind || 'no kind', 'WavePost lacks it']];
    why = why.filter(([, reason]) => reason);
    if (why.length) bad += 1;
    for (const [one, reason] of why) fail(file, route, `${one}: ${reason}`);
  }
  counts.push(`docs/switch/routes/${file}: ${told(kinds)}, ${bad} fail`);
}
function told(kinds) {
  return `${Object.values(kinds).reduce((sum, one) => sum + one, 0)} lines (${Object.entries(kinds).map(([kind, count]) => `${kind} ${count}`).join(', ')})`;
}

// GOWA. This test calls each route, compares the answer with GOWA's own contract, and compares its list with the page.
const CONTRACT = 'gowa::every_path_answers_as_in_the_contract';
const parity = [...read('docs/parity.md').matchAll(/^- \[(.)\] `([A-Z]+ \/\S*)`/gm)];
for (const [, tick, route] of parity) if (tick !== 'x') fail('docs/parity.md', route, 'has no tick');
if (!ok(CONTRACT)) fail('docs/parity.md', `all ${parity.length} routes`, `no "ok" in the logs for ${CONTRACT}`);
const total = Number(read('docs/parity.md').match(/: (\d+) in total/)?.[1]);
if (total !== parity.length) fail('docs/parity.md', 'the page', `says ${total} routes and has ${parity.length}`);
counts.push(`docs/parity.md: ${parity.length} routes, ${parity.filter(([, tick]) => tick !== 'x').length} without a tick`);

// The features.
const FEATURES = 'docs/switch/features.tsv';
const HEAD = 'area\tfeature\tgateways\tkind\twavepost\ttest\tnote';
if (!has(FEATURES)) fail(FEATURES, 'the file', 'is not there');
else {
  const kinds = {};
  const seen = new Set();
  const versions = new Set();
  let bad = 0;
  read(FEATURES).split('\n').forEach((line, index) => {
    const version = line.match(/^# (\S+): .*\b[0-9a-f]{7,40}\b.*\d{4}-\d\d-\d\d$/);
    if (version) versions.add(version[1]);
    if (line.startsWith('# left: ')) fail(FEATURES, 'not read yet', line.slice(8));
    if (!line || line.startsWith('#') || line === HEAD) return;
    const why = [];
    const cells = line.split('\t');
    if (cells.length !== 7) why.push(`line ${index + 1} has ${cells.length} columns, not 7`);
    const [area, feature, gateways = '', kind, answer = '', named = '', note = ''] = cells;
    kinds[kind] = (kinds[kind] ?? 0) + 1;
    if (seen.has(`${area}/${feature}`)) why.push('stands twice');
    seen.add(`${area}/${feature}`);
    for (const one of gateways.split(',')) if (!GATEWAYS.includes(one)) why.push(`"${one}" is no gateway`);
    const ours = answer.split(',').filter(Boolean);
    const proofs = named.split(',').filter(Boolean);
    if (kind === 'op' || kind === 'way') {
      if (!ours.length) why.push('names nothing of WavePost');
      if (!proofs.length) why.push('names no test');
      const full = proofs.map((name) => nameOf(name));
      proofs.forEach((name, at) => {
        if (!ok(full[at])) why.push(full[at] ? `${name} is "${results.get(full[at])}" in the logs` : `${name} is not in the logs, or not unique`);
      });
      for (const one of ours) {
        // An operation has to be called by one of the tests named in its line. A line may add a setting to it.
        if (ops.has(one)) {
          if (!full.some((name) => tests.get(name)?.calls.has(one))) why.push(`none of its tests calls ${one}`);
        } else if (!exists(one)) why.push(`${one} does not exist`);
      }
      if (kind === 'op' && !ours.some((one) => ops.has(one))) why.push('names no operation');
    } else if (kind === 'forbidden' || kind === 'inner') {
      if (!note) why.push(`${kind} needs a reason`);
    } else if (kind === 'left out') {
      // The one thing that WavePost refuses to do. A second one is a missing feature.
      if (!feature.startsWith('Fake reply') || !note) why.push(`WavePost lacks it. ${note}`);
    } else if (kind === 'missing') why.push(`WavePost lacks it. ${note}`);
    else why.push(`"${kind}" is no kind`);
    if (why.length) bad += 1;
    for (const one of why) fail(FEATURES, `${area}, ${feature}`, one);
  });
  for (const one of GATEWAYS) if (!versions.has(one)) fail(FEATURES, one, 'no line "# gateway: version, commit, date" says what was read');
  counts.push(`${FEATURES}: ${told(kinds)}, ${bad} fail`);
}

// The words themselves. They may stand in public text only while everything above holds.
const CLAIM = /most\s+capable|paling\s+mampu|mais\s+capaz|más\s+capaz/i;
const pages = (path) => readdirSync(new URL(path, root), { withFileTypes: true }).flatMap((entry) => {
  if (['node_modules', 'dist', '.astro', 'target'].includes(entry.name)) return [];
  if (entry.isDirectory()) return pages(`${path}${entry.name}/`);
  return /\.(md|mdx|astro|html|json|ts|tsx|js|mjs|txt|toml|py)$/.test(entry.name) ? [`${path}${entry.name}`] : [];
});
const holds = !failed.length;
const saying = ['README.md', ...['docs/', 'site/', 'clients/', 'integrations/'].filter(has).flatMap(pages)].filter((path) => CLAIM.test(read(path)));
if (!holds) for (const path of saying) fail(path, 'the claim', 'says "most capable" while a condition is not met');

console.log(`${logs.length} logs: ${[...results.values()].filter((result) => result === 'ok').length} of ${results.size} tests ok`);
for (const line of counts) console.log(line);
for (const line of failed) console.log(`fails: ${line}`);
console.log(holds ? `The claim holds. It stands in ${saying.length} files.` : `The claim does not hold: ${failed.length} failures.`);
process.exitCode = holds ? 0 : 1;

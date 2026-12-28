// Checks the tables in docs/switch/routes and makes the public pages from them.
//
//   node scripts/routes.mjs           check the tables and write docs/routes.md and docs/switch/*.md
//   node scripts/routes.mjs --check   check the tables, and that the pages are what the tables say
// The part "At a glance" of each page comes from docs/comparison.md.
//
// A table has one line for each route of another gateway: route, kind, wavepost, note. The kinds:
//   op         one or more operations of WavePost do it, as listed in site/public/operations.json
//   way        a setting, an address or a command of WavePost does it
//   forbidden  WhatsApp does not let a linked device do it
//   inner      WavePost has nothing like it: a part of how that gateway is built, or plugins
// It ends with 1 when a line does not fit, when a page differs, or when an operation in the tables has no test.

import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';

const root = new URL('../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const list = (path, end) => readdirSync(new URL(path, root)).filter((name) => name.endsWith(end)).sort();
const check = process.argv.includes('--check');
const wrong = [];

// The operations, under the names that the program and its tests use: messages.send_text.
const { areas } = JSON.parse(read('site/public/operations.json'));
const words = Object.keys(areas).sort((a, b) => b.length - a.length);
const ops = new Map();
for (const op of Object.values(areas).flat()) {
  const area = words.find((word) => op.id.startsWith(`${word}_`));
  if (!area) wrong.push(`site/public/operations.json: ${op.id} is in no area`);
  else ops.set(`${area}.${op.id.slice(area.length + 1)}`, { ...op, area });
}

// Everything else a line may point at.
const settings = new Set(`${read('src/settings.rs')}\n${read('docs/settings.md')}`.match(/WAVEPOST_[A-Z0-9_]+/g));
const addresses = new Set([...['http', 'web', 'mcp/mod', 'gowa/devices'].map((file) => read(`src/${file}.rs`)).join('\n').matchAll(/"(\/[^"\s]*)"/g)].map((found) => found[1]));
for (const op of ops.values()) addresses.add(op.path);
const commands = `${read('src/cli.rs')}\n${['move', 'practice', 'settings', 'install'].map((name) => read(`docs/${name}.md`)).join('\n')}`;
const exists = (way) => {
  if (way.startsWith('WAVEPOST_')) return settings.has(way);
  if (way.startsWith('/')) return addresses.has(way) || addresses.has(way.replace(/(.)\/$/, '$1'));
  if (way.startsWith('wavepost ')) return commands.includes(way);
  const [page, anchor] = way.split('#');
  if (!page.endsWith('.md') || !existsSync(new URL(page, root))) return false;
  const headings = [...read(page).matchAll(/^#+ (.+)$/gm)].map(([, text]) =>
    text.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').trim().replaceAll(' ', '-'));
  return !anchor || headings.includes(anchor);
};

// The tables.
const gateways = list('docs/switch/routes/', '.tsv').map((file) => {
  const path = `docs/switch/routes/${file}`;
  const gateway = { id: file.slice(0, -4), rows: [] };
  const seen = new Set();
  read(path).split('\n').forEach((line, index) => {
    const at = `${path}:${index + 1}`;
    if (line.startsWith('# ')) {
      const [, key, value] = line.match(/^# (\w+): (.+)$/) ?? [];
      return key ? void (gateway[key] = value) : void wrong.push(`${at}: not "# key: value"`);
    }
    if (!line || line === 'route\tkind\twavepost\tnote') return;
    const cells = line.split('\t');
    if (cells.length !== 4) return void wrong.push(`${at}: ${cells.length} columns, not 4`);
    const [route, kind, answer, note] = cells;
    const ours = answer.split(',').filter(Boolean);
    if (!/^(GET|POST|PUT|PATCH|DELETE|ALL) \/\S*$/.test(route)) wrong.push(`${at}: "${route}" is no route`);
    if (seen.has(route)) wrong.push(`${at}: ${route} stands twice`);
    seen.add(route);
    if (kind === 'op' || kind === 'way') {
      if (!ours.length) wrong.push(`${at}: ${route} names nothing of WavePost`);
      for (const one of ours) {
        if (kind === 'op' ? !ops.has(one) : !exists(one)) wrong.push(`${at}: ${one} does not exist`);
      }
    } else if (kind === 'forbidden' || kind === 'inner') {
      if (ours.length || !note) wrong.push(`${at}: ${kind} needs a note and no name`);
    } else wrong.push(`${at}: "${kind}" is no kind`);
    for (const [, name, area] of note.matchAll(/`((\w+)\.\w+)`/g)) {
      if (words.includes(area) && !ops.has(name)) wrong.push(`${at}: ${name} in the note does not exist`);
    }
    gateway.rows.push({ route, kind, ours, note });
  });
  for (const key of ['name', 'source', 'commit', 'date', 'counted']) {
    if (!gateway[key]) wrong.push(`${path}: no line "# ${key}: ..."`);
  }
  return gateway;
});

// A test uses an operation when it calls it by name, through a helper or in a loop, or asks for its verb and route.
const tested = new Set();
const routes = [...ops].map(([name, op]) =>
  [name, op.verb, new RegExp(`^${op.path.replace(/[.+]/g, '\\$&').replace(/\{\w+\}/g, '[^/]+')}$`)]);
for (const file of list('tests/it/', '.rs')) {
  const text = read(`tests/it/${file}`).replace(/^\s*\/\/.*$/gm, '');
  for (const [, helper, name] of text.matchAll(/\b(\w+)\(\s*"(\w+\.\w+)"/g)) {
    if (!['insert', 'contains', 'find'].includes(helper)) tested.add(name);
  }
  // A loop such as `for name in ["pin", "unpin"] { api.call(&format!("messages.{name}"), ...) }`.
  for (const found of text.matchAll(/\bcall\(\s*&format!\("(\w+)\.\{(\w+)\}"\)/g)) {
    const loop = text.slice(0, found.index).lastIndexOf('for ');
    for (const [, word] of text.slice(loop, found.index).matchAll(/"(\w+)"/g)) tested.add(`${found[1]}.${word}`);
  }
  // The same through MCP, where the name is messages_send_text.
  for (const [, id] of text.matchAll(/"name":\s*"(\w+)"/g)) {
    for (const [name, op] of ops) if (op.id === id) tested.add(name);
  }
  // The same with a route: `for kind in ["video", "voice"] { let path = format!("/v1/devices/shop/status/{kind}"); ... "POST", &path`.
  for (const found of text.matchAll(/"(\/v1\/[^"\s]*\/)\{\w*\}"/g)) {
    const loop = text.slice(0, found.index).lastIndexOf('for ');
    const verb = text.slice(found.index, found.index + 200).match(/"(GET|POST|PUT|PATCH|DELETE)", &path/)?.[1];
    for (const [, word] of text.slice(loop, found.index).matchAll(/"(\w+)"/g)) {
      for (const [name, way, shape] of routes) {
        if (way === verb && shape.test(found[1] + word.replaceAll('_', '-'))) tested.add(name);
      }
    }
  }
  for (const found of text.matchAll(/"[^"\s]*?(\/v1\/[^"\s?]*)[^"\n]*"/g)) {
    const before = text.slice(Math.max(0, found.index - 160), found.index);
    const verb = [...before.matchAll(/"(GET|POST|PUT|PATCH|DELETE)"|\.(get|post|put|patch|delete)\(/g)].at(-1);
    if (!verb) continue;
    const path = found[1].replace(/\{[^}]*\}/g, 'x');
    for (const [name, way, shape] of routes) {
      if (way === (verb[1] ?? verb[2].toUpperCase()) && shape.test(path)) tested.add(name);
    }
  }
}
const used = new Set(gateways.flatMap(({ rows }) => rows.filter(({ kind }) => kind === 'op').flatMap(({ ours }) => ours)));
const untested = [...used].filter((name) => ops.has(name) && !tested.has(name)).sort();

// The pages.
const TOPICS = {
  devices: 'Numbers', messages: 'Messages', chats: 'Chats', contacts: 'Contacts', groups: 'Groups', communities: 'Communities',
  channels: 'Channels', status: 'Status', calls: 'Calls', labels: 'Labels', profile: 'Profile', privacy: 'Privacy',
  business: 'Business and catalog', cloud: 'Official Cloud API', webhooks: 'Webhooks', events: 'Live events', blasts: 'Blasts', follow_ups: 'Follow-ups', codes: 'Login codes',
  schedules: 'Planned messages', templates: 'Templates', rules: 'Rules', bots: 'Bots', chatwoot: 'Chatwoot', media: 'Files',
  keys: 'Keys', proxies: 'Proxies', server: 'Server',
};
const topic = ({ kind, ours: [first] }) => {
  if (kind === 'op') return ops.get(first)?.area ?? 'server';
  if (first === '/v1/events') return 'events';
  return { cloud: 'cloud', call: 'calls', chatwoot: 'chatwoot' }[first?.split('/')[1]] ?? 'server';
};
const title = (area) => TOPICS[area] ?? (area[0].toUpperCase() + area.slice(1)).replaceAll('_', ' ');
const cell = (text) => text.replaceAll('|', '\\|');
const right = ({ kind, ours }) => ours.map((one) => {
  if (kind !== 'op') return one.endsWith('.md') || one.includes('.md#') ? `[${one}](../../${one})` : `\`${one}\``;
  const op = ops.get(one);
  return op ? `[\`${op.verb} ${op.path}\`](https://wavepost.dev/api#${op.id})` : one;
}).join('<br>') || 'Not possible';
const number = (count) => count.toLocaleString('en-US');
const count = ({ rows }, kind) => rows.filter((row) => row.kind === kind).length;
const version = ({ version: at, commit, date }) => `${at ? `version ${at}, ` : ''}commit ${commit} of ${date}`;
const REPORT = 'https://github.com/blackshrub/wavepost/issues/new';
const MADE = '<!-- Made by scripts/routes.mjs from docs/switch/routes. Change the table there and run the script. -->\n\n';

// What differs, read from the tables of docs/comparison.md, so that no figure stands in two places.
const rowsOf = (heading) => read('docs/comparison.md').split(`\n## ${heading}\n`)[1].split('\n## ')[0].split('\n')
  .filter((line) => line.startsWith('|') && !line.startsWith('| ---')).map((line) => line.slice(1, -1).split('|').map((text) => text.trim().replaceAll('**', '')));
// A page that lists the routes of another gateway that WavePost answers itself. A test calls each of them.
const native = (id) => {
  const page = `docs/${id}.md`;
  if (!existsSync(new URL(page, root))) return new Set();
  return new Set([...read(page).matchAll(/^- \[x\] `([A-Z]+ \/\S*)`/gm)].map(([, route]) => route));
};
const [heads, ...facts] = rowsOf('Side by side');
const measured = rowsOf('Measured');
const GLANCE = ['Version', 'Runs beside it', 'Works without registering online', 'A plain send after a crash', 'Failed webhook', 'Signed webhooks', 'Limit on new chats', 'Send with an idempotency key'];
// Those that `wavepost move` reads, and the engines that keep keys it can read. See docs/move.md.
const MOVES = ['evolution-api', 'evolution-go', 'wuzapi', 'waha', 'openwa'];
const ENGINES = {"waha": "NOWEB or GOWS", "openwa": "Baileys"};
// Nothing but a browser. Their numbers come with everything around them, and one QR code links each.
const BROWSERS = ['wppconnect'];
const glance = ({ id, name }) => {
  const at = heads.findIndex((head) => head.toLowerCase() === name.toLowerCase());
  const [ours, theirs] = ['WavePost', name].map((who) => measured.find(([row]) => row.toLowerCase().startsWith(who.toLowerCase())));
  if (at < 0 || !theirs) return void wrong.push(`docs/comparison.md: ${name} is missing in a table`);
  let part = `\n## At a glance\n\n| | ${name} | WavePost |\n| --- | --- | --- |\n`;
  for (const fact of GLANCE) {
    const row = facts.find(([head]) => head === fact);
    if (row) part += `| ${fact} | ${row[at]} | ${row[1]} |\n`;
    else wrong.push(`docs/comparison.md: no row "${fact}"`);
  }
  part += `| Memory at rest | ${theirs[1]} | ${ours[1]} |\n| First answer after a start | ${theirs[3]} | ${ours[3]} |\n`;
  part += `\nHow each line was read or measured stands in [the comparison](../comparison.md), with everything else the two can do.\n\n`;
  return part + (MOVES.includes(id)
    ? `**Your numbers move without a new QR code${ENGINES[id] ? ` when they run on ${ENGINES[id]}` : ''}.** \`wavepost move\` reads them from ${name}, with their chats, contacts and webhooks.${ENGINES[id] ? ' With an engine that runs a browser each number needs one QR code, and the rest comes along.' : ''} [How it goes](../move.md).\n`
    : BROWSERS.includes(id)
    ? `**One QR code for each number.** A browser keeps its keys to itself. \`wavepost move\` brings the names, webhooks and proxies from the folder of ${name}. [How it goes](../move.md).\n`
    : `**Your numbers** link again with a QR code today. [Moving them without one](../move.md) comes next.\n`);
};

const pageOf = (gateway) => {
  const { id, name, source, rows, counted } = gateway;
  const [op, way, forbidden, inner] = ['op', 'way', 'forbidden', 'inner'].map((kind) => count(gateway, kind));
  let page = `${MADE}# From ${name} to WavePost\n\n`;
  page += `[${name}](${source}) has ${number(rows.length)} routes. For ${number(op)} of them WavePost has an operation`;
  page += way ? `, and for ${way} another way, such as an address or a command.` : '.';
  if (forbidden) page += ` WhatsApp itself no longer allows ${forbidden} of them.`;
  if (inner) page += ` The other ${inner} ${inner === 1 ? 'has' : 'have'} [no counterpart](#no-counterpart-in-wavepost).`;
  page += `\n${glance(gateway) ?? ''}`;
  page += `\n## Route by route\n\nCounted: ${counted}, in ${version(gateway)}. The WavePost side follows the main branch, so an operation can be newer than the last release.\n\n`;
  const kept = native(id);
  if (kept.size) page += `**The ${kept.size} routes most apps use answer here under the address they have in ${name}${id === 'openwa' ? ', behind `/openwa`' : ''}** and are marked "same address" below. [What stays the same](../${id}.md). For the others:\n\n`;
  page += `Names of fields and the shape of an answer differ. Follow a link to see the fields. Where we know that a part is missing in WavePost, the note says so.\n`;
  page += `Found a mistake? [Open an issue](${REPORT}) with the route, or correct [the table](routes/${id}.tsv).\n`;
  const same = rows.filter(({ kind }) => kind !== 'inner');
  const order = [...Object.keys(TOPICS), ...words];
  const topics = [...new Set(same.map(topic))].sort((a, b) => order.indexOf(a) - order.indexOf(b));
  for (const area of topics) {
    const part = same.filter((row) => topic(row) === area);
    const notes = part.some(({ note }) => note);
    page += `\n## ${title(area)}\n\n| ${name} | WavePost |${notes ? ' Note |' : ''}\n| --- | --- |${notes ? ' --- |' : ''}\n`;
    for (const row of part) page += `| \`${cell(row.route)}\` | ${kept.has(row.route) ? 'Same address, or ' : ''}${cell(right(row))} |${notes ? ` ${cell(row.note)} |` : ''}\n`;
  }
  if (inner) {
    page += `\n## No counterpart in WavePost\n\nWavePost has nothing like these routes.${rows.some(({ note }) => note.includes('plugin')) ? ` Do you use a plugin of ${name}? See whether a webhook or a bot can do its work before you switch.` : ` They belong to the way ${name} is built.`}\n\n| ${name} | What it is |\n| --- | --- |\n`;
    for (const { route, note } of rows.filter(({ kind }) => kind === 'inner')) page += `| \`${cell(route)}\` | ${cell(note)} |\n`;
  }
  return page;
};

const all = gateways.reduce((sum, { rows }) => sum + rows.length, 0);
let index = `${MADE}# Every route of other gateways, and what does the same in WavePost\n\n`;
index += `You use another gateway and want to know what a switch means for your code? Pick yours. Its page lists each of its routes and the one to call in WavePost.\n\n`;
index += `| Gateway | Routes | An operation | Another way | WhatsApp forbids it | No counterpart | Read in |\n| --- | --- | --- | --- | --- | --- | --- |\n`;
for (const gateway of gateways) {
  const kinds = ['op', 'way', 'forbidden', 'inner'].map((kind) => count(gateway, kind)).join(' | ');
  index += `| [${gateway.name}](switch/${gateway.id}.md) | ${gateway.rows.length} | ${kinds} | ${version(gateway)} |\n`;
}
index += `\nThat is ${number(all)} routes. GOWA is not in this table: WavePost answers [its routes](parity.md) as they are, so your code can stay.\n\n`;
index += `## How it was counted\n\n`;
index += `We read the source of each gateway at the commit in the table, and took every route it declares. A route counts once for each verb and path. No gateway was run for this, so a line says what a route is for, not how well it works there.\n\n`;
index += `- **An operation**: one or more operations of WavePost give you the same result. Fields and answers have other names.\n`;
index += `- **Another way**: an address such as \`/metrics\`, a setting or a command does it.\n`;
index += `- **WhatsApp forbids it**: a linked device cannot do this any more.\n`;
index += `- **No counterpart**: WavePost has nothing like it. Most of these belong to the way that gateway is built, such as the files of its console. OpenWA and WAHA also load plugins, code of others that runs inside the gateway. WavePost does not.\n\n`;
index += `\`node scripts/routes.mjs --check\` compares these pages with [the tables](switch/routes), and looks up each operation in the list of the API and in the tests.\n\n`;
index += `## Something wrong or out of date?\n\n[Open an issue](${REPORT}) with the gateway and the route, or send a correction of its table. The other projects keep moving, and we would like to be told.\n`;

const pages = new Map([['docs/routes.md', index], ...gateways.map((gateway) => [`docs/switch/${gateway.id}.md`, pageOf(gateway)])]);
for (const [path, text] of pages) {
  if (!check) writeFileSync(new URL(path, root), text);
  else if (!existsSync(new URL(path, root)) || read(path) !== text) wrong.push(`${path}: differs from the tables. Run node scripts/routes.mjs`);
}

for (const gateway of gateways) {
  const kinds = ['op', 'way', 'forbidden', 'inner'].map((kind) => `${kind} ${count(gateway, kind)}`).join(', ');
  console.log(`${gateway.id}: ${gateway.rows.length} routes (${kinds})`);
}
console.log(`${all} routes, ${used.size} operations of ${ops.size}, ${untested.length} of them without a test`);
for (const name of untested) console.log(`no test: ${name}`);
for (const line of wrong) console.log(`wrong: ${line}`);
process.exitCode = wrong.length || untested.length ? 1 : 0;

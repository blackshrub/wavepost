// Reads the requests in a log or in code, finds whose routes they are, and says what WavePost has for each. It runs in the
// browser of the visitor, so nothing they paste goes anywhere. The page shows its example with the same functions.

/** One route of another gateway: verb, path, how we answer it, ours as [verb and path, link], and what to know. */
export type Row = [verb: string, path: string, kind: 'same' | 'new' | 'none', ours: [string, string?][], note?: string];
export interface Gateway { id: string; name: string; read: string; moves: boolean; engine?: string; rows: Row[] }
export interface Asked { verb?: string; path: string; times: number }
export interface Fit { gateway: Gateway; sure: boolean; found: { row: Row; times: number }[]; strange: Asked[] }

const VERBS = 'GET|POST|PUT|PATCH|DELETE';
const PLAIN = new RegExp(`\\b(${VERBS})\\b["'\`]?[\\s,:]*["'\`]?((?:https?://[^\\s"'\`/]+|\\$?\\{[^}\\s]+\\})?/[^\\s"'\`,)|]*)`, 'g');
const METHOD = new RegExp(`"(?:request_?)?(?:method|verb)"\\s*:\\s*"(${VERBS})"`, 'i');
const TARGET = /"(?:request_?)?(?:uri|url|path|target)"\s*:\s*"([^"]+)"/i;
const TEXT = /(["'`])(?:f?(?:https?:\/\/[^/"'`\s]+|\$?\{[^}]+\}))?(\/[^"'`\s]*)\1/g;
const BARE = /https?:\/\/[^\s"'`/]+(\/[^\s"'`]*)/g;
const NAMED = new RegExp(`\\.(${VERBS.toLowerCase()})\\s*(?:<[^>]*>)?\\($|["'\`](${VERBS})["'\`]|(?:method|verb)["']?\\s*[:=]\\s*["'\`](${VERBS})["'\`]`, 'gi');
const SHELL = new RegExp(`(?:-X|--request)[\\s=]*["']?(${VERBS})`, 'i');

/** The verb of the call around an address in code: a word before its bracket, or a field inside it. */
function verbOf(text: string, from: number, to: number): string | undefined {
  let depth = 0;
  let start = from;
  for (; start > 0 && from - start < 600; start--) {
    const one = text[start - 1];
    if (one === ')') depth++;
    else if (one === '(' && depth-- === 0) break;
    else if (one === '\n' && depth === 0 && /;\s*$/.test(text.slice(Math.max(0, start - 4), start - 1))) break;
  }
  const inside = text[start - 1] === '(';
  let end = to;
  for (depth = 0; end < text.length && end - to < 1200; end++) {
    if (text[end] === '(') depth++;
    else if (text[end] === ')' && depth-- === 0) break;
    else if (!inside && text[end] === '\n') break;
  }
  const before = inside ? text.slice(Math.max(0, start - 60), start).match(/[\w.$]+\s*(?:<[^<>()]*>)?\s*\($/)?.[0] ?? '' : '';
  const word = [before, text.slice(start, from), text.slice(to, end)].flatMap((part) => [...part.matchAll(NAMED)].slice(-1))[0];
  return (word?.[1] ?? word?.[2] ?? word?.[3])?.toUpperCase() ?? (/\bfetch\s*\($/.test(before) ? 'GET' : undefined);
}

/** The path alone, without host and question. In code a slash at the end says that a name follows. */
function path(address: string, code?: boolean): string {
  const text = address.replace(/^(?:https?:\/\/[^/]+|\$?\{[^}]+\})(?=\/)/, '').split(/[?#]/)[0].replace(/\/{2,}/g, '/');
  return text.length < 2 || !text.endsWith('/') ? text : code ? `${text}{}` : text.slice(0, -1);
}

/** The requests in this text, added to what was found before. */
export function read(all: string, into = new Map<string, Asked>()): Map<string, Asked> {
  const add = (verb: string | undefined, address: string, code?: boolean) => {
    const at = path(address, code);
    const key = `${verb ?? ''} ${at}`;
    const known = into.get(key);
    if (known) known.times++;
    else if (into.size < 50_000) into.set(key, { verb, path: at, times: 1 });
  };
  // One command of a shell may go over many lines.
  const text = all.replace(/\\\r?\n/g, '  ');
  let from = 0;
  for (const whole of text.split('\n')) {
    const line = whole.length > 20_000 ? whole.slice(0, 20_000) : whole;
    const start = from;
    from += whole.length + 1;
    const method = line.match(METHOD), target = line.match(TARGET);
    if (method && target) { add(method[1].toUpperCase(), target[1]); continue; }
    const plain = [...line.matchAll(PLAIN)];
    if (plain.length) { for (const [, verb, address] of plain) add(verb, address); continue; }
    const named = [...line.matchAll(TEXT)].map((found) => [found[2], found.index, found[0].length] as const);
    const shell = /\bcurl\b/.test(line);
    for (const [address, at, length] of named.length ? named : [...line.matchAll(BARE)].map((found) => [found[1], found.index, found[0].length] as const)) {
      add(shell ? line.match(SHELL)?.[1].toUpperCase() ?? (/\s(?:-d|--data\S*|-F|--form|--json)\b/.test(line) ? 'POST' : 'GET') : verbOf(text, start + at, start + at + length), address, true);
    }
  }
  return into;
}

interface Place { next: Map<string, Place>; any?: Place; rest?: Map<string, Row>; rows: Map<string, Row> }
const place = (): Place => ({ next: new Map(), rows: new Map() });
const trees = new WeakMap<Gateway, Place>();

function tree(gateway: Gateway): Place {
  const known = trees.get(gateway);
  if (known) return known;
  const root = place();
  for (const row of gateway.rows) {
    let at = root;
    let whole = true;
    for (const part of row[1].replace(/(.)\/$/, '$1').split('/').slice(1)) {
      if (part.startsWith('*')) { (at.rest ??= new Map()).set(row[0], row); whole = false; break; }
      if (/^\{.*\}$/.test(part)) at = at.any ??= place();
      else { let next = at.next.get(part); if (!next) at.next.set(part, next = place()); at = next; }
    }
    if (whole) at.rows.set(row[0], row);
  }
  trees.set(gateway, root);
  return root;
}

/** The route behind a request, with the number of words that are the same. */
function find(at: Place, parts: string[], i: number, verb: string | undefined, same: number): [Row, number] | undefined {
  const pick = (rows?: Map<string, Row>): [Row, number] | undefined => {
    const row = rows && (verb ? rows.get(verb) ?? rows.get('ALL') : rows.values().next().value);
    return row && [row, same];
  };
  if (i === parts.length) return pick(at.rows);
  const next = at.next.get(parts[i]);
  return (next && find(next, parts, i + 1, verb, same + 1)) ?? (at.any && parts[i] ? find(at.any, parts, i + 1, verb, same) : undefined) ?? pick(at.rest);
}

function match(gateway: Gateway, { verb, path }: Asked): [Row, number] | undefined {
  const parts = path.split('/').slice(1);
  const root = tree(gateway);
  // A proxy may put the gateway below a path of its own, such as /whatsapp/message/sendText/shop.
  for (let from = 0; from < Math.min(3, parts.length); from++) {
    const found = find(root, parts, from, verb, 0) ?? (parts.at(-1) === '{}' ? find(root, parts.slice(0, -1), from, verb, 0) : undefined);
    if (found && found[1] > (from ? 1 : 0)) return found;
  }
}

/** Compares with the gateway of this id, or with the one that explains the most. */
export function fit(asked: Iterable<Asked>, gateways: Gateway[], id?: string): Fit | undefined {
  const all = [...asked];
  let best: [number, Gateway] | undefined;
  let second = 0;
  for (const gateway of gateways) {
    if (id && gateway.id !== id) continue;
    let score = 0;
    for (const one of all) score += match(gateway, one)?.[1] ?? 0;
    if (score > (best?.[0] ?? 0)) { second = best?.[0] ?? 0; best = [score, gateway]; } else second = Math.max(second, score);
  }
  const gateway = best?.[1];
  if (!gateway) return;
  const found = new Map<Row, number>();
  const strange: Asked[] = [];
  for (const one of all) {
    const row = match(gateway, one)?.[0];
    if (row) found.set(row, (found.get(row) ?? 0) + one.times);
    // A text in code that looks like a path is only worth a word when it is a request.
    else if (one.verb) strange.push(one);
  }
  const order = { none: 0, new: 1, same: 2 };
  const rows = [...found].map(([row, times]) => ({ row, times }));
  rows.sort((a, b) => order[a.row[2]] - order[b.row[2]] || b.times - a.times);
  // One word that fits, or two gateways that fit as well, is only a guess.
  const sure = !!id || (best![0] > Math.max(1, second) && found.size >= strange.length);
  return { gateway, sure, found: rows, strange: strange.sort((a, b) => b.times - a.times) };
}

const safe = (text: string) => text.replace(/[&<>"]/g, (one) => `&#${one.charCodeAt(0)};`);
const count = (n: number) => n.toLocaleString('en-US');
/** A long path may break after a slash, and nowhere else. */
const breaks = (text: string) => safe(text).replaceAll('/', '/<wbr>');
const words = (note: string) => safe(note).replace(/`([^`]+)`/g, '<code>$1</code>');
const request = (verb: string, at: string) => `<code class="call"><b>${verb}</b> <span>${breaks(at)}</span></code>`;

/** The answer as HTML, for the page that is built and for the browser. */
export function show({ gateway, sure, found, strange }: Fit): string {
  const none = found.filter(({ row }) => row[2] === 'none').length;
  const has = found.length - none;
  const total = found.length + strange.length;
  const all = has < total ? `<b>${has} of ${total}</b> kinds of request ${has === 1 ? 'has' : 'have'}` : total === 1 ? 'This request has' : total === 2 ? 'Both kinds of request have' : `All <b>${total}</b> kinds of request have`;
  const kept = found.filter(({ row }) => row[2] === 'same').length;
  const line = has ? `${all} a place in WavePost${kept === has ? ' as they are' : kept ? `, ${kept} of them as they are` : ''}` : 'None of these requests has a place in WavePost';
  const same = gateway.rows[0][2] === 'same';
  const rows = found.map(({ row: [verb, at, kind, ours, note], times }) => `<li class="${kind}">
    <div class="asks">${request(verb, at)}${times > 1 ? `<span class="times">${count(times)} times</span>` : ''}</div>
    <div class="ours">${kind === 'same' ? '<p>The same request works here</p>' : ''}${kind === 'none' ? '<p class="no">No counterpart</p>' : ''}${ours.map(([name, link]) => {
      const [first, rest] = name.includes(' /') ? name.split(' ') : ['', name];
      const text = first ? request(first, rest) : `<code class="call one">${breaks(name)}</code>`;
      return link ? `<a href="${safe(link)}">${text}</a>` : text;
    }).join('')}${note ? `<p>${words(note)}</p>` : ''}</div></li>`).join('');
  const more = strange.length ? `, ${count(strange.length)} ${strange.length === 1 ? 'is' : 'are'} unknown to us` : '';
  const others = strange.length ? `<details${strange.length < 6 ? ' open' : ''}><summary>${count(strange.length)} ${strange.length === 1 ? 'request is' : 'requests are'} no route of ${safe(gateway.name)}</summary>
    <ul>${strange.slice(0, 50).map((one) => `<li>${request(one.verb!, one.path)}</li>`).join('')}</ul>${strange.length > 50 ? `<p>And ${count(strange.length - 50)} more.</p>` : ''}</details>` : '';
  return `<h2>${line}${none && has ? `, ${none} ${none === 1 ? 'has' : 'have'} none` : ''}${more}.</h2>
    ${sure ? '' : `<p class="nothing">This may be ${safe(gateway.name)}, but too few requests tell. Paste more of them, or choose the gateway.</p>`}
    <div class="cells" aria-hidden="true">${found.map(({ row }) => `<i class="${row[2]}"></i>`).join('')}${'<i class="odd"></i>'.repeat(Math.min(strange.length, 20))}</div>
    <p class="heads" aria-hidden="true"><span>Your app asks ${safe(gateway.name)}</span><span>${same ? 'WavePost' : 'In WavePost'}</span></p>
    <ul class="list">${rows}</ul>${others}`;
}

/** OpenWA uses the paths of WAHA with other answers, so its requests have a place of their own. */
const behind = ({ id }: Gateway) => (id === 'openwa' ? ' Put /openwa behind the new address.' : '');

/** Where our list of this gateway comes from, what changes beside the path, and whether its numbers come along. */
export const about = (one: Gateway) => `${one.name}: ${one.read}. ${beside(one)}${one.moves ? ` Its numbers <a href="/docs/move">come along without a new QR code</a>${one.engine ? ` when they run on ${one.engine}` : ''}.` : ''}`;
function beside(gateway: Gateway): string {
  const { rows } = gateway;
  const kept = rows.filter((row) => row[2] === 'same').length;
  if (kept === rows.length) return 'Fields and answers are the same, so only the address and the login change.';
  return `${kept ? `The ${kept} requests most apps use work here as they are.${behind(gateway)} For the others the` : 'The'} names of fields differ, so your code changes with the path.`;
}

/** The same as a task that a coding agent can do. */
export function task({ gateway, sure, found, strange }: Fit): string {
  const line = ({ row: [verb, at, , ours, note] }: Fit['found'][0]) =>
    `- ${verb} ${at}${ours.length ? ` -> ${ours.map(([name, link]) => (link ? `${name} (https://wavepost.dev${link})` : name)).join(' or ')}` : ''}${note ? `. ${note}` : ''}`;
  const of = (kind: string) => found.filter(({ row }) => row[2] === kind).map(line);
  const parts = [`Change this app from ${gateway.name} to WavePost, a self-hosted WhatsApp gateway.${sure ? '' : ` That it uses ${gateway.name} is a guess from few requests: look first which gateway it really uses, and stop when it is another one.`}`];
  if (of('same').length) parts.push(`These requests stay as they are. Only the address and the login change.${behind(gateway)} They are:\n${of('same').join('\n')}`);
  if (of('new').length) parts.push(`Replace each request on the left with the one on the right:\n${of('new').join('\n')}\n\n{device} is the name of the number in WavePost. Every request carries the header "Authorization: Bearer <key>". Read the fields of each operation in /v1/openapi.json on the WavePost server, or behind the links, because names of fields and answers differ.`);
  if (of('none').length) parts.push(`These have no counterpart. Show me where the app uses them before you change anything there:\n${of('none').join('\n')}`);
  if (strange.length) parts.push(`These are no route of ${gateway.name} that we know. Look up what they are for:\n${strange.slice(0, 50).map((one) => `- ${one.verb} ${one.path}`).join('\n')}`);
  parts.push('Webhooks: https://wavepost.dev/docs/webhooks. When you are done, list every request you changed and every one you could not.');
  return `${parts.join('\n\n')}\n`;
}

export const EXAMPLE = [
  ['09:14:02', 'POST /message/sendText/shop', 201], ['09:14:09', 'GET /instance/connectionState/shop', 200], ['09:15:31', 'POST /chat/whatsappNumbers/shop', 200],
  ['09:15:32', 'POST /message/sendText/shop', 201], ['09:16:40', 'POST /chat/markMessageAsRead/shop', 201], ['09:18:03', 'GET /group/fetchAllGroups/shop?getParticipants=false', 200],
  ['09:18:55', 'POST /message/sendReaction/shop', 201], ['09:20:17', 'GET /license/status', 200],
].map(([at, what, code]) => `${at} "${what} HTTP/1.1" ${code}`).join('\n');

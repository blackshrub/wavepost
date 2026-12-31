import recorded from '../parts/send.json';
import { languages } from './code';
import { examples } from './examples.mjs';
import { jobs, type Job } from './jobs';
import { ORDER, people, person, short, span } from './names';
import { Phone, words, type Face, type Word } from './phone';
import { call, copy, follow, openDashboard, paint, sandbox, visitor, type Told } from './sandbox';
import { height, place } from './wave';
import { asked, has } from './words';

interface Field { name: string; type: string; about: string; required?: boolean; sample?: string }
interface Op { id: string; verb: string; path: string; about: string; in: Field[]; query: Field[]; fields: Field[]; body?: Record<string, any>; first?: string; fills?: string; into?: string; more?: object; needs?: keyof typeof NEEDS }
/** One entry of the strip at the bottom: a message with its stops, or something that happened to the connection. */
interface Row { id: string; at: number; from: 'us' | 'them' | 'line'; chat: string; content: any; stops: Record<string, { ms: number; told: any[] }>; bad?: string; recorded?: boolean }

const NEEDS = {
  number: 'This one needs a linked number: the sandbox has no calls and no older history.',
  cloud: "This one needs a number on Meta's official API.",
  admin: 'This one needs an admin key, and the sandbox does not hand those out.',
  speech: 'This one needs a speech server.',
  answer: 'This one works on a message that somebody sent to you.',
  relay: 'This one needs a program that you connect with `relay.connect`.',
  more: 'The sandbox has nothing yet for this one to work on.',
};
const get = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const [desk, find, view, answer, took, list, send, reply] = [get('desk'), get<HTMLInputElement>('find'), get<HTMLFormElement>('view'), get('paper'), get('took'), get('rows'), get<HTMLButtonElement>('send'), get<HTMLFormElement>('reply')];
const phone = new Phone(document.querySelector('.phone')!);
const guest = visitor();
const make = <K extends keyof HTMLElementTagNameMap>(tag: K, more: Record<string, unknown> = {}, ...inside: (Node | string)[]): HTMLElementTagNameMap[K] => {
  const node = document.createElement(tag);
  Object.assign(node, more);
  node.append(...inside);
  return node;
};
const marked = (text: string) => text.split('`').map((part, i) => (i % 2 ? make('code', {}, part) : part));
const digits = (at: unknown) => String(at ?? '').split('@')[0].replace(/\D/g, '');

let ops: Map<string, Op>;
const load = (() => {
  let all: Promise<Map<string, Op>> | undefined;
  return () => (all ??= fetch('/operations.json').then((r) => r.json()).then(examples).then((list: Op[]) => (ops = new Map(list.map((op) => [op.id, op])))));
})();

// What is chosen now. The three views show the same `body`.
let op: Op | undefined;
let body: Record<string, any> | undefined;
let places: Record<string, string> = {};
let query: Record<string, string> = {};
let shown = 'Form';
let language = 'curl';
let raw: string | undefined;
let who = people[0].phone;
let job: { job: Job; step: number; done: number } | undefined;
let rows: Row[] = [];
let cut = false;
/** WhatsApp refused somebody, so for a moment no new chat begins. */
let held = false;
/** The newest id an answer gave, so that the next operation has something to work on. */
const known: Record<string, string> = {};
const KEEP = 'wavepost-console';

/* ---------- every request there is, in a panel over the desk ---------- */
function search() {
  const typed = asked(find.value);
  let any = false;
  for (const group of document.querySelectorAll<HTMLDetailsElement>('.ops nav details')) {
    let some = 0;
    for (const one of group.querySelectorAll<HTMLElement>('a, button')) {
      const id = one instanceof HTMLAnchorElement ? one.hash.slice(1) : '';
      const about = ops?.get(id);
      const text = `${id.replaceAll('_', ' ')} ${one.textContent} ${about?.about ?? ''} ${about?.path ?? ''}`.toLowerCase();
      one.hidden = !typed.every((word) => has(text, word));
      some += Number(!one.hidden);
    }
    group.hidden = !some;
    group.dataset.was ??= String(group.open);
    group.open = typed.length ? some > 0 : group.dataset.was === 'true';
    if (!typed.length) delete group.dataset.was;
    any ||= some > 0;
  }
  get('none').hidden = any;
}
function choosing(on: boolean) {
  if (on === desk.classList.contains('choosing')) return;
  desk.classList.toggle('choosing', on);
  get('choose').setAttribute('aria-expanded', String(on));
  for (const part of desk.children) (part as HTMLElement).inert = (part.id === 'ops') !== on;
  if (!on) return get('choose').focus();
  find.focus();
  find.select();
  document.querySelector('.ops nav .on')?.scrollIntoView({ block: 'nearest' });
}

/* ---------- the request ---------- */
const area = () => op!.path.split('/')[4] ?? '';
function path(device = '{device}') {
  let made = op!.path.replace('{device}', device);
  for (const f of op!.in) made = made.replace(`{${f.name}}`, encodeURIComponent(places[f.name]?.trim() || '-'));
  const asks = Object.entries(query).filter(([, value]) => value);
  return asks.length ? `${made}?${new URLSearchParams(asks)}` : made;
}
function choose(id: string, own?: object) {
  const next = ops.get(id);
  if (!next) return false;
  op = next;
  raw = undefined;
  body = own ? structuredClone(own) : next.body && structuredClone(next.body);
  // The example says hello to Ana. The person who is chosen stays chosen.
  if (body && !own && digits(body.to) === people[0].phone) body.to = who;
  // A link can name somebody too.
  if (own && person(digits(body?.to))) meet(digits(body!.to));
  if (id === 'messages_send_text' && !own) body!.text = recorded.answer.text;
  places = Object.fromEntries(next.in.filter((f) => f.name !== 'device').map((f) => [f.name, known[`${area()}/${f.name}`] ?? f.sample ?? '']));
  query = Object.fromEntries(next.query.filter((f) => f.required).map((f) => [f.name, f.sample ?? '']));
  get('title').textContent = short(next);
  get('path').textContent = `${next.verb} ${next.path.replace('{device}', 'shop')}`;
  for (const one of document.querySelectorAll('.ops nav a')) {
    const on = (one as HTMLAnchorElement).hash === `#${id}`;
    one.classList.toggle('on', on);
    if (on) one.setAttribute('aria-current', 'true');
    else one.removeAttribute('aria-current');
  }
  draw();
  return true;
}
/** Takes the text of the JSON view over, or says what is wrong with it. */
function settle(): boolean {
  if (raw === undefined) return true;
  try {
    body = JSON.parse(raw);
    raw = undefined;
    return true;
  } catch (e) {
    say(`This is not valid JSON: ${(e as Error).message}`, true);
    return false;
  }
}
function draw() {
  for (const tab of document.querySelectorAll<HTMLElement>('[data-view]')) {
    const on = tab.dataset.view === shown;
    tab.setAttribute('aria-selected', String(on));
    tab.tabIndex = on ? 0 : -1;
  }
  get('copy').hidden = shown === 'Form';
  if (shown === 'JSON') {
    const text = make('textarea', { className: 'raw', value: raw ?? JSON.stringify(body, null, 2) ?? '', spellcheck: false, rows: 8, ariaLabel: 'The body as JSON' });
    if (/[\w+/=]{80}/.test(text.value)) text.wrap = 'off';
    text.oninput = () => (raw = text.value);
    view.replaceChildren(...(body ? [text] : [make('p', {}, 'This request has no body. Its address says it all.')]));
  } else if (shown === 'Code') {
    const pre = make('pre');
    pre.innerHTML = paint(languages[language](op!.verb, path('shop'), body && small(body)));
    const names = Object.keys(languages).map((name) => make('button', { type: 'button', ariaPressed: String(name === language), onclick: () => { language = name; draw(); view.querySelector<HTMLElement>('[aria-pressed=true]')?.focus(); } }, name));
    view.replaceChildren(make('div', { className: 'langs' }, ...names), pre);
  } else form();
}
/** Long rows of letters, such as a picture inside a request, are cut short where people read. */
const small = (value: any) => (value && typeof value === 'object' ? JSON.parse(JSON.stringify(value, (_, one) => (typeof one === 'string' && /^[\w+/=]{200,}$/.test(one) ? `${one.slice(0, 24)}… (${one.length} letters)` : one))) : value);

function form() {
  const parts: Node[] = [];
  if (op!.needs && !job) parts.push(make('p', { className: 'note' }, ...marked(`${NEEDS[op!.needs]} Send shows you what the gateway says then.`)));
  for (const f of op!.in) if (f.name !== 'device') parts.push(row(f, places, f.name === op!.into ? 'Left empty, Send makes one first' : ''));
  const front = op!.fields.filter((f) => f.required || (op!.body && f.name in op!.body) || (body && f.name in body));
  // The person first, then what they get.
  const first = (f: Field) => (isWho(f) ? 0 : ['question', 'text', 'name', 'csv', 'title', 'url', 'file'].includes(f.name) ? 1 : 2);
  front.sort((a, b) => first(a) - first(b));
  const rest = op!.fields.filter((f) => !front.includes(f));
  body ??= op!.fields.length ? {} : undefined;
  for (const f of front) parts.push(row(f, body!));
  for (const f of op!.query.filter((f) => f.required)) parts.push(row(f, query));
  const asks = op!.query.filter((f) => !f.required);
  if (rest.length + asks.length) {
    const more = make('details', {}, make('summary', {}, `Optional fields (${rest.length + asks.length})`));
    // They are made when somebody opens the door, because some requests have forty.
    more.ontoggle = () => more.childElementCount === 1 && more.append(...rest.map((f) => row(f, body!)), ...asks.map((f) => row(f, query)));
    parts.push(more);
  }
  if (!parts.length) parts.push(make('p', {}, 'Nothing to fill in. Press Send.'));
  view.replaceChildren(...parts);
}
const isWho = (f: Field) => ['to', 'from', 'phone'].includes(f.name) && f.type === 'string';

function row(f: Field, into: Record<string, any>, hint = ''): HTMLElement {
  const id = `field-${f.name}`;
  const name = ['url', 'csv', 'id'].includes(f.name) ? f.name.toUpperCase() : f.name.replaceAll('_', ' ').replace(/^./, (c) => c.toUpperCase());
  const label = make('label', { htmlFor: id }, name);
  const about = make('small', {}, ...marked(f.about.replace(/\s+/g, ' ')));
  const set = (value: unknown) => {
    if (value === '' || value === undefined) delete into[f.name];
    else into[f.name] = value;
  };
  const now = into[f.name];
  if (isWho(f) && op!.body) {
    const box = make('input', { id, value: now ?? '', inputMode: 'tel' });
    const name = make('small');
    const says = () => (name.textContent = person(box.value) ? `${person(box.value)!.name}. Press another name above to change it` : '');
    box.oninput = () => { set(box.value.trim()); says(); if (person(box.value)) meet(digits(box.value)); };
    says();
    return make('div', { className: 'slot' }, label, box, name);
  }
  if (f.type === 'boolean') return make('div', { className: 'slot' }, label, make('input', { id, type: 'checkbox', checked: !!now, onchange: (e: Event) => set((e.target as HTMLInputElement).checked || undefined) }), about);
  if (/^[\w ]+( \| [\w ]+)+$/.test(f.type)) {
    const select = make('select', { id, onchange: () => set(select.value) }, ...['', ...f.type.split(' | ')].map((one) => make('option', { value: one, selected: one === (now ?? '') }, one || 'Not set')));
    return make('div', { className: 'slot' }, label, select, about);
  }
  if (now?.base64 || (f.name === 'file' && f.type === 'object')) return make('div', { className: 'slot' }, make('b', {}, name), file(now, set));
  if (f.name === 'content' && now?.type === 'text' && Object.keys(now).length === 2) {
    // A plain text inside: people write words, and the JSON view shows how they are packed.
    const box = make('textarea', { id, value: now.text, rows: 2, oninput: () => set({ type: 'text', text: box.value }) });
    label.textContent = 'Text';
    return make('div', { className: 'slot' }, label, box);
  }
  if (/object|list/.test(f.type)) {
    const plain = f.type === 'list of string' && (now === undefined || now.every((one: string) => !one.includes(',')));
    const box = make('textarea', { id, className: plain ? '' : 'raw', rows: 1, value: now === undefined ? '' : plain ? now.join(', ') : JSON.stringify(now, null, 2), placeholder: plain ? 'One, two, three' : f.type.startsWith('list') ? '[ ]' : '{ }' });
    box.oninput = () => {
      const text = box.value.trim();
      if (plain) return set(text ? text.split(',').map((one) => one.trim()).filter(Boolean) : undefined);
      try { set(text ? JSON.parse(text) : undefined); box.setCustomValidity(''); } catch (e) { box.setCustomValidity(`${name}: this is not valid JSON.`); }
    };
    return make('div', { className: 'slot' }, label, box, about);
  }
  const long = ['text', 'caption', 'question', 'body', 'csv', 'message', 'description', 'footer'].includes(f.name);
  const box = make(long ? 'textarea' : 'input', { id, value: now ?? '', placeholder: hint, ...(long ? { rows: f.name === 'text' ? 2 : 1 } : {}) }) as HTMLInputElement;
  if (/integer|number/.test(f.type)) box.inputMode = 'decimal';
  box.oninput = () => set(/integer|number/.test(f.type) && box.value.trim() && !Number.isNaN(+box.value) ? +box.value : box.value);
  return make('div', { className: 'slot' }, label, box, ...(f.required && ['text', 'caption'].includes(f.name) ? [] : [about]));
}
/** The small example file, or one of your own. It goes to the sandbox and is gone after the hour. */
function file(now: any, set: (value: unknown) => void): HTMLElement {
  const [seen, about] = [make('img', { alt: '' }), make('span')];
  const show = (one: any) => {
    const picture = /^(iVBOR|\/9j\/|UklG|R0lG)/.exec(one?.base64 ?? '')?.[0];
    seen.hidden = !picture;
    if (picture) seen.src = `data:image/${picture === 'iVBOR' ? 'png' : picture === 'UklG' ? 'webp' : picture === 'R0lG' ? 'gif' : 'jpeg'};base64,${one.base64}`;
    about.textContent = one?.name ?? (one ? 'A small example' : 'None yet');
  };
  const pick = make('input', { type: 'file', className: 'hidden', onchange: () => {
    const chosen = pick.files?.[0];
    if (!chosen) return;
    if (chosen.size > 2_800_000) return void (about.textContent = 'This file is over 2.8 MB. The sandbox takes smaller ones, your own server up to 512 MB.');
    const reader = new FileReader();
    reader.onload = () => { const one = { base64: String(reader.result).split(',')[1], name: chosen.name }; set(one); show(one); };
    reader.readAsDataURL(chosen);
  } });
  show(now);
  return make('div', { className: 'file' }, seen, about, make('label', {}, 'Choose a file', pick));
}

/* ---------- sending, and the answer ---------- */
// Two sheets of paper: the answer to the request, and what a webhook gets for one stop.
const sheets = { answer: { status: '', bad: false, body: '' as unknown }, hook: { status: '', bad: false, body: 'Send something. What your server is told about it stands here, step by step.' as unknown } };
let sheet: keyof typeof sheets = 'answer';
/** The stop whose webhook is shown. */
let picked = '';
/** Fields without a value are half of most answers, so they stand behind a button. */
let whole = false;
function full(value: unknown): [unknown, number] {
  let empty = 0;
  const some = ([, one]: [string, unknown]) => one !== null || (empty++, false);
  return [JSON.parse(JSON.stringify(value, (_, one) => (one && typeof one === 'object' && !Array.isArray(one) ? Object.fromEntries(Object.entries(one).filter(some)) : one))), empty];
}
function turn(to: keyof typeof sheets) {
  sheet = to;
  const { status, bad, body: value } = sheets[to];
  took.textContent = status;
  took.classList.toggle('no', bad);
  for (const tab of document.querySelectorAll<HTMLElement>('[data-pane]')) {
    const on = tab.dataset.pane === to;
    tab.setAttribute('aria-selected', String(on));
    tab.tabIndex = on ? 0 : -1;
  }
  if (typeof value === 'string') answer.textContent = value;
  else {
    const [filled, empty] = full(small(value));
    answer.innerHTML = paint(whole ? small(value) : filled);
    if (empty) answer.append('\n', make('button', { type: 'button', onclick: () => ((whole = !whole), turn(sheet)) }, `${whole ? 'Hide' : 'Show'} ${empty} empty ${empty > 1 ? 'fields' : 'field'}`));
  }
  answer.scrollTop = 0;
  drawStage();
}
function say(status: string, bad = false) {
  Object.assign(sheets.answer, { status, bad });
  turn('answer');
}
function show(value: unknown) {
  sheets.answer.body = value === '' ? 'Done. There is nothing to show for this one.' : value;
  turn('answer');
}
/** Makes what this operation works on, with the example of the operation that makes it. */
async function prepare(one: Op): Promise<string | undefined> {
  const maker = ops.get((one.first ?? one.fills)!)!;
  const at = maker.in.reduce((made, f) => made.replace(`{${f.name}}`, f.sample || '-'), maker.path);
  const made = await call(maker.verb, at, { ...maker.body, ...one.more });
  if (made.status >= 300) return;
  for (let i = 0; made.body.state === 'queued' && !(one.more as any)?.send_at && i < 16; i++) {
    const now = await call('GET', `/v1/devices/{device}/messages/${made.body.id}`);
    if (['delivered', 'read', 'failed'].includes(now.body?.state)) break;
    await new Promise((done) => setTimeout(done, 250));
  }
  return made.body.id ?? maker.in.at(-1)?.sample;
}
const filled = (value: any) => (Array.isArray(value) ? value : (Object.values(value ?? {}).find(Array.isArray) ?? [])).length > 0;

async function run() {
  if (!op || !settle()) return;
  const broken = view.querySelector<HTMLTextAreaElement>(':invalid');
  if (broken) return void (say(broken.validationMessage, true), broken.focus());
  const [mine, wire] = [op, body && structuredClone(body)];
  send.disabled = true;
  say('Sending…');
  try {
    await listen();
    if (mine.first && mine.into && !places[mine.into]?.trim()) {
      say('Making one first…');
      const id = await prepare(mine);
      if (id) places[mine.into] = known[`${area()}/${mine.into}`] = id;
      if (shown === 'Form') form();
    }
    const at = Date.now();
    let got = await call(mine.verb, path(), wire);
    let made = false;
    if (mine.fills && got.status === 200 && !filled(got.body)) {
      say('Making one first…');
      await prepare(mine);
      got = await call(mine.verb, path(), wire);
      made = filled(got.body);
    }
    const ok = got.status < 400;
    if (ok && got.body?.state && got.body.chat && got.body.from_me) {
      const file = wire?.file?.base64 ? { ...got.body.content?.file, base64: wire.file.base64 } : got.body.content?.file;
      begin({ id: got.body.id, at, from: 'us', chat: digits(got.body.chat), content: { ...got.body.content, ...(file ? { file } : {}) }, stops: { queued: { ms: got.ms, told: [got.body] } } });
    }
    say(`${ok ? 'OK' : `Error ${got.status}`}, ${got.ms} ms${made ? '. There was none yet, so Send made one' : ''}`, !ok);
    show(got.body);
    const id = got.body?.id ?? got.body?.[0]?.id ?? got.body?.items?.[0]?.id;
    // An answer of `groups` names the {group} of the operations beside it, one of `messages` their {id}.
    const beside = mine.path.split('/').length === 5 && [...ops.values()].find((other) => other.first === mine.id && other.path.split('/')[4] === area());
    if (id && ok) known[`${area()}/${beside ? beside.into : 'id'}`] = String(id);
    if (ok && job) advance();
    // On a phone the chat shows what this did, and everything else has its answer.
    if (showingSteps()) step(ok && /^messages_(send|practice)/.test(mine.id) ? 'side' : 'answer');
  } catch (e) {
    say((e as Error).message, true);
  }
  send.disabled = false;
}

/* ---------- the phone ---------- */
const chats: Record<string, Word[]> = {};
function faceOf(to: string): Face {
  if (to.endsWith('200') && person(to)) return 'off';
  const last = rows.findLast((one) => one.chat === to && one.from === 'us');
  if ((to.endsWith('404') && person(to)) || rows.findLast((one) => one.chat === to)?.bad) return 'none';
  if (last?.stops.delivered && !last.stops.read) return 'note';
  return chats[to]?.length ? 'chat' : 'lock';
}
/** Why nothing arrived: for the stop where it ended, and in a sentence for the screen of the phone. */
const refusal = (chat: string) =>
  chat.endsWith('404') ? ['no WhatsApp', 'Nobody uses WhatsApp on this number.'] : chat.endsWith('463') ? ['refused', 'WhatsApp refused the message.'] : ['held back', 'Not sent, because your number may start no new chats for a moment.'];
function meet(to: string) {
  who = person(to) ? to : who;
  const one = person(who)!;
  const face = faceOf(who);
  get('owner').replaceChildren(make('b', {}, `${one.name}'s phone`), ' ', make('span', {}, cut ? (rows.some((r) => r.chat === who && r.from === 'us' && !r.stops.accepted && !r.bad) ? 'your last message waits on the disk' : 'gets nothing new while you are cut off') : one.habit));
  for (const button of get('people').children) (button as HTMLElement).ariaPressed = String((button as HTMLElement).dataset.phone === who);
  const waits = rows.findLast((r) => r.chat === who && r.from === 'us');
  phone.show(who, chats[who] ?? [], face, face === 'off' ? 'Switched off. WhatsApp keeps the message until it is on again.' : face === 'note' ? words(waits?.content) : face === 'none' ? refusal(who)[1] : '');
  const box = reply.querySelector('input')!;
  box.placeholder = cut ? 'Cut off' : `Write back as ${one.name}`;
  for (const part of reply.querySelectorAll<HTMLInputElement>('input, button')) part.disabled = cut;
}
function hear(to: string, word: Word) {
  chats[to] ??= [];
  if (chats[to].some((one) => one.id === word.id)) return;
  chats[to].push(word);
  if (to !== who) return;
  phone.say(word);
  phone.face('chat');
}
reply.onsubmit = async (e) => {
  e.preventDefault();
  const box = reply.querySelector('input')!;
  const text = box.value.trim();
  if (!text) return;
  box.value = '';
  await listen();
  const got = await call('POST', '/v1/devices/{device}/messages/practice', { from: who, name: person(who)!.name, content: { type: 'text', text } }).catch((error) => ({ status: 0, body: { error: { message: error.message } }, ms: 0 }));
  if (got.status < 300) return;
  box.value = text;
  say(`${got.status || ''} ${got.body?.error?.message ?? 'The sandbox did not take it.'}`.trim(), true);
  show(got.body);
};

/* ---------- the stage: one message on its way, and the strip with all of them ---------- */
let staged: Row | undefined;
let heard = 0;
const [way, rider] = [get('way'), get('rider')];
const FAR = ['0%', '10%', '30%', '50%', '70%', '140%'];
function drawStage() {
  let at = 0;
  const ended = staged?.bad ? refusal(staged.chat)[0] : '';
  way.querySelectorAll<HTMLButtonElement>('button').forEach((dot, i) => {
    const state = ORDER[i];
    const bad = !!staged?.bad && state === 'accepted';
    const stop = staged?.stops[bad ? 'failed' : state];
    dot.disabled = !stop;
    dot.classList.toggle('up', !!stop && !bad);
    dot.classList.toggle('no', bad);
    dot.classList.toggle('on', !!stop && sheet === 'hook' && picked === (bad ? 'failed' : state));
    dot.querySelector('b')!.textContent = bad ? ended : state;
    dot.querySelector('time')!.textContent = stop?.ms ? span(stop.ms) : '';
    dot.ariaLabel = stop ? `${bad ? ended : state}, ${span(stop.ms)} after Send. Show its webhook` : `${state}: not yet`;
    if (stop) at = i + 1;
  });
  way.dataset.at = String(at);
  way.style.setProperty('--far', FAR[at]);
  const x = place(Math.max(0, at - 1));
  rider.style.left = `${x * 100}%`;
  rider.style.top = `${(height(x) - 0.12) * 100}%`;
  rider.classList.toggle('late', at > 3);
  for (const item of list.children) item.classList.toggle('on', (item as HTMLElement).dataset.id === staged?.id);
}
function stage(one: Row) {
  staged = one;
  rider.classList.add('still');
  rider.textContent = words(one.content);
  drawStage();
  void rider.offsetWidth;
  rider.classList.remove('still');
}
function begin(one: Row) {
  if (rows.some((r) => r.id === one.id)) return;
  const old = one.recorded ? undefined : rows.find((r) => r.recorded);
  if (old) {
    // The recorded example leaves as soon as there is something real.
    rows = rows.filter((r) => r !== old);
    delete chats[old.chat];
    list.replaceChildren();
    staged = undefined;
    heard = 0;
    meet(who);
  }
  rows.push(one);
  if (rows.length > 60) rows.shift();
  if (one.from === 'us') {
    if (person(one.chat) && (cut || one.chat !== who)) meet(one.chat);
    stage(one);
  }
  drawRow(one, !one.recorded);
  for (const event of waiting[one.id]?.splice(0) ?? []) told(event);
}
function drawRow(one: Row, fresh = false) {
  let item = [...list.children].find((other) => (other as HTMLElement).dataset.id === one.id) as HTMLElement | undefined;
  if (!item) {
    item = make('li', { className: fresh ? 'fresh' : '' });
    item.dataset.id = one.id;
    const name = person(one.chat)?.name ?? (one.chat.length > 15 ? 'the group' : `+${one.chat}`);
    const what = one.from === 'line' ? [make('b', {}, one.content.text)] : [make('b', {}, one.from === 'us' ? `To ${name} ` : `${name} wrote `), words(one.content)];
    const press = make('button', { type: 'button', onclick: () => (one.from === 'us' ? (stage(one), inspect(one, one.bad ? 'failed' : ORDER.findLast((state) => one.stops[state])!)) : inspect(one, '')) }, make('time', {}, one.recorded ? 'example' : new Date(one.at).toLocaleTimeString('en-GB')), make('span', {}, ...what));
    if (one.from === 'us') press.append(make('u', { ariaHidden: 'true' }, ...ORDER.map(() => make('i'))));
    item.append(press);
    list.prepend(item);
    list.scrollLeft = 0;
  }
  if (one.from === 'us') item.querySelectorAll('u i').forEach((dot, i) => {
    const bad = !!one.bad && ORDER[i] === 'accepted';
    dot.className = bad ? 'no' : one.stops[ORDER[i]] ? 'up' : '';
  });
  if (one === staged || !staged) drawStage();
}
/** What your own server gets for this stop. */
function inspect(one: Row, state: string) {
  const all = one.from === 'us' ? one.stops[state].told : [one.content.told];
  const event = all.findLast((e: any) => e?.id && e.event) ?? all.at(-1);
  picked = state;
  sheets.hook = { status: event.event ?? 'the answer to your request', bad: false, body: event };
  turn('hook');
  if (showingSteps()) step('answer');
}
for (const dot of way.querySelectorAll<HTMLElement>('button')) dot.onclick = () => { const state = dot.dataset.stop!; inspect(staged!, staged!.bad && state === 'accepted' ? 'failed' : state); };
/** The newest webhook lies on top of its sheet, and the tab counts them. */
function hook(event: Told, state = '') {
  get('count').textContent = String(++heard);
  picked = state;
  sheets.hook = { status: event.event, bad: false, body: event };
  if (sheet === 'hook') turn('hook');
}

/* ---------- live events ---------- */
const waiting: Record<string, Told[]> = {};
let live: Promise<void> | undefined;
/** Listens once, from the first request on. The first event must not come before somebody hears it. */
const listen = () =>
  (live ??= new Promise<void>((ready, no) => {
    sandbox().then(() => follow(told, new AbortController().signal, undefined, () => { ready(); catchUp(); }), (e) => { live = undefined; no(e); });
  }));

function told(event: Told) {
  const ids = event.ids ?? event.data?.ids ?? (event.data?.id ? [event.data.id] : []);
  if (event.event === 'device.disconnected' || event.event === 'device.connected') return line(event);
  if (event.event === 'device.reachout_timelock') return ((held = event.data.is_active), lineShown());
  if (event.event === 'message' && !event.data.is_from_me) {
    const from = digits(event.data.chat_id);
    const content = event.data.content ?? { text: event.data.body };
    begin({ id: event.data.id, at: Date.now(), from: 'them', chat: from, content: { ...content, told: event }, stops: {} });
    hear(from, { id: event.data.id, mine: true, content });
    hook(event);
    return keep();
  }
  // A blast, a group or a call has an id too, and no line here.
  if (!event.event.startsWith('message')) return;
  for (const id of ids) {
    const one = rows.find((r) => r.id === id && r.from === 'us');
    if (!one) {
      // Its own answer is still on the way, or a rule, a bot or a blast sent it.
      if (!waiting[id]) setTimeout(() => meetMessage(id), 500);
      (waiting[id] ??= []).push(event);
      continue;
    }
    const state = event.event === 'message.state' ? event.data.state : event.event === 'message.sent' ? 'accepted' : event.event === 'message.ack' ? event.data.receipt_type : '';
    if (!state) continue;
    reach(one, state, event);
    if (one === staged) hook(event, state);
  }
}
async function meetMessage(id: string) {
  if (rows.some((r) => r.id === id)) return;
  const { status, body: story } = await call('GET', `/v1/devices/{device}/messages/${id}/story`);
  if (status >= 300 || !story.message.from_me) return;
  // The story counts on the clock of the server, so its last step says when this one began.
  const at = Date.now() - (story.steps.at(-1)?.after_ms ?? 0);
  begin({ id, at, from: 'us', chat: digits(story.message.chat), content: story.message.content, stops: { queued: { ms: 0, told: [story.message] } } });
  const one = rows.find((r) => r.id === id);
  if (one) for (const step of story.steps) reach(one, step.state, { event: 'message.state', ids: [id], data: { state: step.state, error: story.message.error ?? undefined } }, step.after_ms);
}
function reach(one: Row, state: string, event: any, ms = Date.now() - one.at) {
  const now = ORDER.indexOf(state);
  if (state === 'failed') one.bad = event.data?.error ?? 'refused';
  else if (now < 0) return;
  // Time never runs back, although a story counts on the clock of the server and live steps on this one.
  const latest = Math.max(0, ...Object.values(one.stops).map((s) => s.ms));
  for (const earlier of state === 'failed' ? ['failed'] : ORDER.slice(0, now + 1)) one.stops[earlier] ??= { ms: Math.max(ms, latest), told: [event] };
  const mine = one.stops[state];
  if (!mine.told.includes(event)) mine.told.push(event);
  drawRow(one);
  if (state === 'delivered' && one.chat === who && !one.stops.read) phone.face('note', words(one.content));
  if (state === 'read') hear(one.chat, { id: one.id, mine: false, content: one.content });
  if (state === 'failed') {
    if (one.chat === who) phone.face('none', refusal(one.chat)[1]);
  }
  keep();
}
/** Steps that happened while nobody listened: read from the story of each message that is still under way. */
async function catchUp() {
  for (const one of rows.filter((r) => r.from === 'us' && !r.recorded && !r.stops.read && !r.bad)) {
    const { status, body: story } = await call('GET', `/v1/devices/{device}/messages/${one.id}/story`);
    if (status >= 300) continue;
    for (const step of story.steps) reach(one, step.state, { event: 'message.state', ids: [one.id], data: { state: step.state, error: story.message.error ?? undefined } }, step.after_ms);
  }
}

/* ---------- cutting the connection of your own practice number ---------- */
function line(event: Told) {
  const off = event.event === 'device.disconnected';
  if (off === cut) return;
  cut = off;
  begin({ id: `line-${event.id}`, at: Date.now(), from: 'line', chat: '', content: { text: off ? 'Connection cut' : 'Connected again', told: event }, stops: {} });
  lineShown();
  keep();
}
function lineShown() {
  desk.classList.toggle('cut', cut);
  get('cut').textContent = cut ? 'Connect again' : 'Cut the connection';
  get('line').textContent = cut ? 'Connection cut. What you send now waits on the disk.' : held ? 'No new chats for 15 seconds. A real number waits for days.' : 'Six practice people. Nothing here goes to WhatsApp.';
  meet(who);
}
get('cut').onclick = async () => {
  const button = get<HTMLButtonElement>('cut');
  button.disabled = true;
  try {
    await listen();
    const { status, body: said } = await call('POST', `/v1/devices/{device}/${cut ? 'start' : 'stop'}`);
    if (status >= 300) throw new Error(said?.error?.message);
  } catch (e) {
    get('line').textContent = (e as Error).message || 'The sandbox does not answer. Try again in a minute.';
  }
  button.disabled = false;
};

/** Somebody else gets it: the phone changes, and the request with it. */
function pick(to: string) {
  if (!settle()) return;
  meet(to);
  const field = op!.fields.find((f) => isWho(f) && body && f.name in body);
  if (!field) return;
  body![field.name] = to;
  draw();
}
for (const button of get('people').children) (button as HTMLElement).onclick = () => pick((button as HTMLElement).dataset.phone!);

/* ---------- examples of whole jobs ---------- */
function begins(id: string, at = 0) {
  const found = jobs.find((one) => one.id === id);
  if (!found) return false;
  job = { job: found, step: at, done: 0 };
  who = people[0].phone;
  drawJob();
  meet(who);
  return true;
}
function drawJob() {
  const strip = get('job');
  strip.hidden = !job;
  for (const button of document.querySelectorAll<HTMLElement>('[data-job]')) button.classList.toggle('on', button.dataset.job === job?.job.id);
  if (!job) return;
  const { job: now, step: at, done } = job;
  const all = now.steps.map((one, i) => {
    const button = make('button', { type: 'button', className: i < done ? 'done' : '', onclick: () => { job!.step = i; drawJob(); } }, `${i + 1}. ${one.note}`);
    if (i === at && done < now.steps.length) button.setAttribute('aria-current', 'step');
    return make('li', {}, button);
  });
  if (done >= now.steps.length) {
    all.push(make('li', {}, now.after));
    if (now.id === 'team') all.push(make('li', {}, make('button', { type: 'button', className: 'plain', onclick: () => openDashboard(sandbox(), `${who}@s.whatsapp.net`).catch((e) => say(e.message, true)) }, 'Open the dashboard')));
  }
  strip.replaceChildren(...all);
  if (done < now.steps.length) choose(now.steps[at].op, now.steps[at].body);
}
function advance() {
  job!.done = Math.max(job!.done, job!.step + 1);
  job!.step = Math.min(job!.step + 1, job!.job.steps.length - 1);
  drawJob();
}

/* ---------- address, keys and what stays after a reload ---------- */
function address(hash: string) {
  const word = find.value.trim();
  history.replaceState(null, '', `${location.pathname}${word ? `?find=${encodeURIComponent(word)}` : ''}${hash}`);
}
function open(): boolean {
  const [id, own] = decodeURIComponent(location.hash.slice(1)).split(/\?(.*)/s);
  if (id === 'basics') return location.replace('/docs/reference#basics'), true;
  if (id.startsWith('job-')) return begins(...((([, name, at]) => [name, Number(at ?? 1) - 1]) as (x: string[]) => [string, number])(id.split('-')));
  let given: object | undefined;
  try { given = own ? JSON.parse(own) : undefined; } catch { /* A link that was cut short still opens its operation. */ }
  if (choose(id, given)) {
    job = undefined;
    drawJob();
    document.querySelector(`.ops a[href="#${CSS.escape(id)}"]`)?.closest('details')?.setAttribute('open', '');
    return true;
  }
  const group = id && document.querySelector<HTMLDetailsElement>(`.ops details[id="${CSS.escape(id)}"]`);
  if (group) { group.open = true; choosing(true); group.scrollIntoView(); }
  return false;
}
/** Without the files themselves, which are too large to keep. */
const keep = () => {
  try { sessionStorage.setItem(KEEP, JSON.stringify({ rows: rows.filter((r) => !r.recorded), chats, who, cut }, (name, value) => (name === 'base64' && value.length > 20_000 ? undefined : value))); } catch { /* Full: the list is only gone after a reload. */ }
};
const showingSteps = () => !!desk.querySelector<HTMLElement>('.steps')?.offsetWidth;
function step(name: string) {
  desk.dataset.step = name;
  for (const tab of document.querySelectorAll<HTMLElement>('[data-go]')) tab.setAttribute('aria-selected', String(tab.dataset.go === name));
}
/** Before anybody pressed Send: one send that was recorded here, so that nobody has to guess what comes. */
function example() {
  const { answer: made, steps, reply: back } = recorded;
  const content = { type: 'text', text: made.text };
  const event = (state: string) => ({ id: null, event: 'message.state', device: 'shop', ids: [made.id], data: { state } });
  begin({ id: made.id, at: 0, from: 'us', chat: people[0].phone, content, recorded: true, stops: Object.fromEntries((steps as [string, number][]).map(([state, ms]) => [state, { ms, told: [state === 'queued' ? made : event(state)] }])) });
  chats[people[0].phone] = [{ id: made.id, mine: false, content }, { id: 'recorded', mine: true, content: { type: 'text', text: back } }];
  say(`Example, ${steps[0][1]} ms`);
  show(made);
}

for (const tab of document.querySelectorAll<HTMLElement>('[data-view], [data-pane]')) {
  tab.onclick = () => {
    if (tab.dataset.pane) turn(tab.dataset.pane as keyof typeof sheets);
    else if (settle()) { shown = tab.dataset.view!; draw(); }
  };
  tab.onkeydown = (e) => {
    const next = e.key === 'ArrowRight' ? tab.nextElementSibling : e.key === 'ArrowLeft' ? tab.previousElementSibling : undefined;
    if (next) { (next as HTMLElement).click(); (next as HTMLElement).focus(); }
  };
}
for (const tab of document.querySelectorAll<HTMLElement>('[data-go]')) tab.onclick = () => step(tab.dataset.go!);
for (const button of document.querySelectorAll<HTMLElement>('[data-job]')) button.onclick = () => { shown = 'Form'; begins(button.dataset.job!); address(`#job-${button.dataset.job}`); choosing(false); step('ask'); };
document.querySelector('.ops nav')!.addEventListener('click', (e) => { if ((e.target as HTMLElement).closest('a')) { choosing(false); step('ask'); } });
get('choose').onclick = () => choosing(true);
get('close').onclick = () => choosing(false);
get('copy').onclick = async () => {
  if (!settle()) return;
  if (shown === 'JSON') return copy(JSON.stringify(body, null, 2), get('copy'));
  const { device, key } = await sandbox();
  const own = body && JSON.parse(JSON.stringify(body).replaceAll('{device}', device));
  copy(languages[language](op!.verb, path(device), own).replace(/"\+KEY|\$\{KEY\}|\{KEY\}|\$KEY/, (found) => (found === '"+KEY' ? `${key}"` : key)), get('copy'));
};
get('share').onclick = () => {
  if (!op || !settle()) return;
  const text = JSON.stringify(body);
  const own = body && text !== JSON.stringify(op.body) && text.length < 3000 ? `?${encodeURIComponent(text)}` : '';
  copy(`${location.origin}/console#${op.id}${own}`, get('share'));
};
send.onclick = run;
view.onsubmit = (e) => e.preventDefault();
addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && !send.disabled) { e.preventDefault(); run(); }
  if (e.key === 'Escape') choosing(false);
  // The slash finds an operation here, and not a page of the site.
  if (e.key === '/' && !(e.target as HTMLElement).closest('input, textarea, select')) { e.preventDefault(); e.stopImmediatePropagation(); choosing(true); }
}, true);
find.oninput = () => { search(); address(location.hash); };
addEventListener('hashchange', open);

load().then(async () => {
  find.value = new URLSearchParams(location.search).get('find') ?? '';
  if (find.value) search();
  document.documentElement.classList.remove('finding');
  // The page came with the recorded example on it. From here on this script draws it.
  list.replaceChildren();
  try {
    const was = guest.has() && JSON.parse(sessionStorage.getItem(KEEP) ?? 'null');
    if (was?.rows.length) {
      Object.assign(chats, was.chats);
      ({ who, cut } = was);
      for (const one of was.rows) begin(one);
      ({ who } = was);
      say('');
      show('Your messages from before are back. Press one of them, or send another one.');
    } else example();
  } catch { example(); }
  if (!open()) { choose('messages_send_text'); if (find.value) choosing(true); }
  lineShown();
  send.disabled = false;
  delete send.dataset.loading;
  if (guest.has() && rows.some((r) => !r.recorded)) listen().catch(() => {});
}, () => say('The list of operations could not be loaded. Reload the page.', true));

import { call, copy, curl, paint, sandbox } from './sandbox';
import { asked, has } from './words';

interface Field { name: string; type: string; about: string; required?: boolean; sample?: string }
interface Op { id: string; verb: string; path: string; about: string; scope: string; in: Field[]; query: Field[]; fields: Field[]; body?: object; first?: string; fills?: string; into?: string; more?: object; needs?: keyof typeof NEEDS }

/** What an operation needs that the sandbox does not have. scripts/examples.mjs finds out by running them all. */
const NEEDS = {
  number: 'This one needs a linked number: the sandbox has no calls and no older history.',
  cloud: "This one needs a number on Meta's official API.",
  admin: 'This one needs an admin key, and the sandbox does not hand those out.',
  speech: 'This one needs a speech server.',
  answer: 'This one works on a message that somebody sent to you.',
  relay: 'This one needs a program that you connect with `relay.connect`.',
  more: 'The sandbox has nothing yet for this one to work on.',
};
const find = document.getElementById('find') as HTMLInputElement;
const sections = [...document.querySelectorAll<HTMLElement>('.list section')];
let loaded: Promise<Map<string, Op>> | undefined;
/** The newest id an answer gave, so that the next operation has something to work on. */
const known: Record<string, string> = {};

const load = () =>
  (loaded ??= fetch('/operations.json')
    .then((r) => r.json())
    .then((d) => new Map((Object.values(d.areas) as Op[][]).flat().map((op) => [op.id, op]))));

const make = <K extends keyof HTMLElementTagNameMap>(tag: K, more: Record<string, unknown> = {}, ...inside: (Node | string)[]): HTMLElementTagNameMap[K] => {
  const node = document.createElement(tag);
  Object.assign(node, more);
  node.append(...inside);
  return node;
};

/** Text with `code` in it. */
const words = (text: string) => text.split('`').map((part, i) => (i % 2 ? make('code', {}, part) : part));
const span = (ms: number) => (ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(1)} s`);

/** A message is only queued when the answer comes. This tells how it went on. */
async function onward(id: string, tell: (text: string, bad: boolean) => void) {
  for (let i = 0; i < 40; i++) {
    const { status, body } = await call('GET', `/v1/devices/{device}/messages/${id}/story`);
    if (status >= 300) return;
    const { state, error } = body.message;
    const steps = body.steps.map((s: any) => `${s.state} ${span(s.after_ms)}`).join(', ');
    tell(state === 'failed' ? `${steps}. ${error}` : steps, state === 'failed');
    if (['read', 'failed'].includes(state)) return;
    await new Promise((done) => setTimeout(done, 250));
  }
}

/** Makes what this operation works on, with the example of the operation that makes it. */
async function prepare(op: Op): Promise<string | undefined> {
  const maker = (await load()).get((op.first ?? op.fills)!)!;
  const path = maker.in.reduce((path, f) => path.replace(`{${f.name}}`, f.sample || '-'), maker.path);
  const { status, body } = await call(maker.verb, path, { ...maker.body, ...op.more });
  if (status >= 300) return;
  for (let i = 0; body.state === 'queued' && i < 16; i++) {
    const now = await call('GET', `/v1/devices/{device}/messages/${body.id}`);
    if (['delivered', 'read', 'failed'].includes(now.body?.state)) break;
    await new Promise((done) => setTimeout(done, 250));
  }
  return body.id ?? maker.in.at(-1)?.sample;
}

/** Whether a list has something in it, also when it stands inside the answer. */
const filled = (body: any) => (Array.isArray(body) ? body : Object.values(body).find(Array.isArray) ?? []).length > 0;
/** The answer without the long rows of letters of a small picture. */
const short = (body: any) => typeof body === 'object' ? JSON.parse(JSON.stringify(body, (_, one) => typeof one === 'string' && /^[\w+/=]{200,}$/.test(one) ? `${one.slice(0, 24)}… (${one.length} letters)` : one)) : body;

function table(fields: Field[]): HTMLElement {
  return make('dl', {}, ...fields.map((f) =>
    make('div', {}, make('dt', {}, f.name, ' ', make('span', {}, f.type), ...(f.required ? [make('em', {}, 'needed')] : [])), make('dd', {}, ...words(f.about))),
  ));
}

async function fill(row: HTMLDetailsElement) {
  if (row.dataset.filled) return;
  row.dataset.filled = 'yes';
  const here = row.querySelector('script');
  const op: Op = here ? JSON.parse(here.textContent!) : (await load()).get(row.id)!;
  const area = op.path.split('/')[4] ?? '';
  const inputs = op.in.map((f) => ({ f, box: make('input', { value: known[`${area}/${f.name}`] ?? f.sample ?? '', placeholder: f.name === op.into ? 'Left empty, Run makes one first' : f.about.slice(0, 60) }) }));
  const asks = op.query.slice(0, 12);
  const query = asks.length ? make('input', { value: asks.filter((f) => f.required).map((f) => `${f.name}=${f.sample ?? ''}`).join('&'), placeholder: asks.map((f) => `${f.name}=`).join('&').slice(0, 60) }) : undefined;
  const text = op.body ? make('textarea', { value: sessionStorage.getItem(`wavepost-body-${op.id}`) ?? JSON.stringify(op.body, null, 2), spellcheck: false, rows: 6 }) : undefined;
  // A file inside the body stays on one line, and a picture is shown below it.
  const seen = make('img', { alt: 'The picture in this body', hidden: true });
  const look = () => {
    const [, data] = text?.value.match(/"((?:iVBORw0KGgo|UklGR)[\w+/=]+)"/) ?? [];
    seen.hidden = !data;
    if (data) seen.src = `data:image/${data[0] === 'i' ? 'png' : 'webp'};base64,${data}`;
  };
  if (text && /[\w+/=]{80}/.test(text.value)) text.wrap = 'off';
  look();
  text?.addEventListener('input', () => {
    look();
    sessionStorage.setItem(`wavepost-body-${op.id}`, text.value);
  });
  const [answer, said, then] = [make('pre', { hidden: true }), make('output'), make('p', { className: 'then', hidden: true })];
  let turn = 0;
  const run = make('button', { type: 'button', className: 'go' }, 'Run');
  const copied = make('button', { type: 'button', className: 'copy' }, 'Copy as curl');

  const path = () => {
    let made = op.path;
    for (const { f, box } of inputs) made = made.replace(`{${f.name}}`, encodeURIComponent(box.value.trim() || '-'));
    return query?.value ? `${made}?${query.value.replace(/^\?/, '')}` : made;
  };
  run.onclick = async () => {
    let body: unknown;
    said.className = 'no';
    try {
      body = text && JSON.parse(text.value);
    } catch (e) {
      // The answer below belongs to an earlier body.
      answer.hidden = then.hidden = true;
      return void (said.textContent = `This is not valid JSON: ${(e as Error).message}`);
    }
    run.disabled = true;
    said.className = '';
    said.textContent = 'Running…';
    then.hidden = true;
    const mine = ++turn;
    try {
      const empty = op.first && inputs.find(({ f, box }) => f.name === op.into && !box.value.trim());
      if (empty) {
        said.textContent = 'Making one first…';
        const id = await prepare(op);
        if (id) empty.box.value = known[`${area}/${op.into}`] = id;
      }
      let got = await call(op.verb, path(), body);
      const none = op.fills && got.status === 200 && !filled(got.body);
      if (none) {
        said.textContent = 'Making one first…';
        await prepare(op);
        got = await call(op.verb, path(), body);
        then.hidden = !filled(got.body);
        then.classList.remove('no');
        then.textContent = 'There was none in your sandbox yet, so Run made one.';
      }
      said.className = got.status < 400 ? '' : 'no';
      said.textContent = `${got.status} in ${got.ms} ms`;
      answer.hidden = false;
      answer.innerHTML = got.body === '' ? 'Done. There is nothing to show for this one.' : paint(short(got.body));
      // On a phone the answer begins below the edge.
      if (answer.getBoundingClientRect().top > innerHeight - 160) said.scrollIntoView({ block: 'center', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
      const id = got.body?.id ?? got.body?.[0]?.id ?? got.body?.items?.[0]?.id;
      // An answer of `groups` names the {group} of the operations beside it, one of `messages` their {id}.
      const beside = op.path.split('/').length === 5 && [...(await load()).values()].find((other) => other.first === op.id && other.path.split('/')[4] === area);
      if (id) known[`${area}/${beside ? beside.into : 'id'}`] = String(id);
      if (op.verb === 'POST' && got.body?.state === 'queued') {
        onward(got.body.id, (text, bad) => {
          if (mine !== turn) return;
          then.hidden = false;
          then.textContent = text;
          then.classList.toggle('no', bad);
        }).catch(() => {});
      }
    } catch (e) {
      said.className = 'no';
      said.textContent = (e as Error).message;
    }
    run.disabled = false;
  };
  copied.onclick = async () => {
    const guest = await sandbox();
    copy(curl(op.verb, path().replace('{device}', guest.device), text && JSON.parse(text.value.replaceAll('{device}', guest.device))).replace('$KEY', guest.key), copied);
  };

  const left = make('div', {});
  for (const [title, list] of [['Fields', op.fields], ['In the address', op.query]] as const) if (list.length) left.append(make('h3', {}, title), table(list));
  if (!left.childElementCount) left.append(make('h3', {}, 'Fields'), make('p', {}, 'None. The address says it all.'));
  const right = make('div', {});
  for (const { f, box } of inputs) right.append(make('label', {}, f.name, box));
  if (query) right.append(make('label', {}, 'After the question mark, if you like', query));
  if (text) right.append(make('label', {}, 'Body', text), seen);
  if (op.needs) right.append(make('p', { className: 'lead' }, ...words(`${NEEDS[op.needs]} Run shows you what the gateway says then.`)));
  right.append(make('div', { className: 'acts' }, run, copied, said), then, answer);
  row.append(make('div', { className: 'open' }, left, right));
}

/** The address keeps the search and the open operation, so both survive a reload and can be sent to somebody. */
function address(hash: string) {
  const word = find.value.trim();
  history.replaceState(null, '', `${location.pathname}${word ? `?find=${encodeURIComponent(word)}` : ''}${hash}`);
}
for (const row of document.querySelectorAll('details')) {
  row.addEventListener('toggle', () => {
    if (row.open) fill(row);
    if (row.dataset.quiet) return void delete row.dataset.quiet;
    if (row.open) address(`#${row.id}`);
    else if (location.hash === `#${row.id}`) address('');
  });
}

function search() {
  const words = asked(find.value);
  let any = false;
  for (const section of sections) {
    let some = 0;
    for (const row of section.querySelectorAll('details')) {
      const text = `${row.id.replaceAll('_', ' ')} ${row.querySelector('summary')!.textContent}`.toLowerCase();
      row.hidden = !words.every((w) => has(text, w));
      some += Number(!row.hidden);
    }
    section.hidden = !some;
    document.querySelector(`aside a[href="#${section.id}"] span`)!.textContent = String(some);
    any ||= some > 0;
  }
  document.getElementById('none')!.hidden = any;
}
find.oninput = () => {
  search();
  address(location.hash);
};
function open() {
  const named = location.hash && document.getElementById(location.hash.slice(1));
  if (!(named instanceof HTMLDetailsElement)) return !!named;
  named.open = true;
  named.scrollIntoView();
  return true;
}
addEventListener('hashchange', open);
find.value = new URLSearchParams(location.search).get('find') ?? '';
if (find.value) search();
document.documentElement.classList.remove('finding');
const first = document.querySelector<HTMLDetailsElement>('details.first')!;
// On a wide screen one example is open from the start. A phone has no room for it.
if (!open() && !find.value && matchMedia('(min-width: 861px)').matches) {
  first.dataset.quiet = 'yes';
  first.open = true;
} else first.classList.remove('first');

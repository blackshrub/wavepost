import { asked, has } from './words';
import { examples } from './examples.mjs';

interface Field { name: string; type: string; about: string; required?: boolean }
interface Op { id: string; query: Field[]; fields: Field[]; body?: object }

const find = document.getElementById('find') as HTMLInputElement;
const sections = [...document.querySelectorAll<HTMLElement>('.list section')];
let loaded: Promise<Map<string, Op>> | undefined;
const load = () =>
  (loaded ??= fetch('/operations.json')
    .then((r) => r.json())
    .then(examples)
    .then((list: Op[]) => new Map(list.map((op) => [op.id, op]))));

const make = (tag: string, more: Record<string, unknown> = {}, ...inside: (Node | string)[]): HTMLElement => {
  const node = document.createElement(tag);
  Object.assign(node, more);
  node.append(...inside);
  return node;
};
const words = (text: string) => text.split('`').map((part, i) => (i % 2 ? make('code', {}, part) : part));
const table = (fields: Field[]) =>
  make('dl', {}, ...fields.map((f) =>
    make('div', {}, make('dt', {}, f.name, ' ', make('span', {}, f.type), ...(f.required ? [make('em', {}, 'needed')] : [])), make('dd', {}, ...words(f.about))),
  ));

async function fill(row: HTMLDetailsElement) {
  if (row.querySelector('.open')) return;
  const op = (await load().catch(() => (loaded = undefined)))?.get(row.id);
  row.querySelector('.load-error')?.remove();
  if (!op) {
    row.append(make('p', { className: 'load-error' }, 'The example could not load. Close this row and open it again to retry.'));
    return;
  }
  if (row.querySelector('.open')) return;
  const left = make('div', {});
  for (const [title, list] of [['Fields', op.fields], ['In the address', op.query]] as const) if (list.length) left.append(make('h3', {}, title), table(list));
  if (!left.childElementCount) left.append(make('p', {}, 'No fields. The address says it all.'));
  const right = make('div', {});
  // The letters of a small picture say nothing to a reader.
  if (op.body) right.append(make('h3', {}, 'Example'), make('pre', {}, JSON.stringify(op.body, (_, one) => (typeof one === 'string' && one.length > 200 ? `${one.slice(0, 24)}…` : one), 2)));
  right.append(make('p', {}, make('a', { href: `/console#${op.id}` }, 'Open it in the console')));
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
  if (!(named instanceof HTMLDetailsElement)) return;
  named.open = true;
  named.scrollIntoView();
}
addEventListener('hashchange', open);
find.value = new URLSearchParams(location.search).get('find') ?? '';
if (find.value) search();
document.documentElement.classList.remove('finding');
open();

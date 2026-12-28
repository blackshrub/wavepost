// The list of people of a blast, as the text a person can also type.
export type Person = { phone: string; name: string };

const digits = (text: string) => text.replace(/\D/g, '');
/** The same names of the column as in src/blast.rs. */
const PHONE = /^(phone|number|to|whatsapp|phone_number)$/;

const markOf = (head: string) => (head.split(';').length > head.split(',').length ? ';' : ',');
const CELLS = { ',': /\s*("(?:[^"]|"")*"|[^,]*?)\s*(,|$)/g, ';': /\s*("(?:[^"]|"")*"|[^;]*?)\s*(;|$)/g };
const cellsOf = (line: string, mark: ',' | ';') => {
  const cells: string[] = [];
  for (const [, cell, end] of line.matchAll(CELLS[mark])) {
    cells.push(/^".*"$/.test(cell) ? cell.slice(1, -1).replaceAll('""', '"') : cell);
    if (!end) break;
  }
  return cells;
};

/** Whether the first line is a number already, so that there is no head. */
export const plain = (list: string) => /^\s*\+?[\d\s().-]+\s*(\n|$)/.test(list);

/** The numbers that stand in the list, with their digits only. */
export const listed = (list: string) => {
  const lines = list.trim().split('\n');
  if (plain(list)) return new Set(lines.map(digits).filter(Boolean));
  const mark = markOf(lines[0]);
  const at = cellsOf(lines[0], mark).findIndex((c) => PHONE.test(c.toLowerCase()));
  return new Set(lines.slice(1).flatMap((l) => digits(cellsOf(l, mark)[at] ?? '') || []));
};

/** Everybody in the list, each once, with what stands beside the number. */
export const rows = (list: string): { to: string; variables?: Record<string, string> }[] => {
  if (plain(list)) return [...listed(list)].map((to) => ({ to }));
  const [head, ...lines] = list.split('\n').flatMap((l) => l.trim() || []);
  if (!head) return [];
  const mark = markOf(head);
  const columns = cellsOf(head, mark);
  const at = columns.findIndex((c) => PHONE.test(c.toLowerCase()));
  const all = new Map<string, { to: string; variables?: Record<string, string> }>();
  for (const line of lines) {
    const cells = cellsOf(line, mark);
    const to = digits(cells[at] ?? '');
    const beside = columns.flatMap((c, n) => (n !== at && c && cells[n] ? [[c, cells[n]]] : []));
    if (to && !all.has(to)) all.set(to, beside.length ? { to, variables: Object.fromEntries(beside) } : { to });
  }
  return [...all.values()];
};

const PLACE = /\{\{\s*([^{}|]+?)\s*(?:\|([^{}]*))?\}\}/g;
/** A text in pieces. A place to fill in has the name of what comes there, and what this person gets. */
export const pieces = (text: string, values: Record<string, string | undefined> = {}) => {
  const all: { text: string; place?: string }[] = [];
  let from = 0;
  for (const m of text.matchAll(PLACE)) {
    if (m.index > from) all.push({ text: text.slice(from, m.index) });
    const known = Object.entries(values).find(([k, v]) => v?.trim() && k.toLowerCase() === m[1].toLowerCase())?.[1];
    all.push({ text: known ?? m[2] ?? m[1], place: m[1] });
    from = m.index + m[0].length;
  }
  if (from < text.length) all.push({ text: text.slice(from) });
  return all;
};
/** Whether brackets are left over, so that everybody would get the code in place of a name. */
export const broken = (text: string) => /\{\{|\}\}|\{name|name\}/i.test(text.replace(PLACE, ''));

/** The first line without a number, or with something beside it that is none. */
export const unread = (list: string) => {
  const lines = list.split('\n').flatMap((l) => l.trim() || []);
  if (!lines.length || plain(list)) return lines.find((l) => !plain(l));
  const mark = markOf(lines[0]);
  const at = cellsOf(lines[0], mark).findIndex((c) => PHONE.test(c.toLowerCase()));
  return at < 0 ? lines[0] : lines.slice(1).find((l) => !digits(cellsOf(l, mark)[at] ?? ''));
};

/** The list with these people below it, in the columns that it has. A list of bare numbers gets a head, so that names fit. */
export const added = (list: string, people: Person[]) => {
  const there = listed(list);
  const fresh = people.filter((p) => !there.has(digits(p.phone)));
  if (!fresh.length) return list;
  const text = !list.trim() ? 'phone,name' : plain(list) ? `phone,name\n${list.trim()}` : list.trim();
  const head = text.split('\n')[0];
  const mark = markOf(head);
  const columns = cellsOf(head, mark).map((c) => c.toLowerCase());
  const cell = (value: string) => (/[",;\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value);
  const rows = fresh.map((p) => columns.map((c) => (PHONE.test(c) ? digits(p.phone) : c === 'name' ? cell(p.name) : '')).join(mark));
  return [text, ...rows].join('\n');
};

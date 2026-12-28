// The list of people of a blast, as the text a person can also type.
export type Person = { phone: string; name: string };

const digits = (text: string) => text.replace(/\D/g, '');
/** The same names of the column as in src/blast.rs. */
const PHONE = /^(phone|number|to|whatsapp|phone_number)$/;

const markOf = (head: string) => (head.split(';').length > head.split(',').length ? ';' : ',');
const cellsOf = (line: string, mark: string) => line.split(mark).map((c) => c.trim().replace(/^"|"$/g, ''));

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

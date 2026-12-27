// A list as a file for a spreadsheet.

/** A spreadsheet takes a cell that begins with one of these for a formula, so it gets a sign in front that makes it text. */
const cell = (value: unknown) => {
  const text = String(value ?? '');
  const safe = /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
  return /[",\n\r]/.test(safe) ? `"${safe.replaceAll('"', '""')}"` : safe;
};
export const table = (head: string[], rows: unknown[][]) => `${[head, ...rows].map((row) => row.map(cell).join(',')).join('\r\n')}\r\n`;

/** Hands a text to the browser as a file. */
export const save = (name: string, text: string, type: string) => {
  // The mark in front tells a spreadsheet that the letters are UTF-8.
  const url = URL.createObjectURL(new Blob(['\ufeff', text], { type: `${type};charset=utf-8` }));
  Object.assign(document.createElement('a'), { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
};

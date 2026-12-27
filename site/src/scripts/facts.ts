// Numbers of the pages, read from the files of the repository when the site is built.
import operations from '../../public/operations.json';

const read = (files: Record<string, string>) => Object.values(files);
const tables = import.meta.glob<string>('../../../docs/switch/routes/*.tsv', { query: '?raw', import: 'default', eager: true });
const parity = read(import.meta.glob<string>('../../../docs/parity.md', { query: '?raw', import: 'default', eager: true }))[0];
const features = read(import.meta.glob<string>('../../../docs/switch/features.tsv', { query: '?raw', import: 'default', eager: true }))[0];
const ledger = read(import.meta.glob<string>('../../../docs/complaints.json', { query: '?raw', import: 'default', eager: true }))[0];

export const total = Object.values(operations.areas).reduce((sum, list) => sum + list.length, 0);
/** Those that work in the sandbox at the first press, measured by scripts/examples.mjs. */
export const runs = (Object.values(operations.areas).flat() as { needs?: string }[]).filter((op) => !op.needs).length;
export const many = (n: number) => n.toLocaleString('en');

const NAMES: Record<string, string> = { 'evolution-api': 'Evolution API', 'evolution-go': 'Evolution Go', openwa: 'OpenWA', waha: 'WAHA', waxum: 'waxum', wppconnect: 'WPPConnect', wuzapi: 'WuzAPI' };
// The first line names the columns.
const lines = (table: string) => table.split('\n').filter((line) => line && !line.startsWith('#')).slice(1).map((line) => line.split('\t'));
/** For each other gateway: how many of its routes you can do here, and how many are only about its own insides. */
export const field = Object.entries(tables)
  .map(([file, table]) => {
    const kinds = lines(table).map((cells) => cells[1]);
    const here = kinds.filter((kind) => kind === 'op' || kind === 'way').length;
    const [, version] = table.match(/^# (version: \S+|date: \S+)/m)!;
    return { version: version.replace('date:', 'of').replace(':', ''), name: NAMES[file.split('/').at(-1)!.replace('.tsv', '')], here, inside: kinds.length - here };
  })
  .concat({ version: `of ${parity.match(/\(commit \w+, ([\d-]+)\)/)?.[1]}`, name: 'GOWA', here: parity.match(/^- \[x\]/gm)?.length ?? 0, inside: 0 })
  .sort((a, b) => b.here + b.inside - a.here - a.inside);
export const routes = field.reduce((sum, one) => sum + one.here, 0);
export const wishes = lines(features).filter((cells) => ['op', 'way'].includes(cells[3])).length;
export const complaints: number = ledger ? JSON.parse(ledger).troubles.flatMap((one: any) => Object.values(one.issues).flat()).length : 0;

/** The routes of the other gateways, from the tables in docs/switch/routes and from the contract our tests hold GOWA to. */
import evolution from '../../../tests/it/evolution_api/contract.json';
import openwa from '../../../tests/it/openwa/contract.json';
import waha from '../../../tests/it/waha/contract.json';
import wuzapi from '../../../tests/it/wuzapi/contract.json';
import gowa from '../../../tests/it/gowa/contract.json';
import checks from '../../../scripts/routes.mjs?raw';
import operations from '../../public/operations.json';
import type { Gateway, Row } from './fit';
import { page } from './links.mjs';

const tables = import.meta.glob<string>('../../../docs/switch/routes/*.tsv', { query: '?raw', import: 'default', eager: true });
const ops = new Map<string, { id: string; verb: string; path: string }>(Object.entries(operations.areas).flatMap(([area, list]) => list.map((op) => [`${area}.${op.id.slice(area.length + 1)}`, op] as const)));
// The ones people look for most come first.
const ORDER = ['evolution-api', 'waha', 'openwa', 'gowa', 'wuzapi', 'evolution-go', 'wppconnect', 'waxum'];
const OPEN = ['/health', '/metrics', '/v1/events', '/v1/openapi.json', '/dashboard/'];
/** Routes of others that WavePost answers under their own address, each called by a test. */
const routes = (all: { method: string; path: string }[]) => new Set(all.map(({ method, path }) => `${method} ${path}`));
const SAME: Record<string, Set<string>> = { 'evolution-api': routes(evolution), openwa: routes(openwa), waha: routes(waha), wuzapi: routes(wuzapi) };
const MOVES = checks.match(/const MOVES = \[(.*?)\]/)![1];
const ENGINES: Record<string, string> = JSON.parse(checks.match(/const ENGINES = (\{.*?\});/)![1]);

export function gateways(): Gateway[] {
  const all = Object.entries(tables).map(([at, text]): Gateway => {
    const file = at.split('/').at(-1)!;
    const lines = text.split('\n').filter(Boolean);
    const about = Object.fromEntries(lines.flatMap((line) => [line.match(/^# (\w+): (.+)$/)].filter((found) => found !== null).map((found) => [found[1], found[2]])));
    const id = file.slice(0, -4);
    const rows = lines.filter((line) => !line.startsWith('#') && !line.startsWith('route\t')).map((line): Row => {
      const [route, kind, answer, note] = line.split('\t');
      const [verb, path] = route.split(' ');
      if (SAME[id]?.has(route)) return [verb, path, 'same', []];
      const ours = answer.split(',').filter(Boolean).map((one): [string, string?] => {
        const op = ops.get(one);
        if (kind === 'op') return [`${op!.verb} ${op!.path}`, `/console#${op!.id}`];
        return one.endsWith('.md') || one.includes('.md#') ? ['The guide', page(`../../../${one}`, `docs/switch/routes/${file}`)] : [`${OPEN.includes(one) ? 'GET ' : one === '/mcp' ? 'POST ' : ''}${one}`];
      });
      return [verb, path, kind === 'op' || kind === 'way' ? 'new' : 'none', ours, note || undefined];
    });
    return { id, name: about.name, read: `${about.version ? `version ${about.version}, ` : ''}commit ${about.commit} of ${about.date}`, moves: MOVES.includes(`'${id}'`), engine: ENGINES[id], rows };
  });
  all.push({ id: 'gowa', name: 'GOWA', read: 'version 10.10.0', moves: true, rows: gowa.map(({ method, path }): Row => [method.toUpperCase(), path, 'same', []]) });
  return all.sort((a, b) => ORDER.indexOf(a.id) - ORDER.indexOf(b.id));
}

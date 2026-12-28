/** The order of the documentation. A page that stands nowhere here comes last, so that none is lost. */
import type { CollectionEntry } from 'astro:content';
const SHELF: [string, string[]][] = [
  ['Start', ['install', 'first-steps', 'features', 'practice', 'dashboard', 'keep-your-number', 'questions']],
  ['Build', ['webhooks', 'events', 'bots', 'ai-agents', 'chatwoot', 'buttons', 'libraries', 'official-api', 'relay', 'plugins', 'passkey']],
  ['Run', ['settings', 'reliability', 'several-machines', 'network', 'upkeep']],
  ['Move from another gateway', ['move', 'switch', 'switch/evolution-api', 'switch/evolution-go', 'parity', 'switch/openwa', 'switch/waha', 'switch/waxum', 'switch/wppconnect', 'switch/wuzapi']],
  ['Project', ['words', 'scenarios', 'complaints', 'roadmap']],
  ['Other languages', ['start/id', 'start/es', 'start/pt', 'start/zh']],
];
const SHORT: Record<string, string> = { switch: 'All routes', parity: 'GOWA', 'start/id': 'Bahasa Indonesia', 'start/es': 'Español', 'start/pt': 'Português', 'start/zh': '简体中文' };
export const slug = (id: string) => (id === 'routes' ? 'switch' : id);
export const title = (doc: CollectionEntry<'docs'>) => doc.body?.match(/^# (.+)$/m)?.[1].replaceAll('`', '') ?? doc.id;
export function shelf(docs: CollectionEntry<'docs'>[]) {
  const left = new Map(docs.filter((doc) => doc.id !== 'comparison').map((doc) => [slug(doc.id), doc]));
  const rows = SHELF.map(([name, ids]) => ({
    name,
    list: ids.flatMap((id) => {
      const doc = left.get(id);
      left.delete(id);
      return doc ? [{ to: `/docs/${id}`, name: SHORT[id] ?? (id.startsWith('switch/') ? title(doc).replace(/^From | to WavePost$/g, '') : title(doc)) }] : [];
    }),
  }));
  if (left.size) rows.push({ name: 'More', list: [...left].map(([id, doc]) => ({ to: `/docs/${id}`, name: title(doc) })) });
  // The reference is made from the description of the program and not from a document.
  rows[1].list.unshift({ to: '/docs/reference', name: 'All operations' });
  return rows;
}

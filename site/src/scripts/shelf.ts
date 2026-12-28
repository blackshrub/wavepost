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

/** The language of a page that is not in English. */
const TONGUE: Record<string, string> = { 'start/id': 'id', 'start/es': 'es', 'start/pt': 'pt', 'start/zh': 'zh-Hans' };
export const tongue = (id: string) => TONGUE[id];
export const tongues = Object.entries(TONGUE).map(([id, lang]) => ({ lang, to: `/docs/${id}` }));

/** What a search engine shows under the title: said here, or else the first sentences of the page. */
const ABOUT: Record<string, string> = {
  'ai-agents': 'WavePost is an MCP server. Your agent can read and send WhatsApp messages, and a person can approve each one first.',
  buttons: 'Send WhatsApp buttons, lists and cards with one request, and what to send when every phone has to show it.',
  chatwoot: 'Answer WhatsApp from Chatwoot. Every person becomes one conversation, with files, replies and ticks, and messages wait when Chatwoot is away.',
  'keep-your-number': 'How to lower the risk that WhatsApp restricts or bans your number, and what WavePost does for it from the first start.',
  parity: 'All 146 operations of GOWA answer in WavePost with the same paths. Each one is tested against the contract of GOWA.',
  relay: 'Let your own program carry the messages: a web chat, SMS or the inbox of an app, next to your WhatsApp numbers in one gateway.',
  roadmap: 'What WavePost does today, each point covered by a test, and what comes next.',
  'several-machines': 'Run WavePost on Kubernetes or Docker Swarm, with a second server that takes over, and spread many numbers over several gateways.',
  events: 'Every event WavePost sends, with its fields: messages, states, numbers, groups and calls. Read them by webhook, WebSocket or plain HTTP.',
  'first-steps': 'Link a WhatsApp number, send the first message and receive an answer, step by step with curl.',
  install: 'Install a WhatsApp gateway with one Docker command, or as a program for Linux, Windows and macOS. It needs no database and no second container.',
  move: 'Leave GOWA, WuzAPI or Evolution Go and keep your WhatsApp numbers without a new QR code. See first what would come along.',
  practice: 'Test a WhatsApp app without a phone. Six practice people read, answer, stay silent, are switched off or refuse.',
  questions: 'Can my WhatsApp number be banned? Which library is inside? Does it send anything to you? Short answers about WavePost.',
  reliability: '10,000 WhatsApp messages, 100 crashes, 0 lost. How WavePost keeps a message on disk until it is sent, and how to repeat the test.',
  webhooks: 'Receive WhatsApp messages by webhook, signed and tried again until your server takes them. Also into Kafka, RabbitMQ, NATS and SQS.',
  words: 'Queued, sending, accepted, delivered, read: what each state of a WhatsApp message means, and what to do when one stays behind.',
};
export function about(doc: CollectionEntry<'docs'>) {
  if (ABOUT[doc.id]) return ABOUT[doc.id];
  const plain = (doc.body ?? '').replace(/```[\s\S]*?```|<!--[\s\S]*?-->|<[^>]+>/g, '');
  const first = plain.split(/\n\s*\n/).map((part) => part.trim()).find((part) => part.length > 50 && !/^[#|>\-*[]*\s*$|^[#|>-]/.test(part)) ?? title(doc);
  const text = first.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1').replace(/[`*]/g, '').replace(/\s+/g, ' ');
  // Whole sentences as long as they fit, for a cut one says less.
  let kept = '';
  for (const one of text.match(/[^.。!?]+(?:[.。!?]+(?=\s|$|[^\x00-\x7f])|$|[.!?]+)/g) ?? [text]) {
    if (kept && (kept + one).length > 165) break;
    kept += one;
  }
  return kept.trim();
}

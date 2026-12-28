/** The order of the documentation. A page that stands nowhere here comes last, so that none is lost. */
import type { CollectionEntry } from 'astro:content';
const SHELF: [string, string[]][] = [
  ['Start', ['install', 'first-steps', 'send', 'whatsapp-api', 'features', 'practice', 'dashboard', 'keep-your-number', 'questions']],
  ['Build', ['webhooks', 'events', 'follow-ups', 'login-codes', 'google-sheets', 'n8n', 'bots', 'ai-agents', 'chatwoot', 'buttons', 'libraries', 'official-api', 'relay', 'plugins', 'passkey']],
  ['Run', ['settings', 'reliability', 'several-machines', 'network', 'upkeep']],
  ['Move from another gateway', ['move', 'switch', 'switch/evolution-api', 'switch/evolution-go', 'parity', 'switch/openwa', 'switch/waha', 'switch/waxum', 'switch/wppconnect', 'switch/wuzapi']],
  ['Project', ['words', 'scenarios', 'complaints', 'roadmap']],
  ['Other languages', ['start/id', 'start/es', 'start/pt', 'start/zh']],
];
const SHORT: Record<string, string> = { send: 'Send from your code', 'whatsapp-api': 'Phone or Cloud API', n8n: 'n8n', switch: 'All routes', parity: 'GOWA', 'start/id': 'Bahasa Indonesia', 'start/es': 'Español', 'start/pt': 'Português', 'start/zh': '简体中文' };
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

/** What a search engine shows as the title: the words people look for. The page itself keeps its short heading. */
const NAMES: Record<string, string> = {
  install: 'Install a self-hosted WhatsApp API with Docker',
  'first-steps': 'First steps: link a WhatsApp number, send, receive',
  send: 'Send a WhatsApp message with Python, Node.js, PHP or curl',
  'whatsapp-api': 'WhatsApp API without Meta approval or business account',
  n8n: 'n8n WhatsApp without a business account',
  features: 'All features of a self-hosted WhatsApp gateway',
  practice: 'Test a WhatsApp bot without a phone',
  dashboard: 'WhatsApp gateway dashboard with a team inbox',
  'keep-your-number': 'WhatsApp API and bans: keep your number',
  questions: 'WhatsApp gateway: common questions',
  webhooks: 'WhatsApp webhooks that lose nothing',
  events: 'WhatsApp webhook events and their fields',
  'follow-ups': 'WhatsApp follow-up messages that stop at an answer',
  'login-codes': 'WhatsApp OTP: send and check login codes',
  'google-sheets': 'WhatsApp to Google Sheets, and back',
  bots: 'WhatsApp bot with Typebot, Dify, n8n or OpenAI',
  'ai-agents': 'WhatsApp MCP server for AI agents, self-hosted',
  chatwoot: 'Chatwoot WhatsApp integration, self-hosted',
  buttons: 'WhatsApp API buttons, lists and cards',
  'official-api': 'WhatsApp Cloud API and linked phones in one gateway',
  plugins: 'Plugins for a WhatsApp gateway in JavaScript',
  passkey: 'WhatsApp asks for a passkey when linking a device',
  settings: 'Settings of the WhatsApp gateway',
  reliability: 'A WhatsApp message queue that survives crashes',
  'several-machines': 'WhatsApp gateway on Kubernetes and Docker Swarm',
  move: 'Change WhatsApp gateway without a new QR code',
  routes: 'Every route of 7 WhatsApp gateways, side by side',
  parity: 'GOWA alternative with the same paths',
  words: 'WhatsApp message states and error 463 explained',
  complaints: 'What people ask WhatsApp gateways for, sorted',
  'start/id': 'WA gateway gratis dan open source di server sendiri',
  'start/es': 'API de WhatsApp gratis y open source en tu servidor',
  'start/pt': 'API de WhatsApp grátis e open source no seu servidor',
  'start/zh': '免费开源的 WhatsApp API 网关，可自行部署',
};
export const headline = (doc: CollectionEntry<'docs'>) => {
  if (doc.id.startsWith('switch/')) return `${title(doc).replace(/^From | to WavePost$/g, '')} alternative, free and open source · WavePost`;
  const name = NAMES[doc.id] ?? title(doc);
  return name.includes('WavePost') ? name : `${name} · WavePost`;
};

/** What a search engine shows under the title: said here, or else the first sentences of the page. */
const ABOUT: Record<string, string> = {
  send: 'One HTTP request sends a WhatsApp message, to a person or a group. Tested examples for Python, Node.js, PHP and curl, with no library to install.',
  'whatsapp-api': 'Link the phone you have and send WhatsApp messages from your program in a minute. What that allows, what it risks, and when the Cloud API is better.',
  n8n: 'Connect n8n to the WhatsApp number you have with a QR code. Free nodes, a trigger, and a workflow to copy that answers messages by itself.',
  'start/id': 'WhatsApp gateway gratis dan open source di server Anda sendiri. Kirim dan terima pesan lewat REST API dan webhook. Bisa dicoba tanpa ponsel.',
  'start/es': 'Pasarela de WhatsApp gratis y de código abierto en tu propio servidor. Envía y recibe mensajes por API REST y webhooks. Pruébala sin teléfono.',
  'start/pt': 'Gateway de WhatsApp grátis e de código aberto no seu servidor, alternativa à Evolution API. API REST e webhooks. Dá para testar sem celular.',
  'ai-agents': 'WavePost is an MCP server. Your agent can read and send WhatsApp messages, and a person can approve each one first.',
  buttons: 'Send WhatsApp buttons, lists and cards with one request, and what to send when every phone has to show it.',
  chatwoot: 'Answer WhatsApp from Chatwoot. Every person becomes one conversation, with files, replies and ticks, and messages wait when Chatwoot is away.',
  'keep-your-number': 'How to lower the risk that WhatsApp restricts or bans your number, and what WavePost does for it from the first start.',
  parity: 'All 150 operations of GOWA answer in WavePost with the same paths. Each one is tested against the contract of GOWA.',
  relay: 'Let your own program carry the messages: a web chat, SMS or the inbox of an app, next to your WhatsApp numbers in one gateway.',
  roadmap: 'What WavePost does today, each point covered by a test, and what comes next.',
  'several-machines': 'Run WavePost on Kubernetes or Docker Swarm, with a second server that takes over, and spread many numbers over several gateways.',
  events: 'Every event WavePost sends, with its fields: messages, states, numbers, groups and calls. Read them by webhook, WebSocket or plain HTTP.',
  'first-steps': 'Link a WhatsApp number, send the first message and receive an answer, step by step with curl.',
  install: 'Install a WhatsApp gateway with one Docker command, or as a program for Linux, Windows and macOS. It needs no database and no second container.',
  'follow-ups': 'Send a few WhatsApp messages one after the other, days apart. As soon as the person answers, the rest stays unsent.',
  'login-codes': 'Send a WhatsApp login code and check it with two requests. The code works once, and nobody can guess it. Also for Supabase.',
  'google-sheets': 'Every WhatsApp message becomes a row in your Google Sheet, and a tab with phone numbers becomes a blast. Set up in three steps.',
  move: 'Leave Evolution API, WAHA, OpenWA, GOWA, WuzAPI or Evolution Go and keep your WhatsApp numbers without a new QR code. See first what would come along.',
  practice: 'Test a WhatsApp app without a phone. Six practice people read, answer, stay silent, are switched off or refuse.',
  questions: 'Can my WhatsApp number be banned? Which library is inside? Does it send anything to you? Short answers about WavePost.',
  reliability: '10,000 WhatsApp messages, 100 crashes, 0 lost. How WavePost keeps a message on disk until it is sent, and how to repeat the test.',
  webhooks: 'Receive WhatsApp messages by webhook, signed and tried again until your server takes them. Also into Kafka, RabbitMQ, NATS and SQS.',
  words: 'Queued, sending, accepted, delivered, read: what each state of a WhatsApp message means, and what to do when one stays behind.',
};
export function about(doc: CollectionEntry<'docs'>) {
  if (doc.id.startsWith('switch/')) {
    const name = title(doc).replace(/^From | to WavePost$/g, '');
    const [, all, ours] = doc.body!.match(/has (\d+) routes\. For (\d+) of them/)!;
    return `${name} and WavePost side by side: crashes, webhooks, memory, and ${all} routes with the one to call instead. ${ours} have a direct match.`;
  }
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

// Makes public/operations.json, what the API page shows, from the description a running gateway gives of itself.
//   node scripts/operations.mjs http://127.0.0.1:3000
import { readFileSync, writeFileSync } from 'node:fs';

const doc = await (await fetch(`${process.argv[2] ?? 'http://127.0.0.1:3000'}/v1/openapi.json`)).json();
const see = (x) => {
  const about = x?.description;
  while (x?.$ref) x = x.$ref.split('/').slice(1).reduce((at, part) => at[part], doc);
  return about && x ? { ...x, description: about } : (x ?? {});
};
const real = (schema) => {
  const s = see(schema);
  const one = (s.anyOf ?? s.oneOf)?.filter((x) => x.type !== 'null');
  return one?.length === 1 ? { ...see(one[0]), description: s.description ?? see(one[0]).description } : s;
};

const type = (schema) => {
  const s = real(schema);
  const many = s.enum ?? s.oneOf?.map((x) => x.const).filter(Boolean);
  if (many?.length) return many.filter((x) => x !== null).join(' | ');
  const own = [s.type].flat().filter((t) => t && t !== 'null').join(' or ');
  return own === 'array' ? `list of ${type(s.items ?? {}).split(' | ').length > 1 ? 'words' : type(s.items ?? {})}` : own || 'object';
};

// Small files, because the sandbox has no way out to fetch one: the wave of the mark, and a short tone.
const PICTURE = { base64: 'iVBORw0KGgoAAAANSUhEUgAAAGAAAABgAgMAAACf9p+rAAAACVBMVEX/ikwrEDP///9k13C+AAABC0lEQVR42u2UMXLFIAxEHxrcU/x/H46QI3OgFPRhRimQEDiZ1CmsGdsgsdIuAsNjjz32p+VfpgLwcQZStcCVzkB5WcABlRoQgYvpSCUVW/ACgeEprpePhhMqk0xVgFlRQL2m+6Ab3VNIdgTNSeG0miMOIWUhegSnU31LoFrqvNIJm5BNhiOKZUmrnuBCarx7ILKzXJrEHWnj2gKRyKAdsjGegX6SUgJBLTAGJN8Vcd4Vus7v2BFlnQQ2hM55o0GxkhJNUOjRGglly9qOmBS27RSWkG4KlBviNFkNoNkzbgg9N0fCSRyqAzE4uiz8ENJuiH7mtED/tIXtS2/X7j0H7/uF9Hl+flWP/S/7BgCzPdK0PxLWAAAAAElFTkSuQmCC' };
const SOUND = { base64: 'T2dnUwACAAAAAAAAAADu8vBEAAAAABJ6BSEBE09wdXNIZWFkAQE4AYC7AAAAAABPZ2dTAAAAAAAAAAAAAO7y8EQBAAAAmoAqKAE+T3B1c1RhZ3MNAAAATGF2ZjU5LjI3LjEwMAEAAAAdAAAAZW5jb2Rlcj1MYXZjNTkuMzcuMTAwIGxpYm9wdXNPZ2dTAAS4cQAAAAAAAO7y8EQCAAAAcWrVyh8XFxESExAQFBITExUUDxEWEA8TEBIPDx8dDBIREA8QCILiNEVFWJq34IhhnqHo1ofp4QOyWqAIo0DoAzw0ojNJca2yuZ3jhgCRKLaGUAidVfDkXfvcBCqEd3McvWT4CJ1fsHcyqlc+AQJtFrOZKQ8MCJ1fsHcyql5YIuelu48gOonRgAidc6A96uabsRzb5Kim8s0InV+wdzKqXDNXRQPsGx9dCJ0ATPIJxX8xPVoE36uLZpKJR4wInJAr405aeB3sAPwZ93S+slQInJAr405afg3jpuPhYYsXWhCgCJyQK+NLm0yHpfFp1Jv75hsvRQickCvjTlp4EPMmr6w9msk0hpPfQAickCvjTlp65KUL8LSMdZ8C5AaACJyQK+NOWngegGpKc6ZGCJyQK+NOWnsEgafwf+CudxwInJd44IdWfSM84JqB4sflznuu6O6ACJyQK+NOWnsEdpYVK6cB+wicjJoEARkPHIV+Y9ULeAickCtYcq5m2Zr2oon2VjAd0bYInJAr405aevsNIz0hDuKgCJyXeOCHVnzKA3t/1FGgqyboCJyQK+NOWnsEdpiarOTACJyMmgQBGQ8chYV+hh4kCJ3XpTToqUdFTBZBTj2cVL8/f0Fuzv0xTtqfyhf1uQigb08uZ8dqYitknFtUaspwu64mmkMIfdSq+aAoCJ6yZLHlsyDtbemACJ6yZLG7ApCGswW6Ua21UApQCJ6yZLHic1JPB6IaQfJQM8wInrJkseWzIO1ueT0P3kNgCJ6oDvwCMxg2xTn3Xn5sCIMPmQ/dHyFhDBYKlO+S3A==' };
const FILM = { base64: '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' };
const STICKER = { base64: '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' };
const PAPER = { base64: 'SW52b2ljZSAzMTgKQmxhY2sgZm9yZXN0IGNha2UsIDggcGVvcGxlClJwIDI4NS4wMDAK', name: 'invoice-318.txt' };
const LATER = Math.floor(Date.now() / 1000) + 864000;
const ANA = '447700900001';
// What fits one operation only.
const OWN = {
  follow_ups_start: { people: [{ to: ANA, variables: { name: 'Ana' } }] }, follow_ups_update: { name: 'Reminder' },
  messages_send_voice: { file: SOUND }, messages_send_audio: { file: SOUND }, messages_send_video: { file: FILM }, messages_send_video_note: { file: FILM },
  messages_send_gif: { file: FILM }, messages_send_sticker: { file: STICKER }, messages_send_document: { file: PAPER },
  messages_send_bill: { text: 'Your order 318', bill: { reference: '318', currency: 'BRL', items: [{ name: 'Black forest cake', price: 120 }] } }, messages_vote: { options: ['Friday'] },
  messages_send_raw: { message: { conversation: 'Hello' } }, messages_request_payment: { amount: 120, currency: 'BRL' }, messages_answer_event: { answer: 'going' }, messages_answer_payment: { answer: 'decline' },
  messages_send_channel_invite: { channel: '120363025246125486@newsletter' }, messages_send_channel_admin_invite: { channel: '120363025246125486@newsletter' },
  webhooks_create: { url: 'https://example.com/whatsapp', events: ['message.*'], device: '{device}' },
  blasts_create: { recipients: [{ to: ANA, variables: { name: 'Ana' } }, { to: '447700900002', variables: { name: 'Ben' } }] },
  blasts_preview: { recipients: [{ to: ANA, variables: { name: 'Ana' } }, { to: '447700900002', variables: { name: 'Ben' } }] },
  bots_create: { service: { type: 'practice' } }, rules_create: { words: ['price'], reply: { type: 'text', text: 'From $28. Shall I send the list?' } },
  schedules_create: { content: { type: 'text', text: 'Your table is booked for tomorrow.' } }, media_convert: { file: SOUND, to: 'voice' }, chats_change_all: { change: 'clear' },
  incoming_create: { content: { type: 'text', text: 'Order {{number}} is ready.' } }, incoming_test: { fields: { number: 318 } }, bots_start: { text: 'What does a cake cost?' }, cloud_connect: { phone_number_id: '106540352242922' },
  status_post_text: { audience: [ANA] }, status_post_image: { audience: [ANA] }, status_post_video: { file: FILM, audience: [ANA] }, status_post_voice: { file: SOUND, audience: [ANA] }, status_send_more: { audience: ['447700900002'] },
  business_add_product: { name: 'Black forest cake', pictures: [PICTURE], price: 32, currency: 'USD' }, business_change_product: { name: 'Carrot cake' },
  messages_send_group_invite: { group: '120363000000000001@g.us' }, groups_join_private: { group: '120363000000000001@g.us', admin: ANA, expires_at: LATER }, privacy_change: { value: 'contacts' }, relay_connect: { url: 'https://example.com/whatsapp', number: '447700900009' },
  messages_practice: { from: ANA, name: 'Ana', content: { type: 'text', text: 'Is the cake ready?' } },
  relay_receive: { from: ANA, content: { type: 'text', text: 'Is the cake ready?' } }, relay_status: { state: 'read', ids: ['3EB0C767D26A1B3F5C'] },
};
// What has to be there before an operation can work on it. The page makes it first, by itself.
const MAKES = {
  follow_ups: 'follow_ups_create',
  group: 'groups_create', channel: 'channels_create', community: 'communities_create', label: 'labels_save', product: 'business_add_product', collection: 'business_add_collection',
  messages: 'messages_send_text', webhooks: 'webhooks_create', blasts: 'blasts_create', bots: 'bots_create', incoming: 'incoming_create', rules: 'rules_create', schedules: 'schedules_create', status: 'status_post_text', media: 'media_upload', labels: 'messages_send_text',
};
const FIRST = {
  messages_vote: 'messages_send_poll', messages_votes: 'messages_send_poll', messages_file: 'messages_send_image', messages_file_link: 'messages_send_image', messages_call_off: 'messages_send_event',
  messages_cancel: ['messages_send_text', { send_at: LATER }], messages_ask_again: null, webhooks_resend: null, schedules_resume: null,
};
// Lists that are empty in a new sandbox. The page fills them with one before it shows them.
const FILLS = {
  follow_ups_list: 'follow_ups_create',
  groups_list: 'groups_create', channels_list: 'channels_create', communities_list: 'communities_create', labels_list: 'labels_save', blasts_list: 'blasts_create', bots_list: 'bots_create', incoming_list: 'incoming_create',
  rules_list: 'rules_create', schedules_list: 'schedules_create', status_list: 'status_post_text', chats_list: 'messages_send_text', contacts_list: 'contacts_save',
};
const first = (op, path) => {
  if (FILLS[op.operationId]) return { fills: FILLS[op.operationId] };
  const area = op.tags[0];
  // Things with a name of their own first: a label is put on a message, a file belongs to a channel.
  const making = Object.keys(MAKES).find((name) => path.includes(`/{${name}}`));
  if (!making && !path.includes('/{id}')) return {};
  const [id, more] = [making ? MAKES[making] : FIRST[op.operationId] === undefined ? MAKES[area] : FIRST[op.operationId]].flat();
  return id && id !== op.operationId ? { first: id, into: making ?? 'id', ...(more && { more }) } : {};
};
// examples.mjs runs every example in a clean sandbox and writes down which of them need more than the sandbox has.
const needs = JSON.parse(readFileSync(new URL('./needs.json', import.meta.url), 'utf8'));
const SAMPLES = {
  setting: 'last_seen', template: 'hours', server_id: '100', business: '447700900009', username: 'demo', label: '7', query: 'ready', after: '0', metric: 'request_count', to: '447700900001', phone: '447700900001', chat: '447700900001', contact: '447700900001', participants: ['447700900001', '447700900002'], phones: ['447700900001', '447700900404'],
  text: 'Hello from the API page.', url: 'https://wavepost.dev/og.png', link: 'https://wavepost.dev', name: 'Try-out', question: 'Which day suits you?', options: ['Friday', 'Saturday'], answer: 'Friday',
  latitude: -7.2575, longitude: 112.7521, emoji: '👍', title: 'Opening hours', about: 'Open from nine to five', starts_at: Math.floor(Date.now() / 1000) + 864000, send_at: Math.floor(Date.now() / 1000) + 864000,
  file: PICTURE, picture: PICTURE, note: 'Prefers mornings', groups: ['120363025246125486@g.us'], user: '447700900002',
  message_ids: ['3EB0C767D26A1B3F5C'], invite: 'https://chat.whatsapp.com/AbCdEfGhIjKlMnOpQrStUv', code: 'AbCdEfGhIjKlMnOpQrStUv', shortcut: 'hours', button: 'Choose', correct: 'Friday',
  owner: '447700900001', product_id: '4711', first_at: Math.floor(Date.now() / 1000) + 864000, contacts: [{ name: 'Ana', phone: '447700900001' }], content: { type: 'text', text: 'Hi {{name}}' }, recipients: [{ to: '447700900002', variables: { name: 'Ben' } }],
  color: 1, description: 'Made on the API page', keyword: 'price', message: 'Hello',
};
const sample = (name, schema, depth = 0) => {
  if (name in SAMPLES) return SAMPLES[name];
  const s = real(schema);
  if (s.default !== undefined && s.default !== null) return s.default;
  const word = s.enum?.[0] ?? s.const ?? s.oneOf?.[0]?.const;
  if (word !== undefined) return word;
  const kind = [s.type].flat().find((t) => t !== 'null');
  if (kind === 'array') return depth > 3 ? [] : Array.from({ length: name === 'items' || name === 'cards' ? 2 : 1 }, () => sample('', s.items ?? {}, depth + 1));
  if (kind === 'boolean') return true;
  if (kind === 'integer' || kind === 'number') return s.minimum || 1;
  if (kind === 'object' || s.oneOf || s.anyOf) return depth > 3 ? {} : body(s.oneOf?.[0] ?? s.anyOf?.[0] ?? s, depth + 1);
  return 'text';
};
const body = (schema, depth = 0) => {
  const s = real(schema);
  return Object.fromEntries((s.required ?? []).map((name) => [name, sample(name, s.properties[name], depth)]));
};
const field = (name, schema, required) => ({ name, type: type(schema), about: see(schema).description ?? real(schema).description ?? '', ...(required && { required: true }) });

const areas = {};
for (const [path, verbs] of Object.entries(doc.paths))
  for (const [verb, op] of Object.entries(verbs)) {
    if (!op.operationId) continue;
    const params = (op.parameters ?? []).map(see);
    const made = first(op, path);
    const content = op.requestBody?.content ?? {};
    const json = content['application/json']?.schema;
    const s = json && real(json);
    const fields = s?.properties ? Object.entries(s.properties).map(([n, p]) => field(n, p, s.required?.includes(n))) : [];
    (areas[op.tags[0]] ??= []).push({
      id: op.operationId, verb: verb.toUpperCase(), path, about: op.summary, scope: op['x-permission'],
      in: params.filter((p) => p.in === 'path' && p.name !== 'device').map((p) => ({ ...field(p.name, p.schema, true), sample: (made.into !== p.name && SAMPLES[p.name]) || '' })),
      query: params.filter((p) => p.in === 'query').map((p) => ({ ...field(p.name, p.schema, p.required), ...(p.description && { about: p.description }), ...(p.required && { sample: SAMPLES[p.name] ?? '' }) })),
      fields: fields.sort((a, b) => !!b.required - !!a.required),
      ...made, ...(needs[op.operationId] && { needs: needs[op.operationId] }),
      ...(s && { body: s.oneOf ? { type: 'text', to: SAMPLES.to, text: SAMPLES.text } : { ...body(json), ...OWN[op.operationId] } }),
    });
  }
writeFileSync(new URL('../public/operations.json', import.meta.url), JSON.stringify({ version: doc.info.version, areas }));
console.log(Object.values(areas).flat().length, 'operations');

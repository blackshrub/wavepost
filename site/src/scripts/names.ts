// What an operation does in a few words, from the first sentence of its description.
const OWN: Record<string, string> = {
  messages_send_text: 'Send a text', messages_send: 'Send any kind of message', messages_practice: 'Write to yourself as a practice person',
  messages_send_group_invite: 'Invite somebody to a group', messages_send_channel_admin_invite: 'Invite somebody to run a channel', messages_send_channel_invite: 'Invite people to follow a channel',
  messages_send_raw: "Send WhatsApp's own form of a message", messages_send_products: 'Send several products', messages_send_flow: 'Send a form of several screens',
  messages_send_link: 'Send a link with a preview', messages_send_document: 'Send a file', messages_send_contacts: 'Send a contact',
};
const JOIN = /, (?=and|or|such|which|with|when|also|as|in|without|by|the|for|on|it|so|but|until|like|from|to|named|told|what|your|how)|: /;
export const short = (op: { id: string; about: string }) => OWN[op.id] ?? op.about.split(/\.(?:\s|$)/)[0].split(JOIN)[0].replaceAll('`', '');

/** The six who live behind the sandbox, and what each of them shows. */
export const people = [
  { phone: '6281200000001', name: 'Ana', habit: 'reads it and writes back' },
  { phone: '6281200000002', name: 'Ben', habit: 'reads it and stays silent' },
  { phone: '6281200000100', name: 'Citra', habit: 'gets it and does not open it' },
  { phone: '6281200000200', name: 'Dimas', habit: 'has the phone switched off' },
  { phone: '6281200000463', name: 'Eka', habit: 'is new, and WhatsApp refuses the chat' },
  { phone: '6281200000404', name: 'Dewi', habit: 'has no WhatsApp' },
];
export const person = (at: string) => people.find((one) => one.phone === at.split('@')[0].replace(/\D/g, ''));
export const ORDER = ['queued', 'sending', 'accepted', 'delivered', 'read'];
/** Crest, hollow, crest: one wave over five stops, each in the middle of its fifth. */
export const wave = (high: number) => {
  let line = `M0 ${high / 2}`;
  for (let x = 10; x <= 1000; x += 10) line += `L${x} ${(high / 2 - high * 0.35 * Math.cos(Math.PI * (x / 200 - 0.5))).toFixed(1)}`;
  return line;
};
export const span = (ms: number) => (ms < 1000 ? `${Math.max(0, Math.round(ms))} ms` : ms < 60000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.round(ms / 60000)} min`);

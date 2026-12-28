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
  { phone: '447700900001', name: 'Ana', brief: 'writes back', habit: 'reads it and writes back' },
  { phone: '447700900002', name: 'Ben', brief: 'stays silent', habit: 'reads it and stays silent' },
  { phone: '447700900100', name: 'Chloe', brief: 'leaves it unread', habit: 'gets it and does not open it' },
  { phone: '447700900200', name: 'Diego', brief: 'phone is off', habit: 'has the phone switched off' },
  { phone: '447700900463', name: 'Elena', brief: 'is refused', habit: 'is new, and WhatsApp refuses the chat' },
  { phone: '447700900404', name: 'Felix', brief: 'no WhatsApp', habit: 'has no WhatsApp' },
];
export const person = (at: string) => people.find((one) => one.phone === at.split('@')[0].replace(/\D/g, ''));
export const ORDER = ['queued', 'sending', 'accepted', 'delivered', 'read'];
export const span = (ms: number) => (ms < 1000 ? `${Math.max(0, Math.round(ms))} ms` : ms < 60000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.round(ms / 60000)} min`);

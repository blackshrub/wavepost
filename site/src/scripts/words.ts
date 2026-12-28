/** The words people type, and the words of the documentation. Both searches use this. */
const SAME = [
  ['image', 'picture', 'photo', 'pic', 'gambar', 'foto'],
  ['file', 'document', 'pdf', 'attachment', 'dokumen'],
  ['webhook', 'webhooks', 'incoming', 'receive', 'inbound', 'callback', 'events'],
  ['voice', 'audio', 'sound'],
  ['blast', 'broadcast', 'bulk', 'campaign'],
  ['key', 'token', 'login', 'password'],
  ['otp', 'code', 'codes', 'verification', '2fa'],
  ['follow-up', 'follow-ups', 'followup', 'sequence', 'drip'],
  ['sheet', 'sheets', 'spreadsheet', 'csv', 'excel'],
  ['device', 'number', 'instance', 'session', 'account'],
  ['buttons', 'button', 'list', 'menu'],
  ['location', 'map', 'gps'],
  ['schedule', 'later', 'reminder'],
  ['status', 'story', 'stories'],
  ['channel', 'newsletter'],
  ['delete', 'remove', 'revoke'],
  ['bot', 'chatbot', 'ai'],
  ['install', 'setup', 'docker'],
  ['backup', 'back up', 'export', 'restore'],
];
const SMALL = new Set('a an the to my our your on in of for with how do does i is it can get and or by from'.split(' '));

/** What was typed, without the small words. Each word comes with the others that mean the same. */
export function asked(text: string): string[][] {
  const words = text.toLowerCase().split(/[^\p{L}\p{N}_/-]+/u).filter(Boolean);
  const heavy = words.filter((word) => !SMALL.has(word));
  return (heavy.length ? heavy : words).map((typed) => {
    // A slip in a word of the list above is put right, so that its group still answers.
    const word = typed.length < 5 || SAME.flat().includes(typed) ? typed : (SAME.flat().find((other) => other.length > 4 && near(other, typed)) ?? typed);
    return [word, ...SAME.filter((group) => group.includes(word)).flat().filter((other) => other !== word)];
  });
}

/** One letter wrong, missing, too many or in the wrong place. */
function near(a: string, b: string): boolean {
  if (Math.abs(a.length - b.length) > 1) return false;
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  const [x, y] = [a.slice(i), b.slice(i)];
  return x.slice(1) === y.slice(1) || x.slice(1) === y || x === y.slice(1) || (x[0] === y[1] && x[1] === y[0] && x.slice(2) === y.slice(2));
}

/** 0 when the text does not have it, 1 as it was typed, less for another word or a slip of the finger. */
export function has(text: string, group: string[]): number {
  if (text.includes(group[0])) return 1;
  if (group.slice(1).some((word) => text.includes(word))) return 0.6;
  if (group[0].length < 5) return 0;
  return text.split(/[^\p{L}\p{N}]+/u).some((word) => word.length > 4 && near(word, group[0])) ? 0.5 : 0;
}

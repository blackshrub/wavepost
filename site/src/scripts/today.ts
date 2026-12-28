// The page /today: what the checks against the real WhatsApp say. Written by scripts/watch-whatsapp.mjs, every three hours.
export interface Check { at: string; ok: boolean; version?: string; ms?: number }
export interface Checks { since: string; checks: number; connected: number; versions: number; list: Check[] }

const HOUR = 3_600_000;
const DAYS = 14;
const say = (at: string, how: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat('en-GB', { timeZone: 'UTC', ...how }).format(new Date(at));
const clock = (at: string) => at.slice(11, 16);
const day = (at: string) => say(at, { day: 'numeric', month: 'long' });
const safe = (text: string) => text.replace(/[^\w.:-]/g, '');
const many = (n: number, one: string) => `${n.toLocaleString('en-US')} ${one}${n === 1 ? '' : 's'}`;

/** How long ago, in words. Two checks may be missed before we say that we do not know. */
function ago(at: string, now: number): string {
  const minutes = Math.max(0, Math.round((now - Date.parse(at)) / 60_000));
  if (minutes < 2) return 'a minute ago';
  if (minutes < 90) return `${minutes} minutes ago`;
  const hours = Math.round(minutes / 60);
  return hours < 48 ? `${hours} hours ago` : `${Math.round(hours / 24)} days ago`;
}

/** `now` is left out while the page is built: then it names the moment itself. */
export function answer({ list }: Checks, now?: number): { state: 'yes' | 'no' | 'unknown'; short: string; long: string } {
  const last = list.at(-1);
  const old = !last || (now !== undefined && now - Date.parse(last.at) > 7 * HOUR);
  if (!last || old) return { state: 'unknown', short: 'We cannot say.', long: last ? `The last check was ${ago(last.at, now!)}, and it ${last.ok ? 'connected' : 'did not connect'}.` : 'There is no check yet.' };
  const when = now === undefined ? `on ${day(last.at)} at ${clock(last.at)} UTC` : ago(last.at, now);
  const web = last.version ? `WhatsApp Web ${safe(last.version)}` : 'WhatsApp Web';
  if (!last.ok) return { state: 'no', short: 'Not right now.', long: `WavePost could not connect to ${web} ${when}. An alert went out to us.` };
  return { state: 'yes', short: `Yes, ${when}.`, long: `WavePost connected to ${web}, the version WhatsApp served at that moment.` };
}

/** One row a day, one cell for every three hours. */
export function days({ list }: Checks): string {
  const by = new Map<string, Check[]>();
  for (const one of list) {
    const key = one.at.slice(0, 10);
    by.set(key, [...(by.get(key) ?? []), one]);
  }
  const rows = [...by].slice(-DAYS).reverse().map(([date, all]) => {
    const cells = Array.from({ length: 8 }, (_, slot) => {
      const here = all.filter((one) => Math.floor(Number(one.at.slice(11, 13)) / 3) === slot);
      const shown = here.find((one) => !one.ok) ?? here.at(-1);
      if (!shown) return '<td><i class="none"></i><span class="hidden">no check</span></td>';
      const said = shown.ok ? `connected in ${shown.ms} ms` : 'did not connect';
      return `<td><i class="${shown.ok ? 'ok' : 'bad'}" title="${clock(shown.at)} UTC: ${said}${shown.version ? `, WhatsApp Web ${safe(shown.version)}` : ''}"><time datetime="${safe(shown.at)}">${clock(shown.at)}</time></i><span class="hidden">${said}</span></td>`;
    });
    return `<tr><th scope="row">${say(`${date}T00:00Z`, { day: 'numeric', month: 'short' })}</th>${cells.join('')}</tr>`;
  });
  return rows.join('');
}

/** The sums since the first check, and the last checks one by one. */
export function sums({ since, checks, connected, versions, list }: Checks): string {
  const quick = list.filter((one) => one.ok && one.ms).map((one) => one.ms!).sort((a, b) => a - b);
  const middle = quick[Math.floor(quick.length / 2)];
  return `<div><dt>${connected === checks ? `${many(checks, 'check')}` : `${connected} of ${many(checks, 'check')}`}</dt><dd>${connected === checks ? 'and every one connected' : 'connected'}, since ${day(since)}</dd></div>
    <div><dt>${many(versions, 'version')}</dt><dd>of WhatsApp Web came by in that time</dd></div>
    ${middle ? `<div><dt>${(middle / 1000).toFixed(1)} seconds</dt><dd>from the start to WhatsApp's QR code</dd></div>` : ''}`;
}

export const latest = ({ list }: Checks) => list.slice(-8).reverse().map((one) => `<tr><td><time datetime="${safe(one.at)}">${say(one.at, { day: 'numeric', month: 'short' })}, ${clock(one.at)}</time></td><td>${one.ok ? `${one.ms} ms` : 'Did not connect'}</td><td>${safe(one.version ?? 'unknown')}</td></tr>`).join('');

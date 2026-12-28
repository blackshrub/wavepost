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
  if (minutes < 120) return `${minutes} minutes ago`;
  const hours = Math.floor(minutes / 60);
  return hours < 48 ? `${hours} hours ago` : `${Math.round(hours / 24)} days ago`;
}

/** `now` is left out while the page is built: then it names the moment itself. */
export function answer({ list }: Checks, now?: number): { state: 'yes' | 'no' | 'unknown'; short: string; long: string } {
  const last = list.at(-1);
  const old = !last || (now !== undefined && now - Date.parse(last.at) > 7 * HOUR);
  if (!last || old) return { state: 'unknown', short: 'We cannot say.', long: last ? `The last check was ${ago(last.at, now!)}, and it ${last.ok ? 'connected' : 'did not connect'}.` : 'There is no check yet.' };
  const when = now === undefined ? `on ${day(last.at)} at ${clock(last.at)} UTC` : ago(last.at, now);
  const web = last.version ? `WhatsApp Web ${safe(last.version)}` : 'WhatsApp Web';
  if (!last.ok) return { state: 'no', short: 'Not right now.', long: `WavePost could not connect to ${web} ${when}. We got an alert. <a href="https://github.com/blackshrub/wavepost/issues">See what is known</a>, or <a href="/releases">look for an update</a>.` };
  return { state: 'yes', short: 'Yes.', long: `WavePost connected ${when}, to ${web}, and got the QR code that links a number.` };
}

/** One row a day, also for a day without a check, and one cell for every three hours. `now` tells what is still to come. */
export function days({ list }: Checks, now?: number): string {
  if (!list.length) return '';
  const until = Math.max(now ?? 0, Date.parse(list.at(-1)!.at));
  const start = Date.parse(list[0].at);
  const rows: string[] = [];
  for (let n = 0; n < DAYS; n++) {
    const date = new Date(until - n * 24 * HOUR).toISOString().slice(0, 10);
    const from = Date.parse(`${date}T00:00Z`);
    if (from + 24 * HOUR <= start) break;
    const cells = Array.from({ length: 8 }, (_, slot) => {
      const begin = from + slot * 3 * HOUR, end = begin + 3 * HOUR;
      const here = list.filter((one) => Date.parse(one.at) >= begin && Date.parse(one.at) < end);
      // A failure is never hidden behind a later check in the same three hours: then the box has two halves.
      const failed = here.find((one) => !one.ok);
      const shown = failed && here.at(-1)!.ok ? [failed, here.at(-1)!] : [failed ?? here.at(-1)];
      // Three hours that are not over yet may still get their check.
      if (!shown[0]) return end <= until && begin > start ? '<td><i class="missed" title="No check in these three hours">none</i></td>' : '<td><i class="later"></i></td>';
      const boxes = shown.map((one) => {
        const said = one!.ok ? `connected in ${one!.ms} ms` : 'did not connect';
        const time = shown.length > 1 ? '' : `<time datetime="${safe(one!.at)}">${clock(one!.at)}</time>`;
        return `<i class="${one!.ok ? 'ok' : 'bad'}" title="${clock(one!.at)} UTC: ${said}${one!.version ? `, WhatsApp Web ${safe(one!.version)}` : ''}">${time}</i><span class="hidden">${said}</span>`;
      });
      return `<td${shown.length > 1 ? ' class="both"' : ''}>${boxes.join('')}</td>`;
    });
    rows.push(`<tr><th scope="row">${say(`${date}T00:00Z`, { day: 'numeric', month: 'short' })}</th>${cells.join('')}</tr>`);
  }
  return rows.join('');
}

/** What the boxes mean. The last two only stand there when there is one of them. */
export function legend(html: string): string {
  return `<span><i class="ok"></i>Connected</span>${html.includes('class="bad"') ? '<span><i class="bad"></i>Did not connect</span>' : ''}${html.includes('class="missed"') ? '<span><i class="missed"></i>No check</span>' : ''}<span>One box for every three hours, in UTC</span>`;
}

/** The sums since the first check. Checks that did not happen are named too: the sums speak only of those that did. */
export function sums({ since, checks, connected, versions, list }: Checks, now?: number): string {
  if (!checks) return '';
  const missed = days({ since, checks, connected, versions, list }, now).split('class="missed"').length - 1;
  const how = connected < checks ? 'connected' : checks === 1 ? 'and it connected' : 'and every one connected';
  const quick = list.filter((one) => one.ok && one.ms).map((one) => one.ms!).sort((a, b) => a - b);
  const middle = quick[Math.floor(quick.length / 2)];
  return `<div><dt>${connected === checks ? `${many(checks, 'check')}` : `${connected} of ${many(checks, 'check')}`}</dt><dd>${how}, since ${day(since)}.${missed ? ` ${many(missed, 'check')} did not take place in the last ${DAYS} days.` : ''}</dd></div>
    <div><dt>${many(versions, 'version')}</dt><dd>of WhatsApp Web came by in that time.</dd></div>
    ${middle ? `<div><dt>${(middle / 1000).toFixed(1)} seconds</dt><dd>from the start to WhatsApp's QR code.</dd></div>` : ''}`;
}

/** The last eight checks one by one, and before them every one that failed. */
export const latest = ({ list }: Checks) => list.filter((one, n) => !one.ok || n >= list.length - 8).reverse().map((one) => `<tr><td><time datetime="${safe(one.at)}">${say(one.at, { day: 'numeric', month: 'short' })}, ${clock(one.at)}</time></td><td>${one.ok ? `${one.ms} ms` : 'Did not connect'}</td><td>${safe(one.version ?? 'unknown')}</td></tr>`).join('');

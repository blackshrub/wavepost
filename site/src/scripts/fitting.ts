// The page "Does your app fit?": reads what was pasted or opened, and shows the answer at once.
import { type Asked, type Fit, type Gateway, EXAMPLE, beside, fit, read, show, task } from './fit';

const by = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const log = by<HTMLTextAreaElement>('log'), choice = by<HTMLSelectElement>('gateway'), result = by('result'), what = by('what'), copy = by<HTMLButtonElement>('copy'), file = by<HTMLInputElement>('file');
const COPY = copy.textContent!, WHAT = what.textContent!;
let known: Promise<Gateway[]> | undefined;
let asked: Map<string, Asked>;
let now: Fit | undefined;

/** What was pasted stays in this tab, so that it is still there after a reload or a look at one of the links. */
const KEEP = 'wavepost-fit';
function keep() {
  try {
    if (log.value === EXAMPLE || !log.value) sessionStorage.removeItem(KEEP);
    else sessionStorage.setItem(KEEP, JSON.stringify({ text: log.value, name: what.textContent, choice: choice.value, asked: [...asked].slice(0, 5000) }));
  } catch {}
}
function kept(): boolean {
  try {
    const old = JSON.parse(sessionStorage.getItem(KEEP) ?? '');
    [log.value, what.textContent, choice.value, asked] = [old.text, old.name, old.choice, new Map(old.asked)];
    return true;
  } catch { return false; }
}
const lines = (gateway?: Gateway) => { const row = gateway?.rows.find((one) => one[0] === 'POST' && one[2] !== 'none' && one[1].length > 6); return row ? `${row[0]} ${row[1]}` : 'POST /message/sendText/shop'; };
/** On a phone the answer stands below the field. */
const reveal = () => { if (innerWidth <= 860 && now) result.scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); };

/** The routes of all gateways, fetched when somebody comes near the field. */
const all = () => (known ??= fetch('/fit.json').then((answer) => { if (!answer.ok) throw new Error(); return answer.json(); }).catch((error) => { known = undefined; throw error; }));

async function answer() {
  const words = asked;
  copy.textContent = COPY;
  keep();
  let gateways: Gateway[];
  try { gateways = await all(); } catch { return say('The list of requests did not load. Your text is still here.', 'Check your connection and change something in the field to try again.'); }
  if (words !== asked) return;
  now = fit(asked.values(), gateways, choice.value || undefined);
  const chosen = gateways.find((one) => one.id === choice.value);
  choice.options[0].text = now && !chosen ? `${now.gateway.name}, ${now.sure ? 'recognised' : 'a guess'}` : 'Recognise it';
  copy.disabled = !now;
  by('read').textContent = chosen ? `${chosen.name}: ${chosen.read}. ${beside(chosen)}` : '';
  if (!now) return log.value.trim()
    ? say(`No request of ${chosen?.name ?? 'a gateway we know'} in this text.`, `${chosen ? 'Choose another gateway, or paste' : 'Paste'} lines with a verb and a path, such as ${lines(chosen)}, or code with the address in it.`)
    : say('Paste something above to see what fits.', 'Lines of nginx, Caddy or Traefik work, and so do curl and code.');
  result.innerHTML = show(now);
  by('read').textContent = `${now.gateway.name}: ${now.gateway.read}. ${beside(now.gateway)}`;
  by('said').textContent = result.querySelector('h2')!.textContent;
}

function say(title: string, more: string) {
  now = undefined;
  copy.disabled = true;
  result.innerHTML = '<h2></h2><p class="nothing"></p>';
  result.children[0].textContent = title;
  result.children[1].textContent = more;
  by('said').textContent = title;
}

function typed() {
  asked = read(log.value);
  what.textContent = log.value === EXAMPLE ? WHAT : log.value ? 'Your requests' : 'Paste a log or code here';
  return answer();
}

/** A log can be larger than the field can show, so it is read piece by piece and only its first lines are shown. */
async function opened(one: File) {
  what.textContent = `Reading ${one.name}`;
  const found = new Map<string, Asked>();
  const text = one.stream().pipeThrough(new TextDecoderStream()).getReader();
  let left = '', start = '';
  for (let piece = await text.read(); !piece.done; piece = await text.read()) {
    const text = left + piece.value, end = text.lastIndexOf('\n') + 1;
    left = text.slice(end);
    if (start.length < 4000) start += text.slice(0, Math.min(end, 4000));
    read(text.slice(0, end), found);
  }
  read(left, found);
  log.value = (start || left).slice(0, 4000);
  what.textContent = one.name;
  asked = found;
  await answer();
  reveal();
}

let wait: ReturnType<typeof setTimeout>;
log.addEventListener('focus', () => { void all().catch(() => {}); if (log.value === EXAMPLE) log.select(); });
log.addEventListener('input', (event) => { clearTimeout(wait); wait = setTimeout(async () => { await typed(); if ((event as InputEvent).inputType === 'insertFromPaste') reveal(); }, 120); });
choice.addEventListener('change', () => { asked ??= read(log.value); void answer(); });
by('empty').addEventListener('click', () => { log.value = ''; choice.value = ''; void typed(); log.focus(); });
by('open').addEventListener('click', () => file.click());
file.addEventListener('change', () => { const one = file.files?.[0]; file.value = ''; if (one) void opened(one).catch(() => say('This file cannot be read.', 'Choose a log or a file with code.')); });
addEventListener('dragover', (event) => event.preventDefault());
addEventListener('drop', (event) => { const one = event.dataTransfer?.files[0]; if (one) { event.preventDefault(); void opened(one).catch(() => say('This file cannot be read.', 'Choose a log or a file with code.')); } });
copy.addEventListener('click', async () => {
  if (!now) { asked ??= read(log.value); await answer(); }
  if (!now) return;
  let said = 'Copied. Paste it into your agent.';
  try { await navigator.clipboard.writeText(task(now)); } catch { said = 'The browser did not allow it'; }
  copy.textContent = said;
  setTimeout(() => (copy.textContent = COPY), 2400);
});
if (kept()) void answer();
else if (log.value !== EXAMPLE) void typed();

// Makes the short film of the README, from the start command to the first message: docs/images/first-message.webp and the dark one.
//   node web/scripts/film.mjs target/release/wavepost [folder for the frames] [light or dark]
// It starts the program with practice numbers, walks through the dashboard in a real browser and keeps a picture of each step. The
// terminal prints what the program printed. Only waiting times are shortened or stretched, and the pointer is drawn on top.
// The program answers on port 3000 like the Docker image, so the port must be free. On Linux `unshare --net` gives it one of its own.
// Needs a Chrome (see chrome.mjs) and img2webp from libwebp.
import { execFile, spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdir, mkdtemp, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { find, launch, wait } from './chrome.mjs';

const [, , program, given, only] = process.argv;
const HERE = fileURLToPath(new URL('../..', import.meta.url));
const TICK = 50;
// The dashboard is 880 wide and stands in the film at nine tenths, and both are drawn at the size the file has.
const [LEFT, TOP, SMALL, SHARP] = [20, 98, 0.9, 2];
const LOOK = { width: 880, height: 600, scale: SMALL * SHARP };
const START = 'docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data ghcr.io/blackshrub/wavepost --demo';
const TITLE = 'From the start command to the first message';
const MESSAGE = 'Hello Ana, your order is ready. You can pick it up until 18:00.';

/** The page the film is drawn on. `show` draws one moment of it. */
const stage = (dark) => `<!doctype html><meta charset="utf-8"><style>
@font-face { font-family: Film; src: url(file://${HERE}web/public/fonts/reddit-sans.woff2); font-weight: 400 700 }
@font-face { font-family: Term; src: url(file://${HERE}web/public/fonts/reddit-mono.woff2) }
:root { ${
  dark
    ? '--back:#130c17; --bar:#2d2034; --line:#3b2c42; --ink:#f7eff5; --soft:#c9bacb; --term:#241929; --link:#ffb088'
    : '--back:#f3ece6; --bar:#fbf7f3; --line:#e8ddd8; --ink:#26132f; --soft:#5a4a60; --term:#fff; --link:#6b2680'
} }
* { box-sizing: border-box; margin: 0 }
body { width: 832px; height: 658px; background: var(--back); color: var(--ink); font: 14px/1.5 Film; overflow: hidden; position: relative }
header { position: absolute; left: 20px; right: 20px; top: 0; height: 58px; display: flex; align-items: center; justify-content: space-between }
h1 { font-size: 21px; font-weight: 700; letter-spacing: -.01em }
ol { display: flex; gap: 18px; list-style: none; padding: 0; color: var(--soft); font-size: 15px; font-weight: 500 }
li.on { color: var(--ink); font-weight: 700; box-shadow: 0 2px #ff8a4c }
main { position: absolute; left: 19px; top: 63px; width: 794px; height: 576px; border: 1px solid var(--line); border-radius: 10px; overflow: hidden; background: var(--term) }
nav { height: 34px; background: var(--bar); border-bottom: 1px solid var(--line); padding: 0 14px; font-size: 13px; line-height: 33px; color: var(--soft) }
section, main img { position: absolute; left: 0; top: 34px; width: 792px; height: 540px }
section { padding: 18px 16px; background: var(--term); font: 15px/1.6 Term; white-space: pre-wrap; word-break: break-all; color: var(--soft) }
section b { font-weight: 400; color: var(--ink) }
section i { font-style: normal; color: var(--link) }
section i.on { text-decoration: underline; text-underline-offset: 3px }
section u { text-decoration: none; background: var(--ink) }
svg { position: absolute; left: 0; top: 0; width: 22px; height: 26px }
</style><header><h1></h1><ol><li>Start<li>Open<li>Link<li>Send</ol></header>
<main><nav></nav><section></section><img></main>
<svg viewBox="0 0 22 26"><path d="M2 2v18.5l4.9-4.6 3 7 3.6-1.5-3-6.9h6.8z" fill="#26132f" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>
<script>
const $ = (s) => document.querySelector(s);
const safe = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
async function show({ title, step, lines, over, still, clear, x, y, hand }) {
  $('h1').textContent = title;
  document.querySelectorAll('li').forEach((e, i) => e.classList.toggle('on', i + 1 === step));
  $('nav').textContent = clear > 0.5 ? 'localhost:3000/dashboard' : 'Terminal';
  $('section').innerHTML = lines.map(([kind, text]) => kind === '$' ? '$ <b>' + safe(text) + '</b>'
    : safe(text).replace(/http\\S+start=\\w+/, (link) => '<i' + (over ? ' class=on' : '') + '>' + link + '</i>')).join('\\n') + '<u> </u>';
  const img = $('img');
  if (clear && img.name !== still) { img.src = still; img.name = still; await img.decode(); }
  img.style.opacity = clear;
  $('svg').style.opacity = hand;
  $('svg').style.transform = 'translate(' + (x - 2) + 'px,' + (y - 2) + 'px)';
  await document.fonts.ready;
  await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
}
</script>`;

/** Runs in the dashboard before its own script. */
const readies = () => {
  // The page moves only as far as it must, so its heading stays in the picture.
  const own = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function () {
    own.call(this, { block: 'nearest', behavior: 'instant' });
  };
  // Once the code to scan is drawn, the page gets no more answers until `goOn`, so nothing takes the code away.
  const ask = window.fetch;
  let free;
  window.fetch = async (...what) => {
    const answer = await ask(...what);
    await free;
    return answer;
  };
  const drawn = ({ target }) => {
    if (target.matches?.('.qr img')) free = new Promise((done) => (window.goOn = done));
  };
  // The window never hears that a picture has loaded, the document does.
  document.addEventListener('load', drawn, true);
};

/** Starts the program in a new folder and waits for the link it prints. */
async function start(folder) {
  const data = await mkdtemp(join(folder, 'data-'));
  const env = { ...process.env, WAVEPOST_DATA: data, WAVEPOST_UPDATE_CHECK: 'no', PORT: '3000' };
  const gate = spawn(program, ['--demo'], { env, stdio: ['ignore', 'pipe', 'pipe'] });
  // Also when something here goes wrong on the way.
  process.on('exit', () => gate.kill());
  let said = '';
  for (const out of [gate.stdout, gate.stderr]) out.on('data', (more) => (said += more));
  for (let i = 0; !/start=\w+\s/.test(said); i += 1) {
    if (i > 200 || gate.exitCode !== null) throw new Error(`the program does not start: ${said}`);
    await wait(50);
  }
  // In the image the data lies in /data, and a release has no -dev behind its number.
  const lines = said
    .trim()
    .replaceAll(data, '/data')
    .replace(/(\d)-dev\b/, '$1')
    .split('\n');
  return { gate, lines, link: said.match(/http\S+start=\w+/)[0] };
}

async function film(browser, dark, folder) {
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder, { recursive: true });
  const { gate, lines: log, link } = await start(folder);
  const page = await browser.page({ ...LOOK, dark });
  const paper = await browser.page({ width: 832, height: 658, scale: SHARP, dark });
  await writeFile(join(folder, 'stage.html'), stage(dark));
  await paper.open(`file://${folder}/stage.html`);

  const frames = [];
  const now = { title: TITLE, step: 0, lines: [['$', '']], still: 'last.png', clear: 1, x: 700, y: 560, hand: 0 };
  let at = 0;
  const play = (ms, change) => {
    const many = Math.max(1, Math.round(ms / TICK));
    for (let i = 1; i <= many; i += 1) {
      change?.(i / many);
      frames.push(structuredClone(now));
    }
  };
  const keep = async (name) => {
    now.still = name ?? `${String((at += 1)).padStart(2, '0')}.png`;
    await writeFile(join(folder, now.still), await page.picture());
  };
  const go = (x, y, ms = 450) => {
    const from = { x: now.x, y: now.y };
    play(ms, (k) => {
      const eased = k < 0.5 ? 4 * k ** 3 : 1 - (2 - 2 * k) ** 3 / 2;
      Object.assign(now, { x: from.x + (x - from.x) * eased, y: from.y + (y - from.y) * eased });
    });
  };
  const type = (text, ms) => {
    const line = now.lines.at(-1);
    play(ms, (k) => (line[1] = text.slice(0, Math.round(text.length * k))));
  };
  const say = (step, title) => Object.assign(now, { step, title });
  /** Goes to a control and presses it, with the look it has under the mouse. */
  const press = async (name, { exact = true, most, ms } = {}) => {
    const spot = await page.point(name, exact);
    go(LEFT + spot.x * SMALL, TOP + spot.y * SMALL, ms);
    await keep();
    play(200);
    const done = page.press(name, exact, most);
    // With `most` the film goes on at once, before the page has come to rest.
    await (most ? done.catch(() => {}) : done);
  };
  const write = async (name, text, by) => {
    for (let i = by; i < text.length + by; i += by) {
      await page.write(name, text.slice(0, i));
      await keep();
      play(TICK * 2);
    }
  };
  /** A picture of something that lasts a moment: the program holds its breath until it is taken. */
  const catches = async (look, ...more) => {
    await until(look, ...more);
    gate.kill('SIGSTOP');
    await keep().finally(() => gate.kill('SIGCONT'));
  };
  const until = async (look, ...more) => {
    for (let i = 0; !(await page.run(look, ...more)); i += 1) {
      if (i > 400) throw new Error(`never came: ${look}`);
      await wait(10);
    }
  };

  play(1500);
  now.lines = [['$', '']];
  play(200, (k) => (now.clear = 1 - k));
  say(1, 'Start it with practice numbers');
  play(300);
  type(START, 2100);
  play(350);
  // Docker answers with the id of the container, 64 random digits.
  now.lines.push(['', randomBytes(32).toString('hex')], ['$', '']);
  play(350);
  type('docker logs wavepost', 600);
  play(250);
  now.lines.push(...log.map((line) => ['', line]), ['$', '']);
  play(700);
  say(2, 'The log has the link to your dashboard');
  play(500);
  await paper.run((moment) => show(moment), now);
  const spot = await paper.run(() => {
    const { x, y } = document.querySelector('section i').getClientRects()[0];
    return { x: x + 190, y: y + 12 };
  });
  play(100, () => (now.hand = 1));
  go(spot.x, spot.y);
  now.over = true;
  play(300);

  await page.before(readies);
  await page.open(link);
  await keep();
  play(150, (k) => (now.clear = k));
  play(600);
  say(3, 'Link a number');
  await press('Link a number');
  await keep();
  play(400);
  await press('Name', { exact: false });
  await write('Name', 'shop', 1);
  await press('Continue', { most: 1 });
  // The practice phone scans the code 50 ms after it was made, and then its picture is gone. A page that was slower than that never
  // shows it. The number is then removed and linked again.
  for (let i = 1; ; i += 1) {
    await until(() => !!window.goOn || location.pathname.endsWith('/n/shop/number'));
    if (await page.run(() => document.querySelector('.qr img')?.naturalWidth > 0)) break;
    if (i === 20) throw new Error('the phone was faster than the page 20 times');
    console.log('the phone was faster than the page, once more');
    await page.run(async () => {
      window.goOn?.();
      await fetch('/v1/devices/shop', { method: 'DELETE', headers: { 'x-wavepost': '1' } });
    });
    await page.open(new URL('/dashboard/link', link).href);
    await page.write('Name', 'shop');
    await page.press('Continue', true, 1).catch(() => {});
  }
  await keep();
  await page.run(() => window.goOn());
  now.title = 'The practice phone scans the code';
  play(1300);
  await until(() => document.querySelector('main').innerText.includes('Everything works'));
  await page.rest();
  await keep();
  now.title = 'The number is linked';
  play(900);

  await press('Inbox');
  await keep();
  say(4, 'Write the first message');
  play(150);
  await press('New');
  await keep();
  play(150);
  await press('+62 812 0000 0001', { exact: false });
  const roll = (to) =>
    page.run((to) => {
      const all = [...document.querySelectorAll('dialog[open], dialog[open] *')];
      const box = all.find((e) => e.scrollHeight > e.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(e).overflowY));
      if (box && to !== null) box.scrollTop = to;
      return box?.scrollTop ?? 0;
    }, to);
  const top = await roll(null);
  await page.point('Message', false);
  const end = await roll(null);
  for (let i = 0; i <= 7; i += 1) {
    await roll(top + (end - top) * (1 - (1 - i / 7) ** 3));
    await keep();
    play(TICK);
  }
  await press('Message', { exact: false });
  await write('Message', MESSAGE, 6);
  await press('Send', { most: 1 });
  const all = (word) => {
    const named = [...document.querySelectorAll('main [aria-label], main [title]')].map((e) => e.getAttribute('aria-label') || e.title);
    const stops = named.filter((w) => ['Queued', 'Sending', 'Accepted', 'Delivered', 'Read'].includes(w));
    return !document.querySelector('dialog[open]') && stops.length > 0 && stops.every((w) => w === word);
  };
  for (const [word, title, ms] of [
    ['Sending', 'The dots tell how far it is', 250],
    ['Accepted', 'Accepted by WhatsApp', 500],
    ['Delivered', 'Delivered', 700],
    ['Read', 'Read', 450],
  ]) {
    await catches(all, word);
    now.title = title;
    play(ms);
  }
  await until(() => document.querySelector('main').innerText.includes('I read:'));
  await page.rest();
  await keep();
  now.title = 'And answered';
  play(600);
  await press('What happened to this message');
  await keep('last.png');
  now.title = 'Every step, with its time';
  play(1900);
  gate.kill();

  // What does not move is one picture that stands longer.
  const parts = [];
  for (const frame of frames) {
    const same = JSON.stringify(frame);
    if (parts.at(-1)?.same === same) parts.at(-1).ms += TICK;
    else parts.push({ same, frame, ms: TICK });
  }
  const list = [];
  for (const [i, { frame, ms }] of parts.entries()) {
    const file = join(folder, `frame-${String(i).padStart(3, '0')}.png`);
    await paper.run((moment) => show(moment), frame);
    await writeFile(file, await paper.picture());
    // A picture that fades into another has too many colours for the exact way of keeping it.
    const fades = frame.clear > 0 && frame.clear < 1;
    list.push(...(fades ? ['-lossy', '-q', '70'] : ['-lossless', '-q', '90']), '-m', '4', '-d', String(ms), file);
  }
  await writeFile(join(folder, 'frames.json'), JSON.stringify(parts.map(({ ms, frame }) => [ms, frame.title])));
  const out = join(HERE, 'docs/images', dark ? 'first-message-dark.webp' : 'first-message.webp');
  await promisify(execFile)('img2webp', ['-loop', '0', '-kmin', '0', '-kmax', '100000', ...list, '-o', out]);
  console.log(`${out}: ${(frames.length * TICK) / 1000} s, ${parts.length} pictures, ${(await stat(out)).size} bytes`);
}

if (!program) throw new Error('usage: node web/scripts/film.mjs <the program wavepost> [folder for the frames] [light or dark]');
const work = given ?? (await mkdtemp(join(tmpdir(), 'wavepost-film-')));
const browser = await launch(await find());
try {
  for (const look of only ? [only] : ['light', 'dark']) await film(browser, look === 'dark', join(work, look));
} finally {
  await browser.close();
}

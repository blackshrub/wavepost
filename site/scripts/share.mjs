// Draws the picture that stands beside a shared link, one for each page in src/scripts/share.json.
//   node scripts/share.mjs [CHROMIUM]
import { execFile } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { promisify } from 'node:util';

const run = promisify(execFile);
const at = (path) => new URL(path, import.meta.url);
const chromium = process.argv[2] ?? 'chromium';
const sharp = createRequire(createRequire(import.meta.url).resolve('astro'))('sharp');
const font = (name) => `data:font/woff2;base64,${readFileSync(at(`../../brand/fonts/${name}.woff2`), 'base64')}`;
const [head, body] = [font('gabarito'), font('reddit-sans')];
const mark = readFileSync(at('../../brand/logo/mark-on-orange.svg'), 'utf8');
const safe = (text) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;');
const stops = [[120, 531], [360, 561], [600, 491], [840, 519], [1080, 451]];
const wave = 'M0 566 C40 548 80 531 120 531 C200 531 270 566 360 561 C450 556 520 491 600 491 C690 491 750 526 840 519 C930 512 1000 451 1080 451 C1120 451 1160 458 1200 468';

const page = ([title, line]) => `<!doctype html><meta charset="utf-8"><style>
  @font-face { font-family: Gabarito; src: url(${head}); font-weight: 500 700; } @font-face { font-family: Reddit; src: url(${body}); font-weight: 400 700; }
  * { margin: 0; } body { position: relative; width: 1200px; height: 630px; overflow: hidden; background: #ff8a4c; color: #2b1033; }
  .name { position: absolute; left: 64px; top: 48px; display: flex; align-items: center; gap: 12px; font: 700 44px/1 Gabarito; letter-spacing: -0.01em; } .name svg { width: 68px; height: 68px; }
  .say { position: absolute; left: 64px; right: 64px; top: 146px; } h1 { font: 700 ${title.length > 26 ? 84 : 100}px/1.04 Gabarito; letter-spacing: -0.02em; text-wrap: balance; } p { margin-top: 20px; font: 400 35px/1.3 Reddit; }
  .wave { position: absolute; inset: 0; }
</style><svg class="wave" viewBox="0 0 1200 630"><path d="${wave} V630 H0Z" fill="#ff7230"/><path d="${wave}" fill="none" stroke="#2b1033" stroke-width="9"/>
${stops.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="13.5" fill="#fff" stroke="#2b1033" stroke-width="9"/>`).join('')}</svg>
<div class="name">${mark}WavePost</div><div class="say"><h1>${safe(title)}</h1><p>${safe(line)}</p></div>`;

const pages = Object.entries(JSON.parse(readFileSync(at('../src/scripts/share.json'), 'utf8')));
const dir = mkdtempSync(`${tmpdir()}/share-`);
let bytes = 0;
const one = async ([path, words]) => {
  const name = path.slice(1).replaceAll('/', '-');
  const out = at(`../public/share/${name}.png`);
  writeFileSync(`${dir}/${name}.html`, page(words));
  await run(chromium, ['--headless=new', '--no-sandbox', '--disable-gpu', '--hide-scrollbars', `--user-data-dir=${dir}/${name}`, '--window-size=1200,630', '--virtual-time-budget=3000', `--screenshot=${dir}/${name}.png`, `file://${dir}/${name}.html`]);
  await sharp(`${dir}/${name}.png`).png({ palette: true, colours: 32, effort: 10 }).toFile(out.pathname);
  bytes += statSync(out).size;
};
mkdirSync(at('../public/share/'), { recursive: true });
// Four at a time, so that the machine stays free for others.
await Promise.all([0, 1, 2, 3].map(async () => { for (let next; (next = pages.pop()); ) await one(next); }));
rmSync(dir, { recursive: true });
console.log(`${Math.round(bytes / 1024)} kB`);

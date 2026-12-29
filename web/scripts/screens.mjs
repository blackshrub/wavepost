// Opens every screen of the dashboard in a real browser, on a desktop and on a phone, light and dark, and says what a person
// would trip over: errors, text that is hard to read, things wider than the window, controls without a name.
//   node scripts/screens.mjs http://127.0.0.1:3000 KEY ["phone dark" or another look] [folder for pictures]
// Meant for a practice gateway, `wavepost --demo`: it makes chats, bots and webhooks there. The tests run it too, tests/it/browser.rs.
import { mkdir, writeFile } from 'node:fs/promises';
import { find, launch, wait } from './chrome.mjs';

const [, , at, key, only, pictures] = process.argv;
const LOOKS = [
  { name: 'desktop light', width: 1280, height: 900 },
  { name: 'desktop dark', width: 1440, height: 900, dark: true },
  { name: 'phone light', width: 360, height: 740, phone: true },
  { name: 'phone dark', width: 390, height: 844, phone: true, dark: true },
];
/** What opens a sheet or a menu, and on which screen. A press here changes nothing by itself. */
const SHEETS = [
  ['n/_/inbox', 'Choose a number'],
  ['n/_/inbox', 'Your sign-in and the look of this page'],
  ['n/_/inbox', 'New'],
  ['n/_/inbox', 'Filter'],
  ['n/_/inbox/_', 'More for this chat'],
  ['n/_/inbox/_', 'More for this message'],
  ['n/_/inbox/_', 'What happened to this message'],
  ['n/_/inbox/_', 'Send something else'],
  ['n/_/number', 'More for this number'],
  ['n/_/number', 'Connect Chatwoot'],
  ['n/_/blasts', 'New blast'],
  ['n/_/follow-ups', 'New follow-up'],
  ['n/_/follow-ups/_', 'Start for people'],
  ['n/_/schedules', 'New schedule'],
  ['n/_/replies', 'New reply'],
  ['n/_/replies', 'New text'],
  ['n/_/replies', 'See the answer'],
  ['n/_/calls', 'Call somebody'],
  ['webhooks', 'New webhook'],
  ['webhooks', 'Google Sheet'],
  ['webhooks/_/_', 'Change'],
  ['webhooks/_/_', 'More for this webhook'],
  ['incoming', 'New incoming webhook'],
  ['plugins', 'Install “Away calendar”'],
  ['plugins', 'Install a file'],
  ['keys', 'New key'],
  ['keys', 'Change'],
  ['server', 'Add a setting'],
  ['server', 'Add a proxy'],
];
/** Only a phone has a menu with the other screens. */
const ON_A_PHONE = [['n/_/inbox', 'More screens']];
const ON_A_DESKTOP = [['n/_/number', 'Test this number']];
const MOST = 3;

async function ask(method, path, body) {
  const headers = { authorization: `Bearer ${key}`, 'content-type': 'application/json' };
  const answer = await fetch(`${at}/v1/${path}`, { method, headers, body: body && JSON.stringify(body) });
  const said = await answer.text();
  if (!answer.ok) throw new Error(`${method} ${path}: ${answer.status} ${said.slice(0, 300)}`);
  return said ? JSON.parse(said) : null;
}

/** People with short names and very long ones, and one of everything the screens show. */
async function fill() {
  const shop = (path, body) => ask('POST', `devices/shop/${path}`, body);
  const [ana, budi, off, none] = ['6281200000001', '6281200000002', '6281200000200', '6281200000404'];
  const long = 'Toko Kelontong Berkah Sejahtera Abadi Makmur Sentosa Jaya Bersama Keluarga Besar';
  const { id: group } = await shop('groups', {
    name: `${long} Cabang Surabaya`,
    participants: [ana, budi],
    description: `${long}. `.repeat(3),
  });
  const text = (to, words) => shop('messages/text', { to, text: words });
  await text(ana, 'Good morning! Your order 1042 is ready.');
  await text(budi, `https://shop.example/orders/1042?${'a-very-long-address-without-a-space-'.repeat(6)}`);
  await text(off, 'أهلاً وسهلاً، طلبك جاهز 🎉');
  await text(none, 'Is this number right?').catch(() => null);
  await text(group, '*Bold*, _slanted_, ~gone~ and `code`\n> what somebody said\n- one\n- two');
  await shop('messages/poll', { to: group, question: `Which day? ${long}`, options: ['Monday', long, 'Wednesday'] });
  await shop('messages/location', { to: ana, latitude: -7.25, longitude: 112.75, name: long, address: long });
  await shop('messages/buttons', { to: ana, text: 'Do we deliver it?', buttons: [{ type: 'reply', id: 'yes', text: 'Yes, please' }] });
  await shop('messages/list', {
    to: budi,
    text: 'Choose',
    button: 'Open',
    sections: [{ title: 'Bread', rows: [{ id: '1', title: 'A loaf of brown bread', description: long.slice(0, 70) }] }],
  });
  await shop('blasts', {
    name: `Christmas opening hours for ${long}`,
    content: { type: 'text', text: 'We are open.' },
    recipients: [{ to: ana }, { to: budi }],
  });
  const steps = [
    { after_seconds: 0, content: { type: 'text', text: 'Hi {{name|there}}, here is the quote you asked for.' } },
    { after_seconds: 172_800, content: { type: 'text', text: 'Did you have a chance to look at it?' } },
  ];
  const follow = await shop('follow-ups', { name: `After a quote for ${long}`, steps });
  await shop(`follow-ups/${follow.id}/start`, { people: [{ to: ana }, { to: budi }, { to: none }] });
  const later = Math.floor(Date.now() / 1000) + 86_400;
  await shop('schedules', { name: long, to: ana, content: { type: 'text', text: 'See you tomorrow.' }, first_at: later, repeat: 'weekly' });
  await shop('rules', { name: long, words: ['price', 'how much', long.toLowerCase()], reply: { type: 'text', text: 'It is Rp 25.000.' } });
  await shop('bots', { name: `Helper of ${long}`, service: { type: 'practice' }, only: [budi] });
  await ask('POST', 'webhooks', { url: `http://127.0.0.1:9/${'hooks/'.repeat(12)}`, headers: { 'X-Shop': 'one' }, device: 'shop' });
  await ask('POST', 'keys', { name: `Reports of ${long}`, permissions: ['read'], devices: ['shop'] });
}

/** Runs in the page. Everything that is on the screen, or in the window that lies over it. */
function judge(width) {
  const wrong = [];
  // A button that has just come alive is still pale for one frame. What counts is the colour it comes to.
  for (const change of document.getAnimations()) if (change.effect.getComputedTiming().endTime !== Infinity) change.finish();
  const root = [...document.querySelectorAll('dialog[open]')].at(-1) ?? document.body;
  const words = (e) => (e.getAttribute('aria-label') || e.innerText || e.value || e.outerHTML).replace(/\s+/g, ' ').trim().slice(0, 50);
  const say = (e, what) => wrong.push(`${e.localName}${[...e.classList].map((c) => `.${c}`).join('')} "${words(e)}" ${what}`);
  const paper = Object.assign(document.createElement('canvas'), { width: 1, height: 1 }).getContext('2d', { willReadFrequently: true });
  const kept = new Map();
  // The browser itself turns every way to write a colour into red, green, blue and how much shines through.
  const read = (colour) => {
    if (!kept.has(colour)) {
      paper.clearRect(0, 0, 1, 1);
      paper.fillStyle = colour;
      paper.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = paper.getImageData(0, 0, 1, 1).data;
      kept.set(colour, [r, g, b, a / 255]);
    }
    return kept.get(colour);
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3]));
  const light = (c) => {
    const [r, g, b] = c.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  /** The colour behind an element, or nothing when a picture lies there. */
  const behind = (e) => {
    const layers = [];
    for (let at = e; at; at = at.parentElement) {
      const style = getComputedStyle(at);
      if (style.backgroundImage !== 'none') return null;
      const colour = read(style.backgroundColor);
      if (colour[3]) layers.push(colour);
      if (colour[3] === 1) break;
    }
    const last = matchMedia('(prefers-color-scheme: dark)').matches ? [0, 0, 0] : [255, 255, 255];
    return layers.reduceRight((under, top) => over(top, under), last);
  };
  const readable = (e, colour, style) => {
    const under = behind(e);
    if (!under) return;
    let shine = 1;
    for (let at = e; at; at = at.parentElement) shine *= Number(getComputedStyle(at).opacity);
    const [r, g, b, a] = read(colour);
    const [one, two] = [light(over([r, g, b, a * shine], under)), light(under)].sort((x, y) => y - x);
    const size = Number.parseFloat(style.fontSize);
    const large = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700);
    const contrast = (one + 0.05) / (two + 0.05);
    if (contrast < (large ? 3 : 4.5) - 0.01) say(e, `has a contrast of ${contrast.toFixed(2)}`);
  };
  const scrolls = (e) => {
    for (let at = e.parentElement; at && at !== document.body; at = at.parentElement)
      if (getComputedStyle(at).overflowX !== 'visible') return true;
    return false;
  };

  const extra = Math.max(document.documentElement.scrollWidth, innerWidth) - width;
  if (extra > 0) wrong.push(`the page is ${extra} px wider than the window`);
  for (const e of root.querySelectorAll('*')) {
    if (!e.checkVisibility({ visibilityProperty: true, opacityProperty: true, contentVisibilityAuto: true })) continue;
    const box = e.getBoundingClientRect();
    if (box.width < 2 || box.height < 2) continue;
    const style = getComputedStyle(e);
    if ((box.right > width + 1 || box.left < -1) && style.position !== 'fixed' && !scrolls(e))
      say(e, `reaches from ${box.left | 0} to ${box.right | 0}`);
    const off = e.closest(':disabled, [aria-disabled=true]');
    const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
    if (own && !e.closest('svg')) {
      if (Number.parseFloat(style.fontSize) < 12) say(e, `is written in ${style.fontSize}`);
      if (!off) readable(e, style.color, style);
      const cut =
        e.scrollWidth > e.clientWidth + 1 &&
        style.overflowX === 'hidden' &&
        style.textOverflow !== 'ellipsis' &&
        style.display !== 'inline';
      if (cut) say(e, 'is cut off without a sign');
    }
    if (e.matches('input, textarea') && e.placeholder && !e.value && !off) readable(e, getComputedStyle(e, '::placeholder').color, style);
    // What counts is where a press lands: next to the words it may land on a label, or on room that is not painted.
    const press = e.matches('button, select, summary, input, textarea, [role=switch], a') && style.display !== 'inline' && !off;
    if (press && (box.width < 24 || box.height < 24) && !e.closest('[inert]')) {
      e.scrollIntoView({ block: 'center', behavior: 'instant' });
      const { x, y, width: w, height: h } = e.getBoundingClientRect();
      const hitAt = (dx, dy) => document.elementFromPoint(x + w / 2 + dx, y + h / 2 + dy);
      // A menu that is open lies over it.
      if (!e.contains(hitAt(0, 0))) continue;
      const lands = (dx, dy) => {
        const hit = hitAt(dx, dy);
        return !!hit && (e.contains(hit) || (!!hit.closest('label') && hit.closest('label').control === e));
      };
      const label = e.labels?.[0]?.getBoundingClientRect();
      const wide = label && label.width >= 24 && label.height >= 24;
      // A menu that is open may lie over a part of it as well.
      const under = [-11.5, 11.5].some((d) =>
        [hitAt(d, 0), hitAt(0, d)].some(
          (hit) => hit?.closest('[popover]:popover-open, dialog[open]') && !hit.closest('[popover]:popover-open, dialog[open]').contains(e),
        ),
      );
      if (under) continue;
      if (!wide && ![-11.5, 11.5].every((d) => lands(d, 0) && lands(0, d))) say(e, `is only ${w | 0} by ${h | 0}`);
    }
  }
  return wrong;
}

// One name for all pages of a kind: two chats are both "n/_/inbox/_".
const kindOf = (path) =>
  path
    .split('/')
    .map((part, i, all) => ((all[0] === 'n' ? i === 1 || i > 2 : i > 0) && part ? '_' : part))
    .join('/');

async function walk(browser, look, told) {
  const page = await browser.page(look);
  const tell = (where, what) => told.add(`${where} | ${what} | ${look.name}`);
  const check = async (where) => {
    // 404 is how the API says that nobody has made a link for this number, and that a newer code took the place of this one.
    for (const fault of page.faults.splice(0))
      if (!/^404 from .*(\/link-page|\/statics\/qrcode\/[\w-]+\.png)$/.test(fault)) tell(where, fault);
    for (const what of await page.run(judge, look.width)) tell(where, what);
    for (const what of await page.nameless()) tell(where, what);
    if (!pictures) return;
    await writeFile(`${pictures}/${`${look.name} ${where}`.replace(/[^\w.: -]+/g, '-')}.png`, await page.picture());
  };
  const unfold = async (where) => {
    const folds = await page.run(() => {
      const root = [...document.querySelectorAll('dialog[open]')].at(-1) ?? document;
      const shut = [...root.querySelectorAll('details:not([open])')].filter((fold) => fold.checkVisibility());
      for (const fold of shut) fold.open = true;
      return shut.length;
    });
    if (!folds) return;
    await page.rest().catch((error) => tell(where, error.message));
    await check(`${where}, folds open`);
  };
  await page.open(`${at}/dashboard/`);
  // The answer that nobody is signed in yet belongs to this page.
  page.faults = page.faults.filter((f) => !/^401 from .*\/v1\/session$/.test(f));
  await check('sign in');
  await page.write('API key', key);
  await page.press('Sign in');
  page.faults.length = 0;

  const queue = ['', 'n/shop/number', 'connect', 'link'];
  const seen = new Map();
  while (queue.length) {
    const path = queue.shift();
    const kind = kindOf(path);
    const before = seen.get(kind) ?? [];
    if (before.includes(path) || before.length >= MOST) continue;
    seen.set(kind, [...before, path]);
    const where = kind || 'start';
    await page.open(`${at}/dashboard/${path}`).catch((error) => tell(where, error.message));
    await check(where);
    await unfold(where);
    const links = await page.run(() => {
      const base = new URL(document.baseURI).pathname;
      return [...document.querySelectorAll('a[href]')]
        .filter((a) => a.origin === location.origin && a.pathname.startsWith(base))
        .map((a) => decodeURIComponent(a.pathname.slice(base.length)));
    });
    queue.push(...links);
    if (before.length) continue;
    for (const [on, press] of [...SHEETS, ...(look.phone ? ON_A_PHONE : ON_A_DESKTOP)]) {
      if (on !== kind) continue;
      const inside = `${where}, ${press}`;
      try {
        // Some of them wait behind a fold that is only open when something is wrong, and a fold can come later than the page.
        await page.run(() => {
          const open = () => {
            for (const fold of document.querySelectorAll('details:not([open])')) if (!fold.closest('dialog')) fold.open = true;
          };
          open();
          new MutationObserver(open).observe(document.body, { childList: true, subtree: true, attributeFilter: ['open'] });
        });
        await page.press(press, false);
        await check(inside);
        await unfold(inside);
      } catch (error) {
        tell(inside, error.message);
      }
      await page.open(`${at}/dashboard/${path}`).catch((error) => tell(where, error.message));
    }
  }
  return [...seen].reduce((sum, [, paths]) => sum + paths.length, 0);
}

/** The eyes of this script are worth something only when they see a fault that is there. */
async function sharp(browser, told) {
  const page = await browser.page(LOOKS[0]);
  await page.open(`${at}/dashboard/`);
  // WavePost forbids styles that are written into the page, so these are set by the script.
  await page.run(() => {
    const put = (to, name, style, text = '') => {
      const e = Object.assign(document.createElement(name), { textContent: text });
      e.style.cssText = style;
      return to.appendChild(e);
    };
    const box = put(document.body, 'div', 'position:relative;background:#fff;color:#111;font-size:16px;z-index:9');
    document.body.prepend(box);
    put(box, 'p', 'color:#999', 'pale');
    put(box, 'p', 'opacity:.4', 'faint');
    put(box, 'p', 'font-size:9px', 'tiny');
    put(box, 'p', 'width:2000px', 'wide');
    put(box, 'p', 'width:60px;overflow:hidden;white-space:nowrap', 'much too long for this');
    put(box, 'button', 'width:10px;height:10px;min-height:0;padding:0;display:block;margin:30px', 'x').type = 'button';
    put(box, 'button', 'width:40px;height:40px').type = 'button';
    put(box, 'input', 'color:#111;background:#fff').placeholder = 'dim';
    const sheet = new CSSStyleSheet();
    sheet.replaceSync('::placeholder { color: #bbb !important; opacity: 1 }');
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  });
  const found = [...(await page.run(judge, LOOKS[0].width)), ...(await page.nameless())].join('\n');
  const due = [
    /"pale" has a contrast/,
    /"faint" has a contrast/,
    /"tiny" is written in 9px/,
    /"wide" reaches/,
    /"much too long.* is cut off/,
  ];
  due.push(/"x" is only 10 by 10/, /a button without a name/, /input.* has a contrast/, /px wider than the window/);
  for (const one of due) if (!one.test(found)) told.add(`the check itself | does not see ${one} | in\n${found}`);
}

const program = await find();
if (!program) {
  console.log('No browser here. Name one in WAVEPOST_BROWSER.');
  process.exit(3);
}
if (pictures) await mkdir(pictures, { recursive: true });
const looks = LOOKS.filter((look) => !only || look.name === only);
await fill().catch((error) => {
  // A second look at the same gateway finds everything there.
  if (!error.message.includes('409')) throw error;
});
// Ana answers after a moment.
for (let i = 0; i < 100 && !(await ask('GET', 'devices/shop/chats?unread=true')).total; i += 1) await wait(100);
const browser = await launch(program);
const told = new Set();
const started = performance.now();
const [, ...counts] = await Promise.all([sharp(browser, told), ...looks.map((look) => walk(browser, look, told))]);
await browser.close();
for (const line of [...told].sort()) console.log(line);
console.log(`${counts.join(' + ')} pages in ${((performance.now() - started) / 1000).toFixed(1)} s, ${told.size} remarks`);
process.exit(told.size ? 1 : 0);

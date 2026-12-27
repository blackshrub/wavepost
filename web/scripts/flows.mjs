// Does in a real browser what people do most on the dashboard, and looks at what the gateway then knows.
//   node scripts/flows.mjs http://127.0.0.1:3000 KEY [word of a flow]
// Meant for a practice gateway, `wigwag --demo`. The tests run it too, tests/it/browser.rs.
import assert from 'node:assert/strict';
import { find, launch, wait } from './chrome.mjs';

const [, , at, key, only] = process.argv;
const DESKTOP = { width: 1280, height: 900 };
const PHONE = { width: 390, height: 844, phone: true, dark: true };

async function ask(method, path, body) {
  const headers = { authorization: `Bearer ${key}`, 'content-type': 'application/json' };
  const answer = await fetch(`${at}/v1/${path}`, { method, headers, body: body && JSON.stringify(body) });
  const said = await answer.text();
  if (!answer.ok) throw new Error(`${method} ${path}: ${answer.status} ${said.slice(0, 300)}`);
  return said ? JSON.parse(said) : null;
}
async function until(what, fits) {
  for (let i = 0; i < 150; i += 1) {
    const got = await fits();
    if (got) return got;
    await wait(100);
  }
  throw new Error(`waited in vain until ${what}`);
}
async function enter(browser, look, path = '', before) {
  const page = await browser.page(look);
  if (before) await page.before(before);
  await page.open(`${at}/dashboard/`);
  await page.write('API key', key);
  await page.press('Sign in');
  page.faults.length = 0;
  await page.open(`${at}/dashboard/${path}`);
  return page;
}

const FLOWS = {
  /** A wrong key says so, the right one opens the door, and who signs out is out. */
  async door(browser) {
    const page = await browser.page(DESKTOP);
    await page.open(`${at}/dashboard/`);
    await page.write('API key', 'not-a-key');
    await page.press('Sign in');
    const said = await page.run(() => document.querySelector('.wrong, [role=alert]')?.textContent);
    assert.match(said ?? '', /key/i);
    await page.write('API key', key);
    await page.press('Sign in');
    await until('the inbox is there', () => page.run(() => document.querySelector('h1')?.textContent === 'Inbox'));
    await page.press('Your sign-in and the look of this page');
    await page.press('Sign out');
    await until('the door is there again', () => page.run(() => document.querySelector('h1')?.textContent === 'Sign in to Wigwag'));
  },

  /** The menu and the title count what is new, and the browser tells about it when somebody wants that. */
  async news(browser) {
    const page = await enter(browser, DESKTOP, 'n/shop/outbox', () => {
      window.told = [];
      window.Notification = class {
        static permission = 'granted';
        static requestPermission = async () => 'granted';
        constructor(title, { body }) {
          window.told.push(`${title}: ${body}`);
          window.last = this;
        }
        close() {}
      };
      document.hasFocus = () => false;
    });
    const now = () =>
      page.run(() => ({
        title: Number(/^\((\d+)\)/.exec(document.title)?.[1] ?? 0),
        menu: Number([...document.querySelectorAll('nav a')].map((a) => /^\s*Inbox\s*(\d+)/.exec(a.innerText)?.[1]).find(Boolean) ?? 0),
        told: window.told,
      }));
    const start = await now();
    // The people whose number ends in 001 write back.
    const write = (to, text) => ask('POST', 'devices/shop/messages/text', { to, text });
    await write('6281377700001', 'Hello');
    const one = await until('the first answer is counted', async () => ((await now()).title === start.title + 1 ? now() : null));
    assert.deepEqual([one.menu, one.told], [start.menu + 1, []]);
    await page.press('Your sign-in and the look of this page');
    await page.press('Tell me about new messages');
    await write('6281388800001', 'Are you there?');
    const two = await until('the browser tells', async () => ((await now()).told.length ? now() : null));
    assert.equal(two.told.length, 1);
    assert.match(two.told[0], /: I read: Are you there\?$/);
    await page.run(() => window.last.onclick());
    await until('the press opened the chat', () =>
      page.run(() => decodeURIComponent(location.pathname).endsWith('/inbox/6281388800001@s.whatsapp.net')),
    );
  },

  /** A group is run from its chat: new people, an admin, who may write, a new name. */
  async group(browser) {
    const { id } = await ask('POST', 'devices/shop/groups', { name: 'Harbour Bakery', participants: ['6281200000002'] });
    const page = await enter(browser, PHONE, `n/shop/inbox/${id}`);
    const read = () => ask('GET', `devices/shop/groups/${id}`);
    await page.press('Harbour Bakery', false);
    await page.press('Add people');
    await page.write('Their numbers', '6281399990001, 6281399990002');
    await page.press('Add');
    await until('two people joined', async () => (await read()).participants.length === 4);
    await page.press('What to do with +62 813 9999 0001', false);
    await page.press('Make admin');
    await until('one of them is an admin', async () =>
      (await read()).participants.some((p) => p.id.startsWith('6281399990001') && p.role === 'admin'),
    );
    const before = JSON.stringify(await read());
    await page.press('Only admins can write', false);
    await until('only admins write', async () => JSON.stringify(await read()) !== before);
  },

  /** The list of numbers becomes a file that a spreadsheet opens. */
  async list(browser) {
    const page = await enter(browser, DESKTOP, 'server', () => {
      const make = URL.createObjectURL;
      URL.createObjectURL = (blob) => {
        window.saved = blob;
        return make.call(URL, blob);
      };
    });
    await page.press('Numbers', false);
    await page.press('Save the list as a file');
    const lines = (await until('the file is made', () => page.run(() => window.saved?.text()))).trim().split('\r\n');
    assert.match(lines[0], /^id,name,phone/);
    assert.equal(lines.length - 1, (await ask('GET', 'devices')).length);
  },

  /** The values of extra headers are not shown, so a page that saves something else must leave them alone. */
  async headers(browser) {
    const hook = await ask('POST', 'webhooks', { url: 'http://127.0.0.1:9/hook', headers: { 'X-Shop': 'one' } });
    const page = await enter(browser, DESKTOP, `webhooks/${hook.id}`, () => {
      window.sent = [];
      const fetched = window.fetch;
      window.fetch = (to, how) => {
        if (how?.method === 'PATCH') window.sent.push(JSON.parse(how.body));
        return fetched(to, how);
      };
    });
    await page.press('Change');
    await page.press('Save');
    const first = await until('the form is saved', () => page.run(() => window.sent[0]));
    assert.equal('headers' in first, false);
    await page.press('Change');
    await page.press('How it arrives', false);
    await page.write('Extra headers', 'X-Shop: hidden\nX-Two: b');
    await page.press('Save');
    const wrong = await page.run(() => document.querySelector('dialog[open]')?.innerText);
    assert.match(wrong ?? '', /Write the value of X-Shop again/);
    assert.equal(await page.run(() => window.sent.length), 1);
  },

  /** Thousands of chats: the first ones come at once, the last ones can be reached, and a press still answers fast. */
  async many(browser) {
    const total = (await ask('GET', 'devices/many/chats?limit=1').catch(() => ({ total: 0 }))).total;
    if (total < 5000) return 'left out, it needs a number "many" with 5,000 chats';
    const page = await enter(browser, PHONE, 'link', () => {
      new MutationObserver((_, watch) => {
        if (!document.querySelector('.chats li')) return;
        window.first = performance.now();
        watch.disconnect();
      }).observe(document, { subtree: true, childList: true });
    });
    await page.open(`${at}/dashboard/n/many/inbox`);
    const first = await page.run(() => window.first);
    const begun = performance.now();
    const rows = () => page.run(() => document.querySelectorAll('.chats li').length);
    while ((await rows()) < total) {
      const had = await rows();
      await page.run(() => [...document.querySelectorAll('.chats li')].at(-1).scrollIntoView());
      await until(`more than ${had} chats are there`, async () => (await rows()) > had);
    }
    const all = performance.now() - begun;
    const press = await page.run(async () => {
      const link = [...document.querySelectorAll('.chats a')].at(-1);
      const start = performance.now();
      link.click();
      await new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
      return performance.now() - start;
    });
    await page.rest();
    assert.match(await page.run(() => location.pathname), /\/n\/many\/inbox\/./);
    // Wide of what a calm machine needs, because the tests share theirs.
    assert.ok(first < 3000, `the first chats came after ${first | 0} ms`);
    assert.ok(press < 1000, `a press took ${press | 0} ms`);
    return `first chats after ${first | 0} ms, all ${total} after ${(all / 1000).toFixed(1)} s of scrolling, a press took ${press | 0} ms`;
  },
};

const program = await find();
if (!program) {
  console.log('No browser here. Name one in WIGWAG_BROWSER.');
  process.exit(3);
}
const browser = await launch(program);
let failed = 0;
await Promise.all(
  Object.entries(FLOWS).map(async ([name, flow]) => {
    if (only && !name.includes(only)) return;
    const started = performance.now();
    const said = await flow(browser).catch((error) => {
      failed += 1;
      return `FAILED ${error.message}`;
    });
    console.log(`${name}: ${said ?? 'ok'} (${((performance.now() - started) / 1000).toFixed(1)} s)`);
  }),
);
await browser.close();
process.exit(failed ? 1 : 0);

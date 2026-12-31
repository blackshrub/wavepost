// Does in a real browser what people do most on the dashboard, and looks at what the gateway then knows.
//   node scripts/flows.mjs http://127.0.0.1:3000 KEY [word of a flow]
// Meant for a practice gateway, `wavepost --demo`. The tests run it too, tests/it/browser.rs.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { createServer, request } from 'node:http';
import { find, launch, wait } from './chrome.mjs';

const [, , at, key, only, folder] = process.argv;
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

/** A server that keeps what it is asked. `answer` gets the method, the path and the body, and gives a status and an answer. */
async function pretend(answer) {
  const got = [];
  const server = createServer(async (asked, reply) => {
    // Some servers have a program that knocks at every open port. It is not the gateway.
    if (/^Go-http-client/.test(asked.headers['user-agent'] ?? '')) return reply.writeHead(404).end();
    let body = '';
    for await (const piece of asked) body += piece;
    const one = { method: asked.method, path: asked.url, token: asked.headers.authorization, body: body ? JSON.parse(body) : null };
    got.push(one);
    const [status, said] = answer(one);
    reply.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(said));
  });
  await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
  server.unref();
  return { got, at: `http://127.0.0.1:${server.address().port}`, end: () => server.closeAllConnections() };
}

const FLOWS = {
  /** A wrong key says so, the right one opens the door, and who signs out is out. */
  async door(browser) {
    const page = await browser.page(DESKTOP);
    await page.before(() => {
      window.streams = [];
      window.EventSource = class extends EventSource {
        constructor(...args) {
          super(...args);
          window.streams.push(this);
        }
      };
    });
    await page.open(`${at}/dashboard/`);
    await page.write('API key', 'not-a-key');
    await page.press('Sign in');
    const said = await page.run(() => document.querySelector('.wrong, [role=alert]')?.textContent);
    assert.match(said ?? '', /key/i);
    await page.write('API key', key);
    await page.press('Sign in');
    await until('the inbox is there', () => page.run(() => document.querySelector('h1')?.textContent === 'Inbox'));
    await until('the event stream is open', () => page.run(() => window.streams.at(-1)?.readyState === EventSource.OPEN));
    await page.run(() => {
      const stream = window.streams.at(-1);
      const data = JSON.stringify({ device: 'old', event: 'device.qr_expired', data: {} });
      stream.dispatchEvent(new MessageEvent('device.qr_expired', { data, lastEventId: '72' }));
      stream.dispatchEvent(new Event('error'));
    });
    await until('the stream resumes from the last event', () =>
      page.run(() => {
        const stream = window.streams.at(-1);
        return stream.readyState === EventSource.OPEN && new URL(stream.url).searchParams.get('after') === '72';
      }),
    );
    await page.run(() => window.streams.at(-2).dispatchEvent(new Event('error')));
    assert.equal(await page.run(() => window.streams.at(-1).readyState), 1);
    // Lose the connection once. The user can retry without reloading the page.
    await page.run(() => {
      const send = window.fetch;
      window.fetch = (url, ask) => {
        if (ask?.method === 'DELETE' && String(url).endsWith('/v1/session')) {
          window.fetch = send;
          return Promise.reject(new TypeError('Offline'));
        }
        return send(url, ask);
      };
    });
    await page.press('Your sign-in and the look of this page');
    await page.press('Sign out');
    await until('the connection error', () => page.run(() => document.body.textContent.includes('The gateway does not answer')));
    assert.equal(await page.run(() => document.querySelector('h1')?.textContent), 'Inbox');
    await page.press('Your sign-in and the look of this page');
    await page.press('Sign out');
    await until('the door is there again', () => page.run(() => document.querySelector('h1')?.textContent === 'Sign in to WavePost'));
    assert.equal(await page.run(() => window.streams.every((s) => s.readyState === EventSource.CLOSED)), true);
  },

  /** One of the two messages has an answer. A person who is waiting can still have made progress. */
  async progress(browser) {
    const page = await enter(browser, PHONE, 'n/shop/blasts');
    await until('the blast totals', () => page.run(() => document.querySelector('.how .sending b')?.textContent));
    const bar = () =>
      page.run(() => ({
        counts: [...document.querySelectorAll('.how li')].map((n) => [n.className, n.textContent.trim()]),
        overflow: document.documentElement.scrollWidth - innerWidth,
      }));
    const expected = {
      counts: [
        ['sent', 'Sent 1'],
        ['sending', 'Sending 1'],
      ],
      overflow: 0,
    };
    assert.deepEqual(await bar(), expected);
    await page.press('Arrival', false);
    await until('the recipients', () => page.run(() => !!document.querySelector('.up')));
    assert.deepEqual(await bar(), expected);
    const step = (after_seconds, text) => ({ after_seconds, content: { type: 'text', text } });
    const flow = await ask('POST', 'devices/shop/follow-ups', {
      name: 'Visit',
      steps: [step(4, 'Your visit'), step(3600, 'Anything else?')],
    });
    await ask('POST', `devices/shop/follow-ups/${flow.id}/start`, { people: [{ to: '6281200000003' }] });
    await page.open(`${at}/dashboard/n/shop/follow-ups/${flow.id}`);
    const sent = () => page.run(() => document.querySelector('.cells.follows small')?.textContent ?? '');
    await until('the first message is scheduled', async () => (await sent()).startsWith('Sent 0 of 2'));
    await until('the second message is scheduled', async () => (await sent()).startsWith('Sent 1 of 2, next'));
    assert.deepEqual(page.faults, []);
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

  /** Whoever opens the link of a new demo finds people who wait for an answer, and answers one. */
  async first(browser) {
    const { code } = await ask('POST', 'session/link');
    const page = await browser.page(PHONE);
    await page.open(`${at}/dashboard/#start=${code}`);
    await until('two people have written', () => page.run(() => document.querySelectorAll('.chats li').length === 2));
    const ana = (await ask('GET', 'devices/main/chats')).chats[0];
    assert.equal(ana.unread, 1);
    const text = await page.run(() => document.querySelector('.chats li')?.textContent);
    assert.match(text, /Ana Lopez/);
    // A second look makes no second one.
    await page.open(`${at}/dashboard/`);
    await page.rest();
    assert.equal((await ask('GET', 'devices')).length, 1);
  },

  /** One press leads to the code. The number has a name by then, which can still be another one. */
  async scan(browser) {
    const had = (await ask('GET', 'devices')).map((one) => one.id);
    const page = await enter(browser, DESKTOP, 'link');
    const made = await until('a number was begun', async () => (await ask('GET', 'devices')).find((one) => !had.includes(one.id)));
    assert.match(made.id, /^(main|number-\d+)$/);
    const linked = async (id) => (await ask('GET', 'devices')).find((one) => one.id === id)?.state === 'logged_in';
    await until('it is linked', () => linked(made.id));
    await until('its page is open', () => page.run((id) => location.pathname.includes(`/n/${id}/`), made.id));
    assert.equal((await ask('GET', 'devices')).length, had.length + 1, 'one press makes one number');
  },

  /** A phone cannot scan itself, so there the code to type comes first. A phone may drop the page meanwhile: the code is still there. */
  async typed(browser) {
    const page = await enter(browser, PHONE, 'link');
    assert.equal(await page.run(() => !!document.querySelector('.qr')), false);
    await page.write('Phone number', '+62 811-5555-0009');
    await page.press('Show the code');
    const shown = () => page.run(() => document.querySelector('.pair')?.textContent.trim());
    const code = await until('the code is shown', shown);
    assert.match(code, /^[A-Z0-9]{8}$/);
    await page.open(await page.run(() => location.href));
    assert.equal(await shown(), code);
  },

  /** Its owner typed the code in WhatsApp and comes back to the page of the number. */
  async handed(browser) {
    const page = await enter(browser, PHONE, 'link');
    await page.write('Phone number', '+62 811-5555-0009');
    await page.press('Show the code');
    await until('the page of the number is open', () => page.run(() => /\/n\/(main|number-\d+)\//.test(location.pathname)));
  },

  /** A program of the owner gets a number of its own, and its secret is shown once. */
  async program(browser) {
    const mine = await pretend(() => [200, {}]);
    const page = await enter(browser, DESKTOP, 'connect');
    await page.press('Your own program', false);
    await page.press('Connect');
    assert.equal((await ask('GET', 'devices')).length, 1, 'an empty form makes nothing');
    await page.write('Name', 'webchat');
    await page.write('Address of your program', `${mine.at}/wavepost`);
    await page.write('Phone number', '62 811 5555 0001');
    await page.press('Connect');
    const secret = await until('the secret is shown', () => page.run(() => document.querySelector('.secret code')?.textContent));
    assert.match(secret, /^[0-9a-f]{32}$/);
    await page.press('I have it');
    assert.equal(await page.run(() => !!document.querySelector('.secret')), false);
    assert.equal((await ask('GET', 'devices/webchat')).connection, 'relay');
    await ask('POST', 'devices/webchat/messages/text', { to: '6281299990001', text: 'Hello' });
    await until('the program has the message', () => mine.got.some((one) => one.body.type === 'message'));
    mine.end();
  },

  /** A number at Meta: a wrong token leaves nothing behind, a right one works, and a template goes to who did not write. */
  async meta(browser) {
    const templates = [
      {
        id: '501',
        name: 'order_ready',
        language: 'id',
        status: 'APPROVED',
        category: 'UTILITY',
        components: [{ type: 'BODY', text: 'Hello {{1}}, your order {{2}} is ready.' }],
      },
      {
        id: '502',
        name: 'sale',
        language: 'id',
        status: 'REJECTED',
        category: 'MARKETING',
        rejected_reason: 'INVALID_FORMAT',
        components: [],
      },
    ];
    const meta = await pretend(({ method, path, token, body }) => {
      if (!token?.endsWith(' right-token')) return [401, { error: { message: 'Invalid OAuth access token.', code: 190 } }];
      if (path.includes('/message_templates')) return [200, method === 'GET' ? { data: templates } : { id: '503', status: 'PENDING' }];
      if (path.endsWith('/messages') && body.to) return [200, { messages: [{ id: 'wamid.1' }] }];
      if (method === 'GET')
        return [
          200,
          {
            id: '106540352242922',
            display_phone_number: '+62 811-2222-222',
            verified_name: 'Harbour Bakery',
            quality_rating: 'GREEN',
            platform_type: 'CLOUD_API',
            messaging_limit_tier: 'TIER_10K',
          },
        ];
      return [200, { success: true }];
    });
    // The form has no field for another server, so the page asks for it here.
    const page = await enter(browser, DESKTOP, 'connect', () => {
      const fetched = window.fetch;
      window.fetch = (to, how) => {
        if (how?.method === 'PUT' && window.name) how.body = JSON.stringify({ ...JSON.parse(how.body), server: window.name });
        return fetched(to, how);
      };
    });
    await page.run((server) => {
      window.name = server;
    }, meta.at);
    await page.press('Meta’s official API', false);
    await page.write('Name Only for you', 'support');
    await page.write('Phone number ID', '106540352242922');
    await page.write('WhatsApp Business account ID', '102290129340398');
    await page.write('Access token', 'wrong-token');
    await page.write('App secret', 'secret');
    await page.press('Connect');
    await until('Meta refused', () => page.run(() => /token/i.test(document.querySelector('.toast, [role=alert]')?.textContent ?? '')));
    await until('nothing is left behind', async () => !(await ask('GET', 'devices')).some((d) => d.id === 'support'));
    page.faults.length = 0;
    await page.write('Access token', 'right-token');
    await page.press('Connect');
    await until('its page is there', () => page.run(() => document.querySelector('h1')?.textContent === 'Harbour Bakery'));
    const shown = await page.run(() => document.querySelector('.one-number').innerText);
    assert.match(shown, /New messages cannot reach this number yet/);
    assert.match(shown, /10,000 people in 24 hours/);
    assert.match(shown, /Verify token/);
    await page.press('Templates', false);
    assert.match(await page.run(() => document.querySelector('.templates').innerText), /Why: invalid format/);
    await page.press('New template');
    await page.write('Name Small letters', 'Opening Hours');
    await page.write('Text Write', 'Hello {{1}}, we open at 8.');
    await page.press('Send it to Meta');
    assert.match(await page.run(() => document.querySelector('dialog[open] .wrong')?.textContent ?? ''), /example/);
    await page.write('Example for {{1}}', 'Ana');
    await page.press('Send it to Meta');
    const made = await until('Meta has it', () => meta.got.find((one) => one.method === 'POST' && one.path.includes('/message_templates')));
    assert.deepEqual([made.body.name, made.body.category], ['opening_hours', 'UTILITY']);
    assert.deepEqual(made.body.components, [{ type: 'BODY', text: 'Hello {{1}}, we open at 8.', example: { body_text: [['Ana']] } }]);
    await page.press('Template for login codes');
    const lists = () => meta.got.filter((one) => one.method === 'GET' && one.path.includes('/message_templates')).length;
    const before = lists();
    await page.press('Send it to Meta');
    const codes = await until('Meta has the one for codes', () => meta.got.find((one) => one.body?.category === 'AUTHENTICATION'));
    assert.deepEqual([codes.body.name, codes.body.language], ['login_code', 'en']);
    await until('codes go out with it', async () => (await ask('GET', 'devices/support/settings')).code_template?.name === 'login_code');
    await until('the list came again', () => lists() > before);
    await page.rest();
    assert.ok(await page.run(() => document.querySelector('.screen').scrollTop > 0), 'the page stays where it was');
    // A second one waits for Meta, and the first one goes on working.
    templates.push({ id: '504', name: 'login_code', language: 'en', status: 'APPROVED', category: 'AUTHENTICATION', components: [] });
    await page.open(`${at}/dashboard/n/support/number`);
    await page.press('Templates', false);
    await page.press('Template for login codes');
    await page.run(() => {
      document.querySelector('dialog[open] select[name=language]').value = 'id';
    });
    await page.press('Send it to Meta');
    await until('Meta has the second one', () =>
      meta.got.some((one) => one.body?.category === 'AUTHENTICATION' && one.body.language === 'id'),
    );
    await page.rest();
    assert.equal((await ask('GET', 'devices/support/settings')).code_template.language, 'en');

    await page.open(`${at}/dashboard/n/support/inbox/6281299990002@s.whatsapp.net`);
    await page.press('Choose a template');
    await page.press('order_ready', false);
    await page.write('Field 1', 'Ana');
    await page.write('Field 2', '1042');
    await page.press('Send');
    const sent = await until('Meta has the message', () => meta.got.find((one) => one.body?.type === 'template'));
    assert.deepEqual(
      sent.body.template.components[0].parameters.map((one) => one.text),
      ['Ana', '1042'],
    );
    meta.end();
  },

  /** One's own message is written again, and goes on to another chat. */
  async again(browser) {
    const [ana, budi] = ['6281311110001', '6281311110002'];
    const write = (to, text) => ask('POST', 'devices/shop/messages/text', { to, text });
    await write(budi, 'Hello Budi');
    const first = await write(ana, 'We open at 9.');
    await until('it went out', async () =>
      ['accepted', 'delivered', 'read'].includes((await ask('GET', `devices/shop/messages/${first.id}`)).state),
    );
    const page = await enter(browser, DESKTOP, `n/shop/inbox/${ana}@s.whatsapp.net`);
    await page.press('More for this message');
    await page.press('Edit');
    await page.write('Write a message', 'We open at 8.');
    await page.press('Save');
    await until('it is changed', async () => (await ask('GET', `devices/shop/messages/${first.id}`)).text === 'We open at 8.');
    assert.equal(await page.run(() => document.querySelector('form.write textarea').value), '');
    await until('the chat shows it', () => page.run(() => document.querySelector('.lines').innerText.includes('We open at 8.')));
    await page.press('More for this message');
    await page.press('Forward');
    await page.write('Find a chat', budi);
    await page.run(() => document.querySelector('dialog[open] .people button').click());
    await until('the other chat has it', async () =>
      (await ask('GET', `devices/shop/messages?chat=${budi}&limit=5`)).messages.some((m) => m.text === 'We open at 8.'),
    );
  },

  /** A gateway with a name of its own: somebody picks a language and a look, and another browser of theirs has both. */
  async language(browser) {
    const page = await enter(browser, DESKTOP, 'n/shop/inbox');
    const name = await page.run(() => document.title);
    assert.ok(name.endsWith('Kios Sejahtera') && !/WavePost/.test(name), name);
    await page.press('Your sign-in and the look of this page');
    await page.press('Dark');
    await page.press('Your sign-in and the look of this page');
    await page.press('Language');
    await page.press('Bahasa Indonesia');
    const shown = (of) =>
      of.run(() => {
        const { lang, dataset } = document.documentElement;
        return [lang, dataset.look, document.querySelector('h1')?.textContent];
      });
    const wanted = ['id', 'dark', 'Kotak masuk'];
    await until('the page speaks Indonesian', async () => `${await shown(page)}` === `${wanted}`);
    const other = await enter(browser, PHONE, 'server');
    const said = await until('the other browser does too', async () => {
      const text = await other.run(() => document.body.innerText);
      return /Server ini/.test(text) && text;
    });
    assert.deepEqual((await shown(other)).slice(0, 2), ['id', 'dark']);
    // Names, and what the gateway answers, stay as they are.
    for (const left of ['This server', 'Disk space', 'Copy details for support', 'Restart'])
      assert.ok(!said.includes(left), `"${left}" is still English`);
  },

  /** The files of `wavepost dashboard FOLDER` on a server of somebody else, which passes everything but them on. */
  async apart(browser) {
    if (!folder) return 'left out, it needs the files of "wavepost dashboard FOLDER"';
    const kinds = { html: 'text/html', js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', woff2: 'font/woff2' };
    const server = createServer(async (asked, reply) => {
      const { pathname } = new URL(asked.url, at);
      if (!pathname.startsWith('/dashboard/')) {
        const on = request(at + asked.url, { method: asked.method, headers: asked.headers }, (said) => {
          reply.writeHead(said.statusCode, said.headers);
          said.pipe(reply);
        });
        on.on('error', () => reply.destroy());
        reply.on('close', () => on.destroy());
        return asked.pipe(on);
      }
      const name = /\.\w+$/.test(pathname) ? pathname : '/dashboard/index.html';
      const file = await readFile(folder + name).catch(() => null);
      reply.writeHead(file ? 200 : 404, { 'content-type': kinds[name.split('.').at(-1)] ?? 'application/json' }).end(file);
    });
    await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
    server.unref();
    const there = `http://127.0.0.1:${server.address().port}`;
    const page = await browser.page(DESKTOP);
    await page.open(`${there}/dashboard/`);
    assert.equal(await page.run(() => document.title), 'Kios Sejahtera');
    await page.write('API key', key);
    await page.press('Sign in');
    await until('the inbox is there', () => page.run(() => document.querySelector('h1')?.textContent === 'Inbox'));
    page.faults.length = 0;
    await page.open(`${there}/dashboard/n/shop/outbox`);
    await ask('POST', 'devices/shop/messages/text', { to: '6281299990007', text: 'From the other side' });
    await until('live news come through', () => page.run(() => document.body.innerText.includes('From the other side')));
    await page.press('Your sign-in and the look of this page');
    const menu = await page.run(() => document.body.innerText);
    assert.ok(/Sign out/.test(menu) && !/Language/.test(menu), 'a language needs the pages of the gateway');
    server.closeAllConnections();
  },

  /** A key gets other limits, and stays the same key. */
  async key(browser) {
    const made = await ask('POST', 'keys', { name: 'Web shop', permissions: ['read', 'send'], limits: { messages_per_day: 50 } });
    const page = await enter(browser, DESKTOP, 'keys');
    await page.press('Change');
    await page.press('Limits', false);
    assert.equal(await page.run(() => document.querySelector('[name=most]').value), '50');
    await page.write('Messages each day', '80');
    await page.press('Save');
    const now = await until('it is saved', async () =>
      (await ask('GET', 'keys')).find((k) => k.id === made.id && k.limits?.messages_per_day === 80),
    );
    assert.deepEqual([now.name, now.permissions], ['Web shop', ['read', 'send']]);
  },

  /** A shop gets an address and calls it, and the screen says that the message went out. */
  async incoming(browser) {
    const page = await enter(browser, DESKTOP, 'incoming');
    // Older browsers have no checkVisibility. Keep it available to the driver until it clicks.
    await page.run(() => {
      window.addEventListener(
        'click',
        () => Object.defineProperty(HTMLSelectElement.prototype, 'checkVisibility', { value: undefined, configurable: true }),
        { once: true, capture: true },
      );
    });
    await page.press('New incoming webhook');
    const focused = await page.run(() => {
      Reflect.deleteProperty(HTMLSelectElement.prototype, 'checkVisibility');
      return document.activeElement?.matches('dialog[open] .body select');
    });
    assert.equal(focused, true);
    await page.write('Name', 'Till');
    await page.write('Message', 'Order {{id}} is paid.');
    await page.press('Make the address');
    const address = await until('the address is shown', () => page.run(() => document.querySelector('.secret code')?.textContent));
    const call = () =>
      fetch(address, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ phone: '6281234567890', id: 7 }),
      });
    assert.equal((await call()).status, 200);
    await until('it says that it was sent', () => page.run(() => /its message was sent/.test(document.body.innerText)));
    await page.press('I have it');
    await page.press('Delete');
    await until('it asks first', () => page.run(() => /Delete “Till”/.test(document.body.innerText)));
    await page.press('Delete');
    await until('it is gone', () => page.run(() => !document.querySelector('.rows')));
    assert.equal((await call()).status, 404);
  },

  async plugins(browser) {
    const page = await enter(browser, DESKTOP, 'plugins');
    const says = (what, words) =>
      until(what, () => page.run(`() => document.querySelector('main').innerText.includes(${JSON.stringify(words)})`));
    await says('the catalog is there', 'Away calendar');
    await page.press('Install “Away calendar”');
    await page.press('Mon');
    await page.press('Tue');
    await page.write('Time zone', 'Asia/Jakarta');
    await page.write('What it answers', 'We are closed today.');
    await page.press('Install');
    await says('it works', 'It works.');
    await page.press('Settings');
    await page.write('What it answers', 'We are back on Monday.');
    await page.press('Save');
    await says('the new answer is there', 'We are back on Monday.');
    await page.press('Pause');
    await says('it is paused', 'You paused it.');
    await page.press('Go on');
    await says('it goes on', 'It works.');
    await page.press('More for this plugin');
    await page.press('Delete');
    await until('it asks first', () => page.run(() => /Delete “Away calendar”/.test(document.body.innerText)));
    await page.press('Delete');
    await says('it can be installed again', 'Ready to install');
    await until('it is gone', () => page.run(() => !document.querySelector('a[href*="plugins/"]')));
  },

  /** A program that knows only the address asks to be let in, and somebody says yes, with less than it asked for. */
  async allow(browser) {
    const program = await pretend(() => [200, {}]);
    const back = `${program.at}/callback`;
    const post = async (path, type, body) =>
      (await fetch(`${at}/oauth/${path}`, { method: 'POST', headers: { 'content-type': type }, body })).json();
    const about = { client_name: 'Helper', redirect_uris: ['http://127.0.0.1/callback'] };
    const { client_id } = await post('register', 'application/json', JSON.stringify(about));
    const secret = 'a-long-secret-that-only-the-program-knows-0123456789';
    const challenge = createHash('sha256').update(secret).digest('base64url');
    const asks = { client_id, redirect_uri: back, response_type: 'code', code_challenge: challenge, code_challenge_method: 'S256' };
    const question = `allow?${new URLSearchParams({ ...asks, state: 'one', scope: 'read send' })}`;
    const page = await browser.page(PHONE);
    await page.open(`${at}/dashboard/${question}`);
    await page.write('API key', key);
    await page.press('Sign in');
    await until('it says who asks', () => page.run(() => /Helper wants to use/.test(document.querySelector('h1')?.textContent ?? '')));
    // The answer that nobody is signed in yet belongs to this page.
    assert.deepEqual(
      page.faults.filter((f) => !/^401 from .*\/v1\/session$/.test(f)),
      [],
    );
    await page.press('What it may do', false);
    await page.press('Messages, schedules, blasts and calls.', false);
    await page.press('Allow');
    const came = await until('the program has its code', async () => program.got.find((one) => one.path.startsWith('/callback')));
    const said = new URL(came.path, program.at).searchParams;
    assert.equal(said.get('state'), 'one');
    const form = { grant_type: 'authorization_code', code: said.get('code'), client_id, redirect_uri: back, code_verifier: secret };
    const got = await post('token', 'application/x-www-form-urlencoded', new URLSearchParams(form).toString());
    assert.equal(got.scope, 'read');
    // Who says no sends the program away without a key.
    const before = (await ask('GET', 'keys')).length;
    await page.open(`${at}/dashboard/${question}`);
    await page.press('Refuse');
    await until('the program is told', async () => program.got.some((one) => one.path.includes('error=access_denied')));
    assert.equal((await ask('GET', 'keys')).length, before);
    program.end();
  },

  /** The API page asks for no key: it stands in the code by its name. The code works as it is shown, also after the page was opened again. */
  async code(browser) {
    const page = await enter(browser, DESKTOP, 'api');
    const shown = () => page.run(() => document.querySelector('.code pre')?.innerText ?? '');
    const start = (program, ...args) =>
      new Promise((done) =>
        execFile(program, args, { env: { ...process.env, WAVEPOST_KEY: key }, timeout: 20000 }, (error, out, said) =>
          done(error ? `${error} ${said}` : out),
        ),
      );
    for (let again = 0; again < 2; again += 1) {
      await page.write('Search the operations', 'send text');
      await page.press('Send a text', false);
      await page.press('curl');
      const curl = await until('the code is there', async () => (await shown()).startsWith('curl') && shown());
      assert.ok(curl.includes('Bearer $WAVEPOST_KEY') && !curl.includes(key), curl);
      const sent = JSON.parse(await start('bash', '-c', curl.replace(/^curl/, 'curl -s')));
      assert.ok(sent.id, `${curl}\n${JSON.stringify(sent)}`);
      await page.press('TypeScript');
      const script = await until('the other language', async () => (await shown()).startsWith('const') && shown());
      assert.match(await start(process.execPath, '--input-type=module', '-e', script), /id: '/);
      await page.open(`${at}/dashboard/api`);
    }
  },

  /** What a number did, the way it goes out, and a proxy that does not work. A password is never shown. */
  async record(browser) {
    await ask('POST', 'devices/shop/messages/text', { to: '6281200000001', text: 'One for the count' });
    const { sent } = await until('it is counted', async () => {
      const stats = await ask('GET', 'devices/shop/stats');
      return stats.sent > 0 && stats;
    });
    const page = await enter(browser, DESKTOP, 'n/shop/number');
    const words = (of) => page.run((q) => document.querySelector(q)?.innerText ?? '', of);
    await page.press('Messages', false);
    await until('the columns are there', () => page.run(() => document.querySelectorAll('.columns > div').length === 30));
    assert.match(await words('.count .total'), new RegExp(`The last 30 days[\\s\\S]*${sent} sent`));
    await page.run(() => document.querySelector('.columns > div:last-child').dispatchEvent(new PointerEvent('pointerenter')));
    assert.match(await words('.count .total'), new RegExp(`Today[\\s\\S]*${sent} sent`));
    await page.press('The same as a table', false);
    assert.match(await words('.days tbody tr'), new RegExp(`Today\\s+\\d+\\s+${sent}`));

    await page.press('Proxy', false);
    await page.press('Save');
    assert.match(await words('[name=proxy] ~ *, .field:has([name=proxy])'), /Write the address/);
    await page.write('A proxy only for this number', 'socks5://me:hush-hush@unreachable.example.com:1080');
    await page.press('Test the connection');
    await until('it says that nothing answers', async () => /cannot be reached this way/.test(await words('.page')));
    await page.press('Save');
    await until('it is kept', async () => /Its own, socks5:/.test(await words('.page')));
    assert.ok(!(await page.run(() => document.documentElement.outerHTML)).includes('hush-hush'), 'the password is on the page');
    await page.press('Never use a proxy for this number', false);
    await until('it goes out directly', async () => (await ask('GET', 'devices/shop/proxy')).direct);
    await page.press('Never use a proxy for this number', false);
    await until('it may use the list again', async () => !(await ask('GET', 'devices/shop/proxy')).direct);
  },

  /** A setting is checked before it is kept, a proxy joins and leaves the list, and all of it stands under who did what. */
  async server(browser) {
    const page = await enter(browser, DESKTOP, 'server');
    const words = () => page.run(() => document.body.innerText);
    await until('the settings are there', async () => /Startup settings/.test(await words()));
    await page.press('Startup settings', false);
    await page.press('Add a setting');
    await page.write('Setting', 'WAVEPOST_NOTHING');
    await page.press('Only save');
    await until('the name is refused', async () => /There is no setting WAVEPOST_NOTHING/.test(await words()));
    await page.write('Setting', 'WAVEPOST_THREADS');
    await page.write('Value', 'plenty');
    await page.press('Only save');
    await until('the value is refused', async () => /Nothing was changed/.test(await words()));
    await page.write('Value', '4');
    await page.press('Only save');
    await until('it waits for the next start', async () => /A change waits\./.test(await words()));

    await page.press('Shared proxies', false);
    await page.press('Add a proxy');
    await page.write('Address', 'socks5://me:hush-hush@unreachable.example.com:1080');
    await page.press('Add');
    const [one] = await until('it is on the list', async () =>
      (await ask('GET', 'proxies')).filter((p) => p.address.includes('unreachable')),
    );
    await page.press(`More for ${one.address}`);
    await page.press('Try it');
    await until('it says that nothing answers', async () => /cannot be reached this way/.test(await words()));
    assert.ok(!(await page.run(() => document.documentElement.outerHTML)).includes('hush-hush'), 'the password is on the page');
    await page.press(`More for ${one.address}`);
    await page.press('Remove');
    await page.press('Remove');
    await until('it left the list', async () => !(await ask('GET', 'proxies')).some((p) => p.id === one.id));

    await page.press('Who did what', false);
    await until('it is written down', async () => /proxies\.remove[\s\S]*proxies\.add/.test(await words()));
    await page.press('Only what was refused', false);
    await until('only the refused ones stay', async () => {
      const said = await words();
      return /server\.change_settings\. Refused/.test(said) && !/proxies\.add/.test(said);
    });
  },

  /** Only for a program of its own, because it really ends and starts again. */
  async restart(browser) {
    const page = await enter(browser, DESKTOP, 'server');
    await page.press('Disk space', false);
    await page.press('Let them go after some days');
    await page.press('Save and start again', false);
    await until('it started again', () => page.run(() => /WavePost started again/.test(document.body.innerText)));
    const kept = await ask('GET', 'server/settings');
    assert.deepEqual(kept.find((s) => s.name === 'WAVEPOST_KEEP_FILES_DAYS')?.value, '30');
    await until('the page knows it', () => page.run(() => /Files go after 30 days/.test(document.body.innerText)));
    // While it was away the page asked in vain, and that is no fault.
    page.faults.length = 0;
  },

  /** Needs a site with a newer release, see tests/it/renew.rs. */
  async update(browser) {
    if (!(await ask('GET', 'server')).can_update) return 'left out, this one cannot update itself';
    // It is looked up ten seconds after the start.
    await until('the newer version is known', async () => (await ask('GET', 'server')).update);
    const page = await enter(browser, DESKTOP, 'server');
    await page.press('Update now');
    await page.press('Update', true, 60_000);
    await until('the new version runs', () =>
      page.run(() => /WavePost 99\.0\.0/.test(document.body.innerText) && !/Update now/.test(document.body.innerText)),
    );
    page.faults.length = 0;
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
  console.log('No browser here. Name one in WAVEPOST_BROWSER.');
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

// Drives a Chrome over its own protocol, so the check of the screens needs no package that brings a browser along.
import { spawn } from 'node:child_process';
import { access, glob, mkdtemp, rm } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';

const NAMES = ['google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser', 'chrome'];
const SMALL = '.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell';
const WHOLE = ['.cache/ms-playwright/chromium-*/*/chrome', '.cache/puppeteer/chrome/*/*/chrome'];
export const wait = (ms) => new Promise((done) => setTimeout(done, ms));

/** The program that WAVEPOST_BROWSER names, or a Chrome that is already here. `whole`: not the small one, which takes no extension. */
export async function find(whole = false) {
  const named = process.env.WAVEPOST_BROWSER;
  if (named && !(whole && named.includes('headless-shell'))) return named;
  for (const folder of (process.env.PATH ?? '').split(delimiter)) {
    for (const name of NAMES) {
      const at = join(folder, name);
      if (
        await access(at).then(
          () => true,
          () => false,
        )
      )
        return at;
    }
  }
  for (const kept of whole ? WHOLE : [SMALL, ...WHOLE]) for await (const at of glob(join(homedir(), kept))) return at;
  return null;
}

export async function launch(program, more = []) {
  const folder = await mkdtemp(join(tmpdir(), 'wavepost-browser-'));
  // Over a pipe, and not over a port: then Chrome ends by itself when this script is gone, however it went.
  const own = [
    '--headless',
    '--remote-debugging-pipe',
    `--user-data-dir=${folder}`,
    '--no-first-run',
    '--disable-gpu',
    '--hide-scrollbars',
    // Without it a whole Chrome waits for the password store of a desktop before it loads anything, and a server has none.
    '--password-store=basic',
    // A server has no mouse, and a page would take the large window for a tablet. A phone is told apart below.
    '--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4',
  ];
  // Several windows are open at once, and Chrome slows down those that nobody looks at.
  own.push('--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows');
  // Chrome refuses its sandbox to the administrator of a machine.
  if (process.getuid?.() === 0) own.push('--no-sandbox');
  const child = spawn(program, [...own, ...more, 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe', 'pipe', 'pipe'] });
  const [, , complaints, to, from] = child.stdio;
  const asked = new Map();
  const pages = new Map();
  let next = 0;
  let said = '';
  let ended;
  complaints.setEncoding('utf8').on('data', (more) => {
    said = (said + more).slice(-400);
  });
  const end = (why) => {
    ended ??= new Error(why);
    for (const { fail } of asked.values()) fail(ended);
    asked.clear();
  };
  child.on('error', (error) => end(error.message));
  child.on('exit', () => end(`${program} ended: ${said}`));
  to.on('error', () => end(`${program} does not listen any more`));
  const heard = (text) => {
    const { id, method, params, result, error, sessionId } = JSON.parse(text);
    if (method) return pages.get(sessionId)?.heard(method, params);
    const { done, fail, what } = asked.get(id) ?? {};
    asked.delete(id);
    if (error) fail?.(new Error(`${what}: ${error.message}`));
    else done?.(result);
  };
  let rest = '';
  from.setEncoding('utf8').on('data', (more) => {
    const parts = (rest + more).split('\0');
    rest = parts.pop();
    for (const part of parts) heard(part);
  });
  const ask = (what, params = {}, sessionId) =>
    new Promise((done, fail) => {
      if (ended) return fail(ended);
      next += 1;
      asked.set(next, { done, fail, what });
      to.write(`${JSON.stringify({ id: next, method: what, params, sessionId })}\0`);
    });
  return {
    /** One order to the browser itself. */
    order: ask,
    /** A window with a memory of its own. `look`: { width, height, phone, dark, scale, shared }. An extension works only in a shared one. */
    async page(look) {
      const { browserContextId } = look.shared ? {} : await ask('Target.createBrowserContext');
      const { targetId } = await ask('Target.createTarget', { url: 'about:blank', browserContextId });
      const { sessionId } = await ask('Target.attachToTarget', { targetId, flatten: true });
      const page = new Page((what, params) => ask(what, params, sessionId), look);
      pages.set(sessionId, page);
      await page.start();
      return page;
    },
    async close() {
      const gone = new Promise((done) => child.on('exit', done));
      await ask('Browser.close').catch(() => child.kill());
      await Promise.race([gone, wait(3000)]);
      await rm(folder, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    },
  };
}

class Page {
  /** What went wrong since somebody looked: errors of the script, of the console and of the network. */
  faults = [];
  #loading = new Map();
  #ask;

  constructor(ask, look) {
    this.#ask = ask;
    this.look = look;
  }

  async start() {
    const { width, height, phone, dark, scale = phone ? 2 : 1 } = this.look;
    await Promise.all([
      ...['Page', 'Runtime', 'Network', 'Log', 'Accessibility'].map((part) => this.#ask(`${part}.enable`)),
      this.#ask('Emulation.setDeviceMetricsOverride', { width, height, mobile: !!phone, deviceScaleFactor: scale }),
      this.#ask('Emulation.setFocusEmulationEnabled', { enabled: true }),
      this.#ask('Emulation.setTouchEmulationEnabled', { enabled: !!phone }),
      // Nothing is halfway between two states when it is looked at.
      this.#ask('Emulation.setEmulatedMedia', {
        features: [
          { name: 'prefers-color-scheme', value: dark ? 'dark' : 'light' },
          { name: 'prefers-reduced-motion', value: 'reduce' },
        ],
      }),
    ]);
  }

  /** What a script wants to hear itself, by the name of the event. */
  hears = {};
  /** One order in the words of the browser. */
  order = (what, params) => this.#ask(what, params);

  heard(what, of) {
    this.hears[what]?.(of);
    if (what === 'Network.responseReceived' && this.#loading.has(of.requestId)) this.#loading.get(of.requestId).answered = true;
    if (what === 'Network.requestWillBeSent' && !['EventSource', 'Image'].includes(of.type)) this.#loading.set(of.requestId, of);
    // What a page still wanted when it was left never ends.
    else if (what === 'Page.frameNavigated' && !of.frame.parentId) {
      for (const [id, { loaderId }] of this.#loading) if (loaderId !== of.frame.loaderId) this.#loading.delete(id);
    } else if (what === 'Network.loadingFinished' || what === 'Network.loadingFailed') this.#loading.delete(of.requestId);
    else if (what === 'Network.responseReceived' && of.response.status >= 400)
      this.faults.push(`${of.response.status} from ${of.response.url}`);
    else if (what === 'Runtime.exceptionThrown')
      this.faults.push(`error: ${of.exceptionDetails.exception?.description ?? of.exceptionDetails.text}`);
    else if (what === 'Runtime.consoleAPICalled' && of.type === 'error')
      this.faults.push(`console: ${of.args.map((a) => a.value ?? a.description).join(' ')}`);
    else if (what === 'Log.entryAdded' && of.entry.level === 'error' && of.entry.source !== 'network')
      this.faults.push(`log: ${of.entry.text}`);
  }

  /** Runs in every page of this window before its own script. */
  before = (work) => this.#ask('Page.addScriptToEvaluateOnNewDocument', { source: `(${work})()` });

  async run(work, ...given) {
    const expression = `(${work})(${given.map((g) => JSON.stringify(g)).join(',')})`;
    const { result, exceptionDetails } = await this.#ask('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  }

  async open(address) {
    const { errorText } = await this.#ask('Page.navigate', { url: address });
    if (errorText) throw new Error(`${address}: ${errorText}`);
    await this.rest();
  }

  /** Until nothing is loading and the page has not changed for a moment. */
  async rest(most = 8000) {
    const end = Date.now() + most;
    const calm = (most) =>
      new Promise((done) => {
        const begun = performance.now();
        let last = begun;
        let what = '';
        const watch = new MutationObserver((all) => {
          last = performance.now();
          const { type, target, attributeName } = all.at(-1);
          const e = target.nodeType === 1 ? target : target.parentElement;
          what = `${type} ${attributeName ?? ''} of ${e?.outerHTML.slice(0, 120)}`;
        });
        watch.observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
        // What asks something first lies in front, and the button behind it is busy until it has its answer.
        const busy = () => ([...document.querySelectorAll('dialog[open]')].at(-1) ?? document).querySelector('.waits, [aria-busy=true]');
        const look = () => {
          const still = document.readyState === 'complete' && !busy();
          if ((still && performance.now() - last > 80) || performance.now() - begun > most) {
            watch.disconnect();
            done({
              still,
              what: still ? what : busy()?.outerHTML.slice(0, 120),
              late: performance.now() - last <= 80,
            });
          } else setTimeout(look, 20);
        };
        look();
      });
    let seen;
    while (Date.now() < end) {
      // The page that was left takes its answer along.
      seen = await this.run(calm, most).catch(() => wait(30));
      if (seen?.still && !seen.late && !this.#loading.size) return;
      await wait(20);
    }
    const open = [...this.#loading.values()].map(
      (r) => `${r.request.method} ${r.request.url} (${r.answered ? 'answer begun' : 'no answer'})`,
    );
    throw new Error(`does not come to rest: ${open.join(', ') || seen?.what}`);
  }

  /** Where the control with this name is. With several of them, the one on top. */
  #place = (name, exact) =>
    this.run(
      (name, exact) => {
        const root = [...document.querySelectorAll('dialog[open]')].at(-1) ?? document;
        const fits = (e) => {
          const label = e.labels?.[0]?.innerText ?? '';
          const words = [e.getAttribute('aria-label'), e.innerText, label, e.title, e.name].map((w) =>
            (w ?? '').replace(/\s+/g, ' ').trim(),
          );
          return words.some((w) => (exact ? w === name : w.includes(name)));
        };
        const all = [...root.querySelectorAll('button, a, summary, input, textarea, select, [role=switch]')];
        const found = all.filter((e) => e.checkVisibility({ visibilityProperty: true }) && fits(e))[0];
        if (!found) return null;
        found.scrollIntoView({ block: 'center', behavior: 'instant' });
        const box = found.getBoundingClientRect();
        const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
        const top = document.elementFromPoint(x, y);
        // Some controls let a finger through to what they belong to, and that does the same.
        const through = getComputedStyle(found).pointerEvents === 'none' && !found.disabled && found.parentElement;
        const free =
          !!top && (found.contains(top) || top.contains(found) || top.closest('label')?.control === found || !!through?.contains?.(top));
        return { x, y, free, over: top?.outerHTML.slice(0, 80) };
      },
      name,
      exact,
    );

  #mouse = (type, { x, y }) =>
    this.#ask('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: 1 });

  /** Brings the mouse to the control with this name, so something that lies over it is found out. */
  async point(name, exact = true) {
    let at = null;
    // A busy machine needs its time for a page. Nobody waits here when the control is there.
    for (let i = 0; i < 400; i += 1) {
      at = await this.#place(name, exact);
      if (at?.free) {
        await this.#mouse('mouseMoved', at);
        // An answer that came meanwhile can have moved it. The mouse follows, as a person's would.
        const now = await this.#place(name, exact);
        if (now?.x === at.x && now.y === at.y) return at;
      } else await wait(50);
    }
    if (!at) throw new Error(`there is no "${name}" to press`);
    throw new Error(at.free ? `"${name}" does not stand still` : `"${name}" lies under ${at.over}`);
  }

  /** Presses what a person would press, with the mouse. */
  async press(name, exact = true, most) {
    const at = await this.point(name, exact);
    for (const type of ['mousePressed', 'mouseReleased']) await this.#mouse(type, at);
    await this.rest(most);
  }

  async write(name, text) {
    await this.press(name, false);
    // In place of what stands there.
    await this.run(() => document.activeElement?.select?.());
    await this.#ask('Input.insertText', { text });
    await this.rest();
  }

  /** Controls and pictures that a screen reader would announce without a name. */
  async nameless() {
    const roles = ['button', 'link', 'textbox', 'searchbox', 'combobox', 'checkbox', 'switch', 'radio', 'slider', 'image', 'dialog', 'tab'];
    const { nodes } = await this.#ask('Accessibility.getFullAXTree');
    const bare = nodes.filter((n) => !n.ignored && roles.includes(n.role?.value) && !n.name?.value?.trim() && n.backendDOMNodeId);
    return Promise.all(
      bare.map(async (n) => {
        const { outerHTML } = await this.#ask('DOM.getOuterHTML', { backendNodeId: n.backendDOMNodeId });
        return `a ${n.role.value} without a name: ${outerHTML.slice(0, 120)}`;
      }),
    );
  }

  async picture() {
    const { data } = await this.#ask('Page.captureScreenshot', { format: 'png' });
    return Buffer.from(data, 'base64');
  }
}

// Finishes linking a number when WhatsApp asks for its passkey. A browser signs with that passkey only on a page of
// WhatsApp, so this runs there. It does nothing unless the address was opened from the link page of a gateway.
(() => {
  const given = /^#wavepost=([\w-]+)$/.exec(location.hash);
  if (!given) return;
  // Taken away before a script of the page runs. The link stays in this tab and goes with it.
  history.replaceState(history.state, '', location.pathname + location.search);

  const bytes = (text) => Uint8Array.from(atob(text.replace(/-/g, '+').replace(/_/g, '/').replace(/=+$/, '')), (c) => c.charCodeAt(0));
  const text = (buffer) =>
    btoa(String.fromCharCode(...new Uint8Array(buffer)))
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '');

  /** The link page of the gateway: https, or this computer. */
  const page = (() => {
    try {
      const url = new URL(JSON.parse(new TextDecoder().decode(bytes(given[1]))).page);
      const near = ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
      const safe = url.protocol === 'https:' || (url.protocol === 'http:' && near);
      return safe && url.pathname.endsWith('/link') && /^#[\w-]+$/.test(url.hash) ? url : null;
    } catch {
      return null;
    }
  })();
  const code = page?.hash.slice(1);

  const talk = async (what, more = {}) => {
    const answer = await fetch(`${page.origin}${page.pathname}/${what}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ code, ...more }),
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      signal: AbortSignal.timeout(40_000),
    });
    const said = await answer.json().catch(() => ({}));
    if (!answer.ok) throw Object.assign(new Error(said.message ?? answer.status), { status: answer.status });
    return said;
  };

  const sign = async (options) => {
    const { challenge, allowCredentials = [], ...rest } = options.publicKey ?? options;
    const got = await navigator.credentials.get({
      publicKey: { ...rest, challenge: bytes(challenge), allowCredentials: allowCredentials.map((c) => ({ ...c, id: bytes(c.id) })) },
    });
    const { clientDataJSON, authenticatorData, signature, userHandle } = got.response;
    const response = { clientDataJSON: text(clientDataJSON), authenticatorData: text(authenticatorData), signature: text(signature) };
    if (userHandle?.byteLength) response.userHandle = text(userHandle);
    return { id: got.id, rawId: text(got.rawId), type: got.type, response };
  };

  const [language, say] = wordsFor(navigator.languages);
  const host = document.createElement('div');
  host.lang = language;
  const root = host.attachShadow({ mode: 'closed' });
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(`
    :host { all: initial; color-scheme: light dark; position: fixed; z-index: 2147483647; inset: 16px 16px auto auto; width: min(368px, calc(100vw - 32px)); }
    section { box-sizing: border-box; max-height: calc(100vh - 32px); overflow: auto; padding: 20px; border-radius: 12px;
      font: 16px/1.5 system-ui, sans-serif; color: light-dark(#0e1a30, #eef2f9); background: light-dark(#fff, #16233c);
      border: 1px solid light-dark(#ccd4e2, #3a4a68); box-shadow: 0 12px 40px #0e1a3040; }
    h1 { margin: 0 0 8px; font-size: 18px; line-height: 1.35; }
    p { margin: 0 0 12px; overflow-wrap: anywhere; }
    p:last-child { margin: 0; }
    .code { font: 600 28px/1.3 ui-monospace, monospace; letter-spacing: .06em; }
    .bad { color: light-dark(#a3211b, #ffb3ab); }
    .row { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 16px; }
    button { min-height: 44px; padding: 8px 16px; border-radius: 8px; font: inherit; font-weight: 600; cursor: pointer;
      color: inherit; background: none; border: 1px solid light-dark(#76839c, #8493b0); }
    button.go { color: #fff; background: #1f57c3; border-color: #1f57c3; }
    button:focus-visible { outline: 3px solid light-dark(#1f57c3, #9dbcff); outline-offset: 2px; }
    button:disabled { opacity: .6; cursor: default; }`);
  root.adoptedStyleSheets = [sheet];
  const box = root.appendChild(document.createElement('section'));
  box.setAttribute('role', 'region');
  box.setAttribute('aria-live', 'polite');
  box.setAttribute('aria-label', say.label);

  const add = (tag, words, kind) => {
    const e = box.appendChild(document.createElement(tag));
    e.textContent = words;
    if (kind) e.className = kind;
    return e;
  };
  let shown = '';
  /** `press` is one button: its words and what it does. */
  const show = ({ title, lines = [], number, bad, press, last }) => {
    const mark = JSON.stringify([title, lines, number, bad, press?.[0]]);
    if (mark === shown) return;
    shown = mark;
    box.replaceChildren();
    add('h1', title);
    if (bad) add('p', bad, 'bad');
    for (const line of lines) add('p', line);
    if (number) add('p', number, 'code');
    const row = document.createElement('div');
    row.className = 'row';
    if (press || last) box.append(row);
    if (press) {
      const button = row.appendChild(document.createElement('button'));
      button.className = 'go';
      button.textContent = press[0];
      // Only a person presses here, never a script of the page.
      button.onclick = (e) => {
        if (!e.isTrusted) return;
        button.disabled = true;
        press[1]();
      };
    }
    if (last) {
      const close = row.appendChild(document.createElement('button'));
      close.textContent = say.close;
      close.onclick = () => host.remove();
    }
  };

  let now;
  let done = false;
  /** The challenge that was answered, and whether the code was confirmed: neither goes out twice. */
  let answered;
  let confirmed = false;
  let begun = false;
  let trouble = '';

  const end = (title, ...lines) => {
    done = true;
    show({ title, lines, last: true });
  };
  const failed = () => end(say.failed, say.failedNext);
  const who = () => now?.name ?? page.host;

  const answer = async (options) => {
    trouble = '';
    let signed;
    try {
      signed = await sign(options);
    } catch {
      trouble = say.notSigned;
      shown = '';
      return draw();
    }
    answered = options;
    draw();
    await talk('passkey', { answer: signed }).then(take, lost);
  };
  const confirm = async () => {
    confirmed = true;
    draw();
    await talk('passkey/confirm').then(take, lost);
  };
  const lost = (e) => {
    if (done) return;
    if (e.status === 404) end(say.ended, say.endedNext);
    // The gateway refused a step. Without an answer nobody knows whether it arrived, and the next look tells.
    else if (e.status) failed();
  };
  const take = (next) => {
    now = next;
    draw();
  };

  const draw = () => {
    if (done || !now) return;
    const step = now.passkey;
    if (now.state === 'linked') return end(say.linked, say.linkedNext(who()));
    if (step?.status === 'none') return failed();
    if (!step) {
      if (begun) return show({ title: say.finishing, lines: [say.stay] });
      return show({ title: say.waiting, lines: [say.waitingNext] });
    }
    begun = true;
    if (step.status === 'awaiting_confirmation') {
      if (confirmed) return show({ title: say.finishing, lines: [say.stay] });
      if (!step.code) return void confirm();
      return show({ title: say.compare, lines: [say.compareNext], number: step.code, press: [say.same, confirm] });
    }
    const options = step.public_key;
    if (JSON.stringify(answered) === JSON.stringify(options)) return show({ title: say.finishing, lines: [say.stay] });
    confirmed = false;
    show({
      title: say.ask,
      bad: trouble,
      lines: [say.what(who(), page.host), say.trust],
      press: [say.use, () => answer(options)],
    });
  };

  const follow = async () => {
    while (!done) {
      try {
        take(await talk('now', { mark: now?.mark }));
      } catch (e) {
        if (e.status === 404) lost(e);
        else if (e.name !== 'TimeoutError') {
          if (!now) show({ title: say.away, lines: [say.awayNext(page.host)] });
          await new Promise((next) => setTimeout(next, 2500));
        }
      }
    }
  };

  // This starts before the page has anything to hold the panel, and the page may build itself anew while it loads.
  const put = () => host.isConnected || document.documentElement?.append(host);
  put();
  addEventListener('DOMContentLoaded', put);
  if (page) follow();
  else end(say.broken, say.brokenNext);
})();

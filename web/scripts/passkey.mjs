// The passkey helper on a page with the address of WhatsApp Web: `node passkey.mjs GATEWAY LINK`. The browser has the helper as an
// extension and a passkey for whatsapp.com that signs for real, and nothing is asked of WhatsApp: this script answers for its address.
import { strict as assert } from 'node:assert';
import { createHash, generateKeyPairSync, randomBytes, verify } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { find, launch, wait } from './chrome.mjs';

const [, , , link] = process.argv;
const program = await find(true);
if (!program) {
  console.log('Left out: there is no Chrome here.');
  process.exit(3);
}
const helper = fileURLToPath(new URL('../../integrations/passkey-helper', import.meta.url));
const { content_scripts: scripts, ...manifest } = JSON.parse(await readFile(join(helper, 'manifest.json'), 'utf8'));
assert.deepEqual(scripts[0].matches, ['https://web.whatsapp.com/*']);
assert.ok(!manifest.permissions && !manifest.host_permissions, 'the helper asks for no permission');

// The gateway of this test is on this computer, for which Chrome asks a person first.
const browser = await launch(program, [
  '--disable-features=LocalNetworkAccessChecks',
  '--enable-unsafe-extension-debugging',
  '--lang=en-US',
]);
try {
  await browser.order('Extensions.loadUnpacked', { path: helper });
  const page = await browser.page({ width: 1200, height: 800, shared: true });
  const order = page.order;
  let sent;
  page.hears['Fetch.requestPaused'] = ({ requestId, request }) => {
    const body = Buffer.from(`<!doctype html><title>WhatsApp Web</title><script>window.saw = location.href</script><p>${request.method}`);
    const headers = [
      { name: 'content-type', value: 'text/html' },
      { name: 'content-security-policy', value: "default-src 'self'; script-src 'unsafe-inline'; style-src 'self'" },
    ];
    order('Fetch.fulfillRequest', { requestId, responseCode: 200, responseHeaders: headers, body: body.toString('base64') });
  };
  page.hears['Network.requestWillBeSent'] = ({ request }) => {
    if (request.method === 'POST' && request.url.endsWith('/link/passkey')) sent = JSON.parse(request.postData);
  };
  await order('Fetch.enable', { patterns: [{ urlPattern: 'https://web.whatsapp.com/*' }] });
  await order('WebAuthn.enable');
  const { authenticatorId } = await order('WebAuthn.addVirtualAuthenticator', {
    options: { protocol: 'ctap2', transport: 'internal', hasResidentKey: true, hasUserVerification: true, isUserVerified: true },
  });
  const { privateKey, publicKey } = generateKeyPairSync('ec', { namedCurve: 'P-256' });
  const id = randomBytes(16);
  const credential = {
    credentialId: id.toString('base64'),
    isResidentCredential: true,
    rpId: 'whatsapp.com',
    privateKey: privateKey.export({ type: 'pkcs8', format: 'der' }).toString('base64'),
    userHandle: Buffer.from('ana').toString('base64'),
    signCount: 1,
  };

  // The panel is closed to the scripts of the page, so it is read the way the inspector does.
  const all = (node) => [node, ...[...(node.children ?? []), ...(node.shadowRoots ?? [])].flatMap(all)];
  const nodes = async () => all((await order('DOM.getDocument', { depth: -1, pierce: true })).root);
  const words = (node) =>
    all(node)
      .map((n) => n.nodeValue)
      .join('');
  const until = async (name, what) => {
    let last = '';
    for (let i = 0; i < 200; i += 1) {
      const found = await nodes();
      const hit = found.find((n) => n.localName === name && words(n).trim() === what);
      if (hit) return hit;
      last = found
        .filter((n) => n.localName === 'section')
        .map(words)
        .join();
      await wait(50);
    }
    throw new Error(`the panel never said "${what}", but: ${last}`);
  };
  const press = async (what) => {
    const { nodeId } = await until('button', what);
    await order('DOM.scrollIntoViewIfNeeded', { nodeId });
    const { model } = await order('DOM.getBoxModel', { nodeId });
    const [x, y] = [model.content[0] + model.width / 4, model.content[1] + model.height / 4];
    for (const type of ['mousePressed', 'mouseReleased'])
      await order('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
  };

  const picture = async (name) => {
    if (process.env.WAVEPOST_PICTURE) await writeFile(`${process.env.WAVEPOST_PICTURE}-${name}.png`, await page.picture());
  };

  // The page that the customer has open says what WhatsApp wants, and its button makes the address.
  await order('Page.navigate', { url: link });
  await until('h2', 'WhatsApp asks for a passkey');
  await picture('page');
  await page.run(() => {
    window.open = (to) => {
      window.wanted = to;
    };
  });
  await press('Open WhatsApp Web');
  let address;
  for (let i = 0; i < 100 && !address; i += 1) {
    address = await page.run(() => window.wanted);
    await wait(20);
  }
  assert.match(address, /^https:\/\/web\.whatsapp\.com\/#wavepost=[\w-]+$/);
  await order('Page.navigate', { url: address });
  await until('h1', 'WhatsApp asks for your passkey');
  assert.equal(await page.run(() => window.saw), 'https://web.whatsapp.com/', 'the page itself never sees the link');
  await picture('helper');

  // Without a passkey the browser signs nothing, and the same button is there for another try.
  await press('Use my passkey');
  await until(
    'p',
    'The browser got no passkey. Use the passkey of this WhatsApp number, on this computer or on your phone, and try again.',
  );
  await order('WebAuthn.addCredential', { authenticatorId, credential });
  await press('Use my passkey');
  await until('h1', 'Compare this code with your phone');
  await until('p', 'DEMO-2345');

  const part = (name) => Buffer.from(sent.answer.response[name], 'base64url');
  const client = JSON.parse(part('clientDataJSON'));
  assert.deepEqual([client.type, client.origin, client.challenge], ['webauthn.get', 'https://web.whatsapp.com', 'd2lnd2Fn']);
  assert.equal(sent.answer.rawId, id.toString('base64url'));
  const signed = Buffer.concat([part('authenticatorData'), createHash('sha256').update(part('clientDataJSON')).digest()]);
  assert.ok(verify('sha256', signed, publicKey, part('signature')), 'the passkey signed this');

  await press('The codes match');
  await until('h1', 'Your number is linked');
  assert.deepEqual(await page.run(() => [localStorage.length, sessionStorage.length, document.cookie]), [0, 0, '']);
  console.log('The helper signed, compared and linked.');
} finally {
  await browser.close();
}

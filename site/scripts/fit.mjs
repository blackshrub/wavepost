// Holds src/scripts/fit.ts to logs and code of every kind: node scripts/fit.mjs [the fit.json of a built site]
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { EXAMPLE, fit, read, show, task } from '../src/scripts/fit.ts';

const all = JSON.parse(readFileSync(process.argv[2] ?? new URL('../dist/fit.json', import.meta.url), 'utf8'));
const seen = (text, id) => {
  const answer = fit(read(text).values(), all, id);
  return answer && [answer.gateway.id, ...answer.found.map(({ row, times }) => `${row[0]} ${row[1]}${times > 1 ? ` x${times}` : ''}`)];
};
const SEND = ['evolution-api', 'POST /message/sendText/{instanceName}'];
const cases = {
  nginx: ['1.2.3.4 - - [28/Dec/2026:09:14:02 +0000] "POST /message/sendText/shop?x=1 HTTP/1.1" 201 412 "-" "axios"', SEND],
  Caddy: ['{"level":"info","request":{"remote_ip":"1.2.3.4","method":"POST","host":"wa.example.com","uri":"/message/sendText/shop"},"status":201}', SEND],
  Traefik: ['{"RequestMethod":"POST","RequestPath":"/message/sendText/shop","DownstreamStatus":201}', SEND],
  curl: ["curl --request POST \\\n  --url https://wa.example.com/message/sendText/shop", SEND],
  'curl with data': [`curl 'https://wa.example.com/message/sendText/shop' -H 'apikey: x' -d '{"number":"1"}'`, SEND],
  axios: ['await axios.post(`${base}/message/sendText/${name}`, { number })', SEND],
  fetch: ["fetch(`${url}/message/sendText/${name}`, {\n  method: 'POST',\n  body })", SEND],
  Python: ['requests.post(f"{URL}/message/sendText/{name}", json=body)', SEND],
  PHP: ["$client->post('https://wa.example.com/message/sendText/' . $name, $body);", SEND],
  'put together': ["http.post(BASE + '/message/sendText/' + name)", SEND],
  'a slash at the end': ['"GET /api/shop/lids/ HTTP/1.1" 200', ['waha', 'GET /api/{session}/lids/']],
  'below a path': ['"POST /whatsapp/api/message/sendText/shop HTTP/2.0" 201', SEND],
  WAHA: ['"POST /api/sendText HTTP/1.1" 201\n"GET /api/default/chats HTTP/1.1" 200', ['waha', 'POST /api/sendText', 'GET /api/{session}/chats']],
  GOWA: ['"POST /send/message HTTP/1.1" 200\n"GET /devices HTTP/1.1" 200', ['gowa', 'POST /send/message', 'GET /devices']],
  WuzAPI: ['"POST /chat/send/text HTTP/1.1" 200\n"POST /session/connect HTTP/1.1" 200', ['wuzapi', 'POST /chat/send/text', 'POST /session/connect']],
  'two calls': ["await fetch(`${base}/instance/connect/${name}`, { headers });\nawait fetch(`${base}/message/sendText/${name}`, {\n  method: 'POST', body: make(x) });\nawait fetch(`${base}/instance/connectionState/${name}`)",
    ['evolution-api', 'GET /instance/connect/{instanceName}', 'POST /message/sendText/{instanceName}', 'GET /instance/connectionState/{instanceName}']],
  'the verb first': ['requests.request("POST", BASE + "/webhook/set/" + INSTANCE, json=a)\nrequests.put(BASE + "/group/updateGroupSubject/" + INSTANCE)', ['evolution-api', 'POST /webhook/set/{instanceName}']],
  'a config': ["axios({ method: 'post', url: `${base}/message/sendText/${name}`, data })\naxios({ url: base + '/instance/fetchInstances', method: 'get' })", ['evolution-api', 'POST /message/sendText/{instanceName}', 'GET /instance/fetchInstances']],
  'nothing of a gateway': ['"GET /favicon.ico HTTP/1.1" 404\nconst home = "/usr/bin"', undefined],
  empty: ['', undefined],
};
for (const [name, [text, wanted]] of Object.entries(cases)) assert.deepEqual(seen(text), wanted, name);
// Every route of every gateway finds itself, also when the gateway is known.
let count = 0;
for (const { id, rows } of all) {
  for (const [verb, path] of rows) {
    const real = path.replace(/\{[^}]+\}/g, 'x1').replace(/\*\w*/, 'a/b.jpg');
    const found = seen(`"${verb === 'ALL' ? 'GET' : verb} ${real} HTTP/1.1"`, id);
    // Where two routes differ only in a name, the first answers for both.
    // A route without one word of its own, such as /{session}, could be anything.
    if (/\/[^{/]/.test(path)) assert.equal(found?.[1].replace(/\{[^}]+\}/g, 'x1').replace(/\*\w*/, 'a/b.jpg').replace(/(.)\/$/, '$1'), `${verb} ${real}`.replace(/(.)\/$/, '$1'), `${id}: ${verb} ${path}`);
    count++;
  }
}
const example = fit(read(EXAMPLE).values(), all);
assert.equal(example.gateway.id, 'evolution-api');
assert.equal(example.found[0].row[2], 'none');
assert.match(show(example), /<b>6 of 7<\/b> kinds of request have a place in WavePost as they are, 1 has none\./);
assert.match(task(example), /stay as they are\.[^:]*:\n- POST \/message\/sendText\/\{instanceName\}\n/);
const moved = fit(read('"POST /api/sendText HTTP/1.1" 201\n"GET /api/default/chats HTTP/1.1" 200').values(), all);
assert.match(show(moved), /Both kinds of request have a place in WavePost as they are\./);
assert.match(show(moved), /as they are/);
assert.match(task(moved), /stay as they are\.[^:]*:\n- POST \/api\/sendText\n/);
assert.doesNotMatch(task(moved), /openwa/);
const beside = fit(read('"POST /api/sessions/a/messages/send-text HTTP/1.1" 201\n"GET /api/sessions/a/chats HTTP/1.1" 200').values(), all);
assert.match(task(beside), /Put \/openwa behind the new address\./);
const wuz = fit(read('"POST /chat/send/text HTTP/1.1" 200\n"POST /session/connect HTTP/1.1" 200').values(), all);
assert.match(task(wuz), /- POST \/chat\/send\/text -> POST \/v1\/devices\/\{device\}\/messages\/text/);
const mixed = fit(read('"POST /message/sendText/x HTTP/1.1" 201\n"POST /chat/archiveChat/x HTTP/1.1" 201').values(), all);
assert.match(show(mixed), /Both kinds of request have a place in WavePost, 1 of them as they are\./);
assert.equal(example.sure, true);
const other = fit(read('"POST /checkout HTTP/1.1"\n"GET /users/12 HTTP/1.1"').values(), all);
assert.ok(!other || !other.sure, 'a shop is no gateway');
if (other) assert.match(task(other), /is a guess from few requests/);
assert.doesNotMatch(task(example), /is a guess/);
const odd = fit(read(`${EXAMPLE}\n"POST /own/route HTTP/1.1"`).values(), all);
assert.match(show(odd), /<b>6 of 8<\/b> kinds of request have a place in WavePost as they are, 1 has none, 1 is unknown to us\./);
assert.match(task(odd), /- POST \/own\/route/);
const bad = fit(read('"POST /message/sendText/x HTTP/1.1"\n"GET /<img/src=x> HTTP/1.1"').values(), all);
assert.ok(!show(bad).includes('<img'), 'text of a visitor becomes HTML');
const lines = Array.from({ length: 200_000 }, (_, i) => `1.2.3.4 - - [28/Dec/2026] "POST /message/sendText/shop${i % 900} HTTP/1.1" 201 412`);
const start = performance.now();
fit(read(lines.join('\n')).values(), all);
console.log(`${Object.keys(cases).length} kinds of text and ${count} routes understood, 200,000 lines in ${Math.round(performance.now() - start)} ms`);

// The way from this dashboard to a program: every request made here, and every operation there is, as code.
import { createMemo, createResource, createSignal, For, Show } from 'solid-js';
import { type Asked, asked, book } from '../api';
import { choose, chosen, id } from '../state';
import { Icon } from '../ui/icons';
import { Code, Head, Waiting } from '../ui/parts';

/** @as-is */
const LANGUAGES = ['curl', 'TypeScript', 'Python', 'PHP', 'Go'] as const;
type Language = (typeof LANGUAGES)[number];
const quote = (text: string) => JSON.stringify(text);
/** @as-is */
const python = (x: unknown): string =>
  x === null
    ? 'None'
    : x === true
      ? 'True'
      : x === false
        ? 'False'
        : Array.isArray(x)
          ? `[${x.map(python).join(', ')}]`
          : typeof x === 'object'
            ? `{${Object.entries(x as object)
                .filter(([, v]) => v !== undefined)
                .map(([k, v]) => `${quote(k)}: ${python(v)}`)
                .join(', ')}}`
            : JSON.stringify(x);
const single = (text: string) => `'${text.replaceAll('\\', '\\\\').replaceAll("'", "\\'")}'`;
const php = (x: unknown): string =>
  Array.isArray(x)
    ? `[${x.map(php).join(', ')}]`
    : x && typeof x === 'object'
      ? `[${Object.entries(x)
          .filter(([, v]) => v !== undefined)
          .map(([k, v]) => `${single(k)} => ${php(v)}`)
          .join(', ')}]`
      : typeof x === 'string'
        ? single(x)
        : JSON.stringify(x);

/** The key is read from the surroundings of the program, so that nobody pastes one into a repository. @as-is */
export const code = (language: Language, { verb, path, body }: Pick<Asked, 'verb' | 'path' | 'body'>) => {
  const url = new URL(path.replace(/^\//, '../'), document.baseURI).href;
  const json = body === undefined ? undefined : JSON.stringify(body, null, 2);
  const flat = body === undefined ? undefined : JSON.stringify(body);
  if (language === 'curl')
    return `curl ${verb === 'GET' ? '' : `-X ${verb} `}'${url}' \\\n  -H "Authorization: Bearer $WAVEPOST_KEY"${json ? ` \\\n  -H 'Content-Type: application/json' \\\n  -d '${json.replaceAll("'", "'\\''")}'` : ''}`;
  if (language === 'TypeScript')
    return `const answer = await fetch(${quote(url)}, {\n  method: ${quote(verb)},\n  headers: {\n    Authorization: \`Bearer \${process.env.WAVEPOST_KEY}\`,${json ? `\n    'Content-Type': 'application/json',` : ''}\n  },${json ? `\n  body: JSON.stringify(${json.replaceAll('\n', '\n  ')}),` : ''}\n});\nif (!answer.ok) throw new Error((await answer.json()).error.message);\nconsole.log(await answer.json());`;
  if (language === 'Python')
    return `import os\nimport httpx\n\nanswer = httpx.request(\n    ${quote(verb)},\n    ${quote(url)},\n    headers={"Authorization": f"Bearer {os.environ['WAVEPOST_KEY']}"},${body === undefined ? '' : `\n    json=${python(body)},`}\n)\nanswer.raise_for_status()\nprint(answer.json())`;
  if (language === 'PHP')
    return `<?php\n$ch = curl_init(${single(url)});\ncurl_setopt_array($ch, [\n    CURLOPT_CUSTOMREQUEST => ${single(verb)},\n    CURLOPT_RETURNTRANSFER => true,\n    CURLOPT_HTTPHEADER => ['Authorization: Bearer ' . getenv('WAVEPOST_KEY')${json ? ", 'Content-Type: application/json'" : ''}],${body === undefined ? '' : `\n    CURLOPT_POSTFIELDS => json_encode(${php(body)}),`}\n]);\nprint_r(json_decode(curl_exec($ch), true));`;
  const text = flat?.includes('`') ? quote(flat) : `\`${flat}\``;
  return `package main\n\nimport (\n\t"fmt"\n\t"io"\n\t"net/http"\n\t"os"${flat ? '\n\t"strings"' : ''}\n)\n\nfunc main() {\n\treq, err := http.NewRequest(${quote(verb)}, ${quote(url)}, ${flat ? `strings.NewReader(${text})` : 'nil'})\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\treq.Header.Set("Authorization", "Bearer "+os.Getenv("WAVEPOST_KEY"))${flat ? '\n\treq.Header.Set("Content-Type", "application/json")' : ''}\n\tanswer, err := http.DefaultClient.Do(req)\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tdefer answer.Body.Close()\n\tbody, _ := io.ReadAll(answer.Body)\n\tfmt.Println(answer.Status, string(body))\n}`;
};

type Schema = {
  $ref?: string;
  example?: unknown;
  const?: unknown;
  type?: string | string[];
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  enum?: unknown[];
  anyOf?: Schema[];
  oneOf?: Schema[];
  allOf?: Schema[];
};
type Described = {
  paths: Record<
    string,
    Record<
      string,
      {
        /** The live streams have none: they cannot be tried here. */
        operationId?: string;
        summary: string;
        tags?: string[];
        requestBody?: { content: Record<string, { schema?: Schema; example?: unknown }> };
      }
    >
  >;
  components: { schemas: Record<string, Schema> };
};

const PERSON = '447700900001';
const GROUP = '120363025000000001@g.us';
const file = (name: string) => ({ url: `https://shop.example/${name}` });
/** A whole hour, a day from now: a time that lies behind is refused. */
const TOMORROW = Math.ceil(Date.now() / 36e5) * 3600 + 86400;
/** @as-is */
const BLAST = {
  name: 'New this week',
  content: { type: 'text', text: 'Hello {name}, your order is ready' },
  recipients: [{ to: PERSON, variables: { name: 'Ben' } }],
};
/** What a field holds in the examples, by its name, or by the last word of the address and its name. @as-is */
const SAMPLES: Record<string, unknown> = {
  text: 'Your order is ready',
  name: 'Web shop',
  title: 'New this week',
  description: 'Open every day from 9 to 5',
  about: 'Open every day from 9 to 5',
  message: 'We are open every day from 9 to 5.',
  note: 'Pays on delivery',
  label: 'Sales',
  reason: 'We are busy now',
  emoji: '👍',
  url: 'https://shop.example/hook',
  proxy: 'socks5://user:password@proxy.example:1080',
  address: 'socks5://user:password@proxy.example:1080',
  to: PERSON,
  chat: PERSON,
  user: PERSON,
  phone: PERSON,
  phones: [PERSON],
  number: PERSON,
  from: PERSON,
  admin: PERSON,
  owner: PERSON,
  audience: [PERSON],
  participants: [PERSON],
  group: GROUP,
  groups: [GROUP],
  channel: '120363025000000002@newsletter',
  devices: ['shop'],
  permissions: ['read', 'send'],
  question: 'When shall we deliver?',
  options: ['Today', 'Tomorrow'],
  option: 'Today',
  button: 'Choose',
  correct: 'Today',
  buttons: [{ type: 'reply', id: 'today', text: 'Today' }],
  'buttons.text': 'When shall we deliver?',
  rows: [{ id: 'today', title: 'Today' }],
  'list.text': 'When shall we deliver?',
  shortcut: 'hours',
  language: 'en',
  currency: 'USD',
  amount: 24,
  price: 24,
  'bill.items': [{ name: 'Coffee, 1 kg', price: 24 }],
  reference: 'ORDER-1042',
  latitude: 51.5072,
  longitude: -0.1276,
  first_at: TOMORROW,
  starts_at: TOMORROW,
  expires_at: TOMORROW,
  seconds: 86400,
  minutes: 60,
  pin: '123456',
  file: file('photo.jpg'),
  'video.file': file('video.mp4'),
  'video-note.file': file('video.mp4'),
  'gif.file': file('video.mp4'),
  'audio.file': file('song.mp3'),
  'voice.file': file('voice.ogg'),
  'sticker.file': file('sticker.webp'),
  'document.file': file('price-list.pdf'),
  'invoice.file': file('invoice.pdf'),
  picture: file('photo.jpg'),
  pictures: [file('photo.jpg')],
  products: ['24680135792468'],
  product_id: '24680135792468',
  message_ids: ['3EB0C431C26A1916E07A'],
  ids: ['3EB0C431C26A1916E07A'],
  invite: 'https://chat.whatsapp.com/Gk3XyZ1abCdEfGhIjKlMnO',
  fields: { customer: 4711 },
  settings: { WAVEPOST_KEEP_FILES_DAYS: '90' },
  'raw.message': { extendedTextMessage: { text: 'Hello' } },
  // What Meta asks for in its own words.
  category: 'UTILITY',
  categories: ['CONTACT_US'],
  from_account: '102290129340398',
  'graph.path': '{number}',
  components: [{ type: 'BODY', text: 'Your order is ready' }],
  // Not in the description that these belong together.
  'schedules.': { to: PERSON, first_at: TOMORROW, content: { type: 'text', text: 'Your order is ready' } },
  'blasts.': BLAST,
  'preview.': BLAST,
  'follow_ups.': {
    name: 'After a quote',
    steps: [
      { after_seconds: 0, content: { type: 'text', text: 'Hi {{name|there}}, here is your quote.' } },
      { after_seconds: 172800, content: { type: 'text', text: 'Did you have a chance to look at it?' } },
    ],
  },
  'codes.': { to: PERSON, app: 'Bakery' },
  'rules.': { words: ['price', 'cost'], reply: { type: 'text', text: 'Here is our price list: https://shop.example/prices' } },
};
/** Of a thing that needs no field at all, the first of these that it has. @as-is */
const TELLING = ['url', 'name', 'proxy', 'about', 'description', 'label', 'emoji', 'reason', 'devices', 'language', 'seconds', 'minutes'];
/** Something that fits the description, with only what is needed. `about` is the last word of the address. @as-is */
const sample = (s: Schema | undefined, all: Record<string, Schema>, about = '', name = '', depth = 0): unknown => {
  if (!s || depth > 12) return undefined;
  const next = (one: Schema | undefined, called = name) => sample(one, all, about, called, depth + 1);
  if (s.example !== undefined) return s.example;
  if (s.const !== undefined) return s.const;
  if (s.enum) return s.enum[0];
  if (s.$ref) return next(all[s.$ref.split('/').at(-1)!]);
  const type = Array.isArray(s.type) ? s.type[0] : s.type;
  for (const known of [SAMPLES[`${about}.${name}`], SAMPLES[name]])
    if (known !== undefined && (Array.isArray(known) ? 'array' : typeof known) === (type?.replace('integer', 'number') ?? 'object'))
      return known;
  if (s.allOf) return Object.assign({}, ...s.allOf.map((x) => next(x)));
  if (s.oneOf ?? s.anyOf) return next((s.oneOf ?? s.anyOf)![0]);
  if (s.properties) {
    const has = s.properties;
    const one = TELLING.find((x) => has[x]);
    return Object.fromEntries((s.required?.length ? s.required : one ? [one] : []).map((x) => [x, next(has[x], x)]));
  }
  if (type === 'array') return [next(s.items)];
  return type === 'string'
    ? `your ${name.replaceAll('_', ' ')}`
    : type === 'integer' || type === 'number'
      ? 1
      : type === 'boolean'
        ? true
        : {};
};

type Operation = { path: string; verb: string; op: Described['paths'][string][string]; find: string };
/** @as-is */
const FIRST = ['messages', 'chats', 'contacts', 'groups', 'devices', 'webhooks'];

export const Api = () => {
  const [language, setLanguage] = createSignal<Language>(LANGUAGES.find((l) => l === chosen().code) ?? 'curl');
  const [query, setQuery] = createSignal('');
  const [open, setOpen] = createSignal<string>();
  const [told] = createResource(async () => (await book()) as Described);
  const [all, setAll] = createSignal(false);
  const shown = () => (all() ? found() : found().slice(0, 25));
  const every = createMemo(() =>
    Object.entries(told()?.paths ?? {}).flatMap(([path, verbs]) =>
      Object.entries(verbs)
        .filter(([, op]) => op.operationId)
        .map(([verb, op]) => ({
          path,
          verb: verb.toUpperCase(),
          op,
          find: `${verb} ${path} ${op.operationId} ${op.summary}`.toLowerCase(),
        })),
    ),
  );
  /** By what they are about. What most programs begin with stands first. */
  const groups = createMemo(() => {
    const by = new Map<string, Operation[]>();
    for (const o of every()) {
      const name = o.op.tags?.[0] ?? 'other';
      by.set(name, [...(by.get(name) ?? []), o]);
    }
    const place = (name: string, list: string[]) => (list.indexOf(name) + list.length + 1) % (list.length + 1);
    const text = (o: Operation) => (o.op.operationId === 'messages.send_text' ? 0 : 1);
    return [...by]
      .sort(([a], [b]) => place(a, FIRST) - place(b, FIRST) || a.localeCompare(b))
      .map(([name, of]) => ({ name, of: of.sort((a, b) => text(a) - text(b)) }));
  });
  /** Every word has to be there. The closest match is the operation with the fewest other words in its summary and address. */
  const found = createMemo(() => {
    const words = query().toLowerCase().split(/\s+/).filter(Boolean);
    const hits = every().filter((o) => words.every((w) => o.find.includes(w)));
    if (!words.length) return hits;
    const score = (o: (typeof hits)[number]) => {
      const end = o.path.toLowerCase().split('/').at(-1)!;
      return o.op.summary.length + o.path.length - (words.some((w) => end.startsWith(w)) ? 100 : 0);
    };
    return hits.sort((a, b) => score(a) - score(b));
  });
  const Taken = (p: { of: Pick<Asked, 'verb' | 'path' | 'body'> }) => <Code text={code(language(), p.of)} name={language()} />;
  const Operations = (p: { of: Operation[] }) => (
    <ul class="rows">
      <For each={p.of} fallback={<li class="quiet">{told.loading ? 'Loading' : 'No operation has these words.'}</li>}>
        {(o) => {
          const key = `${o.verb} ${o.path}`;
          const body = () =>
            sample(o.op.requestBody?.content['application/json']?.schema, told()!.components.schemas, o.path.split('/').at(-1));
          return (
            <li>
              <button
                type="button"
                class="cells req"
                aria-expanded={open() === key}
                onClick={() => setOpen(open() === key ? undefined : key)}
              >
                <code class={`verb ${o.verb}`}>{o.verb}</code>
                <span class="what">
                  <span>{o.op.summary.replaceAll('`', '')}</span>
                  <code class="cut quiet">{o.path}</code>
                </span>
              </button>
              <Show when={open() === key}>
                <Taken of={{ verb: o.verb, path: o.path.replace('{device}', id() || 'shop'), body: body() }} />
              </Show>
            </li>
          );
        }}
      </For>
    </ul>
  );
  return (
    <div class="page">
      <Head title="API" about="Everything this dashboard does, your program can do. Do it here once, then take the code.">
        <a class="btn" href="../v1/openapi.json" target="_blank" rel="noopener">
          <Icon name="down2" size={18} />
          OpenAPI file
        </a>
      </Head>
      <div class="views" role="group" aria-label="Language of the code">
        <For each={LANGUAGES}>
          {(l) => (
            <button type="button" aria-pressed={language() === l} onClick={() => (setLanguage(l), choose({ code: l }))}>
              {l}
            </button>
          )}
        </For>
      </div>
      <section class="form">
        <h2>What you just did here</h2>
        <Show
          when={asked().length}
          fallback={<p class="quiet">Nothing yet. Send a message or open a chat, then come back: the request stands here with its code.</p>}
        >
          <ul class="rows">
            <For each={asked().slice(0, 15)}>
              {(a) => (
                <li>
                  <button
                    type="button"
                    class="cells req"
                    aria-expanded={open() === `a${a.n}`}
                    onClick={() => setOpen(open() === `a${a.n}` ? undefined : `a${a.n}`)}
                  >
                    <code class={`verb ${a.verb}`}>{a.verb}</code>
                    <code class="cut">{a.path}</code>
                    <span class={`small num ${a.status < 400 ? 'quiet' : 'bad'}`}>
                      {a.status || 'no answer'}, {a.ms} ms
                    </span>
                  </button>
                  <Show when={open() === `a${a.n}`}>
                    <Taken of={a} />
                  </Show>
                </li>
              )}
            </For>
          </ul>
        </Show>
      </section>
      <section class="form">
        <h2>All {every().length || ''} operations</h2>
        <label class="find">
          <Icon name="search" size={18} />
          <input
            type="search"
            placeholder="Search, for example: group invite"
            aria-label="Search the operations"
            onInput={(e) => setQuery(e.currentTarget.value.trim())}
          />
        </label>
        <Show
          when={query()}
          fallback={
            <Show when={!told.loading} fallback={<Waiting rows={8} />}>
              <div class="areas">
                <For each={groups()}>
                  {(group, n) => {
                    const [seen, setSeen] = createSignal(n() === 0);
                    return (
                      <details class="door" open={n() === 0} onToggle={(e) => e.currentTarget.open && setSeen(true)}>
                        <summary>
                          <Icon name="right" size={18} />
                          <b class="mono">{group.name}</b>
                          <span class="quiet small num">{group.of.length}</span>
                        </summary>
                        <Show when={seen()}>
                          <Operations of={group.of} />
                        </Show>
                      </details>
                    );
                  }}
                </For>
              </div>
            </Show>
          }
        >
          <Operations of={shown()} />
          <Show when={shown().length < found().length}>
            <button type="button" class="btn" onClick={() => setAll(true)}>
              Show all {found().length}
            </button>
          </Show>
        </Show>
      </section>
    </div>
  );
};

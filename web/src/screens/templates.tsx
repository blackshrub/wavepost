// Templates that Meta approved: the only messages that may go out when a person wrote more than 24 hours ago.
import { createResource, createSignal, For, Show } from 'solid-js';
import { ask, miss, Refusal } from '../api';
import { id, may } from '../state';
import type { CloudTemplate } from '../types';
import { Icon } from '../ui/icons';
import { Act, Field, Fold, Note, Sheet, sofar, sure, Tick, tell } from '../ui/parts';
import { reader } from './way';

type Part = { type: string; text?: string; format?: string; buttons?: { text: string }[] };
const partOf = (t: CloudTemplate, type: string) => (t.components as Part[]).find((c) => c.type?.toUpperCase() === type);
/** The fields of a text, each once: {{1}} or {{name}}. */
export const holes = (text = '') => [...new Set([...text.matchAll(/\{\{\s*(\w+)\s*\}\}/g)].map((m) => m[1]))];
const filled = (text: string, values: Record<string, string>) =>
  text.replace(/\{\{\s*(\w+)\s*\}\}/g, (hole, name: string) => values[name] || hole);

const STATE: Record<string, [string, string]> = {
  APPROVED: ['Approved', 'good'],
  PENDING: ['Meta is looking at it', 'ask'],
  IN_APPEAL: ['Meta looks at it again', 'ask'],
  REJECTED: ['Refused', 'bad'],
  PAUSED: ['Paused, people did not like it', 'bad'],
  DISABLED: ['Switched off by Meta', 'bad'],
};
const CATEGORY: Record<string, string> = { MARKETING: 'Advertising', UTILITY: 'About an order or account', AUTHENTICATION: 'Login code' };
/** The languages that are asked for most. Meta knows more, and the API takes all of them. */
const LANGUAGES = [
  ['en', 'English'],
  ['en_US', 'English (US)'],
  ['id', 'Indonesian'],
  ['es', 'Spanish'],
  ['pt_BR', 'Portuguese (Brazil)'],
  ['ar', 'Arabic'],
  ['hi', 'Hindi'],
  ['de', 'German'],
  ['fr', 'French'],
  ['it', 'Italian'],
  ['ms', 'Malay'],
  ['nl', 'Dutch'],
  ['ru', 'Russian'],
  ['tr', 'Turkish'],
  ['zh_CN', 'Chinese'],
];

const all = async (device: string) => {
  const found: CloudTemplate[] = [];
  let after: string | null | undefined;
  do {
    const page = await ask('GET /devices/{device}/cloud/templates', { device, limit: 100, after }, { quiet: true });
    found.push(...page.items);
    after = page.after;
  } while (after && found.length < 1000);
  return found;
};

const Bubble = (p: { of: CloudTemplate; values?: Record<string, string> }) => (
  <div class="bubble">
    <Show when={partOf(p.of, 'HEADER')?.text}>
      <b dir="auto">{filled(partOf(p.of, 'HEADER')!.text!, p.values ?? {})}</b>
    </Show>
    <p class="text" dir="auto">
      {filled(partOf(p.of, 'BODY')?.text ?? '', p.values ?? {})}
    </p>
    <Show when={partOf(p.of, 'FOOTER')?.text}>
      <p class="quiet small" dir="auto">
        {partOf(p.of, 'FOOTER')!.text}
      </p>
    </Show>
    <For each={partOf(p.of, 'BUTTONS')?.buttons}>{(b) => <span class="tag">{b.text}</span>}</For>
  </div>
);

const NewTemplate = (p: { device: string; onClose: () => void; made: () => void }) => {
  const [body, setBody] = createSignal('');
  const [advertising, setAdvertising] = createSignal(false);
  let form!: HTMLDivElement;
  const read = reader(() => form);
  const save = async () => {
    const name = read('name')
      .toLowerCase()
      .replace(/[^a-z0-9_]+/g, '_')
      .replace(/^_+|_+$/g, '');
    if (!name) throw miss('name', 'Give it a name, such as order_ready.');
    const text = body().trim();
    if (!text) throw miss('body', 'Write the text first.');
    const fields = holes(text);
    const examples = fields.map((field) => {
      const one = read(`example-${field}`);
      if (!one) throw miss(`example-${field}`, 'Meta wants to see an example.');
      return one;
    });
    const numbered = fields.every((f) => /^\d+$/.test(f));
    const example = numbered
      ? { body_text: [examples] }
      : { body_text_named_params: fields.map((param_name, n) => ({ param_name, example: examples[n] })) };
    const answers = read('answers')
      .split('\n')
      .map((x) => x.trim())
      .filter(Boolean);
    if (answers.length > 10) throw miss('answers', 'Meta takes at most 10.');
    await ask('POST /devices/{device}/cloud/templates', {
      device: p.device,
      name,
      language: read('language'),
      category: advertising() ? 'MARKETING' : 'UTILITY',
      components: [
        { type: 'BODY', text, ...(fields.length ? { example } : {}) },
        ...(read('footer') ? [{ type: 'FOOTER', text: read('footer') }] : []),
        ...(answers.length ? [{ type: 'BUTTONS', buttons: answers.map((one) => ({ type: 'QUICK_REPLY', text: one })) }] : []),
      ],
      ...(numbered ? {} : { parameter_format: 'NAMED' }),
    });
    p.onClose();
    p.made();
    tell('Sent to Meta. It usually answers within a few minutes, sometimes a day.');
  };
  return (
    <Sheet
      title="New template"
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Send it to Meta
        </Act>
      }
    >
      <div class="form" ref={form}>
        <Field label="Name" hint="Small letters, numbers and _. People do not see it.">
          <input class="in mono" name="name" maxlength="512" placeholder="order_ready" autocapitalize="none" autocomplete="off" />
        </Field>
        <Field label="Language">
          <select class="in" name="language">
            <For each={LANGUAGES}>{([code, word]) => <option value={code}>{word}</option>}</For>
          </select>
        </Field>
        <Field label="Text" hint="Write {{1}}, {{2}} where something changes, such as a name or an order number.">
          <textarea
            class="in"
            name="body"
            rows="4"
            maxlength="1024"
            dir="auto"
            placeholder="Hello {{1}}, your order {{2}} is ready."
            onInput={(e) => setBody(e.currentTarget.value)}
          />
        </Field>
        <For each={holes(body())}>
          {(field) => (
            <Field label={`Example for {{${field}}}`}>
              <input class="in" name={`example-${field}`} dir="auto" autocomplete="off" />
            </Field>
          )}
        </For>
        <Field label="Last line" hint="Small and grey, such as the name of your shop. You can leave it empty.">
          <input class="in" name="footer" maxlength="60" dir="auto" />
        </Field>
        <Field label="Answers to tap" hint="One on each line. You can leave it empty.">
          <textarea class="in" name="answers" rows="2" dir="auto" />
        </Field>
        <Tick
          on={advertising()}
          set={setAdvertising}
          label="This is advertising"
          hint="An offer, a reminder to buy or news. Meta refuses it when you do not say so, and charges more for it."
        />
      </div>
    </Sheet>
  );
};

type ForCodes = { name: string; language: string };

/** Meta writes the text of a login code itself, so only the language is left to choose. */
const CodesTemplate = (p: { device: string; onClose: () => void; made: (one: ForCodes) => Promise<string> }) => {
  let form!: HTMLDivElement;
  const read = reader(() => form);
  const save = async () => {
    const one = { name: 'login_code', language: read('language') };
    await ask('POST /devices/{device}/cloud/templates', {
      device: p.device,
      ...one,
      category: 'AUTHENTICATION',
      components: [
        { type: 'BODY', add_security_recommendation: true },
        { type: 'FOOTER', code_expiration_minutes: 5 },
        { type: 'BUTTONS', buttons: [{ type: 'OTP', otp_type: 'COPY_CODE' }] },
      ],
    });
    const said = await p.made(one);
    p.onClose();
    tell(said);
  };
  return (
    <Sheet
      title="Template for login codes"
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Send it to Meta
        </Act>
      }
    >
      <div class="form" ref={form}>
        <p>Meta writes the text itself and adds a button that copies the code. A code works for 5 minutes.</p>
        <Field label="Language">
          <select class="in" name="language">
            <For each={LANGUAGES}>{([code, word]) => <option value={code}>{word}</option>}</For>
          </select>
        </Field>
      </div>
    </Sheet>
  );
};

/** The list, on the page of a number at Meta. */
export const Templates = (p: { device: string }) => {
  const [list, { refetch }] = createResource(() => p.device, all);
  const [forCodes, { mutate }] = createResource(
    () => p.device,
    async (device) => (await ask('GET /devices/{device}/settings', { device }, { quiet: true })).code_template ?? null,
  );
  const [making, setMaking] = createSignal<'any' | 'codes'>();
  const isForCodes = (t: CloudTemplate) => {
    const one = sofar(forCodes);
    return one?.name === t.name && one.language === t.language;
  };
  const useForCodes = async (one: ForCodes | null) => {
    await ask('PATCH /devices/{device}/settings', { device: p.device, code_template: one });
    mutate(one);
  };
  const remove = (t: CloudTemplate) => async () => {
    const text = 'Messages that already went out stay. Meta does not let you use the name again for 30 days.';
    if (!(await sure(`Delete the template ${t.name}?`, text, 'Delete it'))) return;
    await ask('DELETE /devices/{device}/cloud/templates', { device: p.device, name: t.name, template: t.id });
    if (isForCodes(t)) await useForCodes(null);
    await refetch();
    tell('Deleted.');
  };
  const now = () => {
    if (list.error) return 'Meta does not answer';
    const found = sofar(list);
    if (!found) return 'Looking them up';
    const ready = found.filter((t) => t.status === 'APPROVED').length;
    return found.length ? `${ready} approved${found.length > ready ? `, ${found.length - ready} not` : ''}` : 'None yet';
  };
  return (
    <Fold title="Templates" now={now()}>
      <p class="hint">When a person wrote more than 24 hours ago, Meta only lets a template go out. It has to approve each one first.</p>
      <Show when={!list.error} fallback={<Note kind="bad">{(list.error as Error).message}</Note>}>
        <ul class="rows templates">
          <For each={sofar(list)}>
            {(t) => (
              <li class="cells rule comes">
                <div>
                  <b class="mono">{t.name}</b>{' '}
                  <span class={`small ${STATE[t.status ?? '']?.[1] ?? 'quiet'}`}>{STATE[t.status ?? '']?.[0] ?? t.status}</span>
                  <p class="small" dir="auto">
                    {partOf(t, 'BODY')?.text}
                  </p>
                  <p class="quiet small">
                    {CATEGORY[t.category ?? ''] ?? t.category}, {LANGUAGES.find(([code]) => code === t.language)?.[1] ?? t.language}
                    {t.rejected_reason && t.rejected_reason !== 'NONE'
                      ? `. Why: ${t.rejected_reason.toLowerCase().replaceAll('_', ' ')}`
                      : ''}
                  </p>
                  <Show when={isForCodes(t)}>
                    <p class="small">
                      {t.status === 'APPROVED'
                        ? 'Your login codes go out with this one.'
                        : 'No login code goes out until Meta approves this one.'}
                    </p>
                  </Show>
                </div>
                <Show when={may('manage')}>
                  <div class="row">
                    <Show when={t.category === 'AUTHENTICATION' && t.status === 'APPROVED' && !isForCodes(t)}>
                      <Act
                        class="plain"
                        run={async () => {
                          await useForCodes({ name: t.name, language: t.language ?? 'en' });
                          tell('Saved.');
                        }}
                      >
                        Use for login codes
                      </Act>
                    </Show>
                    <Act class="no plain" run={remove(t)}>
                      Delete
                    </Act>
                  </div>
                </Show>
              </li>
            )}
          </For>
        </ul>
      </Show>
      <Show when={may('manage')}>
        <div class="row">
          <button type="button" class="btn" onClick={() => setMaking('any')}>
            <Icon name="plus" size={18} />
            New template
          </button>
          <button type="button" class="btn" onClick={() => setMaking('codes')}>
            <Icon name="key" size={18} />
            Template for login codes
          </button>
        </div>
      </Show>
      <Show when={making() === 'any'}>
        <NewTemplate device={p.device} onClose={() => setMaking()} made={() => refetch()} />
      </Show>
      <Show when={making() === 'codes'}>
        <CodesTemplate
          device={p.device}
          onClose={() => setMaking()}
          made={async (one) => {
            // The one in use works until Meta has looked at the new one, so codes never stop.
            const works = sofar(list)?.some((t) => isForCodes(t) && t.status === 'APPROVED');
            if (!works) await useForCodes(one);
            await refetch();
            return works
              ? 'Sent to Meta. Your codes go out with the old one until you choose this one.'
              : 'Sent to Meta. Login codes can go out as soon as it is approved.';
          }}
        />
      </Show>
    </Fold>
  );
};

/** Sends one to the chat that is open. */
export const SendTemplate = (p: { chat: string; onClose: () => void; sent: () => void }) => {
  const [list] = createResource(id, async (device) => (await all(device)).filter((t) => t.status === 'APPROVED'));
  const [chosen, setChosen] = createSignal<CloudTemplate>();
  const [values, setValues] = createSignal<Record<string, string>>({});
  const fields = () => [...new Set(['HEADER', 'BODY'].flatMap((type) => holes(partOf(chosen()!, type)?.text)))];
  /** A picture in the header or a code to copy needs more than text. */
  const plain = (t: CloudTemplate) => (partOf(t, 'HEADER')?.format ?? 'TEXT') === 'TEXT' && t.category !== 'AUTHENTICATION';
  const send = async () => {
    const t = chosen();
    if (!t) throw new Refusal(400, 'EMPTY', 'Choose a template first.');
    for (const field of fields()) if (!values()[field]) throw miss(`field-${field}`, 'Fill this in.');
    const parts = ['HEADER', 'BODY'].flatMap((type) => {
      const inside = holes(partOf(t, type)?.text);
      const parameters = inside.map((name) => ({
        type: 'text',
        text: values()[name],
        ...(/^\d+$/.test(name) ? {} : { parameter_name: name }),
      }));
      return parameters.length ? [{ type: type.toLowerCase(), parameters }] : [];
    });
    await ask(
      'POST /devices/{device}/messages/template',
      { device: id(), to: p.chat, name: t.name, language: t.language ?? 'en', components: parts, any_hour: true, by_person: true },
      { key: crypto.randomUUID?.() },
    );
    p.onClose();
    p.sent();
  };
  return (
    <Sheet
      title="Send a template"
      onClose={p.onClose}
      foot={
        chosen() && (
          <Act class="go" icon="send" run={send}>
            Send
          </Act>
        )
      }
    >
      <div class="form">
        <Show when={!list.error} fallback={<Note kind="bad">{(list.error as Error).message}</Note>}>
          <Show when={chosen()} fallback={<p>Meta approved these. Choose one.</p>}>
            {(t) => (
              <>
                <Bubble of={t()} values={values()} />
                <For each={fields()}>
                  {(field) => (
                    <Field label={/^\d+$/.test(field) ? `Field ${field}` : field.replaceAll('_', ' ')}>
                      <input
                        class="in"
                        name={`field-${field}`}
                        dir="auto"
                        autocomplete="off"
                        onInput={(e) => setValues({ ...values(), [field]: e.currentTarget.value.trim() })}
                      />
                    </Field>
                  )}
                </For>
                <div class="row">
                  <button type="button" class="btn plain" onClick={() => (setChosen(), setValues({}))}>
                    Choose another
                  </button>
                </div>
              </>
            )}
          </Show>
          <Show when={!chosen()}>
            <ul class="people">
              <For
                each={list()?.filter(plain)}
                fallback={
                  <Show when={list()}>
                    <li class="quiet">None is approved yet. Make one on the page of this number.</li>
                  </Show>
                }
              >
                {(t) => (
                  <li>
                    <button type="button" onClick={() => setChosen(t)}>
                      <span class="names">
                        <b class="cut mono">{t.name}</b>
                        <small class="cut quiet" dir="auto">
                          {partOf(t, 'BODY')?.text}
                        </small>
                      </span>
                    </button>
                  </li>
                )}
              </For>
            </ul>
          </Show>
        </Show>
      </div>
    </Sheet>
  );
};

/** Says it before Meta refuses. `at` is when the person wrote last. */
export const Closed = (p: { at?: number; choose: () => void }) => (
  <Show when={!p.at || p.at < Date.now() / 1000 - 86_400}>
    <div class="over closed">
      <Icon name="clock" size={18} />
      <span>
        {p.at ? 'This person wrote more than 24 hours ago' : 'This person did not write yet'}, so Meta only lets a template go out.
      </span>
      <button type="button" class="btn" onClick={() => p.choose()}>
        Choose a template
      </button>
    </div>
  </Show>
);

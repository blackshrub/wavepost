// Addresses that another program calls, and each call becomes a message.
import { createSignal, For, onMount, Show } from 'solid-js';
import { ask, miss, Refusal, root } from '../api';
import { devices, id, may } from '../state';
import type { Incoming, IncomingCall, LastCall } from '../types';
import { Icon } from '../ui/icons';
import { Act, Code, copy, Empty, Field, Fold, Head, Note, Sheet, sure, Tick, tell, wrong } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { inText, moment, phone } from '../words';

const HEADERS = ['X-Shopify-Hmac-Sha256', 'X-WC-Webhook-Signature', 'X-Hub-Signature-256'];
const WHY: Record<string, string> = {
  UNAUTHORIZED: 'Its signature was missing or did not fit the secret.',
  BAD_REQUEST: 'It brought neither JSON nor a form.',
  INVALID_JID: 'It had no phone number with its country code.',
};
const nameOf = (device: string) => devices.find((d) => d.id === device)?.name ?? device;
const textOf = (one?: Incoming) => (one?.content.type === 'text' ? one.content.text : '');
/** The names of the places in a text, each once. */
const places = (text: string) => [...text.matchAll(/\{\{\s*([^{}\s]+)\s*\}\}/g)].map((m) => m[1]);

type Nest = { [name: string]: Nest | string };
/** Names that count from 0 are a list. */
const shaped = (from: Nest | string): unknown => {
  if (typeof from === 'string') return from;
  const all = Object.entries(from).map(([name, value]) => [name, shaped(value)] as const);
  return all.length && all.every(([name], i) => name === String(i)) ? all.map(([, value]) => value) : Object.fromEntries(all);
};
const ownNumber = (device: string) => devices.find((d) => d.id === device)?.jid?.split(/[:@]/)[0] ?? '';
/** What a call brings for all places of `one`. The phone number is the own one, so a trial reaches nobody else. */
const example = (
  one: Pick<Incoming, 'device' | 'to' | 'only_when' | 'once_by'>,
  text: string,
  own = ownNumber(one.device) || '447700900123',
) => {
  const found: Nest = Object.create(null);
  const put = (name: string, value: string) => {
    const way = name.split('.');
    const last = way.pop()!;
    let at = found;
    for (const step of way) {
      if (typeof at[step] !== 'object') at[step] = Object.create(null) as Nest;
      at = at[step] as Nest;
    }
    at[last] ??= value;
  };
  for (const name of places(one.to)) put(name, own);
  for (const [name, value] of Object.entries(one.only_when)) put(name, value);
  for (const name of places(`${one.once_by ?? ''} ${text}`))
    put(name, /^(customer\.)?(first_?)?name$/i.test(name) ? 'Ana' : /(id|number|total)$/i.test(name) ? '1042' : 'example');
  return JSON.stringify(shaped(found), null, 2);
};

/** Makes one, or changes `of`. Its number and its address stay. */
const IncomingSheet = (p: { of?: Incoming; onClose: () => void; done: (kept: Incoming) => void }) => {
  const was = p.of;
  const plain = !was || was.content.type === 'text';
  const [typed, setTyped] = createSignal({
    device: was?.device ?? id(),
    name: was?.name ?? '',
    to: was?.to ?? '{{phone}}',
    text: textOf(was),
    only_when: Object.entries(was?.only_when ?? {})
      .map(([name, value]) => `${name} = ${value}`)
      .join('\n'),
    once_by: was?.once_by ?? '',
    signature_header: was?.signature_header ?? '',
    secret: '',
  });
  const [important, setImportant] = createSignal(!!was?.important);
  const [signed, setSigned] = createSignal(!!was?.has_secret);
  const type = (e: { currentTarget: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement }) =>
    setTyped({ ...typed(), [e.currentTarget.name]: e.currentTarget.value });
  const [supabase, setSupabase] = createSignal(false);
  /** Supabase, Clerk and others sign in one way, with a secret that says so itself. */
  const standard = () => /^(v1,)?whsec_/.test(typed().secret) || (!typed().secret && !!was?.has_secret && !was.signature_header);
  const begin = (with_: string) => {
    const own = with_ !== 'supabase';
    setSupabase(!own);
    setImportant(!own);
    setTyped({
      ...typed(),
      name: own ? '' : 'Supabase',
      to: own ? '{{phone}}' : '{{user.phone}}',
      text: own ? '' : '{{sms.otp}} is your code. Do not share it with anybody.',
    });
  };
  /** The fields that must have a value, from lines such as `status = paid`. */
  const only = () =>
    Object.fromEntries(
      typed()
        .only_when.split('\n')
        .filter((line) => line.includes('='))
        .map((line) => [line.slice(0, line.indexOf('=')).trim(), line.slice(line.indexOf('=') + 1).trim()])
        .filter(([name]) => name),
    );
  const body = () => example({ device: typed().device, to: typed().to, only_when: only(), once_by: typed().once_by }, typed().text);
  const save = async () => {
    const t = typed();
    if (!t.to.trim()) throw miss('to', 'Say who gets the message.');
    if (plain && !t.text.trim()) throw miss('text', 'Write the message.');
    if (t.only_when.split('\n').some((line) => line.trim() && !/^\s*[^=\s][^=]*=/.test(line)))
      throw miss('only_when', 'Write a field, an equals sign and its value on each line.');
    if (signed() && !standard() && !t.signature_header.trim()) throw miss('signature_header', 'Name the header that has the signature.');
    if (signed() && !t.secret && !was?.has_secret) throw miss('secret', 'Write the secret that the other program signs with.');
    const wish = {
      name: t.name.trim() || null,
      to: t.to.trim(),
      only_when: only(),
      once_by: t.once_by.trim() || null,
      // Both or neither. An empty secret takes the old one away, and one that is not sent stays.
      signature_header: signed() && !standard() ? t.signature_header.trim() : '',
      important: important(),
      ...(signed() ? (t.secret ? { secret: t.secret } : {}) : { secret: '' }),
      ...(plain ? { content: { type: 'text' as const, text: t.text } } : {}),
    };
    const kept = was
      ? await ask('PATCH /devices/{device}/incoming/{id}', { device: was.device, id: was.id, ...wish })
      : await ask('POST /devices/{device}/incoming', { device: t.device, content: { type: 'text', text: t.text }, ...wish });
    p.onClose();
    p.done(kept);
  };
  return (
    <Sheet
      title={was ? 'Change the incoming webhook' : 'New incoming webhook'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          {was ? 'Save' : 'Make the address'}
        </Act>
      }
    >
      <div class="form">
        <Show when={!was && devices.length > 1}>
          <Field label="Number" hint="The message goes out from this one.">
            <select class="in" name="device" onChange={type}>
              <For each={devices}>
                {(d) => (
                  <option value={d.id} selected={d.id === typed().device}>
                    {d.name ?? d.id}
                  </option>
                )}
              </For>
            </select>
          </Field>
        </Show>
        <Show when={!was}>
          <Field label="What calls it">
            <select class="in" name="with" onChange={(e) => begin(e.currentTarget.value)}>
              <option value="">Any program</option>
              <option value="supabase">Supabase, for its login codes</option>
            </select>
          </Field>
          <Show when={supabase()}>
            <Note>
              Save this first. Then open Authentication, Hooks in Supabase, add a Send SMS hook of the kind HTTPS and paste the address you
              get here. Supabase shows a secret there: put it under Signature.
            </Note>
          </Show>
        </Show>
        <Field label="Name" hint="Which program calls it, so you know it again in the list.">
          <input class="in" name="name" maxlength="60" placeholder="Web shop" value={typed().name} onInput={type} />
        </Field>
        <Field
          label="Who gets the message"
          hint={
            <>
              <code>{'{{phone}}'}</code> takes the number from the field “phone” of the call. It needs its country code. You can also write
              one number, or the address of a group.
            </>
          }
        >
          <input class="in" name="to" autocomplete="off" spellcheck={false} value={typed().to} onInput={type} />
        </Field>
        <Show
          when={plain}
          fallback={<Note>What it sends is not a plain text, so you change that through the API. It stays as it is here.</Note>}
        >
          <Field
            label="Message"
            hint="Two braces around the name of a field put its value there. A field inside another has a dot, as in customer.name."
          >
            <textarea
              class="in"
              name="text"
              rows="3"
              placeholder="Hello {{name}}, your order {{id}} is paid."
              value={typed().text}
              onInput={type}
            />
          </Field>
        </Show>
        <div class="takes">
          <p class="small">The other program then sends this, as JSON or as a form:</p>
          <Code text={body()} name="JSON" />
        </div>
        <div class="folds">
          <Fold
            title="When it sends"
            now={
              [Object.keys(only()).length && 'only when fields fit', typed().once_by.trim() && 'the same one only once']
                .filter(Boolean)
                .concat(important() ? ['also at night'] : [])
                .join(', ') || 'At each call'
            }
          >
            <Tick
              on={important()}
              set={setImportant}
              label="It cannot wait"
              hint="For login codes and alarms. It goes out at night too, when other messages wait for the morning."
            />
            <Field label="Only when" hint="One field and its value on each line. All of them must fit. Empty means always.">
              <textarea class="in" name="only_when" rows="2" placeholder="status = paid" value={typed().only_when} onInput={type} />
            </Field>
            <Field
              label="Only once for each"
              hint="Many programs call again when they are not sure. The same value here sends no second message."
            >
              <input class="in" name="once_by" autocomplete="off" placeholder="{{id}}" value={typed().once_by} onInput={type} />
            </Field>
          </Fold>
          <Fold title="Signature" now={signed() ? 'Checked at each call' : 'Not checked'}>
            <Tick
              on={signed()}
              set={setSigned}
              label="Refuse calls without the right signature"
              hint="Shopify, WooCommerce, GitHub and Supabase sign each call with a secret. Then the address alone is not enough."
            />
            <Show when={signed()}>
              <Field label="Secret" hint={was?.has_secret ? 'Empty keeps the one it has.' : 'The same one as in the other program.'}>
                <input class="in" name="secret" type="password" autocomplete="new-password" value={typed().secret} onInput={type} />
              </Field>
              <Show when={!standard()}>
                <Field label="Header with the signature">
                  <input
                    class="in"
                    name="signature_header"
                    list="signs"
                    autocomplete="off"
                    placeholder={HEADERS[0]}
                    value={typed().signature_header}
                    onInput={type}
                  />
                </Field>
                <datalist id="signs">
                  <For each={HEADERS}>{(name) => <option value={name} />}</For>
                </datalist>
              </Show>
            </Show>
          </Fold>
        </div>
        <Show when={was}>
          <p class="quiet small">The address stays the same. If you lost it, get a new one under “Calls and test” in the list.</p>
        </Show>
      </div>
    </Sheet>
  );
};

/** The one that was just made. Its address waits here, also on another screen, until somebody says that they have it. */
const [fresh, setFresh] = createSignal<Incoming>();
addEventListener('beforeunload', (e) => fresh() && e.preventDefault());

/** Runs it once with example fields. A real message goes out, so it says to whom before the button. */
const Trial = (p: { one: Incoming; done?: () => void }) => {
  const asks = () => places(p.one.to).length > 0;
  const [number, setNumber] = createSignal(ownNumber(p.one.device));
  const [went, setWent] = createSignal('');
  const run = async () => {
    setWent('');
    const to = number().replace(/[^\d]/g, '');
    if (asks() && !to) throw miss('number', 'Write the number that gets the test.');
    try {
      const fields = JSON.parse(example(p.one, JSON.stringify(p.one.content), to || undefined));
      const { message } = await ask('POST /devices/{device}/incoming/{id}/test', { device: p.one.device, id: p.one.id, fields });
      const who = phone(asks() ? to : p.one.to);
      setWent(
        message
          ? `The message to ${who} goes out now, or as soon as your number is connected.`
          : 'It sent nothing, because a field did not fit.',
      );
    } catch (e) {
      if (asks() && e instanceof Refusal && e.code === 'INVALID_JID')
        throw miss('number', 'Write the number with its country code, for example 447700... and not 07700...');
      throw e;
    } finally {
      p.done?.();
    }
  };
  return (
    <div class="takes" onInput={(e) => e.stopPropagation()} on:change={(e: Event) => e.stopPropagation()}>
      <Show
        when={asks()}
        fallback={<p class="small">{`A real WhatsApp message goes to ${phone(p.one.to)}, with made-up values in it.`}</p>}
      >
        <Field label="Number that gets the test" hint="A real WhatsApp message goes there, with made-up values in it.">
          <input
            class="in"
            name="number"
            type="tel"
            autocomplete="off"
            value={number()}
            onInput={(e) => setNumber(e.currentTarget.value)}
          />
        </Field>
      </Show>
      <div class="row">
        <Act run={run}>{asks() ? 'Send yourself a test' : 'Send a test'}</Act>
      </div>
      <p class="small" role="status">
        {went()}
      </p>
    </div>
  );
};

const HOW: Record<string, string> = { sent: 'Sent', skipped: 'Sent nothing', failed: 'Failed' };
const CallRow = (p: { call: IncomingCall; open: boolean }) => {
  const came = () => Object.entries(p.call.fields);
  return (
    <Fold title={HOW[p.call.state] ?? p.call.state} now={p.call.test ? `${moment(p.call.at)}, your test` : moment(p.call.at)} open={p.open}>
      <Show when={p.call.state === 'skipped'}>
        <p class="quiet small">A field did not fit, or it was the same call again.</p>
      </Show>
      <Show when={!p.call.missing.length && p.call.error}>{(why) => <p class="bad small">{WHY[why()] ?? why()}</p>}</Show>
      <div class={p.call.missing.length ? 'brought-by lacking' : 'brought-by'}>
        <Show when={p.call.missing.length}>
          <div>
            <p class="bad small">Your message asks for these, and they did not come:</p>
            <ul class="came small">
              <For each={p.call.missing}>
                {(name) => (
                  <li>
                    <code>{name}</code>
                  </li>
                )}
              </For>
            </ul>
          </div>
        </Show>
        <div>
          <Show when={came().length} fallback={<p class="quiet small">No field of this call was kept.</p>}>
            <p class="small">The call brought these:</p>
            <dl class="came small">
              <For each={came()}>
                {([name, value]) => (
                  <>
                    <dt>
                      <code>{name}</code>
                    </dt>
                    <dd dir="auto">{value}</dd>
                  </>
                )}
              </For>
            </dl>
            <Show when={p.call.more}>
              <p class="quiet small">{`And ${p.call.more} more, which are not kept.`}</p>
            </Show>
          </Show>
        </div>
      </div>
    </Fold>
  );
};

/** One of the list, opened: try it, see what its calls brought, get a new address. */
const Opened = (p: { one: Incoming; onClose: () => void; read: () => void }) => {
  const [calls, setCalls] = createSignal<IncomingCall[]>();
  const read = () =>
    ask('GET /devices/{device}/incoming/{id}', { device: p.one.device, id: p.one.id }).then((one) => setCalls(one.calls ?? []), wrong);
  onMount(read);
  const renew = async () => {
    if (
      !(await sure(
        'Get a new address?',
        'The old address stops at once. The other program is refused until you have put the new one into it.',
        'Get a new address',
      ))
    )
      return;
    const kept = await ask('POST /devices/{device}/incoming/{id}/address', { device: p.one.device, id: p.one.id });
    p.onClose();
    setFresh(kept);
    p.read();
  };
  return (
    <Sheet wide title={p.one.name ?? 'Without a name'} onClose={p.onClose}>
      <div class="form">
        <Show when={may('manage')}>
          <h3>Try it</h3>
          <Trial one={p.one} done={read} />
        </Show>
        <h3>The newest calls</h3>
        <Show when={calls()}>
          {(all) => (
            <Show when={all().length} fallback={<p class="quiet small">Nobody has called it yet.</p>}>
              <div class="folds">
                <For each={all()}>{(call, i) => <CallRow call={call} open={i() === 0} />}</For>
              </div>
              <p class="quiet small">The newest 10 are kept, and a long value is cut.</p>
            </Show>
          )}
        </Show>
        <Show when={may('manage')}>
          <h3>Address</h3>
          <p class="small">WavePost cannot show the address again. If you lost it, get a new one.</p>
          <div class="row">
            <Act run={renew}>New address</Act>
          </div>
        </Show>
      </div>
    </Sheet>
  );
};

const Made = (p: { one: Incoming }) => {
  // The gateway tells the way from its own root, which may have a path in front of it.
  const url = () => new URL(p.one.path ?? '', root).href;
  const call = () =>
    `curl '${url()}' \\\n  -H 'Content-Type: application/json' \\\n  -d '${example(p.one, JSON.stringify(p.one.content)).replaceAll("'", "'\\''")}'`;
  return (
    <Note kind="good" icon="hook">
      <b>Copy this address now and put it into the other program.</b> It is shown only this once. Whoever has it can send this message.
      <div class="secret">
        <code>{url()}</code>
        <button type="button" class="btn go" onClick={() => copy(url(), 'The address is copied')}>
          <Icon name="copy" size={18} />
          Copy
        </button>
        <button type="button" class="btn" onClick={() => setFresh()}>
          I have it
        </button>
      </div>
      <div class="takes">
        <Trial one={p.one} />
        <Show when={!p.one.has_secret}>
          <Fold title="Try it from a terminal" now="The same call, as the other program makes it">
            <Code text={call()} name="curl" />
          </Fold>
        </Show>
      </div>
    </Note>
  );
};

const Went = (p: { last: LastCall | null }) => (
  <Show when={p.last} fallback={<p class="quiet small">Nobody has called it yet.</p>}>
    {(last) => (
      <p class={last().state === 'failed' ? 'bad small' : 'quiet small'}>
        {last().state === 'sent'
          ? `The newest call came ${inText(last().at)} and its message was sent.`
          : last().state === 'skipped'
            ? `The newest call came ${inText(last().at)} and sent nothing: a field did not fit, or it was the same call again.`
            : `The newest call came ${inText(last().at)} and failed.`}{' '}
        <Show when={last().state === 'failed' && last().error}>{(why) => <>{WHY[why()] ?? why()}</>}</Show>
      </p>
    )}
  </Show>
);

export const IncomingWebhooks = () => {
  const [editing, setEditing] = createSignal<Incoming | true>();
  const [opened, setOpened] = createSignal<Incoming>();
  const list = reading<Incoming>(
    async () => (await Promise.all(devices.map((d) => ask('GET /devices/{device}/incoming', { device: d.id }, { quiet: true })))).flat(),
    () => devices.map((d) => d.id).join(),
    (e) => e.event.startsWith('message'),
  );
  const drop = (one: Incoming) => async () => {
    if (
      !(await sure(
        `Delete “${one.name ?? nameOf(one.device)}”?`,
        'Its address stops working at once, and the program that calls it is refused. This cannot be undone.',
        'Delete',
      ))
    )
      return;
    await ask('DELETE /devices/{device}/incoming/{id}', { device: one.device, id: one.id });
    if (fresh()?.id === one.id) setFresh();
    await list.read();
    tell('The address no longer works.');
  };
  const New = () => (
    <Show when={may('manage')}>
      <button type="button" class="btn go" onClick={() => setEditing(true)}>
        <Icon name="plus" size={18} />
        New incoming webhook
      </button>
    </Show>
  );
  return (
    <>
      <div class="page">
        <Head
          title="Incoming webhooks"
          about="Another program calls an address, and a WhatsApp message goes out. It needs no key and no code of yours."
        >
          <Show when={list.all.length}>
            <New />
          </Show>
        </Head>
        <Show when={fresh()}>{(one) => <Made one={one()} />}</Show>
        <Listing
          of={list}
          empty={
            <Empty icon="hook" title="Let a shop, a form or an alarm write on WhatsApp">
              <p>
                You get an address and put it into that program. When an order is paid, a form is filled in or an alarm goes off, it calls
                the address and your message goes out.
              </p>
              <New />
            </Empty>
          }
        >
          <ul class="rows">
            <For each={list.all}>
              {(one) => (
                <li class="cells rule comes">
                  <div>
                    <b>{one.name ?? 'Without a name'}</b>
                    <p class="small" dir="auto">
                      {textOf(one) || 'A message that is not a plain text'}
                    </p>
                    <p class="quiet small">
                      {`From ${nameOf(one.device)} to ${places(one.to).length ? one.to : phone(one.to)}`}
                      <Show when={one.has_secret}>, only signed calls</Show>
                    </p>
                    <Went last={one.last} />
                  </div>
                  <div class="row">
                    <button type="button" class="btn plain" onClick={() => setOpened(one)}>
                      {may('manage') ? 'Calls and test' : 'Calls'}
                    </button>
                    <Show when={may('manage')}>
                      <button type="button" class="btn plain" onClick={() => setEditing(one)}>
                        Change
                      </button>
                      <Act class="no plain" run={drop(one)}>
                        Delete
                      </Act>
                    </Show>
                  </div>
                </li>
              )}
            </For>
          </ul>
        </Listing>
      </div>
      <Show when={opened()} keyed>
        {(one) => <Opened one={one} onClose={() => setOpened()} read={() => void list.read()} />}
      </Show>
      <Show when={editing()} keyed>
        {(one) => (
          <IncomingSheet
            of={one === true ? undefined : one}
            onClose={() => setEditing()}
            done={(kept) => {
              if (kept.path) setFresh(kept);
              else tell('Saved. The address stays the same.');
              void list.read();
            }}
          />
        )}
      </Show>
    </>
  );
};

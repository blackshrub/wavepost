// Where the gateway tells your programs what happened, and how that went each time.
import { createEffect, createMemo, createResource, createSignal, For, type JSX, on, Show } from 'solid-js';
import { ask, miss } from '../api';
import { phrase } from '../phrase';
import { back, go, href, parts } from '../route';
import { devices, may, me } from '../state';
import type { Delivery, Webhook } from '../types';
import { Icon } from '../ui/icons';
import { Act, Code, Empty, Field, Fold, Head, Menu, Note, Sheet, sofar, sure, Tick, tell, wrong } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { count, inText, lasts, many, moment } from '../words';
import { ANSWER, about, type Try } from './deliveries';

const GROUPS: [string, string, string][] = [
  ['message', 'New messages', 'Somebody writes to you, or you write from the phone.'],
  ['message.*', 'What happens to a message', 'Sent, delivered, read, failed, changed, deleted, a reaction.'],
  ['device.*', 'The state of a number', 'Connected, disconnected, logged out, restricted.'],
  ['group.*', 'Groups', 'Somebody joins or leaves, the name changes.'],
  ['chat.*', 'Chats', 'Archived, pinned, muted, read or deleted, here or on the phone.'],
  ['call.*', 'Calls', 'It rings, somebody answers, it ends.'],
  ['blast.*', 'Blasts', 'Paused or done.'],
  ['contact.*', 'Contacts', 'A new number, photo or about text, and who asks for no more news.'],
];
const host = (url: string | undefined) => {
  try {
    return new URL(url ?? '').host;
  } catch {
    return url ?? '';
  }
};

const path = (url: string | undefined) => {
  try {
    const { pathname } = new URL(url ?? '');
    return pathname === '/' ? '' : pathname;
  } catch {
    return '';
  }
};

const numberOf = (value: string) => (value === '' ? undefined : Number(value));
/** What a list offers, with the value that is set even when it came through the API. */
const among = (offered: number[], set?: number | null) => [...new Set([...offered, ...(set == null ? [] : [set])])].sort((a, b) => a - b);

/** Why it pauses by itself, and what happens next. */
const Stopped = (p: { why: NonNullable<Webhook['paused_by_failures']>; children?: JSX.Element }) => (
  <Note kind="bad">
    <b>Paused by itself {inText(p.why.since)}, because your program did not take the events.</b> New events wait. The next try is{' '}
    {inText(p.why.next_at)}, and when it works, all of them follow.
    <p class="small">{p.why.error}</p>
    {p.children}
  </Note>
);

const HookSheet = (p: { of?: Webhook; onClose: () => void; done: (w: Webhook) => void }) => {
  const w = p.of;
  const [all, setAll] = createSignal(!w?.events?.length);
  const [events, setEvents] = createSignal(w?.events ?? ['message', 'message.*']);
  const [groups, setGroups] = createSignal(!w?.skip_groups);
  const [people, setPeople] = createSignal(!w?.skip_direct);
  const [channels, setChannels] = createSignal(!w?.skip_channels);
  const [statuses, setStatuses] = createSignal(!w?.skip_statuses);
  const [own, setOwn] = createSignal(!w?.skip_own);
  const [files, setFiles] = createSignal(w?.embed_files_mb ?? 0);
  const [collect, setCollect] = createSignal(w?.collect_seconds ?? 0);
  const [signed, setSigned] = createSignal(!!w?.has_secret);
  const [raw, setRaw] = createSignal(!!w?.embed_raw);
  // Nothing stands for the plan of the gateway: ten times within a day.
  const [retries, setRetries] = createSignal(w?.retries ?? undefined);
  const [wait, setWait] = createSignal(w?.retry_wait_seconds ?? undefined);
  const [same, setSame] = createSignal(!!w?.retry_same_wait);
  const [stop, setStop] = createSignal(w?.pause_after_failures ?? 0);
  const fails = () =>
    [
      retries() === 0 ? 'Not tried again' : retries() ? `Tried again ${many(retries() ?? 0, 'time')}` : 'Tried again for a day',
      stop() ? `pauses after ${many(stop(), 'failed event')}` : 'never pauses by itself',
    ].join(', ');
  const told = () => {
    const from = [
      [people(), 'chats with one person'],
      [groups(), 'chats in groups'],
      [channels(), 'posts in channels'],
      [statuses(), 'status updates'],
      [own(), 'what this number writes'],
    ]
      .filter(([on]) => !on)
      .map(([, word]) => word);
    return `${all() ? 'Everything' : many(events().length, 'kind of event', 'kinds of event')}${from.length ? `, without ${from.join(', ')}` : ''}`;
  };
  const arrives = () =>
    [
      collect() ? `One event after ${collect()} quiet seconds` : 'One event for each message',
      files() ? `files up to ${files()} MB inside` : 'files by address',
      signed() ? 'with a signature' : 'without a signature',
    ].join(', ');
  let form!: HTMLDivElement;
  const value = (name: string) => form.querySelector<HTMLInputElement>(`[name=${name}]`)?.value.trim() ?? '';
  const list = (name: string) =>
    value(name)
      .split(/[\s,]+/)
      .filter(Boolean);
  // The server tells the names only, with "hidden" as every value.
  const kept = Object.keys(w?.headers ?? {})
    .map((name) => `${name}: hidden`)
    .join('\n');
  /** One header on each line. Nothing is sent while nobody changed them. */
  const headers = () => {
    const text = form.querySelector<HTMLTextAreaElement>('[name=headers]')?.value.trim() ?? '';
    if (text === kept) return {};
    const pairs = text.split('\n').flatMap((line) => {
      if (!line.trim()) return [];
      const [, name, words] = /^\s*([\w-]+)\s*:\s*(.+?)\s*$/.exec(line) ?? [];
      if (!name || !words) throw miss('headers', 'Write each header as Name: value, one on a line.');
      if (words === 'hidden') throw miss('headers', `Write the value of ${name} again. It is not shown here.`);
      return [[name, words]];
    });
    return { headers: Object.fromEntries(pairs) };
  };
  const save = async () => {
    if (!/^https?:\/\/\S+$/.test(value('url'))) throw miss('url', 'Write the whole address, with https:// at the front.');
    const wish = {
      url: value('url'),
      events: all() ? [] : [...new Set([...events().filter((e) => GROUPS.some(([g]) => g === e)), ...(all() ? [] : list('others'))])],
      skip_groups: !groups(),
      skip_direct: !people(),
      skip_channels: !channels(),
      skip_statuses: !statuses(),
      skip_own: !own(),
      kinds: list('kinds'),
      ...headers(),
      embed_files_mb: Number(value('files')),
      collect_seconds: Number(value('collect')),
      embed_raw: raw(),
      retries: retries() ?? null,
      retry_wait_seconds: wait() ?? null,
      retry_same_wait: same(),
      pause_after_failures: stop(),
      ...(value('secret') ? { secret: value('secret') } : {}),
    };
    const saved = w
      ? await ask('PATCH /webhooks/{id}', { id: w.id, ...wish })
      : await ask('POST /webhooks', { ...wish, device: value('device') || undefined });
    // First the new address: a sheet that closes before it goes one step back in the history, and that would win.
    await p.done(saved);
    p.onClose();
  };
  return (
    <Sheet
      title={w ? 'Change the webhook' : 'New webhook'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Save
        </Act>
      }
    >
      <div class="form" ref={form}>
        <Show when={w?.paused_by_failures}>{(why) => <Stopped why={why()} />}</Show>
        <Field label="Address" hint="Where your program listens. It answers with 200 when it has the event.">
          <input class="in" name="url" type="url" value={w?.url ?? ''} placeholder="https://example.com/whatsapp" />
        </Field>
        <Show when={!w && devices.length > 1}>
          <Field label="Number">
            <select class="in" name="device">
              <option value="">All numbers, also those that come later</option>
              <For each={devices}>{(d) => <option value={d.id}>{d.name ?? d.id}</option>}</For>
            </select>
          </Field>
        </Show>
        <div class="folds">
          <Fold title="What it receives" now={told()}>
            <Tick
              on={all()}
              set={setAll}
              label="Every kind of event"
              hint="Except the messages your programs send, so that a bot never answers itself."
            />
            <Show when={!all()}>
              <div class="ticks">
                <For each={GROUPS}>
                  {([name, word, hint]) => (
                    <Tick
                      on={events().includes(name)}
                      set={(on) => setEvents(on ? [...events(), name] : events().filter((e) => e !== name))}
                      label={word}
                      hint={hint}
                    />
                  )}
                </For>
              </div>
              <Field
                label="Other events"
                hint={
                  <>
                    By name, such as <code>presence</code>.
                  </>
                }
              >
                <input class="in mono" name="others" value={(w?.events ?? []).filter((e) => !GROUPS.some(([g]) => g === e)).join(', ')} />
              </Field>
            </Show>
            <div class="ticks">
              <Tick on={people()} set={setPeople} label="From chats with one person" />
              <Tick on={groups()} set={setGroups} label="From groups" />
              <Tick on={channels()} set={setChannels} label="From channels" />
              <Tick on={statuses()} set={setStatuses} label="Statuses of contacts" />
              <Tick on={own()} set={setOwn} label="What this number writes itself" />
            </div>
            <Field label="Only these kinds of message" hint="Such as text, image or poll. Empty means every kind.">
              <input class="in mono" name="kinds" value={(w?.kinds ?? []).join(', ')} />
            </Field>
          </Fold>
          <Fold title="How it arrives" now={arrives()}>
            <Field label="Files" hint="A larger file comes with its address only.">
              <select class="in" name="files" onChange={(e) => setFiles(Number(e.currentTarget.value))}>
                <For each={[...new Set([0, 5, 20, 50, w?.embed_files_mb ?? 0])].sort((a, b) => a - b)}>
                  {(mb) => (
                    <option value={mb} selected={mb === (w?.embed_files_mb ?? 0)}>
                      {mb ? `Inside the event, up to ${mb} MB` : 'Only the address to fetch them'}
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Field label="Several messages in a row" hint="For people who write one thought in five messages.">
              <select class="in" name="collect" onChange={(e) => setCollect(Number(e.currentTarget.value))}>
                <For each={[...new Set([0, 5, 10, 30, w?.collect_seconds ?? 0])].sort((a, b) => a - b)}>
                  {(s) => (
                    <option value={s} selected={s === (w?.collect_seconds ?? 0)}>
                      {s ? `One event, after ${s} quiet seconds` : 'One event for each message'}
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Field label="Extra headers" hint="For a receiver that wants a login. One on each line.">
              <textarea class="in mono" name="headers" rows="2" placeholder="Authorization: Bearer abc">
                {kept}
              </textarea>
            </Field>
            <Field
              label="Secret"
              hint={
                w?.has_secret
                  ? 'It has one. Write a new one to change it.'
                  : 'Signs each request, so your program knows that it comes from here. You choose it.'
              }
            >
              <input
                class="in mono"
                name="secret"
                autocomplete="off"
                onInput={(e) => setSigned(!!w?.has_secret || !!e.currentTarget.value.trim())}
              />
            </Field>
            <Tick
              on={raw()}
              set={setRaw}
              label="Also as WhatsApp sent it"
              hint="Adds the untouched message to each event, for fields that WavePost does not name."
            />
          </Fold>
          <Fold title="When your program does not answer" now={fails()}>
            <Field label="Try again">
              <select class="in" name="retries" onChange={(e) => setRetries(numberOf(e.currentTarget.value))}>
                <option value="">Ten times within a day</option>
                <For each={among([0, 3, 5, 20, 100], w?.retries)}>
                  {(n) => (
                    <option value={n} selected={n === w?.retries}>
                      {n ? many(n, 'time') : 'Never'}
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Show when={retries() !== 0}>
              <Field label="First wait">
                <select class="in" name="wait" onChange={(e) => setWait(numberOf(e.currentTarget.value))}>
                  <option value="">5 seconds</option>
                  <For each={among([10, 60, 300, 900, 3600], w?.retry_wait_seconds)}>
                    {(s) => (
                      <option value={s} selected={s === wait()}>
                        {s < 60 ? many(s, 'second') : lasts(s)}
                      </option>
                    )}
                  </For>
                </select>
              </Field>
              <Tick
                on={same()}
                set={setSame}
                label="Always wait equally long"
                hint="Otherwise each wait is longer than the one before, up to 8 hours."
              />
            </Show>
            <Field
              label="Pause by itself"
              hint="Events wait for up to a week while it pauses. One is tried every few minutes, and when your program takes it, the others follow in order."
            >
              <select class="in" name="stop" onChange={(e) => setStop(Number(e.currentTarget.value))}>
                <option value="0">Never</option>
                <For each={among([5, 10, 20, 50], w?.pause_after_failures || undefined)}>
                  {(n) => (
                    <option value={n} selected={n === w?.pause_after_failures}>
                      {phrase('After {0} failed events in a row', n)}
                    </option>
                  )}
                </For>
              </select>
            </Field>
          </Fold>
        </div>
      </div>
    </Sheet>
  );
};

/** Three steps, because the sheet has to let WavePost in by itself: no login of Google is ever asked for here. */
export const ConnectSheet = (p: { onClose: () => void; done: (w: Webhook) => unknown }) => {
  const [made] = createResource(() => ask('POST /webhooks/google-sheets-script', {}).catch((e) => void wrong(e)));
  let url!: HTMLInputElement;
  let number: HTMLSelectElement | undefined;
  let kept: Webhook | undefined;
  const connect = async () => {
    const address = url.value.trim();
    if (!/^https:\/\/script\.google\.com\/.+\/exec$/.test(address))
      throw miss('url', 'Paste the web app address. It begins with https://script.google.com and ends with /exec.');
    const wish = { url: address, form: 'google_sheets' as const, secret: sofar(made)!.secret };
    // A second try after a refusal changes the one that is there, so none is left over.
    kept = kept
      ? await ask('PATCH /webhooks/{id}', { id: kept.id, ...wish })
      : await ask('POST /webhooks', { ...wish, device: number?.value || undefined });
    const said = await ask('POST /webhooks/{id}/test', { id: kept.id });
    if (said.error) throw miss('url', said.error);
    tell('Connected. A test row stands in the sheet.');
    await p.done(kept);
    p.onClose();
  };
  return (
    <Sheet
      title="Connect a Google Sheet"
      wide
      onClose={p.onClose}
      foot={
        <Act class="go" disabled={!sofar(made)} run={connect}>
          Connect and send a test row
        </Act>
      }
    >
      <div class="form">
        <p class="quiet">Every message becomes a row, and a blast can take its people from a tab.</p>
        <Show when={matchMedia('(pointer: coarse)').matches}>
          <Note>Do this on a computer. The script goes into a page of Google that hardly works on a phone.</Note>
        </Show>
        <ol class="byhand">
          <li>
            <h3>Copy this script</h3>
            <Show when={sofar(made)} fallback={<p class="quiet">One moment.</p>}>
              {(m) => (
                <div class="brief-code">
                  <Code name="wavepost.gs" text={m().script} />
                </div>
              )}
            </Show>
          </li>
          <li>
            <h3>Put it into your sheet</h3>
            <ul>
              <li>
                In the sheet open <b>Extensions</b>, <b>Apps Script</b>.
              </li>
              <li>Paste the script in place of what is there, and save.</li>
              <li>
                Choose <b>Deploy</b>, <b>New deployment</b>, <b>Web app</b>.
              </li>
              <li>
                Execute as <b>Me</b>, access for <b>Anyone</b>. Without the key in the script nobody can use it.
              </li>
            </ul>
          </li>
          <li>
            <h3>Paste the address that Google shows</h3>
            <Field label="Web app address">
              <input class="in" name="url" type="url" ref={url} placeholder="https://script.google.com/macros/s/…/exec" />
            </Field>
            <Show when={devices.length > 1}>
              <Field label="Number">
                <select class="in" name="device" ref={number}>
                  <option value="">All numbers, also those that come later</option>
                  <For each={devices}>{(d) => <option value={d.id}>{d.name ?? d.id}</option>}</For>
                </select>
              </Field>
            </Show>
          </li>
        </ol>
      </div>
    </Sheet>
  );
};

const Answer = (p: { state: string; status?: number | null }) => (
  <span class={`tag ${ANSWER[p.state]?.[1] ?? ''}`}>
    {ANSWER[p.state]?.[0] ?? p.state}
    {p.status ? `, ${p.status}` : ''}
  </span>
);
const VIEWS = [
  ['all', 'All'],
  ['failed', 'Failed'],
  ['waiting', 'Tries again'],
  ['delivered', 'Got it'],
] as const;
const PAGE = 100;
/** What came of sending it again, and what happens next. The gateway begins to count anew then, so no number of a try stands here. */
const After = (p: { of: Delivery; again: boolean }) => {
  const next = () => (p.of.state === 'waiting' && p.of.next_at) || undefined;
  return (
    <Show when={p.again} fallback={<Show when={next()}>{(at) => <>The next try goes out {inText(at())}.</>}</Show>}>
      <Show when={p.of.attempts} fallback="On its way again.">
        <Show
          when={p.of.state !== 'delivered'}
          fallback={
            <>
              It answered with {p.of.status} in {p.of.took_ms} ms.
            </>
          }
        >
          <span class="bad">{p.of.error ?? 'It did not work this time either.'}</span>{' '}
          <Show when={next()}>{(at) => <>The tries start from the beginning again, the next one goes out {inText(at())}.</>}</Show>
        </Show>
      </Show>
    </Show>
  );
};
const FEW = 5;
/** Each time an event went out, newest first. A page of events comes without them, so an open one asks for its own. */
const Tries = (p: { of: Delivery }) => {
  const [tries, setTries] = createSignal<Try[]>();
  const [lost, setLost] = createSignal(false);
  const [whole, setWhole] = createSignal(false);
  createEffect(
    on(
      // Each new try changes one of these.
      () => [p.of.id, p.of.attempts, p.of.state, p.of.next_at].join(),
      async () => {
        try {
          const wish = { id: p.of.webhook, delivery: p.of.id };
          const [one]: (Delivery & { tries?: Try[] | null })[] = await ask('GET /webhooks/{id}/deliveries', wish, { quiet: true });
          setTries(one?.tries ?? []);
          setLost(false);
        } catch {
          setLost(true);
        }
      },
    ),
  );
  const shown = () => (whole() ? tries() : tries()?.slice(0, FEW)) ?? [];
  return (
    <section class="tries">
      <p>
        <b>Tries</b>{' '}
        <Show when={(tries()?.length ?? 0) >= 20}>
          <small class="quiet">The newest 20 are kept.</small>
        </Show>
      </p>
      <Show
        when={tries()}
        fallback={
          <Show when={lost()} fallback={<For each={Array(Math.min(p.of.attempts, FEW))}>{() => <div class="attempt" />}</For>}>
            <p class="small bad">The tries could not be read. Close this event and open it again.</p>
          </Show>
        }
      >
        <Show
          when={shown().length}
          fallback={<p class="small quiet">{p.of.attempts ? 'This event is older than the list of tries.' : 'It has not gone out yet.'}</p>}
        >
          <ol>
            <For each={shown()}>
              {(t, i) => (
                <li class="attempt">
                  <time class="small num">{moment(t.at)}</time>
                  <Answer state={t.error ? 'failed' : 'delivered'} status={t.status} />
                  <span class="quiet small num">{t.took_ms} ms</span>
                  {/* The same reason again and again stands once, at the newest. */}
                  <Show when={t.error !== shown()[i() - 1]?.error && t.error}>
                    <span class="why small bad">{t.error}</span>
                  </Show>
                </li>
              )}
            </For>
          </ol>
          <Show when={(tries()?.length ?? 0) > FEW}>
            <button type="button" class="link small" aria-expanded={whole()} onClick={() => setWhole(!whole())}>
              {whole() ? 'Show fewer' : phrase('Show all {0}', tries()?.length)}
            </button>
          </Show>
        </Show>
      </Show>
    </section>
  );
};
/** The headers of a call. A value that the owner gave stays with the gateway, so only its name stands here. */
const Heads = (p: { of: Delivery; hook: Webhook }) => {
  const own = () => Object.keys(p.hook.headers ?? {});
  const heads = (): [string, JSX.Element][] => [
    ['X-Webhook-Request-Id', <span class="mono">{p.of.request_id}</span>],
    ['X-Webhook-Attempt', 'The number of the try, from 1.'],
    ['X-Webhook-Timestamp', 'When it went out, in Unix seconds.'],
    [
      'X-Webhook-Signature-256',
      p.hook.has_secret
        ? 'HMAC-SHA256 of the timestamp, a dot and the body, made with the secret of this webhook.'
        : 'HMAC-SHA256 of the timestamp, a dot and the body, made with the secret in the settings of the server.',
    ],
    ['X-Hub-Signature-256', 'The same for the body alone.'],
    ['Content-Type', <span class="mono">application/json</span>],
    ...own().map((name): [string, JSX.Element] => [name, 'Your own header. Its value stays hidden.']),
  ];
  return (
    // A queue server gets the event in its own way, without these.
    <Show when={/^https?:/.test(p.of.url)}>
      <Fold title="Headers" now="As this webhook sends them now, with a signature.">
        <dl class="facts heads">
          <For each={heads()}>
            {([name, what]) => (
              <div>
                <dt class="mono">{name}</dt>
                <dd>{what}</dd>
              </div>
            )}
          </For>
        </dl>
      </Fold>
    </Show>
  );
};
const One = (p: { hook: Webhook; changed: () => void; edit: () => void }) => {
  // webhooks/<id>/<which>/<one of them>
  const view = createMemo(() => VIEWS.find(([name]) => name === parts()[2])?.[0] ?? 'all');
  const open = createMemo(() => Number(parts()[3]) || undefined);
  const show = (which: string, one?: number) => go(href('webhooks', p.hook.id, which, one ? String(one) : undefined), true);
  const id = createMemo(() => p.hook.id);
  let found = false;
  // How many the gateway still tries. Under "Failed" nobody would know of them.
  const [trying, setTrying] = createSignal(0);
  // The one that was sent again by hand, whose answer stands beside the button.
  const [again, setAgain] = createSignal<number>();
  const list = reading<Delivery>(
    async () => {
      const wish = { id: id(), state: view() === 'all' ? undefined : view() };
      const [newest, waiting] = await Promise.all([
        ask('GET /webhooks/{id}/deliveries', { ...wish, limit: PAGE }, { quiet: true }),
        wish.state === 'failed' ? ask('GET /webhooks/{id}/deliveries', { ...wish, state: 'waiting', limit: PAGE }, { quiet: true }) : [],
      ]);
      setTrying(waiting.length);
      const one = open();
      if (!one || newest.some((d) => d.id === one)) return newest;
      // A link to one that is older than this page, or one that left this state while it is open.
      const other = await ask('GET /webhooks/{id}/deliveries', { id: id(), before: one + 1, limit: 1 }, { quiet: true });
      return [...newest, ...other.filter((d) => d.id === one)].sort((a, b) => b.id - a.id);
    },
    () => [id(), view()],
    () => true,
  );
  // One program that is off gives every event the same reason, so that stands once above them.
  const shared = createMemo(() => {
    const times = new Map<string, number>();
    for (const { error } of list.all) if (error) times.set(error, (times.get(error) ?? 0) + 1);
    const [most] = [...times].sort((a, b) => b[1] - a[1]);
    return most?.[1] > 1 ? { error: most[0], times: most[1] } : undefined;
  });
  const Trying = () => (
    <>
      {trying() < PAGE
        ? many(trying(), 'event is still being tried.', 'events are still being tried.')
        : phrase('At least {0} events are still being tried.', PAGE)}
    </>
  );
  const test = async () => {
    const said = await ask('POST /webhooks/{id}/test', { id: p.hook.id });
    if (said.ok) tell(`It answered with ${said.status} in ${said.took_ms} ms.`);
    else if (!said.delivery) tell(said.error ?? `It answered with ${said.status}.`, { bad: true });
    if (said.delivery) show('all', said.delivery);
    await list.read();
  };
  const since = async () => {
    const day = Math.floor(Date.now() / 1000) - 86_400;
    if (
      !(await sure(
        'Send the events of the last 24 hours again?',
        'Your program gets them a second time, with the same ids. Use it after a fault on your side.',
        'Send again',
        false,
      ))
    )
      return;
    const sent = await ask('POST /webhooks/{id}/resend', { id: p.hook.id, since: day });
    tell(sent.count ? `${many(sent.count, 'event')} on the way again.` : 'There were no events in the last 24 hours.');
  };
  const drop = async () => {
    if (!(await sure('Delete this webhook?', `${host(p.hook.url)} hears nothing more from this gateway.`, 'Delete'))) return;
    await ask('DELETE /webhooks/{id}', { id: p.hook.id });
    p.changed();
    go(href('webhooks'), true);
  };
  return (
    <div class="page">
      <div>
        <button type="button" class="up" onClick={() => back(href('webhooks'))}>
          <Icon name="left" size={18} />
          Webhooks
        </button>
      </div>
      <Head title={`${host(p.hook.url)}${path(p.hook.url)}`} about={<span class="mono cut">{p.hook.url}</span>}>
        <Act class="go" icon="send" run={test}>
          Send a test
        </Act>
        <Show when={!p.hook.from_environment}>
          <button type="button" class="btn" onClick={p.edit}>
            <Icon name="edit" size={18} />
            Change
          </button>
        </Show>
        <Menu label="More for this webhook" button={() => <Icon name="more" />}>
          <button type="button" onClick={since}>
            <Icon name="again" size={18} />
            Send events again
          </button>
          <Show when={!p.hook.from_environment}>
            <button
              type="button"
              onClick={async () => {
                await ask('PATCH /webhooks/{id}', { id: p.hook.id, paused: !p.hook.paused });
                p.changed();
              }}
            >
              <Icon name={p.hook.paused ? 'play' : 'pause'} size={18} />
              {p.hook.paused ? 'Go on' : 'Pause'}
            </button>
            <button type="button" class="no" onClick={drop}>
              <Icon name="trash" size={18} />
              Delete
            </button>
          </Show>
        </Menu>
      </Head>
      <Show when={p.hook.from_environment}>
        <Note>It comes from WAVEPOST_WEBHOOK in the settings of the server. Change it there.</Note>
      </Show>
      <Show when={p.hook.paused}>
        <Note kind="ask">Paused. New events are not sent to it until you let it go on.</Note>
      </Show>
      <Show when={!p.hook.paused && p.hook.paused_by_failures}>
        {(why) => (
          <Stopped why={why()}>
            <div class="row">
              <Act
                icon="play"
                run={async () => {
                  await ask('PATCH /webhooks/{id}', { id: p.hook.id, paused: false });
                  p.changed();
                  tell('It goes on. The events that waited are sent now.');
                }}
              >
                Go on now
              </Act>
            </div>
          </Stopped>
        )}
      </Show>
      <div class="views" role="group" aria-label="Which events">
        <For each={VIEWS}>
          {([name, word]) => (
            <button type="button" aria-pressed={view() === name} onClick={() => show(name)}>
              {word}
            </button>
          )}
        </For>
      </div>
      <Listing
        of={list}
        high={44}
        empty={
          <Show
            when={trying()}
            fallback={
              <Empty icon="hook" title={view() === 'all' ? 'Nothing was sent yet' : 'None of these'}>
                <p>{view() === 'all' ? 'Send a test, or wait for the next message.' : 'No event is in this state.'}</p>
              </Empty>
            }
          >
            <Empty icon="hook" title="No event was given up">
              <p>
                <Trying />
              </p>
              <button type="button" class="btn" onClick={() => show('waiting')}>
                Show them
              </button>
            </Empty>
          </Show>
        }
      >
        <Show when={trying()}>
          <Note>
            <Trying />{' '}
            <button type="button" class="link" onClick={() => show('waiting')}>
              Show them
            </button>
          </Note>
        </Show>
        <Show when={shared()}>
          {(why) => (
            <Note kind="bad">
              {count(why().times)} events did not arrive for this reason: {why().error}
            </Note>
          )}
        </Show>
        <ul class="rows">
          <For each={list.all}>
            {(d) => (
              <li
                ref={(row) => open() === d.id && !found && ((found = true), queueMicrotask(() => row.scrollIntoView({ block: 'nearest' })))}
              >
                <button
                  type="button"
                  class="cells sent"
                  aria-expanded={open() === d.id}
                  onClick={() => show(view(), open() === d.id ? undefined : d.id)}
                >
                  <code>{d.event}</code>
                  <span class="cut about" dir="auto">
                    {about(d)}
                  </span>
                  <Answer state={d.state} status={d.status} />
                  <span class="quiet small num">{d.took_ms ? `${d.took_ms} ms` : ''}</span>
                  <time class="quiet small num">{moment(d.created_at)}</time>
                  <Show when={d.error !== shared()?.error && d.error}>
                    <span class="why small bad">{d.error}</span>
                  </Show>
                </button>
                <Show when={open() === d.id}>
                  <div class="more">
                    <Tries of={d} />
                    <Heads of={d} hook={p.hook} />
                    <Code text={JSON.stringify(d.body, null, 2)} name="JSON" />
                    <div class="row">
                      <Act
                        icon="again"
                        run={async () => {
                          await ask('POST /deliveries/{id}/resend', { id: d.id });
                          // The gateway counts from 0 again, so the first try that ended is this one.
                          let now: Delivery | undefined;
                          for (let i = 0; i < 20 && !now?.attempts; i += 1) {
                            await list.read();
                            setAgain(d.id);
                            now = list.all.find((x) => x.id === d.id);
                            if (!now?.attempts) await new Promise((later) => setTimeout(later, 300));
                          }
                        }}
                      >
                        Send this again
                      </Act>
                      <p class="small after" role="status">
                        <After of={d} again={again() === d.id} />
                      </p>
                    </div>
                  </div>
                </Show>
              </li>
            )}
          </For>
        </ul>
      </Listing>
    </div>
  );
};

export const Webhooks = () => (
  <Show when={!may('admin')} fallback={<All />}>
    <div class="page">
      <Head
        title="Webhooks"
        about="The gateway calls your program when something happens: a message comes in, one was read, a phone went offline."
      />
      <Empty icon="hook" title="Only for whoever runs the gateway">
        <p>
          {me()?.demo
            ? 'The playground has none. In your own WavePost you make them here.'
            : 'Your key may not see them. Ask for one that may do everything.'}
        </p>
      </Empty>
    </div>
  </Show>
);
const All = () => {
  const [editing, setEditing] = createSignal<Webhook | true>();
  const [linking, setLinking] = createSignal(false);
  // Read again on the way back to the list, because the last answers have changed.
  const atList = createMemo(() => !parts()[1]);
  const list = reading<Webhook>(() => ask('GET /webhooks', {}, { quiet: true }), atList, atList);
  const chosen = createMemo(() => list.all.find((w) => w.id === parts()[1]));
  return (
    <>
      <Show
        when={chosen()}
        fallback={
          <div class="page">
            <Head
              title="Webhooks"
              about="The gateway calls your program when something happens. Each call is kept with its answer, so you can look and send it again."
            >
              <button type="button" class="btn" onClick={() => setLinking(true)}>
                <Icon name="table" size={18} />
                Google Sheet
              </button>
              <button type="button" class="btn go" onClick={() => setEditing(true)}>
                <Icon name="plus" size={18} />
                New webhook
              </button>
            </Head>
            <Listing
              of={list}
              empty={
                <Empty icon="hook" title="No program is told anything yet">
                  <p>Add the address of your program. You can send a test at once and see what it answers.</p>
                </Empty>
              }
            >
              <ul class="rows">
                <For each={list.all}>
                  {(w) => (
                    <li>
                      <a class="cells hook" href={href('webhooks', w.id)}>
                        <b class="cut">
                          <Show when={w.form !== 'google_sheets'} fallback="Google Sheet">
                            {host(w.url)}
                            <span class="path">{path(w.url)}</span>
                          </Show>
                        </b>
                        <Show when={w.from_environment}>
                          <span class="tag">From the server</span>
                        </Show>
                        <Show
                          when={!w.paused && !w.paused_by_failures}
                          fallback={<span class={`tag ${w.paused ? 'ask' : 'bad'}`}>{w.paused ? 'Paused' : 'Paused by itself'}</span>}
                        >
                          <Show when={w.last} fallback={<span class="tag">Nothing sent yet</span>}>
                            {(last) => <Answer state={last().state} status={last().status} />}
                          </Show>
                        </Show>
                        <span class="quiet small cut">
                          {w.device ? `Only ${devices.find((d) => d.id === w.device)?.name || w.device}` : 'All numbers'},{' '}
                          {w.events?.length
                            ? w.events.map((e) => GROUPS.find(([g]) => g === e)?.[1].toLowerCase() ?? e).join(', ')
                            : 'every event'}
                        </span>
                        <time class="quiet small num">{w.last ? moment(w.last.at) : ''}</time>
                        <Show when={w.paused_by_failures?.error ?? (w.last?.state !== 'delivered' && w.last?.error)}>
                          {(why) => (
                            <span class="why small bad">
                              {why()}
                              <Show when={!w.paused && w.paused_by_failures}>{(self) => <> Tried again {inText(self().next_at)}.</>}</Show>
                            </span>
                          )}
                        </Show>
                      </a>
                    </li>
                  )}
                </For>
              </ul>
            </Listing>
          </div>
        }
      >
        {(w) => <One hook={w()} changed={() => void list.read()} edit={() => setEditing(w())} />}
      </Show>
      <Show when={linking()}>
        <ConnectSheet onClose={() => setLinking(false)} done={(kept) => list.read().then(() => go(href('webhooks', kept.id)), wrong)} />
      </Show>
      <Show when={editing()} keyed>
        {(w) => (
          <HookSheet
            of={w === true ? undefined : w}
            onClose={() => setEditing()}
            done={(kept) => list.read().then(() => (tell('Saved.'), go(href('webhooks', kept.id))), wrong)}
          />
        )}
      </Show>
    </>
  );
};

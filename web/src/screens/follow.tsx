// A few messages one after the other, that end by themselves when the person answers.
import { createEffect, createMemo, createResource, createSignal, For, Index, onCleanup, Show } from 'solid-js';
import { ask, miss, upload } from '../api';
import { listen, onReturn, soon } from '../live';
import { added, broken, listed, pieces, rows, unread } from '../people';
import { go, href, parts } from '../route';
import { id, may } from '../state';
import type { Content, FollowUp, FollowUpPerson, FollowUpStarted } from '../types';
import { Line } from '../ui/content';
import { Icon } from '../ui/icons';
import { Act, Empty, Field, Head, Menu, Note, Sheet, sofar, sure, tell, wrong } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { count, inText, lasts, many, phone } from '../words';
import { PickPeople } from './pick';

const UNITS = [
  [60, 'minutes'],
  [3600, 'hours'],
  [86_400, 'days'],
] as const;
/** The largest unit that says it without a fraction. */
const unitOf = (seconds: number) => UNITS.findLast(([size]) => seconds >= size && seconds % size === 0)?.[0] ?? 60;
const STATUS: Record<string, [string, string]> = {
  waiting: ['In progress', 'ask'],
  answered: ['Answered', 'good'],
  completed: ['No answer', ''],
  stopped: ['Stopped', ''],
  opted_out: ['Wants no more', ''],
  failed: ['Failed', 'bad'],
};
const words = (c: Content | FollowUp['steps'][number]['content']) => ('text' in c && c.text) || ('caption' in c && c.caption) || '';
const whole = (f: FollowUp) => f.steps.reduce((sum, s) => sum + s.after_seconds, 0);
const wait = (seconds: number, first: boolean) =>
  seconds ? (first ? `${lasts(seconds)} after the start` : `${lasts(seconds)} later`) : 'Right away';

type Values = Record<string, string | undefined>;
/** A text whose places to fill in stand out, with what this person gets, or by the name of what comes there. */
const Filled = (p: { text: string; with?: Values }) => (
  <p class="text" dir="auto">
    <For each={pieces(p.text, p.with)}>
      {(part) => (part.place ? <span class="slot">{p.with ? part.text : part.place}</span> : <Line text={part.text} />)}
    </For>
  </p>
);
const fileOf = (c?: Content | FollowUp['steps'][number]['content']) =>
  c && c.type !== 'text' ? ('file' in c && c.file && 'name' in c.file && c.file.name) || c.type : undefined;

/** The messages as they will stand in the chat, with the time between them. A long row shows its beginning first. */
const Chat = (p: { of: FollowUp['steps']; with?: Values }) => {
  const [whole, setWhole] = createSignal(false);
  // On a phone the people below matter more than the whole row.
  const few = matchMedia('(max-width: 760px)').matches ? 1 : 2;
  const cut = () => !whole() && p.of.length > few + 1;
  return (
    <ol class="talk">
      <For each={cut() ? p.of.slice(0, few) : p.of}>
        {(s, n) => (
          <li>
            <span class="gap small">
              <Icon name="clock" size={14} />
              {wait(s.after_seconds, !n())}
            </span>
            <div class="bubble sample">
              <Show when={fileOf(s.content)}>
                {(file) => (
                  <span class="gap small">
                    <Icon name="image" size={16} />
                    {file()}
                  </span>
                )}
              </Show>
              <Show when={words(s.content)}>{(text) => <Filled text={text()} with={p.with} />}</Show>
            </div>
          </li>
        )}
      </For>
      <Show when={cut()}>
        <li>
          <button type="button" class="btn" onClick={() => setWhole(true)}>
            {`Show all ${p.of.length} messages`}
          </button>
        </li>
      </Show>
      <li class="end small">
        <Icon name="reply" size={16} />
        An answer ends it, at any point.
      </li>
    </ol>
  );
};

type Draft = { text: string; number: number; unit: number; kept?: Content; file?: File };
const drafted = (content: Content | undefined, seconds: number): Draft => {
  // 0 is "right away", which has no number.
  const unit = seconds ? unitOf(seconds) : 0;
  return { text: content ? words(content) : '', number: unit ? seconds / unit : 1, unit, kept: content };
};

const FollowUpSheet = (p: { of?: FollowUp; onClose: () => void; done: (kept: FollowUp) => void }) => {
  const [steps, setSteps] = createSignal<Draft[]>(
    p.of?.steps.map((s) => drafted(s.content, s.after_seconds)) ?? [drafted(undefined, 0), drafted(undefined, 2 * 86_400)],
  );
  let name!: HTMLInputElement;
  let list!: HTMLOListElement;
  const put = (at: number, change: Partial<Draft>) => setSteps(steps().map((s, n) => (n === at ? { ...s, ...change } : s)));
  const save = async () => {
    if (!name.value.trim()) throw miss('name', 'Give it a name.');
    const made: { after_seconds: number; content: Content }[] = [];
    steps().forEach((s, n) => {
      if (!s.text.trim() && !s.file && !fileOf(s.kept)) throw miss(`text${n}`, 'Write the message, or take it out.');
      if (broken(s.text))
        throw miss(`text${n}`, 'A bracket is missing around a name. Delete that part, and press the button with the name again.');
      if (n && Math.round(s.number * s.unit) < 60) throw miss(`wait${n}`, 'Leave a minute or more between two messages.');
    });
    for (const [n, s] of steps().entries()) {
      if (s.file) {
        const kept: Content = { type: 'image', file: await upload(s.file), caption: s.text || null };
        put(n, { kept, file: undefined });
      }
    }
    for (const s of steps()) {
      const kept = s.kept && s.kept.type !== 'text' ? s.kept : undefined;
      const content: Content = !kept ? { type: 'text', text: s.text } : 'caption' in kept ? { ...kept, caption: s.text || null } : kept;
      made.push({ after_seconds: Math.round(s.number * s.unit), content });
    }
    const wish = { device: id(), name: name.value.trim(), steps: made };
    const kept = p.of
      ? await ask('PATCH /devices/{device}/follow-ups/{id}', { id: p.of.id, ...wish })
      : await ask('POST /devices/{device}/follow-ups', wish);
    p.onClose();
    p.done(kept);
  };
  return (
    <Sheet
      title={p.of ? 'Change the follow-up' : 'New follow-up'}
      wide
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Save
        </Act>
      }
    >
      <div class="form">
        <Field label="Name" hint="Only you see it.">
          <input class="in" name="name" ref={name} maxlength="100" value={p.of?.name ?? ''} placeholder="After a quote" />
        </Field>
        <ol class="talk making" ref={list}>
          <Index each={steps()}>
            {(s, n) => {
              const [missed, setMissed] = createSignal('');
              const mark = (e: Event, text: string) => {
                setMissed(text);
                (e.target as Element).setAttribute('aria-invalid', String(!!text));
              };
              return (
                <li
                  ref={(row) => row.addEventListener('missed', (e) => mark(e, (e as CustomEvent<string>).detail))}
                  onInput={(e) => missed() && mark(e, '')}
                >
                  <div class="gap" role="group" aria-label={n ? `Wait before message ${n + 1}` : 'Wait before the first message'}>
                    <Icon name="clock" size={16} />
                    <Show when={s().unit}>
                      <input
                        class="in num"
                        name={`wait${n}`}
                        type="number"
                        min="1"
                        max="999"
                        aria-label="How long"
                        value={s().number}
                        onInput={(e) => put(n, { number: Number(e.currentTarget.value) })}
                      />
                    </Show>
                    <select class="in" aria-label="Unit" onChange={(e) => put(n, { unit: Number(e.currentTarget.value) })}>
                      <Show when={!n}>
                        <option value={0} selected={!s().unit}>
                          Right away
                        </option>
                      </Show>
                      <For each={UNITS}>
                        {([size, word]) => (
                          <option value={size} selected={s().unit === size}>
                            {word}
                          </option>
                        )}
                      </For>
                    </select>
                    <Show when={s().unit}>
                      <span class="quiet small">{n ? 'later' : 'after the start'}</span>
                    </Show>
                  </div>
                  <div class="typed">
                    <textarea
                      class="in"
                      name={`text${n}`}
                      rows="3"
                      dir="auto"
                      aria-label={`Message ${n + 1}`}
                      placeholder={n ? 'Did you have a chance to look at it?' : 'Hi, here is the quote you asked for.'}
                      value={s().text}
                      onInput={(e) => put(n, { text: e.currentTarget.value })}
                    />
                    <Show when={steps().length > 1}>
                      <button
                        type="button"
                        class="icon"
                        aria-label={`Take message ${n + 1} out`}
                        title="Take it out"
                        onClick={() => setSteps(steps().filter((_, at) => at !== n))}
                      >
                        <Icon name="trash" />
                      </button>
                    </Show>
                  </div>
                  <div class="row">
                    <button
                      type="button"
                      class="tag"
                      onClick={(e) => {
                        const field = e.currentTarget.closest('li')!.querySelector('textarea')!;
                        field.setRangeText('{{name|there}}', field.selectionStart, field.selectionEnd, 'end');
                        field.dispatchEvent(new Event('input', { bubbles: true }));
                        field.focus();
                      }}
                    >
                      <Icon name="plus" size={14} />
                      Their name
                    </button>
                    <label class="tag">
                      <Icon name="image" size={14} />
                      {s().file?.name ?? fileOf(s().kept) ?? 'A picture'}
                      <input
                        type="file"
                        accept="image/*"
                        class="hidden"
                        onChange={(e) => e.currentTarget.files?.[0] && put(n, { file: e.currentTarget.files[0], kept: undefined })}
                      />
                    </label>
                    <Show when={s().file || fileOf(s().kept)}>
                      <button type="button" class="tag" onClick={() => put(n, { file: undefined, kept: undefined })}>
                        <Icon name="x" size={14} />
                        Without the picture
                      </button>
                    </Show>
                  </div>
                  <Show when={pieces(s().text).some((one) => one.place)}>
                    <p class="quiet small" dir="auto">
                      <b>Ana gets:</b>{' '}
                      {pieces(s().text, { name: 'Ana' })
                        .map((one) => one.text)
                        .join('')}
                    </p>
                  </Show>
                  <Show when={missed()}>
                    <span class="wrong" role="alert">
                      {missed()}
                    </span>
                  </Show>
                </li>
              );
            }}
          </Index>
          <li class="end small">
            <Icon name="reply" size={16} />
            An answer ends it, at any point.
          </li>
        </ol>
        <div class="row">
          <button
            type="button"
            class="btn"
            disabled={steps().length >= 20}
            onClick={() => {
              setSteps([...steps(), drafted(undefined, 3 * 86_400)]);
              queueMicrotask(() => [...list.querySelectorAll('textarea')].at(-1)?.focus());
            }}
          >
            <Icon name="plus" size={18} />
            Add a message
          </button>
        </div>
      </div>
    </Sheet>
  );
};

/** What became of a start, in one sentence. */
const told = (s: FollowUpStarted) =>
  [
    `Started for ${many(s.started, 'person', 'people')}.`,
    s.already && `In the middle of it already: ${count(s.already)}.`,
    s.opted_out && `Want no such messages: ${count(s.opted_out)}.`,
    s.errors.length && `Could not be used: ${count(s.errors.length)}. ${s.errors[0].error}`,
  ]
    .filter(Boolean)
    .join(' ');

const StartSheet = (p: { of: FollowUp; onClose: () => void; done: () => void }) => {
  const [people, setPeople] = createSignal('');
  const [picking, setPicking] = createSignal(false);
  let list!: HTMLTextAreaElement;
  const numbers = createMemo(() => rows(people()));
  const first = createMemo(() => (numbers()[0]?.to.length > 7 ? numbers()[0].to : undefined));
  // The name it goes out with, as the gateway knows it.
  const [known] = createResource(first, (contact) =>
    ask('GET /devices/{device}/contacts/{contact}', { device: id(), contact }, { quiet: true }).then(
      (c) => c.name ?? undefined,
      () => undefined,
    ),
  );
  const values = () => (first() ? { name: sofar(known), ...numbers()[0].variables } : undefined);
  const start = async () => {
    const strange = unread(people());
    if (strange) throw miss('people', `“${strange}” is not a phone number. Correct it, or take the line out.`);
    if (!numbers().length) throw miss('people', 'Add the people first.');
    const wish = { device: id(), id: p.of.id, people: numbers() };
    const started = await ask('POST /devices/{device}/follow-ups/{id}/start', wish);
    p.done();
    // Nobody began, so the window stays and says why.
    if (!started.started) throw miss('people', told(started));
    p.onClose();
    tell(told(started), { bad: !!started.errors.length });
  };
  return (
    <>
      <Sheet
        title={`Start “${p.of.name}”`}
        onClose={p.onClose}
        foot={
          <Act class="go" icon="play" run={start}>
            {numbers().length && !unread(people()) ? `Start for ${many(numbers().length, 'person', 'people')}` : 'Start'}
          </Act>
        }
      >
        <div class="form">
          <Field label="People" hint="One number on each line. People you know get their name in the message.">
            <textarea
              class="in mono"
              name="people"
              ref={list}
              rows="6"
              value={people()}
              placeholder={'447700900001\n447700900002'}
              onInput={(e) => setPeople(e.currentTarget.value)}
            />
          </Field>
          <div class="row">
            <button type="button" class="btn" onClick={() => setPicking(true)}>
              <Icon name="people" size={18} />
              Pick from your chats
            </button>
          </div>
          <Show when={first()}>
            {(to) => (
              <h3>
                What <span class="num">{values()?.name || phone(to())}</span> gets
              </h3>
            )}
          </Show>
          <Chat of={p.of.steps} with={values()} />
          <Note kind="ask">Write only to people who expect it. Anyone who answers STOP is left out from then on.</Note>
        </div>
      </Sheet>
      <Show when={picking()}>
        <PickPeople
          there={listed(people())}
          onClose={() => setPicking(false)}
          done={(chosen) => {
            list.value = added(people(), chosen);
            list.dispatchEvent(new Event('input', { bubbles: true }));
          }}
        />
      </Show>
    </>
  );
};

const PAGE = 100;
const One = (p: { of: FollowUp; changed: () => void; change: () => void }) => {
  const [only, setOnly] = createSignal('');
  const [starting, setStarting] = createSignal(false);
  const [more, setMore] = createSignal<FollowUpPerson[]>([]);
  const read = (before?: number) =>
    ask(
      'GET /devices/{device}/follow-ups/{id}/people',
      { device: id(), id: p.of.id, status: only() || undefined, before, limit: PAGE },
      { quiet: true },
    );
  const [people, { refetch }] = createResource(
    () => [p.of.id, only(), JSON.stringify(p.of.counts)] as const,
    () => (setMore([]), read()),
  );
  // Between two steps the person is still waiting, so the totals alone do not change.
  const refresh = soon(async () => refetch());
  onCleanup(
    listen((e) => {
      if (e.device !== id() || e.event !== 'message.sent') return;
      const meta = e.data.metadata as { follow_up?: string } | undefined;
      if (meta?.follow_up === p.of.id) refresh();
    }),
  );
  onCleanup(onReturn(refresh));
  const all = () => [...(people.latest ?? []), ...more()];
  let rowsOf: HTMLUListElement | undefined;
  let stayAt: string | undefined;
  // The row is drawn anew when its state changes, and the keys go back to it.
  createEffect(() => {
    if (people.loading || !stayAt) return;
    const at = stayAt;
    stayAt = undefined;
    queueMicrotask(() => rowsOf?.querySelector<HTMLElement>(`[data-chat="${CSS.escape(at)}"]`)?.focus({ preventScroll: true }));
  });
  const end = async (to?: string[], name?: string) => {
    const title = to ? `Stop it for ${name}?` : `Stop it for all ${count(p.of.counts.waiting)}?`;
    const what = to
      ? 'The messages that are left stay unsent. You can start it again later, from the first one.'
      : 'Nobody gets the messages that are left. You can start it again later, from the first one.';
    if (!(await sure(title, what, 'Stop it'))) return;
    await ask('POST /devices/{device}/follow-ups/{id}/stop', { device: id(), id: p.of.id, to });
    stayAt = to?.[0];
    p.changed();
  };
  const again = async (r: FollowUpPerson) => {
    const title = `Start it again for ${r.name ?? phone(r.chat)}?`;
    if (!(await sure(title, 'They get all its messages once more, from the first one.', 'Start it', false, 'Not now'))) return;
    const started = await ask('POST /devices/{device}/follow-ups/{id}/start', { device: id(), id: p.of.id, people: [{ to: r.chat }] });
    stayAt = r.chat;
    p.changed();
    tell(told(started), { bad: !started.started });
  };
  const drop = async () => {
    const left = p.of.counts.waiting;
    const what = left
      ? `${many(left, 'person', 'people')} in the middle of it will get no more messages.`
      : 'Its list of people is deleted too.';
    if (!(await sure(`Delete “${p.of.name}”?`, what, 'Delete'))) return;
    await ask('DELETE /devices/{device}/follow-ups/{id}', { device: id(), id: p.of.id });
    go(href('n', id(), 'follow-ups'));
    p.changed();
  };
  const views = () =>
    [
      ['', 'Everyone', p.of.counts.total],
      // Something went wrong there, so it stands where nobody overlooks it.
      ['failed', 'Failed', p.of.counts.failed],
      ['waiting', 'In progress', p.of.counts.waiting],
      ['answered', 'Answered', p.of.counts.answered],
      ['completed', 'No answer', p.of.counts.completed],
      ['stopped', 'Stopped', p.of.counts.stopped],
    ].filter(([name, , n]) => !name || n || name === only()) as [string, string, number][];
  return (
    <div class="page">
      <div>
        <a class="up" href={href('n', id(), 'follow-ups')}>
          <Icon name="left" size={18} />
          Follow-ups
        </a>
      </div>
      <Head title={p.of.name}>
        <Show when={may('send')}>
          <button type="button" class="btn go" onClick={() => setStarting(true)}>
            <Icon name="play" size={18} />
            Start for people
          </button>
        </Show>
        <Show when={may('manage') || (may('send') && p.of.counts.waiting)}>
          <Menu label={`More for ${p.of.name}`} button={() => <Icon name="more" />}>
            <Show when={may('manage')}>
              <button type="button" onClick={p.change}>
                <Icon name="edit" />
                Change
              </button>
            </Show>
            <Show when={may('send') && p.of.counts.waiting}>
              <button type="button" onClick={() => end().catch(wrong)}>
                <Icon name="stop" />
                Stop for everyone
              </button>
            </Show>
            <Show when={may('manage')}>
              <button type="button" class="no" onClick={() => drop().catch(wrong)}>
                <Icon name="trash" />
                Delete
              </button>
            </Show>
          </Menu>
        </Show>
      </Head>
      <Chat of={p.of.steps} />
      <Show
        when={p.of.counts.total}
        fallback={<Note>Nobody is in it yet. Start it for people here, with a blast, or with an automatic reply.</Note>}
      >
        <div class="views" role="group" aria-label="Which people">
          <For each={views()}>
            {([name, word, n]) => (
              <button type="button" aria-pressed={only() === name} onClick={() => setOnly(name)}>
                {word} <span class="num quiet">{count(n)}</span>
              </button>
            )}
          </For>
        </div>
        <ul class="rows" ref={rowsOf}>
          <For each={all()} fallback={<li class="quiet">{people.loading ? '' : 'Nobody here.'}</li>}>
            {(r) => (
              <li class="cells follows">
                <a class="names" data-chat={r.chat} href={href('n', id(), 'inbox', r.chat)}>
                  <b class="cut" dir="auto">
                    {r.name ?? phone(r.chat)}
                  </b>
                  <small class="cut quiet num">
                    {r.status === 'waiting' && r.next_at
                      ? `Sent ${r.sent} of ${p.of.steps.length}, next ${inText(r.next_at)}`
                      : `Sent ${r.sent} of ${p.of.steps.length}`}
                  </small>
                </a>
                <Show when={r.status !== 'waiting'}>
                  <span class={`tag ${STATUS[r.status]?.[1] ?? ''}`}>{STATUS[r.status]?.[0] ?? r.status}</span>
                </Show>
                <Show when={r.status === 'waiting' && may('send')}>
                  <button
                    type="button"
                    class="icon"
                    aria-label={`Stop it for ${r.name ?? phone(r.chat)}`}
                    title="Stop it"
                    onClick={() => end([r.chat], r.name ?? phone(r.chat)).catch(wrong)}
                  >
                    <Icon name="x" />
                  </button>
                </Show>
                <Show when={r.status !== 'waiting' && r.status !== 'opted_out' && may('send')}>
                  <button
                    type="button"
                    class="icon"
                    aria-label={`Start it again for ${r.name ?? phone(r.chat)}`}
                    title="Start it again"
                    onClick={() => again(r).catch(wrong)}
                  >
                    <Icon name="again" />
                  </button>
                </Show>
                <Show when={r.error}>
                  <span class="why small bad">{r.error}</span>
                </Show>
              </li>
            )}
          </For>
        </ul>
        <Show when={all().length && all().length % PAGE === 0}>
          <Act run={async () => void setMore([...more(), ...(await read(all().at(-1)?.n))])}>Show more</Act>
        </Show>
      </Show>
      <Show when={starting()}>
        <StartSheet of={p.of} onClose={() => setStarting(false)} done={p.changed} />
      </Show>
    </div>
  );
};

export const FollowUps = () => {
  const [editing, setEditing] = createSignal<FollowUp | true>();
  const list = reading<FollowUp>(
    () => ask('GET /devices/{device}/follow-ups', { device: id() }, { quiet: true }),
    id,
    (e) => e.device === id() && (e.event.startsWith('follow_up') || e.event.startsWith('message.')),
  );
  const chosen = () => list.all.find((f) => f.id === parts()[3]);
  return (
    <>
      <Show
        when={chosen()}
        fallback={
          <div class="page">
            <Head title="Follow-ups" about="A few messages, one after the other. As soon as the person answers, the rest stays unsent.">
              <Show when={may('manage')}>
                <button type="button" class="btn go" onClick={() => setEditing(true)}>
                  <Icon name="plus" size={18} />
                  New follow-up
                </button>
              </Show>
            </Head>
            <Listing
              of={list}
              empty={
                <Empty icon="follow" title="No follow-ups yet">
                  <p>You sent a quote and hear nothing. Two days later a friendly question goes out by itself, unless they answered.</p>
                </Empty>
              }
            >
              <ul class="rows">
                <For each={list.all}>
                  {(f) => (
                    <li>
                      <a class="cells follow" href={href('n', id(), 'follow-ups', f.id)}>
                        <b class="cut">{f.name}</b>
                        <span class="quiet small">
                          {many(f.steps.length, 'message')}
                          {whole(f) ? ` in ${lasts(whole(f))}` : ''}
                        </span>
                        <span class="small num tally">
                          <Show when={f.counts.total} fallback={<span class="quiet">Nobody yet</span>}>
                            <span>
                              <b>{count(f.counts.waiting)}</b> in progress
                            </span>
                            <span class="good">
                              <b>{count(f.counts.answered)}</b> answered
                            </span>
                            <span class="quiet">
                              <b>{count(f.counts.completed)}</b> no answer
                            </span>
                          </Show>
                        </span>
                      </a>
                    </li>
                  )}
                </For>
              </ul>
            </Listing>
          </div>
        }
      >
        {(f) => <One of={f()} changed={() => void list.read()} change={() => setEditing(f())} />}
      </Show>
      <Show when={editing()} keyed>
        {(f) => (
          <FollowUpSheet
            of={f === true ? undefined : f}
            onClose={() => setEditing()}
            done={(kept) => {
              void list.read();
              tell('Saved.');
              if (f === true) go(href('n', id(), 'follow-ups', kept.id));
            }}
          />
        )}
      </Show>
    </>
  );
};

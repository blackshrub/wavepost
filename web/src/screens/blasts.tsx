// One message to many people who asked for it, with their own words in it.
import { createMemo, createResource, createSignal, For, lazy, Show, Suspense } from 'solid-js';
import { ask, miss, upload } from '../api';
import { added, broken, listed, plain } from '../people';
import { language, phrase } from '../phrase';
import { go, href, parts } from '../route';
import { id, limited, may } from '../state';
import type { Blast, Content, NewBlast, Preview, Recipient } from '../types';
import { Text } from '../ui/content';
import { Icon } from '../ui/icons';
import { Act, Empty, Field, Fold, Head, Note, Sheet, sofar, sure, Tick, tell } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { count, inText, lasts, many, moment, phone } from '../words';
import { local } from './extras';
import { PickPeople } from './pick';

const ConnectSheet = lazy(() => import('./webhooks').then((m) => ({ default: m.ConnectSheet })));
const STATUS: Record<string, [string, string]> = {
  waiting: ['Planned', 'ask'],
  running: ['Sending', 'good'],
  paused: ['Paused', 'ask'],
  cancelled: ['Stopped', ''],
  completed: ['Done', ''],
};
const PEOPLE: Record<string, string> = {
  pending: 'Not yet',
  sending: 'Sending',
  sent: 'Sent',
  delivered: 'Delivered',
  read: 'Read',
  failed: 'Failed',
  skipped: 'Left out',
  cancelled: 'Stopped',
};
export const Status = (p: { of: string }) => <span class={`tag ${STATUS[p.of]?.[1] ?? ''}`}>{STATUS[p.of]?.[0] ?? p.of}</span>;

/** How far a blast is, with the words of the message states. */
const Bar = (p: { of: Blast }) => {
  const c = () => p.of.counts;
  // A message that was read counts as delivered and as sent too. Here every person stands in one place.
  const parts = () =>
    [
      ['read', c().read, 'Read'],
      ['delivered', c().delivered - c().read, 'Delivered'],
      ['sent', c().sent - c().delivered, 'Sent'],
      ['sending', c().sending, 'Sending'],
      ['failed', c().failed, 'Failed'],
      ['skipped', c().skipped + c().cancelled, 'Left out'],
      ['pending', c().pending, 'Not yet'],
    ] as const;
  return (
    <div class="how">
      <svg class="bar" viewBox="0 0 1000 10" preserveAspectRatio="none" aria-hidden="true">
        <For each={parts()}>
          {([name, n], at) => (
            <rect
              class={name}
              height="10"
              x={
                (parts()
                  .slice(0, at())
                  .reduce((sum, [, x]) => sum + x, 0) /
                  Math.max(1, c().total)) *
                1000
              }
              width={(n / Math.max(1, c().total)) * 1000}
            />
          )}
        </For>
      </svg>
      <ul class="small num">
        <For each={parts().filter(([, n]) => n)}>
          {([name, n, word]) => (
            <li class={name}>
              <i />
              {word} <b>{count(n)}</b>
            </li>
          )}
        </For>
      </ul>
    </div>
  );
};

const NewSheet = (p: { onClose: () => void; done: (blast: Blast) => void }) => {
  const [text, setText] = createSignal('');
  const [people, setPeople] = createSignal('');
  const [picking, setPicking] = createSignal(false);
  const [from, setFrom] = createSignal<'list' | 'label' | 'sheet'>('list');
  const [chosen, setChosen] = createSignal<string[]>([]);
  const [hook, setHook] = createSignal('');
  const [tab, setTab] = createSignal('');
  const [linking, setLinking] = createSignal(false);
  const [then, setThen] = createSignal('');
  const quiet = { quiet: true };
  const [labels] = createResource(() => ask('GET /devices/{device}/labels', { device: id() }, quiet).catch(() => []));
  const [sheets, { refetch: lookAgain }] = createResource(() =>
    ask('GET /webhooks', { device: id() }, quiet).then(
      (all) => all.filter((w) => w.form === 'google_sheets' && (!w.device || w.device === id())),
      () => [],
    ),
  );
  const [follows] = createResource(() => ask('GET /devices/{device}/follow-ups', { device: id() }, quiet).catch(() => []));
  const sheet = () => hook() || sofar(sheets)?.[0]?.id || '';
  const [picture, setPicture] = createSignal<File>();
  const [check, setCheck] = createSignal(true);
  const [pace, setPace] = createSignal('');
  // While WhatsApp limits the number a blast would only stand still, so it is planned for the moment after that.
  const [later, setLater] = createSignal(!!limited());
  const first = () => local(Math.max(Date.now() + 3_600_000, limited() ? (limited()! + 60) * 1000 : 0));
  const [seen, setSeen] = createSignal<{ of: string; is: Preview }>();
  let name!: HTMLInputElement;
  let at: HTMLInputElement | undefined;
  let gap!: HTMLInputElement;
  let words!: HTMLTextAreaElement;
  let list!: HTMLTextAreaElement;
  let result: HTMLElement | undefined;
  let kept: { id: string; name: string } | undefined;
  // A plain list of numbers is the first column of a CSV without a head.
  const csv = () => (plain(people()) ? `phone\n${people().trim()}` : people().trim());
  const heads = () =>
    csv()
      .split('\n')[0]
      .split(/[,;\t]/)
      .map((c) => c.trim().replace(/^"|"$/g, ''))
      .filter((c) => /^\w[\w ]*$/.test(c) && !/^(phone|number|to|nomor)$/i.test(c));
  const columns = createMemo(() => (from() === 'list' ? heads() : ['name|there']));
  /** Who gets it, from the place that is chosen. */
  const who = () => {
    if (from() === 'label') {
      if (!chosen().length) throw miss('labels', 'Choose a label first.');
      return { labels: chosen() };
    }
    if (from() === 'sheet') {
      if (!sheet()) throw miss('tab', 'Connect a Google Sheet first.');
      if (!tab().trim()) throw miss('tab', 'Write the name of the tab.');
      return { sheet: { webhook: sheet(), tab: tab().trim() } };
    }
    if (!csv()) throw miss('people', 'Add the people first.');
    return { csv: csv() };
  };
  const wish = async (): Promise<Omit<NewBlast, 'device'>> => {
    const people = who();
    if (!text().trim() && !picture()) throw miss('text', 'Write the message first.');
    if (broken(text()))
      throw miss('text', 'A bracket is missing around a name. Delete that part, and press the button with the name again.');
    if (picture() && !kept) kept = await upload(picture()!);
    const content: Content = kept ? { type: 'image', file: kept, caption: text() } : { type: 'text', text: text() };
    return {
      name: name.value.trim() || `Blast of ${new Date().toLocaleDateString(language ?? 'en', { day: 'numeric', month: 'long' })}`,
      ...people,
      content,
      follow_up: then() || undefined,
      check_numbers: check(),
      interval_seconds: Number(gap.value) || undefined,
      starts_at: later() && at?.value ? Math.floor(new Date(at.value).getTime() / 1000) : undefined,
    };
  };
  const mark = () => `${from()}|${chosen()}|${sheet()}|${tab()}|${then()}|${csv()}|${text()}|${picture()?.name}|${check()}|${pace()}`;
  const look = async () => {
    const of = mark();
    setSeen({ of, is: await ask('POST /devices/{device}/blasts/preview', { device: id(), ...(await wish()) }) });
    queueMicrotask(() => result?.scrollIntoView({ behavior: 'smooth', block: 'start' }));
  };
  /** The gateway refuses a list with a line it cannot use, so that nobody finds out later who was left out. */
  const tidy = async (bad: number[]) => {
    const first = csv() === people().trim() ? 1 : 2;
    const kept = people()
      .trim()
      .split('\n')
      .filter((_, n) => !bad.includes(n + first));
    setPeople(kept.join('\n'));
    await look();
  };
  const start = async () => {
    const blast = await ask('POST /devices/{device}/blasts', { device: id(), ...(await wish()) }, { key: crypto.randomUUID?.() });
    p.onClose();
    p.done(blast);
  };
  const fresh = () => (seen()?.of === mark() ? seen()!.is : undefined);
  return (
    <>
      <Sheet
        title="New blast"
        wide
        onClose={p.onClose}
        foot={
          <Show
            when={fresh()}
            fallback={
              <Act class="go" run={look} disabled={from() === 'sheet' && !sheet()}>
                Check it first
              </Act>
            }
          >
            {(is) => (
              <>
                <Act run={look}>Check again</Act>
                <Act class="go" icon="send" disabled={!is().valid || !!is().invalid} run={start}>
                  {later() ? 'Plan' : 'Send'} to {many(is().valid, 'person', 'people')}
                </Act>
              </>
            )}
          </Show>
        }
      >
        <div class="form">
          <div class="views" role="group" aria-label="Where the people come from">
            <For
              each={
                [
                  ['list', 'A list'],
                  ['label', 'A label'],
                  ['sheet', 'Google Sheet'],
                ] as const
              }
            >
              {([name, word]) => (
                <button type="button" aria-pressed={from() === name} onClick={() => setFrom(name)}>
                  {word}
                </button>
              )}
            </For>
          </div>
          <Show when={from() === 'label'}>
            <Show
              when={sofar(labels)?.length}
              fallback={<Note>There is no label yet. Give one to a chat in the inbox, or in WhatsApp Business on the phone.</Note>}
            >
              <Field label="Everyone with this label">
                <div class="row">
                  <For each={sofar(labels)}>
                    {(l) => (
                      <button
                        type="button"
                        class="tag pick"
                        name="labels"
                        aria-pressed={chosen().includes(l.id)}
                        onClick={() => setChosen(chosen().includes(l.id) ? chosen().filter((x) => x !== l.id) : [...chosen(), l.id])}
                      >
                        <Show when={chosen().includes(l.id)}>
                          <Icon name="check" size={14} />
                        </Show>
                        {l.name} <span class="num">{count(l.chats.length)}</span>
                      </button>
                    )}
                  </For>
                </div>
              </Field>
            </Show>
          </Show>
          <Show when={from() === 'sheet'}>
            <Show
              when={sheets.loading || sofar(sheets)?.length}
              fallback={
                <Note>
                  No Google Sheet is connected yet. It takes three steps, and what you wrote here stays.{' '}
                  <button type="button" class="link" onClick={() => setLinking(true)}>
                    Connect one
                  </button>
                </Note>
              }
            >
              <Show when={(sofar(sheets)?.length ?? 0) > 1}>
                <Field label="Sheet">
                  <select class="in" name="hook" onChange={(e) => setHook(e.currentTarget.value)}>
                    <For each={sofar(sheets)}>
                      {(w, n) => (
                        <option value={w.id}>
                          Google Sheet {n() + 1}, connected {inText(w.created_at)}
                        </option>
                      )}
                    </For>
                  </select>
                </Field>
              </Show>
              <Field
                label="Tab"
                hint={
                  <>
                    Its first line names the columns, and one of them is <code>phone</code>. Every other column can stand in the message,
                    such as <code>{'{{name}}'}</code>.
                  </>
                }
              >
                <input class="in" name="tab" value={tab()} placeholder="Customers" onInput={(e) => setTab(e.currentTarget.value)} />
              </Field>
            </Show>
          </Show>
          <Show when={from() === 'list'}>
            <Field
              label="People"
              hint={
                <>
                  One number on each line, or a CSV with a head, such as <code>phone,name,day</code>. Every column can stand in the message.
                </>
              }
            >
              <textarea
                class="in mono"
                name="people"
                ref={list}
                rows="6"
                value={people()}
                placeholder={'phone,name\n447700900001,Ana\n447700900002,Ben'}
                onInput={(e) => setPeople(e.currentTarget.value)}
              />
            </Field>
            <div class="row">
              <button type="button" class="btn" onClick={() => setPicking(true)}>
                <Icon name="people" size={18} />
                Pick from your chats
              </button>
              <label class="btn">
                <Icon name="file" size={18} />
                Take a CSV file
                <input
                  type="file"
                  accept=".csv,text/csv,text/plain"
                  class="hidden"
                  onChange={async (e) => setPeople((await e.currentTarget.files?.[0]?.text()) ?? '')}
                />
              </label>
            </div>
          </Show>
          <Field label="Message">
            <textarea
              class="in"
              name="text"
              ref={words}
              rows="5"
              dir="auto"
              value={text()}
              onInput={(e) => setText(e.currentTarget.value)}
            />
          </Field>
          <div class="row">
            <For each={columns()}>
              {(c) => (
                <button
                  type="button"
                  class="tag"
                  onClick={() => (
                    words.setRangeText(`{{${c}}}`, words.selectionStart, words.selectionEnd, 'end'), setText(words.value), words.focus()
                  )}
                >
                  <Icon name="plus" size={14} />
                  {c === 'name|there' ? 'Their name' : c}
                </button>
              )}
            </For>
            <label class="btn">
              <Icon name="image" size={18} />
              {picture()?.name ?? 'Add a picture'}
              <input
                type="file"
                accept="image/*"
                class="hidden"
                onChange={(e) => ((kept = undefined), setPicture(e.currentTarget.files?.[0]))}
              />
            </label>
          </div>
          <Show when={sofar(follows)?.length}>
            <Field label="And then" hint="For each person who got the message, until they answer.">
              <select class="in" name="then" onChange={(e) => setThen(e.currentTarget.value)}>
                <option value="">Nothing more</option>
                <For each={sofar(follows)}>{(f) => <option value={f.id}>{phrase('Start the follow-up {0}', f.name)}</option>}</For>
              </select>
            </Field>
          </Show>
          <Show when={limited()}>
            {(until) => (
              <Note kind="ask">
                WhatsApp limits this number until {inText(until())}. A blast waits for everyone until then, also for people you have chats
                with.
              </Note>
            )}
          </Show>
          <Tick on={later()} set={(on) => setLater(on || !!limited())} label="Start later" />
          <Show when={later()}>
            <Field label="Start">
              <input class="in num" type="datetime-local" ref={at} value={first()} min={limited() ? first() : local(Date.now())} />
            </Field>
          </Show>
          <div class="folds">
            <Fold
              title="More options"
              now={`${check() ? 'Leaves out' : 'Also tries'} numbers that are not on WhatsApp, ${pace() ? `${pace()} seconds between two` : 'speed as set for this number'}`}
            >
              <Tick
                on={check()}
                set={setCheck}
                label="Leave out numbers that are not on WhatsApp"
                hint="Asked shortly before each message goes out."
              />
              <Field label="Seconds between two messages" hint="Slower is safer for the number.">
                <input
                  class="in num"
                  type="number"
                  min="1"
                  max="3600"
                  ref={gap}
                  placeholder="As set for this number"
                  onInput={(e) => setPace(e.currentTarget.value)}
                />
              </Field>
              <Field label="Name" hint="Only you see it.">
                <input class="in" ref={name} maxlength="100" placeholder="News in January" />
              </Field>
            </Fold>
          </div>
          <Show when={fresh()}>
            {(is) => (
              <section class="form" ref={result}>
                <h3>This is what happens</h3>
                <Note kind={is().invalid ? 'ask' : is().valid ? 'good' : 'bad'}>
                  {many(is().valid, 'person gets', 'people get')} it, in about {lasts(is().estimated_seconds)}
                  {later() && at?.value ? ` from ${inText(new Date(at.value).getTime() / 1000)}` : ''}.
                  {is().opted_out ? ` ${many(is().opted_out, 'person', 'people')} asked for no more news and are left out.` : ''}
                  {is().invalid
                    ? is().invalid === 1
                      ? ' 1 line cannot be used. Take it out or put it right first.'
                      : ` ${is().invalid} lines cannot be used. Take them out or put them right first.`
                    : ''}
                </Note>
                <For each={is().samples.slice(0, 2)}>
                  {(s) => (
                    <div>
                      <p class="quiet small">
                        What <span class="num">{phone(s.to)}</span> gets
                      </p>
                      <div class="bubble sample">
                        <Text text={('text' in s.content && s.content.text) || ('caption' in s.content && s.content.caption) || ''} />
                      </div>
                    </div>
                  )}
                </For>
                <Show when={is().errors.length}>
                  <ul class="small bad">
                    <For each={is().errors.slice(0, 5)}>
                      {(e) => (
                        <li>
                          {from() === 'label' ? '' : `Line ${e.row}: `}
                          {e.error}
                        </li>
                      )}
                    </For>
                  </ul>
                  <Show when={from() === 'list'}>
                    <div class="row">
                      <Act icon="trash" run={() => tidy(is().errors.map((e) => e.row))}>
                        Take {is().errors.length === 1 ? 'this line' : `these ${is().errors.length} lines`} out
                      </Act>
                    </div>
                  </Show>
                </Show>
              </section>
            )}
          </Show>
          <Note kind="ask">Write only to people who asked for your news. Anyone who answers STOP is left out from then on.</Note>
        </div>
      </Sheet>
      {/* Beside the other window, not in it: a key pressed here is not for that one. */}
      <Show when={linking()}>
        <Suspense>
          <ConnectSheet onClose={() => setLinking(false)} done={async () => void (await lookAgain())} />
        </Suspense>
      </Show>
      <Show when={picking()}>
        <PickPeople
          there={listed(people())}
          onClose={() => setPicking(false)}
          done={(chosen) => {
            list.value = added(people(), chosen);
            // As if it were typed, so the window knows that there is something to lose.
            list.dispatchEvent(new Event('input', { bubbles: true }));
            list.scrollTop = list.scrollHeight;
            tell(`${many(chosen.length, 'person', 'people')} added to the list.`);
          }}
        />
      </Show>
    </>
  );
};

const One = (p: { blast: Blast; changed: () => void }) => {
  const [only, setOnly] = createSignal('');
  const [people] = createResource(
    () => [p.blast.id, only(), p.blast.updated_at] as const,
    ([blast, status]) =>
      ask(
        'GET /devices/{device}/blasts/{id}/recipients',
        { device: id(), id: blast, status: status || undefined, limit: 200 },
        { quiet: true },
      ),
  );
  const act = (word: 'pause' | 'resume' | 'cancel') => async () => {
    if (
      word === 'cancel' &&
      !(await sure(
        'Stop this blast for good?',
        'Whoever has not got the message yet will not get it. A stopped blast cannot go on again.',
        'Stop it',
      ))
    )
      return;
    await ask(`POST /devices/{device}/blasts/{id}/${word}` as 'POST /devices/{device}/blasts/{id}/pause', { device: id(), id: p.blast.id });
    p.changed();
  };
  const busy = () => ['waiting', 'running', 'paused'].includes(p.blast.status);
  const held = () => (p.blast.status === 'paused' ? limited() : undefined);
  return (
    <div class="page">
      <div>
        <a class="up" href={href('n', id(), 'blasts')}>
          <Icon name="left" size={18} />
          Blasts
        </a>
      </div>
      <Head
        title={p.blast.name}
        about={
          <>
            <Status of={p.blast.status} />{' '}
            {p.blast.status === 'waiting' ? `Starts ${inText(p.blast.starts_at)}` : `Began ${inText(p.blast.starts_at)}`}
          </>
        }
      >
        <Show when={busy() && may('send')}>
          <Show
            when={p.blast.status === 'paused'}
            fallback={
              <Act icon="pause" run={act('pause')}>
                Pause
              </Act>
            }
          >
            <Act class="go" icon="play" run={act('resume')} disabled={!!held()}>
              {held() ? `Can go on ${inText(held()!)}` : 'Go on'}
            </Act>
          </Show>
          <Act icon="stop" class="no" run={act('cancel')}>
            Stop
          </Act>
        </Show>
      </Head>
      <Show
        when={held()}
        fallback={
          <Show when={p.blast.last_error}>
            <Note kind="ask">
              {/^WhatsApp limits/.test(p.blast.last_error ?? '')
                ? 'WhatsApp limited this number, so the blast stopped. The limit is over and it can go on.'
                : p.blast.last_error}
            </Note>
          </Show>
        }
      >
        {(until) => (
          <Note kind="ask">
            WhatsApp limits this number until {inText(until())}. The blast waits for everyone, also for people you have chats with, because
            sending to many now can make the limit longer.
          </Note>
        )}
      </Show>
      <Bar of={p.blast} />
      <div class="bubble sample">
        <Text
          text={('text' in p.blast.content && p.blast.content.text) || ('caption' in p.blast.content && p.blast.content.caption) || ''}
        />
      </div>
      <div class="views" role="group" aria-label="Which people">
        <For
          each={[
            ['', 'Everyone'],
            ['failed', 'Failed'],
            ['skipped', 'Left out'],
            ['read', 'Read'],
            ['pending', 'Not yet'],
          ]}
        >
          {([name, word]) => (
            <button type="button" aria-pressed={only() === name} onClick={() => setOnly(name)}>
              {word}
            </button>
          )}
        </For>
      </div>
      <ul class="rows">
        <For each={people.latest as Recipient[]} fallback={<li class="quiet">Nobody here.</li>}>
          {(r) => (
            <li class="cells who">
              <b class="num">{phone(r.to)}</b>
              <span class="cut quiet">
                {Object.entries(r.variables)
                  .filter(([name]) => name !== 'phone' && name !== 'to')
                  .map(([, value]) => value)
                  .join(', ')}
              </span>
              <span class={r.status === 'failed' ? 'bad' : 'quiet'}>{PEOPLE[r.status] ?? r.status}</span>
              <Show when={r.error}>
                <span class="why small bad">{r.error}</span>
              </Show>
            </li>
          )}
        </For>
      </ul>
    </div>
  );
};

export const Blasts = () => {
  const [making, setMaking] = createSignal(false);
  const list = reading<Blast>(
    () => ask('GET /devices/{device}/blasts', { device: id() }, { quiet: true }),
    id,
    (e) => e.device === id() && (e.event.startsWith('blast') || e.event.startsWith('message.')),
  );
  const chosen = () => list.all.find((b) => b.id === parts()[3]);
  return (
    <>
      <Show
        when={chosen()}
        fallback={
          <div class="page">
            <Head title="Blasts" about="One message to many people, each with their own name in it.">
              <Show when={may('send')}>
                <button type="button" class="btn go" onClick={() => setMaking(true)}>
                  <Icon name="plus" size={18} />
                  New blast
                </button>
              </Show>
            </Head>
            <Listing
              of={list}
              empty={
                <Empty icon="blast" title="No blasts yet">
                  <p>
                    Take a list of people from a spreadsheet, write one message, and see what each of them gets before anything goes out.
                  </p>
                </Empty>
              }
            >
              <ul class="rows">
                <For each={list.all}>
                  {(b) => (
                    <li>
                      <a class="cells blast" href={href('n', id(), 'blasts', b.id)}>
                        <b class="cut">{b.name}</b>
                        <Status of={b.status} />
                        <time class="quiet small num">{moment(b.starts_at)}</time>
                        <Bar of={b} />
                      </a>
                    </li>
                  )}
                </For>
              </ul>
            </Listing>
          </div>
        }
      >
        {(b) => <One blast={b()} changed={() => void list.read()} />}
      </Show>
      <Show when={making()}>
        <NewSheet
          onClose={() => setMaking(false)}
          done={(b) => (list.read(), tell('The blast is on its way.'), go(href('n', id(), 'blasts', b.id)))}
        />
      </Show>
    </>
  );
};

// Answers that go out by themselves, and texts that are kept to use again.
import { createResource, createSignal, For, Show } from 'solid-js';
import { ask, miss } from '../api';
import { phrase } from '../phrase';
import { id, may } from '../state';
import type { Content, Match, Rule, Template, Tried } from '../types';
import { Icon } from '../ui/icons';
import { Act, copy, Empty, Field, Fold, Head, Menu, Sheet, sofar, sure, Tick, tell, wrong } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { when as at, many } from '../words';
import { textOf } from './saved';
import { Days, here } from './schedules';

const HOW: [Match, string][] = [
  ['contains', 'has one of these words'],
  ['starts_with', 'begins with'],
  ['exact', 'is exactly'],
  ['pattern', 'fits this pattern (regular expression)'],
];
const WHERE = { direct: 'In chats with one person', groups: 'In groups', everywhere: 'In every chat' };
// What people send besides words, in the words of the phone.
const KINDS: [string, string[], string][] = [
  ['any', [], 'any kind'],
  ['voice', ['voice', 'audio'], 'a voice note or other sound'],
  ['image', ['image', 'album', 'video', 'video_note', 'gif'], 'a photo or a video'],
  ['document', ['document'], 'a document'],
  ['location', ['location', 'live_location'], 'a location'],
];

const RuleSheet = (p: { rule?: Rule; onClose: () => void; done: () => void }) => {
  const r = p.rule;
  const [how, setHow] = createSignal<Match | 'every'>(r && !r.words?.length ? 'every' : (r?.match ?? 'contains'));
  const every = () => how() === 'every';
  const [chats, setChats] = createSignal<keyof typeof WHERE>(r?.chats ?? 'direct');
  const [hours, setHours] = createSignal(!!r?.hours);
  const [days, setDays] = createSignal<number[]>(r?.hours?.days ?? [1, 2, 3, 4, 5]);
  const [first, setFirst] = createSignal(!!r?.first_only);
  const [then, setThen] = createSignal(r?.follow_up ?? '');
  const [follows] = createResource(() => ask('GET /devices/{device}/follow-ups', { device: id() }, { quiet: true }).catch(() => []));
  const now = () =>
    [WHERE[chats()], first() && 'the first time only', hours() ? 'at certain hours' : 'at any hour'].filter(Boolean).join(', ');
  let form!: HTMLDivElement;
  const value = (name: string) => form.querySelector<HTMLInputElement>(`[name=${name}]`)?.value.trim() ?? '';
  const save = async () => {
    const words = every()
      ? []
      : value('words')
          .split(/[,，、\n]\s*/)
          .map((w) => w.trim())
          .filter(Boolean);
    if (!every() && !words.length) throw miss('words', 'Write one word or more, or choose every message.');
    if (!value('text') && !then()) throw miss('text', 'Write the answer.');
    const wish = {
      name: value('name') || words[0] || 'Every message',
      words,
      match: every() ? (r?.match ?? 'contains') : (how() as Match),
      chats: chats(),
      kinds: every() ? (KINDS.find(([name]) => name === value('kind'))?.[1] ?? r?.kinds ?? []) : [],
      reply: r?.reply && !('text' in r.reply) ? r.reply : value('text') ? { type: 'text' as const, text: value('text') } : null,
      follow_up: then() || null,
      first_only: first(),
      cooldown_seconds: Number(value('cool')) * 60 || undefined,
      most_answers_per_hour: value('most') === '' ? null : Number(value('most')),
      hours: hours()
        ? { days: days(), from: value('from'), until: value('until'), timezone: here, outside: value('side') === 'outside' }
        : null,
    };
    if (r) await ask('PATCH /devices/{device}/rules/{id}', { device: id(), id: r.id, ...wish });
    else await ask('POST /devices/{device}/rules', { device: id(), ...wish });
    p.done();
    p.onClose();
    tell('Saved. It works from the next message on.');
  };
  return (
    <Sheet
      title={r ? 'Change the answer' : 'New automatic reply'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Save
        </Act>
      }
    >
      <div class="form" ref={form}>
        <Field label="When a message">
          <select class="in" name="match" onChange={(e) => setHow(e.currentTarget.value as Match | 'every')}>
            <For each={HOW}>
              {([name, word]) => (
                <option value={name} selected={how() === name}>
                  {word}
                </option>
              )}
            </For>
            <option value="every" selected={every()}>
              comes in, whatever it says
            </option>
          </select>
        </Field>
        <Show when={every()}>
          <Field label="And it is">
            <select class="in" name="kind">
              <For each={KINDS}>
                {([name, kinds, word]) => (
                  <option value={name} selected={kinds.join() === (r?.kinds ?? []).join()}>
                    {word}
                  </option>
                )}
              </For>
              <Show when={r?.kinds?.length && !KINDS.some(([, kinds]) => kinds.join() === r.kinds?.join())}>
                <option value="own" selected>
                  {r?.kinds?.join(', ')}
                </option>
              </Show>
            </select>
          </Field>
        </Show>
        <Show when={!every()}>
          <Field label="Words" hint="Divide them with commas. Large and small letters are the same.">
            <input class="in" name="words" value={r?.words?.join(', ') ?? ''} placeholder="price, how much" />
          </Field>
        </Show>
        <Field label="The answer">
          <textarea class="in" name="text" rows="5" dir="auto">
            {r ? textOf(r) : ''}
          </textarea>
        </Field>
        <Show when={sofar(follows)?.length}>
          <Field label="And then" hint="More messages follow until the person answers.">
            <select class="in" name="then" onChange={(e) => setThen(e.currentTarget.value)}>
              <option value="">Nothing more</option>
              <For each={sofar(follows)}>
                {(f) => (
                  <option value={f.id} selected={f.id === then()}>
                    {phrase('Start the follow-up {0}', f.name)}
                  </option>
                )}
              </For>
            </select>
          </Field>
        </Show>
        <div class="folds">
          <Fold title="More options" now={now()}>
            <Field label="Where">
              <select class="in" name="chats" onChange={(e) => setChats(e.currentTarget.value as keyof typeof WHERE)}>
                <For each={Object.entries(WHERE)}>
                  {([name, word]) => (
                    <option value={name} selected={chats() === name}>
                      {word}
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Tick on={first()} set={setFirst} label="Only to somebody who writes for the first time" />
            <Tick on={hours()} set={setHours} label="Only at certain hours" />
            <Show when={hours()}>
              <Field label="Which">
                <select class="in" name="side">
                  <option value="inside">Within these hours</option>
                  <option value="outside" selected={r?.hours?.outside}>
                    Outside these hours, such as when you are closed
                  </option>
                </select>
              </Field>
              <div class="two">
                <Field label="From">
                  <input class="in num" name="from" type="time" value={r?.hours?.from ?? '09:00'} />
                </Field>
                <Field label="Until" hint={here}>
                  <input class="in num" name="until" type="time" value={r?.hours?.until ?? '17:00'} />
                </Field>
              </div>
              <Days on={days()} set={setDays} />
            </Show>
            <Field label="Rest for each chat, in minutes" hint="How long it stays quiet after it answered somebody.">
              <input class="in num" name="cool" type="number" min="0" value={r?.cooldown_seconds ? r.cooldown_seconds / 60 : ''} />
            </Field>
            <Field
              label="Most answers to one chat in an hour"
              hint="So two automatic replies do not answer each other for ever. 0 means no limit."
            >
              <input class="in num" name="most" type="number" min="0" max="3600" value={r?.most_answers_per_hour ?? 20} />
            </Field>
            <Field label="Name" hint="Only you see it.">
              <input class="in" name="name" value={r?.name ?? ''} />
            </Field>
          </Fold>
        </div>
      </div>
    </Sheet>
  );
};

const TemplateSheet = (p: { of?: Template; onClose: () => void; done: () => void }) => {
  let name!: HTMLInputElement;
  let text!: HTMLTextAreaElement;
  const save = async () => {
    const it = name.value
      .trim()
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, '-');
    if (!it) throw miss('name', 'Give it a name.');
    const was = p.of?.content;
    // A file, a link or a poll stays what it is. Only its words change.
    const caption = !!was && 'caption' in was;
    if (!text.value.trim() && !caption) throw miss('text', 'Write the text.');
    const content: Content = caption
      ? { ...was, caption: text.value.trim() ? text.value : null }
      : was && 'text' in was
        ? { ...was, text: text.value }
        : { type: 'text', text: text.value };
    await ask('PUT /templates/{id}', { id: it, content });
    p.done();
    p.onClose();
    tell('Saved.');
  };
  return (
    <Sheet
      title={p.of ? 'Change the text' : 'New text'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Save
        </Act>
      }
    >
      <div class="form">
        <Field label="Name" hint="You find it by this name, and your programs send it by this name.">
          <input class="in" name="name" ref={name} value={p.of?.id ?? ''} readOnly={!!p.of} placeholder="order-ready" />
        </Field>
        <Field
          label="Text"
          hint={
            <>
              A place such as <code>{'{{price}}'}</code> is filled in when it is sent.
            </>
          }
        >
          <textarea class="in" name="text" ref={text} rows="7" dir="auto">
            {p.of ? textOf({ reply: p.of.content }) : ''}
          </textarea>
        </Field>
      </div>
    </Sheet>
  );
};

/** Writes as a customer would, and sees which reply goes out. */
const TryIt = () => {
  const [tried, setTried] = createSignal<Tried[]>();
  let text!: HTMLInputElement;
  const look = async () => {
    if (!text.value.trim()) throw new Error('Write what a customer would write.');
    setTried(await ask('POST /devices/{device}/rules/test', { device: id(), text: text.value }));
  };
  const answer = () => tried()?.find((t) => t.fits);
  return (
    <section class="form try-reply">
      <h2>Try it</h2>
      <form
        class="row"
        onSubmit={(e) => {
          e.preventDefault();
          look().catch(wrong);
        }}
      >
        <input
          class="in"
          ref={text}
          dir="auto"
          aria-label="What a customer would write"
          placeholder="Write as a customer: are you open today?"
          onInput={() => setTried()}
        />
        <button type="submit" class="btn">
          See the answer
        </button>
      </form>
      <div role="status">
        <Show when={tried()}>
          <Show
            when={answer()}
            fallback={
              <>
                <p>No reply fits, so nothing goes out.</p>
                <ul class="quiet small">
                  <For each={tried()}>
                    {(t) => (
                      <li>
                        <b>{t.name}</b>: {t.why}
                      </li>
                    )}
                  </For>
                </ul>
              </>
            }
          >
            {(t) => (
              <>
                <p class="quiet small">
                  <b>{t().name}</b> answers. Nothing was sent.
                </p>
                <p class="answer" dir="auto">
                  {textOf({ reply: t().reply }) || 'It has no text: it reacts, labels or passes the message on.'}
                </p>
              </>
            )}
          </Show>
        </Show>
      </div>
    </section>
  );
};

export const Replies = () => {
  const [editing, setEditing] = createSignal<Rule | true>();
  const [writing, setWriting] = createSignal<Template | true>();
  const rules = reading<Rule>(
    () => ask('GET /devices/{device}/rules', { device: id() }, { quiet: true }),
    id,
    (e) => e.device === id() && e.event === 'message',
  );
  const templates = reading<Template>(
    () => ask('GET /templates', {}, { quiet: true }),
    () => 1,
  );
  const drop = async (r: Rule) => {
    if (!(await sure(`Delete “${r.name}”?`, 'It stops answering at once. To rest it for a while, turn it off.', 'Delete'))) return;
    await ask('DELETE /devices/{device}/rules/{id}', { device: id(), id: r.id });
    await rules.read();
  };
  return (
    <>
      <div class="page">
        <Head
          title="Automatic replies"
          about="An answer goes out by itself when a message fits. They are tried from top to bottom, and only the first one that fits answers."
        >
          <Show when={may('manage')}>
            <button type="button" class="btn go" onClick={() => setEditing(true)}>
              <Icon name="plus" size={18} />
              New reply
            </button>
          </Show>
        </Head>
        <Listing
          of={rules}
          empty={
            <Empty icon="reply" title="Nothing answers by itself">
              <p>Begin with the question you get most, such as your opening hours or a price.</p>
            </Empty>
          }
        >
          <ul class="rows">
            <For each={rules.all}>
              {(r) => (
                <li class="cells rule">
                  <div>
                    <b>{r.name}</b>
                    <p class="quiet small rule-of">
                      {r.words?.length
                        ? `${HOW.find(([m]) => m === (r.match ?? 'contains'))?.[1]}: ${r.words.join(', ')}`
                        : 'every message'}
                      {r.first_only ? ', first time only' : ''}
                      {r.hours
                        ? r.hours.outside
                          ? `, but not from ${r.hours.from} to ${r.hours.until}`
                          : `, from ${r.hours.from} to ${r.hours.until}`
                        : ''}
                    </p>
                    <p class="brief" dir="auto">
                      {textOf(r) || (r.react ? `Reacts with ${r.react}` : r.follow_up ? 'Starts a follow-up' : 'Passes it on')}
                    </p>
                    <p class="quiet small num">
                      {r.hits ? `Answered ${many(r.hits, 'time')}, last ${at(r.last_at ?? 0)}` : 'Has not answered yet'}
                    </p>
                  </div>
                  <Show when={may('manage')}>
                    <span class="row">
                      <input
                        class="lever"
                        type="checkbox"
                        role="switch"
                        aria-checked={!r.paused}
                        checked={!r.paused}
                        aria-label={`${r.name} is on`}
                        onChange={(e) =>
                          ask('PATCH /devices/{device}/rules/{id}', { device: id(), id: r.id, paused: !e.currentTarget.checked }).then(
                            rules.read,
                            wrong,
                          )
                        }
                      />
                      <Menu label={`More for ${r.name}`} button={() => <Icon name="more" />}>
                        <button type="button" onClick={() => setEditing(r)}>
                          <Icon name="edit" />
                          Change
                        </button>
                        <button type="button" class="no" onClick={() => drop(r).catch(wrong)}>
                          <Icon name="trash" />
                          Delete
                        </button>
                      </Menu>
                    </span>
                  </Show>
                </li>
              )}
            </For>
          </ul>
        </Listing>
        <Show when={rules.all.length}>
          <TryIt />
        </Show>
        <section class="form">
          <header class="head">
            <div>
              <h2>Saved texts</h2>
              <p class="quiet">What you write often. Type / in the message box to use one. Your programs send them by name.</p>
            </div>
            <Show when={may('manage')}>
              <button type="button" class="btn" onClick={() => setWriting(true)}>
                <Icon name="plus" size={18} />
                New text
              </button>
            </Show>
          </header>
          <Listing of={templates} empty={<p class="quiet">No saved texts yet.</p>}>
            <ul class="rows">
              <For each={templates.all}>
                {(t) => (
                  <li class="cells rule">
                    <div>
                      <button type="button" class="mono" onClick={() => copy(t.id)} title="Copy">
                        {t.id}
                      </button>
                      <p class="cut" dir="auto">
                        {textOf({ reply: t.content }) || t.content.type}
                      </p>
                      <p class="quiet small">{t.variables.length ? `Fill in: ${t.variables.join(', ')}` : 'Nothing to fill in'}</p>
                    </div>
                    <Show when={may('manage')}>
                      <Menu label={`More for ${t.id}`} button={() => <Icon name="more" />}>
                        <button type="button" onClick={() => setWriting(t)}>
                          <Icon name="edit" />
                          Change
                        </button>
                        <button
                          type="button"
                          class="no"
                          onClick={async () =>
                            (await sure(`Delete “${t.id}”?`, 'Programs that send it by this name get an error from then on.', 'Delete')) &&
                            ask('DELETE /templates/{id}', { id: t.id }).then(templates.read, wrong)
                          }
                        >
                          <Icon name="trash" />
                          Delete
                        </button>
                      </Menu>
                    </Show>
                  </li>
                )}
              </For>
            </ul>
          </Listing>
        </section>
      </div>
      <Show when={editing()} keyed>
        {(r) => <RuleSheet rule={r === true ? undefined : r} onClose={() => setEditing()} done={() => void rules.read()} />}
      </Show>
      <Show when={writing()} keyed>
        {(t) => <TemplateSheet of={t === true ? undefined : t} onClose={() => setWriting()} done={() => void templates.read()} />}
      </Show>
    </>
  );
};

// Programs that hold the conversation: connect one, try it here, and switch it on.
import {
  batch,
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  on,
  onCleanup,
  onMount,
  type ParentProps,
  Show,
  untrack,
} from 'solid-js';
import { createStore, reconcile, unwrap } from 'solid-js/store';
import { ask, type In, miss } from '../api';
import { listen } from '../live';
import { back, go, href, parts } from '../route';
import { id, may, me as who } from '../state';
import type { Bot, Match, Talk } from '../types';
import { Icon } from '../ui/icons';
import { Act, Empty, Face, Field, Fold, Head, Menu, sure, Tick, tell, Waiting, wrong } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { when as at, inText, isGroup, many, phone, titleOf } from '../words';
import { Days, here } from './schedules';
import { type About, type Asks, Badge, OFTEN, PRACTICE, SERVICES, service, serviceOf } from './services';
import { TryIt, tried } from './tryit';

type Draft = Omit<In<'POST /devices/{device}/bots'>, 'device'>;
type Fields = Record<string, unknown>;

/** What somebody changed and did not save stays while they look at something else. */
const kept = new Map<string, Draft>();
const begun = new Map<string, Fields>();
const NOT_OURS = ['id', 'answers', 'last_at', 'last_error', 'last_error_at', 'created_at', 'has_key', 'listen_has_key'];
const draftOf = (b: Bot) => Object.fromEntries(Object.entries(b).filter(([name]) => !NOT_OURS.includes(name))) as Draft;

const some = ([one, two, ...more]: string[]) => (more.length ? `${one}, ${two} or ${more.length} more` : two ? `${one} or ${two}` : one);
const PLACES = { direct: 'in chats with one person', groups: 'in groups', everywhere: 'in every chat' } as const;
const whoText = (b: Draft) => {
  const what = b.words?.length ? `Messages with ${some(b.words)}` : 'Every message';
  const { from, until, outside } = b.hours ?? {};
  const when = b.hours ? (outside ? `, but not from ${from} to ${until}` : `, from ${from} to ${until}`) : '';
  return `${what} ${PLACES[b.chats ?? 'direct']}${when}`;
};
/** The older bot that gets every message this one waits for, so this one never answers. */
const before = (b: Bot, all: Bot[]) =>
  !b.paused && !b.words?.length
    ? all
        .slice(0, all.indexOf(b))
        .find(
          (o) =>
            !o.paused &&
            !o.words?.length &&
            !o.hours &&
            !o.only?.length &&
            !o.except?.length &&
            [b.chats ?? 'direct', 'everywhere'].includes(o.chats ?? 'direct'),
        )
    : undefined;
const styleText = (b: Draft) => {
  const choices = { numbers: 'a numbered list', buttons: 'a row of buttons', list: 'a list', poll: 'a poll' }[b.choices ?? 'numbers'];
  const rest = [b.typing !== false && 'shows typing', b.split && 'one message for each paragraph', `choices as ${choices}`];
  return rest
    .filter(Boolean)
    .join(', ')
    .replace(/^./, (c) => c.toUpperCase());
};
const QUIET: [number, string][] = [
  [0, 'Goes on at once'],
  [30, 'Stays quiet for 30 minutes'],
  [60, 'Stays quiet for an hour'],
  [240, 'Stays quiet for 4 hours'],
  [1440, 'Stays quiet for a day'],
  [-1, 'Stays quiet until you give the chat back'],
];
const ENDS: [number, string][] = [
  [30, 'After 30 quiet minutes'],
  [60, 'After a quiet hour'],
  [1440, 'After a quiet day'],
  [10080, 'After a quiet week'],
  [0, 'Never by itself'],
];
const COLLECT: [number, string][] = [
  [0, 'No'],
  [3, 'Until nothing came for 3 seconds'],
  [5, 'Until nothing came for 5 seconds'],
  [10, 'Until nothing came for 10 seconds'],
  [20, 'Until nothing came for 20 seconds'],
];
const CHOICES: [string, string][] = [
  ['numbers', 'A numbered list, which works on every phone'],
  ['buttons', 'Buttons'],
  ['list', 'A list that opens'],
  ['poll', 'A poll'],
];
/** A value that was set through the API stays in the list. */
const withOwn = (list: [number, string][], now: number, unit: string) =>
  list.some(([n]) => n === now) ? list : [...list, [now, many(now, unit)] as [number, string]];

export const Bots = () => (
  <Show when={`${id()} ${parts()[3] ?? ''}`} keyed>
    <Show when={parts()[3]} fallback={<All />}>
      {(which) => (
        <Show when={which() === 'new'} fallback={<One id={which()} />}>
          <Show when={service(parts()[4] ?? '')} fallback={<Choose />} keyed>
            {(s) => <Connect about={s} />}
          </Show>
        </Show>
      )}
    </Show>
  </Show>
);

const Back = (p: { to: string; word: string }) => (
  <a class="up" href={p.to}>
    <Icon name="left" size={18} />
    {p.word}
  </a>
);

const All = () => {
  const mine = (e: { device: string; event: string }) => e.device === id() && e.event.startsWith('bot.');
  const bots = reading<Bot>(
    () => ask('GET /devices/{device}/bots', { device: id() }, { quiet: true }),
    id,
    (e) => mine(e) || (e.device === id() && e.event === 'message'),
  );
  const chats = reading<Talk>(
    async () => {
      const all = await ask('GET /devices/{device}/bot-conversations', { device: id(), paused: true }, { quiet: true });
      return all.filter((t) => t.paused_by !== 'ended');
    },
    id,
    mine,
    'chat',
  );
  return (
    <div class="page">
      <Head title="Bots" about="A bot talks with the people who write to this number, and stops when one of you takes over.">
        <Show when={may('manage') && bots.all.length}>
          <a class="btn go" href={href('n', id(), 'bots', 'new')}>
            <Icon name="plus" size={18} />
            Connect a bot
          </a>
        </Show>
      </Head>
      <Listing
        of={bots}
        high={84}
        empty={
          <Empty icon="bot" title="No bot answers here yet">
            <p>
              Try the practice bot, which needs nothing, or bring the bot you already have. You talk to it here before anybody else does.
            </p>
            <Show when={may('manage')}>
              <a class="btn go" href={href('n', id(), 'bots', 'new')}>
                <Icon name="plus" size={18} />
                Connect a bot
              </a>
            </Show>
          </Empty>
        }
      >
        <ul class="rows">
          <For each={bots.all}>
            {(b) => (
              <li class="cells bot">
                <Badge kind={b.service?.type ?? ''} />
                <div>
                  <a class="whole" href={href('n', id(), 'bots', b.id)}>
                    {b.name || serviceOf(b.service ?? {})?.name}
                  </a>
                  <p class="quiet small">{whoText(b)}</p>
                  <Show when={before(b, bots.all)}>
                    {(o) => (
                      <p class="small ask-text">
                        <Icon name="warn" size={16} />
                        <span>Gets no messages, “{o().name}” takes them first</span>
                      </p>
                    )}
                  </Show>
                  <Show
                    when={b.last_error}
                    fallback={
                      <p class="quiet small num">
                        {b.answers ? `Answered ${many(b.answers, 'time')}, last ${at(b.last_at ?? 0)}` : 'Has not answered yet'}
                      </p>
                    }
                  >
                    <p class="small bad-text cut">
                      <Icon name="warn" size={16} />
                      <span class="cut">
                        Failed {inText(b.last_error_at ?? 0)}. {b.last_error}
                      </span>
                    </p>
                  </Show>
                </div>
                <Show when={may('manage')} fallback={<span class="tag">{b.paused ? 'Off' : 'On'}</span>}>
                  <input
                    class="lever"
                    type="checkbox"
                    role="switch"
                    aria-checked={!b.paused}
                    checked={!b.paused}
                    aria-label={`${b.name} is on`}
                    onChange={async (e) => {
                      const lever = e.currentTarget;
                      const on = lever.checked;
                      if (on && !(await sureOfIt(tried(b.id), !!b.answers))) {
                        lever.checked = false;
                        go(href('n', id(), 'bots', b.id));
                        return;
                      }
                      ask('PATCH /devices/{device}/bots/{id}', { device: id(), id: b.id, paused: !on }).then(bots.read, wrong);
                    }}
                  />
                </Show>
              </li>
            )}
          </For>
        </ul>
        <Show when={bots.all.filter((b) => !b.paused).length > 1}>
          <p class="quiet small">
            Each message goes to one bot. A bot that waits for certain words comes first, then the oldest bot that takes every message.
          </p>
        </Show>
      </Listing>
      <Show when={chats.all.length}>
        <section class="form">
          <div>
            <h2>Chats you handle yourselves</h2>
            <p class="quiet">The bot is quiet here.</p>
          </div>
          <ul class="rows">
            <For each={chats.all}>
              {(t) => (
                <li class="cells bot kept">
                  <Face id={t.chat} name={t.name} group={isGroup(t.chat)} />
                  <div>
                    <a class="whole" href={href('n', id(), 'inbox', t.chat)} dir="auto">
                      {titleOf({ id: t.chat, name: t.name })}
                    </a>
                    <p class="quiet small">
                      {whyQuiet(t)}. {untilWhen(t)}.
                    </p>
                  </div>
                  <Show when={may('send')}>
                    <Act
                      run={() =>
                        ask('POST /devices/{device}/bot-conversations/{chat}/resume', { device: id(), chat: t.chat }).then(chats.read)
                      }
                    >
                      Give back to the bot
                    </Act>
                  </Show>
                </li>
              )}
            </For>
          </ul>
        </section>
      </Show>
    </div>
  );
};

/** Before a bot nobody has tried, or one whose last test failed, answers customers. */
const sureOfIt = async (went: boolean | undefined, answered: boolean) =>
  went ||
  (went === undefined && answered) ||
  sure(
    went === false ? 'The last test failed' : 'Nobody has tried it yet',
    'From now on it answers the people who write to this number.',
    'Switch on anyway',
    false,
    'Try it first',
  );

const WHY: Record<string, string> = {
  person: 'One of you wrote here',
  request: 'Somebody took over',
  chatwoot: 'It is open in Chatwoot',
  word: 'A person was asked for',
  bot: 'The bot asked for a person',
  too_many: 'It looked like two bots talking to each other',
};
export const whyQuiet = (t: Talk) => WHY[t.paused_by ?? ''] ?? 'The bot was stopped';
export const untilWhen = (t: Talk) =>
  t.paused_until ? `The bot goes on ${inText(t.paused_until)}` : 'It waits until you give the chat back';

/** Makes a bot that is off, under a name that is still free, and opens it. */
const make = async (usual: string, wish: Fields) => {
  const all = await ask('GET /devices/{device}/bots', { device: id() }, { quiet: true });
  let name = usual;
  for (let n = 2; all.some((b) => b.name === name); n++) name = `${usual} ${n}`;
  const made = await ask('POST /devices/{device}/bots', { device: id(), name, service: wish as Draft['service'], paused: true });
  go(href('n', id(), 'bots', made.id), true);
};

const Cards = (p: { of: About[] }) => (
  <ul class="picks">
    <For each={p.of}>
      {(s) => (
        <li>
          <a href={href('n', id(), 'bots', 'new', s.route ?? s.kind)}>
            <Badge kind={s.kind} />
            <span>
              <b>{s.name}</b>
              <small class="quiet">{s.need}</small>
            </span>
          </a>
        </li>
      )}
    </For>
  </ul>
);
const Choose = () => (
  <div class="page">
    <div class="form">
      <Back to={href('n', id(), 'bots')} word="Bots" />
      <Head title="Connect a bot" />
    </div>
    <div class="practice">
      <Badge kind={PRACTICE.kind} />
      <span>
        <b>{PRACTICE.name}</b>
        <small class="quiet">{PRACTICE.need}. Write to it and see what a bot does.</small>
      </span>
      <Act class="go" run={() => make(PRACTICE.name, { type: PRACTICE.kind })}>
        Try it now
      </Act>
    </div>
    <div class="form">
      <h2 class="own">Or bring your own. Have this at hand:</h2>
      <Cards of={SERVICES.slice(0, OFTEN)} />
      <details class="door">
        <summary>
          <Icon name="right" size={18} />
          Other services
        </summary>
        <div class="form">
          <Cards of={SERVICES.slice(OFTEN)} />
        </div>
      </details>
    </div>
  </div>
);

/** Settings that few people need, behind one line. It opens by itself when a field inside has to be corrected. */
const Door = (p: ParentProps<{ title: string }>) => (
  <details class="door" ref={(box) => box.addEventListener('missed', () => (box.open = true))}>
    <summary>
      <Icon name="right" size={18} />
      {p.title}
    </summary>
    <div class="folds">{p.children}</div>
  </details>
);

/** One field of a service. */
const Ask = (p: { of: Asks; value: unknown; set: (value: unknown) => void; kept?: boolean }) => {
  const name = `service.${p.of.name}`;
  const text = () => (typeof p.value === 'string' ? p.value : '');
  const place = () => (p.kept && p.of.as?.startsWith('secret') ? 'Saved. Write a new one to replace it.' : p.of.place);
  const put = (e: { currentTarget: { value: string } }) => p.set(e.currentTarget.value);
  return (
    <Show when={p.of.as !== 'tick'} fallback={<Tick on={p.value === true} set={p.set} label={p.of.label} hint={p.of.hint as string} />}>
      <Field label={p.of.label} hint={p.of.hint}>
        <Show
          when={p.of.as === 'select'}
          fallback={
            <Show
              when={p.of.as === 'area' || p.of.as === 'secret-area'}
              fallback={
                <input
                  class="in"
                  name={name}
                  value={text()}
                  onInput={put}
                  placeholder={place()}
                  type={p.of.as === 'secret' ? 'password' : 'text'}
                  inputmode={p.of.name === 'url' ? 'url' : undefined}
                  autocomplete={p.of.as === 'secret' ? 'new-password' : 'off'}
                  spellcheck={false}
                />
              }
            >
              <textarea
                class={p.of.as === 'area' ? 'in' : 'in mono'}
                name={name}
                rows={p.of.as === 'area' ? 7 : 4}
                placeholder={place()}
                spellcheck={p.of.as === 'area'}
                onInput={put}
              >
                {text()}
              </textarea>
            </Show>
          }
        >
          <select class="in" name={name} onChange={put}>
            <For each={p.of.options}>
              {([value, word]) => (
                <option value={value} selected={(p.value ?? p.of.options?.[0][0]) === value}>
                  {word}
                </option>
              )}
            </For>
          </select>
        </Show>
      </Field>
    </Show>
  );
};

/** The address of a flow of Typebot holds two things: where it is, and which one. */
const readField = (kind: string, name: string, s: Fields) =>
  kind === 'typebot' && name === 'url' ? [s.url, s.typebot].filter(Boolean).join('/') : s[name];
const writeField = (kind: string, name: string, value: unknown): Fields => {
  if (kind !== 'typebot') return { [name]: value === '' ? undefined : value };
  const [, url, typebot] = /^(\w+:\/\/[^/]+(?:\/.*)?)\/([^/?#]+)\/?(?:[?#].*)?$/.exec(String(value).trim()) ?? [];
  return url && typebot ? { url, typebot } : { url: String(value).trim(), typebot: '' };
};
/** Which model answers. The service itself tells which ones it has, as soon as its key or its address is there. */
const ModelField = (p: { of: Asks; about: About; s: Fields; set: (value: unknown) => void; bot?: string; hasKey?: boolean }) => {
  let box!: HTMLDivElement;
  const [names, setNames] = createSignal<string[]>([]);
  const [busy, setBusy] = createSignal(false);
  const [own, setOwn] = createSignal(false);
  const [seen, setSeen] = createSignal(false);
  // On the page of a bot nobody is asked before the group is opened.
  onMount(() => {
    const fold = box.closest<HTMLDetailsElement>('.fold');
    if (!fold || fold.open) setSeen(true);
    else fold.addEventListener('toggle', () => setSeen(true), { once: true });
  });
  const word = (name: string) => String(p.s[name] ?? '').trim();
  /** What the list depends on. Empty while there is not enough to ask. */
  const from = createMemo(() => {
    const enough = word('url')
      ? /^https?:\/\/[^/\s]{3,}/.test(word('url'))
      : !p.about.route && (word('key').length > 7 || (!word('key') && !!p.hasKey));
    return seen() && enough ? `${word('url')} ${word('key')}` : '';
  });
  const read = async (now: string) => {
    const wish = { type: 'openai' as const, model: '', url: word('url') || undefined, key: word('key') || undefined };
    try {
      const all = await ask('POST /devices/{device}/bots/models', { device: id()!, service: wish, bot: p.bot }, { quiet: true });
      if (from() !== now) return;
      const here = box.contains(document.activeElement);
      setOwn(!!word('model') && !all.includes(word('model')));
      setNames(all);
      if (here) box.querySelector<HTMLElement>('.in')?.focus();
    } catch (e) {
      if (from() !== now || !/error, 40[13]\b/.test((e as Error).message)) return;
      const detail = word('key') || p.hasKey ? 'The service does not accept this key.' : 'This service asks for a key.';
      box
        .closest('.page')
        ?.querySelector('[name="service.key"]')
        ?.dispatchEvent(new CustomEvent('missed', { detail, bubbles: true }));
    } finally {
      if (from() === now) setBusy(false);
    }
  };
  createEffect(
    on(from, (now) => {
      setNames([]);
      setBusy(!!now);
      if (!now) return;
      const wait = setTimeout(() => void read(now), 500);
      onCleanup(() => clearTimeout(wait));
    }),
  );
  const hint = () => {
    if (busy()) return 'Asking which models it has…';
    if (from()) return 'Write the name as the service writes it.';
    return p.about.route ? 'Once the address is there, you choose from a list.' : 'Once the key is there, you choose from a list.';
  };
  return (
    <div ref={box}>
      <Show
        when={names().length && !own()}
        fallback={
          <Field label={p.of.label} hint={hint()}>
            <input
              class="in"
              name="service.model"
              value={String(p.s.model ?? '')}
              onInput={(e) => p.set(e.currentTarget.value)}
              autocomplete="off"
              spellcheck={false}
            />
          </Field>
        }
      >
        <Field label={p.of.label}>
          <select
            class="in"
            name="service.model"
            onChange={(e) => {
              const other = e.currentTarget.selectedIndex === names().length + 1;
              p.set(other ? '' : e.currentTarget.value);
              setOwn(other);
              if (other) box.querySelector<HTMLElement>('.in')?.focus();
            }}
          >
            <option value="">Choose a model</option>
            <For each={names()}>
              {(name) => (
                <option value={name} selected={name === p.s.model}>
                  {name}
                </option>
              )}
            </For>
            <option value="">Another name</option>
          </select>
        </Field>
      </Show>
    </div>
  );
};

/** The fields of a service. Those that few people need stand behind a door, unless they hold something. */
const ServiceFields = (p: { about: About; of: Fields; set: (change: Fields) => void; hasKey?: boolean; bot?: string }) => {
  const about = untrack(() => p.about);
  const now = (f: Asks) => readField(about.kind, f.name, p.of);
  const holds = (f: Asks) =>
    f.name === 'key' && p.hasKey ? true : ![undefined, null, '', f.options?.[0][0], about.start?.[f.name]].includes(now(f) as string);
  const all = about.fields.filter((f) => (p.bot ? !f.knows : !f.later));
  // Decided once, so that no field moves while somebody writes in it.
  const rare = untrack(() => all.filter((f) => f.rare && !holds(f)));
  const one = (f: Asks) => {
    const set = (v: unknown) => p.set(writeField(about.kind, f.name, v));
    return f.as === 'model' ? (
      <ModelField of={f} about={about} s={p.of} set={set} bot={p.bot} hasKey={p.hasKey} />
    ) : (
      <Ask of={f} value={now(f)} set={set} kept={p.hasKey} />
    );
  };
  return (
    <>
      <For each={all.filter((f) => !rare.includes(f))}>{one}</For>
      <Show when={rare.length}>
        <details class="door" ref={(box) => box.addEventListener('missed', () => (box.open = true))}>
          <summary>
            <Icon name="right" size={18} />
            {(!rare.some((f) => f.later) && about.door) || 'More for this service'}
          </summary>
          <div class="form">
            <For each={rare}>{one}</For>
          </div>
        </details>
      </Show>
    </>
  );
};
/** Says under the field what is missing, before the gateway is asked. */
const lookOver = (about: About | undefined, s: Fields, hasKey?: boolean) => {
  for (const f of about?.fields ?? []) {
    const empty = !String(s[f.name] ?? '').trim() && !(f.name === 'key' && hasKey);
    if (f.needed && empty) throw miss(`service.${f.name}`, f.needed);
  }
};

const Connect = (p: { about: About }) => {
  const about = untrack(() => p.about);
  const route = about.route ?? about.kind;
  const [s, setS] = createStore<Fields>({ type: about.kind, ...about.start, ...begun.get(route) });
  onCleanup(() => {
    const secret = about.fields.filter((f) => f.as?.startsWith('secret')).map((f) => f.name);
    begun.set(route, Object.fromEntries(Object.entries(unwrap(s)).filter(([n]) => !secret.includes(n))));
  });
  let form!: HTMLFormElement;
  onMount(() => matchMedia('(pointer: fine)').matches && form.querySelector<HTMLElement>('.in')?.focus({ preventScroll: true }));
  const save = async () => {
    lookOver(about, s);
    await make(about.kind === 'openai' ? 'Assistant' : about.kind === 'http' ? 'Bot' : about.name, { ...unwrap(s) });
    begun.delete(route);
  };
  return (
    <div class="page narrow">
      <div class="form">
        <Back to={href('n', id(), 'bots', 'new')} word="All services" />
        <div class="titled">
          <Badge kind={about.kind} />
          <h1>Connect {about.name.replace(/^(Your|Another)/, (first) => first.toLowerCase())}</h1>
        </div>
      </div>
      <form
        class="form"
        ref={form}
        onSubmit={(e) => (e.preventDefault(), e.currentTarget.querySelector<HTMLButtonElement>('.btn.go')?.click())}
      >
        <ServiceFields about={about} of={s} set={setS} />
        <div class="row">
          <Act class="go" run={save}>
            Save and try it
          </Act>
          <span class="quiet small">
            {about.fields.some((f) => f.knows) ? 'Next you tell it what it has to know. ' : ''}It stays off until you switch it on.
          </span>
        </div>
        {/* Enter in a field presses the button above, which shows that it is busy. */}
        <button type="submit" class="hidden" tabindex={-1} aria-hidden="true">
          Save
        </button>
      </form>
    </div>
  );
};

const Pick = (p: {
  label: string;
  name: string;
  now: string | number;
  all: [string | number, string][];
  set: (v: string) => void;
  hint?: string;
}) => (
  <Field label={p.label} hint={p.hint}>
    <select class="in" name={p.name} onChange={(e) => p.set(e.currentTarget.value)}>
      <For each={p.all}>
        {([value, word]) => (
          <option value={value} selected={p.now === value}>
            {word}
          </option>
        )}
      </For>
    </select>
  </Field>
);
/** Several words or numbers in one field. What was typed stays as it was typed. */
const Several = (p: { label: string; name: string; now?: string[]; set: (all: string[]) => void; hint?: string; place?: string }) => (
  <Field label={p.label} hint={p.hint}>
    <input
      class="in"
      name={p.name}
      value={p.now?.join(', ') ?? ''}
      placeholder={p.place}
      onChange={(e) =>
        p.set(
          e.currentTarget.value
            .split(/[,，、\n]\s*/)
            .map((w) => w.trim())
            .filter(Boolean),
        )
      }
    />
  </Field>
);
const Line = (p: {
  label: string;
  name: string;
  now?: string | null;
  set: (v: string | null) => void;
  hint?: JSX.Element;
  place?: string;
  as?: string;
}) => (
  <Field label={p.label} hint={p.hint}>
    <input
      class="in"
      name={p.name}
      type={p.as ?? 'text'}
      value={p.now ?? ''}
      placeholder={p.place}
      autocomplete={p.as === 'password' ? 'new-password' : 'off'}
      onInput={(e) => p.set(e.currentTarget.value || null)}
    />
  </Field>
);

const One = (p: { id: string }) => {
  const device = id()!;
  const me = p.id;
  const [bot, setBot] = createSignal<Bot | null>();
  const [d, setD] = createStore<Draft>({} as Draft);
  // On a phone one of the two is on the screen.
  const [view, setView] = createSignal<'try' | 'settings'>('try');
  const saved = createMemo(() => (bot() ? JSON.stringify(draftOf(bot()!)) : ''));
  const dirty = createMemo(() => !!bot() && JSON.stringify(d) !== saved());
  const take = (b: Bot) => {
    // Together, because the fields look at both when they are drawn.
    batch(() => {
      setBot(b);
      setD(reconcile(structuredClone(draftOf(b))));
    });
  };
  const read = async () => {
    const b = await ask('GET /devices/{device}/bots/{id}', { device, id: me }, { quiet: true });
    const mine = kept.get(me);
    if (!dirty()) take(b);
    else setBot(b);
    if (mine) setD(reconcile(mine));
  };
  onMount(() => read().catch((e) => (setBot(null), wrong(e))));
  onCleanup(listen((e) => e.device === device && e.event.startsWith('bot.') && e.data.bot === me && void read().catch(() => {})));
  let changed = false;
  createEffect(
    on(
      dirty,
      (now) => {
        changed = now;
        if (!now) kept.delete(me);
      },
      { defer: true },
    ),
  );
  onCleanup(() => changed && kept.set(me, structuredClone(unwrap(d))));
  const stay = (e: BeforeUnloadEvent) => dirty() && e.preventDefault();
  addEventListener('beforeunload', stay);
  onCleanup(() => removeEventListener('beforeunload', stay));

  const put = (change: Partial<Draft>) => setD(change as Draft);
  const listening = (change: Fields) => put({ listen: { ...d.listen, ...change } as Draft['listen'] });
  const nudging = (change: Fields) => put({ nudge: { ...d.nudge, ...change } as Draft['nudge'] });
  const hours = (change: Fields) => put({ hours: { ...d.hours, ...change } as Draft['hours'] });
  const s = () => (d.service ?? {}) as Fields;
  const about = () => serviceOf(s());
  const knows = () => about()?.fields.filter((f) => f.knows) ?? [];
  const practice = () => s().type === PRACTICE.kind;
  /** Everything that differs from what is saved. */
  const changes = () => {
    const was = JSON.parse(saved() || '{}');
    return Object.fromEntries(Object.entries(unwrap(d)).filter(([name, value]) => JSON.stringify(value) !== JSON.stringify(was[name])));
  };
  const save = async (more: Partial<Draft> = {}) => {
    lookOver(about(), s(), bot()?.has_key);
    const wish = { ...changes(), ...more };
    const b = await ask('PATCH /devices/{device}/bots/{id}', { device, id: me, ...wish } as In<'PATCH /devices/{device}/bots/{id}'>);
    take(b);
    return b;
  };
  const [test, setTest] = createSignal(tried(me));
  const turn = async (onNow: boolean) => {
    // On a real number people would get sample answers.
    const fine = () =>
      practice() && !who()?.demo
        ? sure(
            'Switch on a practice bot?',
            'People who write to this number get its sample answers.',
            'Switch on anyway',
            false,
            'Keep it off',
          )
        : sureOfIt(test(), !!bot()?.answers);
    if (onNow && !(await fine())) return void setView('try');
    const unsaved = dirty();
    await save({ paused: !onNow });
    tell(onNow ? `${unsaved ? 'Saved. ' : ''}It answers from the next message on.` : 'It is off. Nobody gets an answer from it.');
  };
  const drop = async () => {
    if (!(await sure(`Delete “${bot()?.name}”?`, 'It stops answering at once. The messages stay.', 'Delete'))) return;
    await ask('DELETE /devices/{device}/bots/{id}', { device, id: me });
    kept.delete(me);
    setD(reconcile(JSON.parse(saved())));
    go(href('n', device, 'bots'), true);
  };
  const manage = () => may('manage');
  const mend = () => {
    setView('settings');
    // The group with the name is the one of the connection.
    const field = document.querySelector('.folds [name="name"]');
    const box = field?.closest('details');
    for (let around = box; around; around = around.parentElement?.closest('details')) around.open = true;
    box?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  };

  // Two groups of settings: what most people look at, and the rest.
  const often = (b: () => Bot) => (
    <>
      <Fold title={practice() ? 'Name' : 'Connection'} now={practice() ? d.name : about()?.name + (hostOf(s()) ? `, ${hostOf(s())}` : '')}>
        <Line label="Name" name="name" now={d.name} set={(v) => put({ name: v ?? '' })} hint="Only you see it." />
        <ServiceFields
          about={about() ?? PRACTICE}
          of={s()}
          set={(change) => setD('service', change as never)}
          hasKey={b().has_key}
          bot={me}
        />
      </Fold>

      <Fold title="Who gets an answer" now={whoText(d)}>
        <Pick
          label="Where"
          name="chats"
          now={d.chats ?? 'direct'}
          all={[
            ['direct', 'Chats with one person'],
            ['groups', 'Groups'],
            ['everywhere', 'Every chat'],
          ]}
          set={(v) => put({ chats: v as Draft['chats'] })}
        />
        <Show when={d.chats && d.chats !== 'direct'}>
          <Tick
            on={d.only_when_named !== false}
            set={(v) => put({ only_when_named: v })}
            label="In a group, only when somebody mentions this number or replies to it"
          />
        </Show>
        <Several
          label="Words that start it"
          name="words"
          now={d.words}
          set={(words) => put({ words })}
          hint="Empty means every message. Divide them with commas."
          place="price, order"
        />
        <Show when={d.words?.length}>
          <Pick
            label="The message"
            name="match"
            now={d.match ?? 'contains'}
            all={[
              ['contains', 'has one of these words'],
              ['starts_with', 'begins with one of them'],
              ['exact', 'is exactly one of them'],
              ['pattern', 'fits a regular expression, for developers'],
            ]}
            set={(v) => put({ match: v as Match })}
          />
        </Show>
        <Tick on={!!d.only_when_they_start} set={(v) => put({ only_when_they_start: v })} label="Skip chats that one of you began" />
        <Tick
          on={!!d.hours}
          set={(v) => put({ hours: v ? { from: '17:00', until: '09:00', timezone: here, days: [], outside: false } : null })}
          label="Only at certain hours"
        />
        <Show when={d.hours}>
          {(h) => (
            <>
              <div class="two">
                <Line label="From" name="from" as="time" now={h().from} set={(v) => hours({ from: v ?? '' })} />
                <Line label="Until" name="until" as="time" now={h().until} set={(v) => hours({ until: v ?? '' })} hint={h().timezone} />
              </div>
              <Days on={h().days?.length ? h().days! : [1, 2, 3, 4, 5, 6, 7]} set={(days) => hours({ days })} />
            </>
          )}
        </Show>
        <Several
          label="Only these people"
          name="only"
          now={d.only?.map(readable)}
          set={(only) => put({ only })}
          hint="Numbers with the country code. Empty means everybody."
        />
        <Several label="Never these people" name="except" now={d.except?.map(readable)} set={(except) => put({ except })} />
      </Fold>

      <Fold
        title="After one of you writes in a chat"
        now={withOwn(QUIET, d.quiet_minutes_after_person ?? 60, 'minute').find(([n]) => n === (d.quiet_minutes_after_person ?? 60))?.[1]}
      >
        <Pick
          label="What the bot does then"
          name="quiet_minutes_after_person"
          now={d.quiet_minutes_after_person ?? 60}
          all={withOwn(QUIET, d.quiet_minutes_after_person ?? 60, 'minute')}
          set={(v) => put({ quiet_minutes_after_person: Number(v) })}
          hint="It counts from the last thing you wrote, here, on the phone or in Chatwoot."
        />
        <Several
          label="Words with which somebody asks for a person"
          name="person_words"
          now={d.person_words}
          set={(person_words) => put({ person_words })}
          place="person, agent"
          hint="The bot goes quiet when a message is exactly one of these."
        />
        <Line
          label="Code the bot writes to hand over"
          name="person_mark"
          now={d.person_mark}
          set={(person_mark) => put({ person_mark })}
          place="#person"
          hint="When the bot writes it, the chat is yours. Nobody sees the code."
        />
      </Fold>
    </>
  );
  const seldom = (b: () => Bot) => (
    <>
      <Fold title="How it writes" now={styleText(d)}>
        <Pick
          label="Wait before it answers"
          name="collect_seconds"
          now={d.collect_seconds ?? 0}
          all={withOwn(COLLECT, d.collect_seconds ?? 0, 'second')}
          set={(v) => put({ collect_seconds: Number(v) })}
          hint="With a wait, somebody who writes three short messages gets one answer."
        />
        <Pick
          label="Choices the bot offers"
          name="choices"
          now={d.choices ?? 'numbers'}
          all={CHOICES}
          set={(v) => put({ choices: v as Draft['choices'] })}
        />
        <Tick on={d.typing !== false} set={(v) => put({ typing: v })} label="Show “typing” while it thinks" />
        <Tick on={!!d.split} set={(v) => put({ split: v })} label="Send every paragraph as its own message" />
      </Fold>

      <Fold title="Voice messages" now={d.listen ? 'Turned into text for the bot' : 'The bot gets the sound file'}>
        <Tick on={!!d.listen} set={(v) => put({ listen: v ? {} : null })} label="Turn voice into text for the bot" />
        <Show when={d.listen}>
          {(l) => (
            <>
              <Line
                label="Server"
                name="listen.url"
                now={l().url}
                set={(url) => listening({ url })}
                place="https://api.openai.com/v1"
                hint="Any server with /audio/transcriptions. Your own Whisper keeps every voice message in your house."
              />
              <Line
                label="Key"
                name="listen.key"
                as="password"
                now={l().key}
                set={(key) => listening({ key })}
                place={b().listen_has_key ? 'Saved. Write a new one to replace it.' : undefined}
                hint="Empty when it is the server of the bot itself."
              />
              <div class="two">
                <Line label="Model" name="listen.model" now={l().model} set={(model) => listening({ model })} place="whisper-1" />
                <Line
                  label="Language"
                  name="listen.language"
                  now={l().language}
                  set={(language) => listening({ language })}
                  place="Found by itself"
                />
              </div>
            </>
          )}
        </Show>
      </Fold>

      <Fold
        title="When a conversation ends"
        now={withOwn(ENDS, d.ends_after_minutes ?? 1440, 'minute').find(([n]) => n === (d.ends_after_minutes ?? 1440))?.[1]}
      >
        <Pick
          label="It ends"
          name="ends_after_minutes"
          now={d.ends_after_minutes ?? 1440}
          all={withOwn(ENDS, d.ends_after_minutes ?? 1440, 'minute')}
          set={(v) => put({ ends_after_minutes: Number(v) })}
          hint="The next message after it begins from the start."
        />
        <Several
          label="Words that end it"
          name="stop_words"
          now={d.stop_words}
          set={(stop_words) => put({ stop_words })}
          place="stop, bye"
        />
        <Line label="Goodbye message" name="goodbye" now={d.goodbye} set={(goodbye) => put({ goodbye })} hint="Sent when it ends." />
        <Tick
          on={!!d.nudge}
          set={(v) => put({ nudge: v ? { after_minutes: 30, text: 'Are you still there?' } : null })}
          label="Ask once more when somebody does not answer"
        />
        <Show when={d.nudge}>
          {(n) => (
            <div class="two">
              <Line
                label="After so many minutes"
                name="nudge.after_minutes"
                as="number"
                now={String(n().after_minutes ?? '')}
                set={(v) => nudging({ after_minutes: Number(v) })}
              />
              <Line label="Text" name="nudge" now={n().text} set={(text) => nudging({ text })} />
            </div>
          )}
        </Show>
      </Fold>

      <Fold
        title="When the bot fails or answers too often"
        now={d.on_failure ? `Sends “${d.on_failure}”` : 'Sends nothing, and tells you here'}
      >
        <Line
          label="Text for the person"
          name="on_failure"
          now={d.on_failure}
          set={(on_failure) => put({ on_failure })}
          place="One moment, somebody will answer you soon."
        />
        <Line
          label="Most answers in one chat within an hour"
          name="most_answers_per_hour"
          as="number"
          now={String(d.most_answers_per_hour ?? 100)}
          set={(v) => put({ most_answers_per_hour: Number(v ?? 0) })}
          hint="More than this looks like two bots that answer each other, and the bot goes quiet there. 0 means no limit."
        />
      </Fold>

      <Fold title="Links to files people send" now={d.gateway_url ? 'The bot gets a link to each file' : 'The bot gets no link to them'}>
        <Line
          label="Address of this gateway, as the bot reaches it"
          name="gateway_url"
          now={d.gateway_url}
          set={(gateway_url) => put({ gateway_url })}
          place={location.origin}
          hint="With it the bot gets a link to every photo and file. A link works for a day and needs no key."
        />
      </Fold>
    </>
  );

  return (
    <Show
      when={bot()}
      fallback={
        <div class="page">
          <Show when={bot() === null} fallback={<Waiting rows={4} high={72} />}>
            <Empty icon="bot" title="This bot is not here any more">
              <a class="btn" href={href('n', device, 'bots')}>
                All bots
              </a>
            </Empty>
          </Show>
        </div>
      }
    >
      {(b) => (
        <div class="page one-bot" data-view={view()}>
          <div class="form top">
            <button type="button" class="up" onClick={() => back(href('n', device, 'bots'))}>
              <Icon name="left" size={18} />
              Bots
            </button>
            <header class="head">
              <div class="titled">
                <Badge kind={String(s().type)} />
                <div>
                  <h1>{d.name || about()?.name}</h1>
                  <p class="quiet small num">
                    <span class="tag" classList={{ good: !b().paused }}>
                      {b().paused ? 'Off' : 'On'}
                    </span>{' '}
                    {b().answers
                      ? `Answered ${many(b().answers, 'time')}, last ${at(b().last_at ?? 0)}`
                      : b().paused
                        ? 'Only you can write to it, here'
                        : 'Nobody has written to it yet'}
                  </p>
                </div>
              </div>
              <Show when={manage()}>
                <div class="row">
                  <Show when={b().paused} fallback={<Act run={() => turn(false)}>Switch off</Act>}>
                    <Act class="go" run={() => turn(true)}>
                      Switch on
                    </Act>
                  </Show>
                  <Menu label="More for this bot" button={() => <Icon name="more" />}>
                    <button type="button" class="no" onClick={() => drop().catch(wrong)}>
                      <Icon name="trash" />
                      Delete this bot
                    </button>
                  </Menu>
                </div>
              </Show>
            </header>
            <Show when={b().last_error}>
              <p class="note bad" role="status">
                <Icon name="warn" />
                <span>
                  It could not answer {inText(b().last_error_at ?? 0)}. {b().last_error}{' '}
                  <button type="button" class="link" onClick={mend}>
                    Look at the connection
                  </button>
                </span>
              </p>
            </Show>
            <div class="views only-phone" role="group" aria-label="What to show">
              <button type="button" aria-pressed={view() === 'try'} onClick={() => setView('try')}>
                Try it
              </button>
              <button type="button" aria-pressed={view() === 'settings'} onClick={() => setView('settings')}>
                Settings
              </button>
            </div>
          </div>

          <fieldset class="folds" disabled={!manage()}>
            <Show
              when={practice()}
              fallback={
                <>
                  <Show when={knows().length}>
                    <Fold
                      title="What it knows"
                      now={
                        String(s().instructions ?? '')
                          .trim()
                          .split('\n')[0]
                          .slice(0, 80) || 'Nothing yet. It answers in general.'
                      }
                      open={untrack(() => !s().instructions)}
                    >
                      <For each={untrack(knows)}>
                        {(f) => <Ask of={f} value={s()[f.name]} set={(v) => setD('service', { [f.name]: v } as never)} />}
                      </For>
                    </Fold>
                  </Show>
                  {often(b)}
                  <Door title="More settings">{seldom(b)}</Door>
                </>
              }
            >
              <div class="own">
                <p>This bot gives everybody the same sample answers.</p>
                <a class="btn" href={href('n', device, 'bots', 'new')}>
                  Connect your own bot
                </a>
              </div>
              <Door title="More settings">
                {often(b)}
                {seldom(b)}
              </Door>
            </Show>

            <Show when={dirty() && manage()}>
              <div class="unsaved" role="status">
                <span>Not saved yet</span>
                <button type="button" class="btn" onClick={() => setD(reconcile(JSON.parse(saved())))}>
                  Discard changes
                </button>
                <Act
                  class="go"
                  run={() => save().then((now) => tell(now.paused ? 'Saved.' : 'Saved. It counts from the next message on.'))}
                >
                  Save
                </Act>
              </div>
            </Show>
          </fieldset>

          <TryIt
            bot={me}
            name={d.name || about()?.name || 'Bot'}
            changes={() => (dirty() ? changes() : undefined)}
            may={manage()}
            went={setTest}
          />
        </div>
      )}
    </Show>
  );
};
const readable = (address: string) => (address.endsWith('@s.whatsapp.net') ? phone(address) : address);
const hostOf = (s: Fields) => {
  try {
    return new URL(String(s.url)).host;
  } catch {
    return s.model ? String(s.model) : '';
  }
};

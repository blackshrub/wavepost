// Who may use this gateway, and what each of them may do.
import { createSignal, For, Show } from 'solid-js';
import { ask, miss, Refusal } from '../api';
import { devices, may, me } from '../state';
import type { Key, NewKey, Scope } from '../types';
import { Icon } from '../ui/icons';
import { Act, copy, Empty, Field, Fold, Head, Note, Sheet, sure, Tick, tell } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { doing } from '../ui/shell';
import { count, inText, many, phone } from '../words';
import { Days, here } from './schedules';

export const MAY: [Scope, string, string][] = [
  ['read', 'Read chats', 'Chats, messages, contacts and groups.'],
  ['send', 'Send', 'Messages, schedules, blasts and calls.'],
  ['manage', 'Change', 'Groups, contacts, automatic replies and settings.'],
  ['privacy', 'Privacy', 'Who sees the picture and the last time online.'],
  ['delete', 'Delete', 'Messages and what is known about a person.'],
  ['session', 'Link numbers', 'Link, log out and remove a number.'],
  ['admin', 'Everything of the server', 'Keys and webhooks. Whoever has this can give out more keys.'],
];

/** The day of a moment as a date field wants it, in the time of this browser. */
const dateOf = (at: number) => new Date((at - new Date(at * 1000).getTimezoneOffset() * 60) * 1000).toISOString().slice(0, 10);

/** The fields of a key: of `was`, or of a new one that begins with what is in `first`. `wish` is what they say. */
export const keyForm = (was?: Key, first: { name?: string; permissions?: Scope[] } = {}) => {
  const had = was?.limits;
  const [may, setMay] = createSignal<Scope[]>(was?.permissions ?? first.permissions ?? ['read', 'send']);
  const [all, setAll] = createSignal(!was?.devices.length);
  const [only, setOnly] = createSignal<string[]>(was?.devices ?? []);
  const [asks, setAsks] = createSignal(!!had?.approval);
  const [hours, setHours] = createSignal(!!had?.hours);
  const [days, setDays] = createSignal(had?.hours ? (had.hours.days ?? []) : [1, 2, 3, 4, 5]);
  const [typed, setTyped] = createSignal<Record<string, string>>({
    most: String(had?.messages_per_day ?? ''),
    pace: String(was?.requests_per_minute ?? ''),
    to: had?.only_to?.map((x) => x.replace('@s.whatsapp.net', '')).join('\n') ?? '',
    ends: was?.expires_at ? dateOf(was.expires_at) : '',
  });
  const zone = had?.hours?.timezone ?? here;
  const type = (e: { currentTarget: HTMLInputElement | HTMLTextAreaElement }) =>
    setTyped({ ...typed(), [e.currentTarget.name]: e.currentTarget.value.trim() });
  const limited = () =>
    [
      asks() && 'asks first',
      typed().most && `${typed().most} messages a day`,
      typed().pace && `${typed().pace} requests a minute`,
      typed().to && 'only to some',
      hours() && 'at certain hours',
      typed().ends && 'ends by itself',
    ]
      .filter(Boolean)
      .join(', ');
  let form!: HTMLDivElement;
  const value = (name: string) => form.querySelector<HTMLInputElement>(`[name=${name}]`)?.value.trim() ?? '';
  const wish = () => {
    if (!value('name')) throw miss('name', 'Give it the name of the person or program that uses it.');
    if (!may().length) throw new Refusal(400, 'EMPTY', 'Choose what it may do.');
    if (!all() && !only().length) throw new Refusal(400, 'EMPTY', 'Choose a number, or all of them.');
    const to = value('to')
      .split(/[\n,;，、]+/)
      .map((x) => x.replace(/[^\d@.a-z]/g, ''))
      .filter(Boolean);
    const limits = {
      approval: asks() || undefined,
      messages_per_day: Number(value('most')) || undefined,
      only_to: to.length ? to : undefined,
      hours: hours() ? { days: days(), from: value('from'), until: value('until'), timezone: zone } : undefined,
    };
    return {
      name: value('name'),
      permissions: may(),
      devices: all() ? [] : only(),
      // 0 takes an end away that was there.
      expires_at: value('ends') ? Math.floor(new Date(`${value('ends')}T23:59`).getTime() / 1000) : was?.expires_at ? 0 : undefined,
      requests_per_minute: Number(value('pace')) || undefined,
      limits: was || Object.values(limits).some((x) => x !== undefined) ? limits : undefined,
    };
  };
  const Fields = () => (
    <div class="form" ref={form}>
      <Field label="Who uses it" hint="A person or a program, so you know which key to end later.">
        <input class="in" name="name" maxlength="60" placeholder="Web shop" value={was?.name ?? first.name ?? ''} />
      </Field>
      <div class="folds">
        <Fold
          title="What it may do"
          now={
            may().length
              ? MAY.filter(([name]) => may().includes(name))
                  .map(([, word]) => word)
                  .join(', ')
              : 'Nothing yet'
          }
        >
          <div class="ticks">
            <For each={MAY}>
              {([name, word, hint]) => (
                <Tick
                  on={may().includes(name)}
                  set={(on) => setMay(on ? [...may(), name] : may().filter((x) => x !== name))}
                  label={word}
                  hint={hint}
                />
              )}
            </For>
          </div>
        </Fold>
        <Fold
          title="Which numbers"
          open={!was && devices.length > 1}
          now={all() ? 'All, also those that come later' : many(only().length, 'number')}
        >
          <div class="ticks">
            <Tick on={all()} set={setAll} label="All numbers, also those that come later" />
            <Show when={!all()}>
              <For each={devices}>
                {(d) => (
                  <Tick
                    on={only().includes(d.id)}
                    set={(on) => setOnly(on ? [...only(), d.id] : only().filter((x) => x !== d.id))}
                    label={d.name ?? d.id}
                    hint={d.jid ? phone(d.jid) : doing(d).text}
                  />
                )}
              </For>
            </Show>
          </div>
        </Fold>
        <Show when={may().includes('send')}>
          <Fold title="Limits" now={limited() || 'None'}>
            <Tick
              on={asks()}
              set={setAsks}
              label="A person says yes to each message first"
              hint="Good for a robot. The messages wait in the Outbox."
            />
            <div class="two">
              <Field label="Messages each day" hint="Empty means no limit.">
                <input class="in num" name="most" type="number" min="1" value={typed().most} onInput={type} />
              </Field>
              <Field label="Requests each minute" hint="The next one is told how long to wait. Empty means no limit.">
                <input class="in num" name="pace" type="number" min="1" value={typed().pace} onInput={type} />
              </Field>
            </div>
            <Field label="Ends on" hint="Empty means never.">
              <input class="in num" name="ends" type="date" value={typed().ends} onInput={type} />
            </Field>
            <Field label="Only to" hint="Numbers or groups, one on each line. Empty means anyone.">
              <textarea class="in num" name="to" rows="2" value={typed().to} onInput={type} />
            </Field>
            <Tick on={hours()} set={setHours} label="Only at certain hours" />
            <Show when={hours()}>
              <div class="two">
                <Field label="From">
                  <input class="in num" name="from" type="time" value={had?.hours?.from ?? '08:00'} />
                </Field>
                <Field label="Until" hint={zone}>
                  <input class="in num" name="until" type="time" value={had?.hours?.until ?? '20:00'} />
                </Field>
              </div>
              <Days on={days()} set={setDays} />
            </Show>
          </Fold>
        </Show>
      </div>
    </div>
  );
  return { wish, Fields };
};

/** Makes a key, or changes `of`. A change counts at once, and the program that uses the key notices nothing else. */
const KeySheet = (p: { of?: Key; onClose: () => void; made?: (key: NewKey) => void; changed?: () => void }) => {
  const was = p.of;
  const { wish, Fields } = keyForm(was);
  const save = async () => {
    if (was) {
      await ask('PATCH /keys/{id}', { id: was.id, ...wish() });
      p.onClose();
      p.changed?.();
      return tell('Saved. The key itself stays the same.');
    }
    const key = await ask('POST /keys', wish());
    p.onClose();
    p.made?.(key);
  };
  return (
    <Sheet
      title={was ? 'Change the key' : 'New key'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          {was ? 'Save' : 'Make the key'}
        </Act>
      }
    >
      <Fields />
    </Sheet>
  );
};

/** The key that was just made. It waits here, also on another screen, until somebody says that they have it. */
const [fresh, setFresh] = createSignal<NewKey>();
addEventListener('beforeunload', (e) => fresh() && e.preventDefault());

export const Keys = () => (
  <Show when={!may('admin')} fallback={<All />}>
    <div class="page">
      <Head
        title="Keys"
        about="Each person and each program gets a key of its own, with only what it needs. You can end one without the others."
      />
      <Empty icon="key" title="Only for whoever runs the gateway">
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
  const [making, setMaking] = createSignal(false);
  const [changing, setChanging] = createSignal<Key>();
  const list = reading<Key>(
    () => ask('GET /keys', {}, { quiet: true }),
    () => 1,
  );
  const end = (k: Key) => async () => {
    if (
      !(await sure(
        `End the key “${k.name}”?`,
        'Whoever uses it is refused from now on, also in this dashboard. This cannot be undone.',
        'End it',
      ))
    )
      return;
    await ask('DELETE /keys/{id}', { id: k.id });
    await list.read();
    tell('The key no longer works.');
  };
  const limits = (k: Key) =>
    [
      k.limits?.approval && 'asks first',
      k.limits?.messages_per_day && `${count(k.limits.messages_per_day)} messages a day`,
      k.requests_per_minute && `${count(k.requests_per_minute)} requests a minute`,
      k.limits?.only_to?.length &&
        `only to ${k.limits.only_to.length === 1 ? phone(k.limits.only_to[0]) : `${k.limits.only_to.length} chats`}`,
      k.limits?.hours && `${k.limits.hours.from} to ${k.limits.hours.until}`,
      k.expires_at && `ends ${inText(k.expires_at)}`,
    ]
      .filter(Boolean)
      .join(', ');
  return (
    <>
      <div class="page">
        <Head
          title="Keys"
          about="Give each person and each program a key of its own. Then you can see who may do what, and end one without the others."
        >
          <button type="button" class="btn go" onClick={() => setMaking(true)}>
            <Icon name="plus" size={18} />
            New key
          </button>
        </Head>
        <Show when={fresh()}>
          {(k) => (
            <Note kind="good" icon="key">
              <b>Copy the key of {k().name} now.</b> It is shown only this once.
              <div class="secret">
                <code>{k().secret}</code>
                <button type="button" class="btn go" onClick={() => copy(k().secret, 'The key is copied')}>
                  <Icon name="copy" size={18} />
                  Copy
                </button>
                <button type="button" class="btn" onClick={() => setFresh()}>
                  I have it
                </button>
              </div>
            </Note>
          )}
        </Show>
        <Listing
          of={list}
          empty={
            <Empty icon="key" title="Only the first key so far">
              <p>That key may do everything. Make one for each program, with only what it needs.</p>
            </Empty>
          }
        >
          <ul class="rows">
            <For each={list.all}>
              {(k) => (
                <li class="cells rule">
                  <div>
                    <b>{k.name}</b>
                    <p class="small">
                      {MAY.filter(([s]) => k.permissions.includes(s))
                        .map(([, word]) => word)
                        .join(', ')}
                    </p>
                    <p class="quiet small">
                      {k.devices.length
                        ? `Only ${k.devices.map((one) => devices.find((d) => d.id === one)?.name || one).join(', ')}`
                        : 'All numbers'}
                      {limits(k) ? `, ${limits(k)}` : ''}. Made {inText(k.created_at)}.{' '}
                      {k.last_used_at ? `Last used ${inText(k.last_used_at)}.` : 'Not used yet.'}
                    </p>
                  </div>
                  <div class="row">
                    <button type="button" class="btn plain" onClick={() => setChanging(k)}>
                      Change
                    </button>
                    <Act class="no plain" run={end(k)}>
                      End it
                    </Act>
                  </div>
                </li>
              )}
            </For>
          </ul>
        </Listing>
      </div>
      <Show when={making()}>
        <KeySheet onClose={() => setMaking(false)} made={(k) => (setFresh(k), void list.read())} />
      </Show>
      <Show when={changing()} keyed>
        {(k) => <KeySheet of={k} onClose={() => setChanging()} changed={() => void list.read()} />}
      </Show>
    </>
  );
};

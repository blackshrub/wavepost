// Small programs that run inside Wigwag: the ones that come with it, the ones that are installed, and one's own.
import { createSignal, For, type JSX, Match, Show, Switch } from 'solid-js';
import { ask, miss, playground } from '../api';
import { back, go, href, parts } from '../route';
import { devices, id, may } from '../state';
import type { Plugin, PluginField, PluginHead, PluginLine, Scope } from '../types';
import { Icon } from '../ui/icons';
import { Act, Empty, Field, Fold, Head, Menu, Note, Sheet, sure, Tick, tell } from '../ui/parts';
import { Listing, reading } from '../ui/reading';
import { count, inText, moment } from '../words';
import { MAY } from './keys';

/** What the plugins that come with Wigwag say about themselves, so that it can be said in other languages. */
const OURS: Record<string, string> = {
  'Away calendar': 'Away calendar',
  'Answers people who write on a day you are closed, once a day each.':
    'Answers people who write on a day you are closed, once a day each.',
  'Open on': 'Open on',
  'Such as mon, tue, wed, thu, fri': 'Such as mon, tue, wed, thu, fri',
  'Closed dates': 'Closed dates',
  'Such as 2027-01-01, 2027-03-10': 'Such as 2027-01-01, 2027-03-10',
  'Time zone': 'Time zone',
  'Such as Asia/Jakarta': 'Such as Asia/Jakarta',
  Answer: 'What it answers',
  'Forward to a group': 'Forward to a group',
  'Copies messages that hold one of your words to a group.': 'Copies messages that hold one of your words to a group.',
  Words: 'Words',
  'Such as refund, broken, complaint': 'Such as refund, broken, complaint',
  Group: 'Group',
  'Its address, which ends in @g.us': 'Its address, which ends in @g.us',
  'Also from other groups': 'Also from other groups',
  'Order status': 'Order status',
  'Answers a message such as "order 123" with what your shop says about that order.':
    'Answers a message such as “order 123” with what your shop says about that order.',
  'Address to ask': 'Address to ask',
  'Such as https://shop.example/status/{number}. Its answer is a plain text for the customer.':
    'The page of your shop that knows the order. Its answer, a plain text, goes to the customer.',
  'Word before the number': 'Word before the number',
  '"order" when you leave this empty': 'It is “order” when you leave this empty.',
  Token: 'Token',
  'Sent as Authorization: Bearer': 'Your shop sees by it that Wigwag asks. It is sent as a Bearer token.',
  'Answer when there is no such order': 'Answer when there is no such order',
};
const own = (text: string) => OURS[text] ?? text;
const mayChange = () => may('admin') && !playground();
const nameOf = (device: string | null) => (device ? (devices.find((d) => d.id === device)?.name ?? device) : 'All numbers');
const wordsOf = (all: Scope[]) =>
  MAY.filter(([scope]) => all.includes(scope))
    .map(([, word]) => word)
    .join(', ');
const waits = (one: Plugin) => one.waits_for.map((name) => own((one.fields ?? []).find((f) => f.name === name)?.label ?? name)).join(', ');
/** Whether a file says that it is the plugin `id`. The gateway reads it properly afterwards. */
const says = (source: string, name: string) => new RegExp(`\\bid["']?\\s*:\\s*["'\`]${name}["'\`]`).test(source);

const State = (p: { of: Plugin }) => (
  <Switch fallback={<span class="tag good">Works</span>}>
    <Match when={p.of.paused_because}>
      <span class="tag bad">Paused by itself</span>
    </Match>
    <Match when={p.of.paused}>
      <span class="tag">Paused</span>
    </Match>
    <Match when={p.of.waits_for.length}>
      <span class="tag ask">Needs settings</span>
    </Match>
  </Switch>
);

/** The number and the permissions, which are the same for each way in. */
const reach = (was?: Plugin) => {
  const [device, setDevice] = createSignal(was ? (was.device ?? '*') : id() || '*');
  const [scopes, setScopes] = createSignal<Scope[]>(was?.permissions ?? ['read', 'send']);
  const Where = () => (
    <Field label="Number" hint="It hears only what comes in on this number, and writes only from it.">
      <select class="in" name="device" onChange={(e) => setDevice(e.currentTarget.value)}>
        <For each={devices}>
          {(d) => (
            <option value={d.id} selected={d.id === device()}>
              {d.name ?? d.id}
            </option>
          )}
        </For>
        <option value="*" selected={device() === '*'}>
          All numbers, also those that come later
        </option>
      </select>
    </Field>
  );
  const What = () => (
    <Fold title="What it may do" now={wordsOf(scopes()) || 'Nothing yet'}>
      <div class="ticks">
        <For each={MAY}>
          {([scope, word, hint]) => (
            <Tick
              on={scopes().includes(scope)}
              set={(on) => setScopes(on ? [...scopes(), scope] : scopes().filter((x) => x !== scope))}
              label={word}
              hint={hint}
            />
          )}
        </For>
      </div>
    </Fold>
  );
  const wish = () => {
    if (!scopes().length) throw miss('device', 'Tick at least one thing that it may do.');
    return { device: device(), permissions: scopes() };
  };
  return { Where, What, wish };
};

/** The settings of a plugin as fields, made from what it says about them. */
const settingsOf = (head: PluginHead, was?: Plugin) => {
  const fields = head.fields ?? [];
  const first = (f: PluginField) => {
    const value = was?.settings[f.name];
    if (f.kind === 'yes_no') return value === true;
    if (value !== undefined && value !== null && f.kind !== 'secret') return String(value);
    return !was && f.name === 'zone' ? Intl.DateTimeFormat().resolvedOptions().timeZone : '';
  };
  const [typed, setTyped] = createSignal<Record<string, string | boolean>>(Object.fromEntries(fields.map((f) => [f.name, first(f)])));
  const [gone, setGone] = createSignal<string[]>([]);
  const put = (name: string, value: string | boolean) => setTyped({ ...typed(), [name]: value });
  const stored = (f: PluginField) => !!was?.secrets.includes(f.name);
  const hint = (f: PluginField): JSX.Element => (
    <>
      {f.about ? own(f.about) : ''}
      <Show when={stored(f)}> One is stored and never shown again. Empty keeps it.</Show>
      <Show when={!f.must && !f.about && !stored(f)}>You can leave this empty.</Show>
    </>
  );
  const One = (p: { f: PluginField }) => {
    const text = (e: { currentTarget: HTMLInputElement | HTMLSelectElement }) => put(p.f.name, e.currentTarget.value);
    return (
      <Show
        when={p.f.kind !== 'yes_no'}
        fallback={
          <Tick
            on={typed()[p.f.name] === true}
            set={(on) => put(p.f.name, on)}
            label={own(p.f.label)}
            hint={p.f.about ? own(p.f.about) : undefined}
          />
        }
      >
        <Field label={own(p.f.label)} hint={hint(p.f)}>
          <Show
            when={p.f.kind === 'choice'}
            fallback={
              <input
                class="in"
                name={`set-${p.f.name}`}
                type={p.f.kind === 'secret' ? 'password' : p.f.kind === 'number' ? 'number' : 'text'}
                step="any"
                autocomplete={p.f.kind === 'secret' ? 'new-password' : 'off'}
                value={String(typed()[p.f.name])}
                onInput={text}
              />
            }
          >
            <select class="in" name={`set-${p.f.name}`} onChange={text}>
              <option value="">Not chosen</option>
              <For each={p.f.choices}>
                {(choice) => (
                  <option value={choice} selected={typed()[p.f.name] === choice}>
                    {choice}
                  </option>
                )}
              </For>
            </select>
          </Show>
        </Field>
        <Show when={stored(p.f) && !p.f.must}>
          <Tick
            on={gone().includes(p.f.name)}
            set={(on) => setGone(on ? [...gone(), p.f.name] : gone().filter((x) => x !== p.f.name))}
            label="Take the stored one away"
          />
        </Show>
      </Show>
    );
  };
  /** Only what is filled in when it is new. Later `null` takes a value away, and a secret that is not sent stays. */
  const wish = () => {
    const all: Record<string, unknown> = {};
    for (const f of fields) {
      const value = typed()[f.name];
      const text = typeof value === 'string' ? value.trim() : '';
      if (f.kind === 'yes_no') all[f.name] = value;
      else if (text) all[f.name] = f.kind === 'number' ? Number(text) : text;
      else if (f.must && !stored(f)) throw miss(`set-${f.name}`, 'It cannot work without this.');
      else if (was && (f.kind !== 'secret' || gone().includes(f.name))) all[f.name] = null;
    }
    return all;
  };
  return { Fields: () => <For each={fields}>{(f) => <One f={f} />}</For>, wish };
};

/** Installs `head` from the catalog, or changes the plugin `was`. */
const SettingsSheet = (p: { head: PluginHead; was?: Plugin; onClose: () => void; done: (kept: Plugin) => void | Promise<void> }) => {
  const settings = settingsOf(p.head, p.was);
  const { Where, What, wish } = reach(p.was);
  const save = async () => {
    const all = { settings: settings.wish(), ...wish() };
    const kept = p.was
      ? await ask('PATCH /plugins/{id}', { id: p.was.id, ...all })
      : await ask('POST /plugins', { from: p.head.id, ...all });
    // First the new address: a sheet that closes before it goes one step back in the history, and that would win.
    await p.done(kept);
    p.onClose();
  };
  return (
    <Sheet
      title={p.was ? 'Settings of the plugin' : `Install “${own(p.head.name)}”`}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          {p.was ? 'Save' : 'Install'}
        </Act>
      }
    >
      <div class="form">
        <p>{own(p.head.about)}</p>
        <Where />
        <settings.Fields />
        <div class="folds">
          <What />
        </div>
      </div>
    </Sheet>
  );
};

/** A file of one's own: a new plugin, or a newer version of `was`. */
const FileSheet = (p: { was?: Plugin; all: Plugin[]; onClose: () => void; done: (kept: Plugin) => void | Promise<void> }) => {
  const [file, setFile] = createSignal<File>();
  const { Where, What, wish } = reach();
  const save = async () => {
    const source = await file()?.text();
    if (!source) throw miss('file', 'Choose the file of the plugin.');
    if (p.was && !says(source, p.was.id)) throw miss('file', `This file is another plugin. A new version has the id “${p.was.id}”.`);
    const there = !p.was && p.all.find((one) => says(source, one.id));
    if (there) throw miss('file', `“${own(there.name)}” is installed already. Open it there and choose “New version”.`);
    const kept = await ask('POST /plugins', { source, ...(p.was ? {} : wish()) });
    // First the new address: a sheet that closes before it goes one step back in the history, and that would win.
    await p.done(kept);
    p.onClose();
  };
  return (
    <Sheet
      title={p.was ? 'New version' : 'Install a file of your own'}
      onClose={p.onClose}
      foot={
        <Act class="go" run={save}>
          Install
        </Act>
      }
    >
      <div class="form">
        <Note kind="ask">
          {p.was
            ? 'The file is a program. It gets the number and the permissions that the plugin has now. Take only a file you trust.'
            : 'The file is a program. It gets the permissions you choose here and uses them without asking again. Take only a file you trust.'}
        </Note>
        <Field label="File" hint="One JavaScript file of at most 256 KB.">
          <input
            class="in"
            name="file"
            type="file"
            accept=".js,.mjs,text/javascript"
            onChange={(e) => setFile(e.currentTarget.files?.[0])}
          />
        </Field>
        <Show when={!p.was} fallback={<p class="quiet small">Its settings stay. If Wigwag had paused it, it goes on.</p>}>
          <Where />
          <div class="folds">
            <What />
          </div>
          <p class="quiet small">You fill in its settings after this.</p>
        </Show>
      </div>
    </Sheet>
  );
};

const Values = (p: { of: Plugin }) => {
  const said = (f: PluginField) => {
    if (f.kind === 'secret') return p.of.secrets.includes(f.name) ? 'Stored, and never shown again' : 'Not filled in';
    const value = p.of.settings[f.name];
    if (f.kind === 'yes_no') return value === true ? 'Yes' : 'No';
    return value === undefined || value === null || value === '' ? 'Not filled in' : String(value);
  };
  return (
    <dl class="facts">
      <For each={p.of.fields}>
        {(f) => (
          <div>
            <dt>{own(f.label)}</dt>
            <dd dir="auto">{said(f)}</dd>
          </div>
        )}
      </For>
      <div>
        <dt>Number</dt>
        <dd>{nameOf(p.of.device)}</dd>
      </div>
      <div>
        <dt>What it may do</dt>
        <dd>{wordsOf(p.of.permissions)}</dd>
      </div>
      <div>
        <dt>Starts at</dt>
        <dd>
          <code>{p.of.events.join(', ')}</code>
        </dd>
      </div>
      <div>
        <dt>Version</dt>
        <dd>{p.of.version}</dd>
      </div>
    </dl>
  );
};

const Page = (p: { one: Plugin; all: Plugin[]; newest?: string; changed: () => Promise<void> }) => {
  const [open, setOpen] = createSignal<'settings' | 'file'>();
  const [missed, setMissed] = createSignal(0);
  const log = reading<PluginLine & { id: number }>(
    async () => {
      const { lines, dropped } = await ask('GET /plugins/{id}/log', { id: p.one.id }, { quiet: true });
      setMissed(dropped);
      return lines.map((line, i) => ({ ...line, id: i })).reverse();
    },
    () => p.one.id,
    (e) => e.event.startsWith('message'),
  );
  const pause = (paused: boolean) => async () => {
    await ask('PATCH /plugins/{id}', { id: p.one.id, paused });
    await p.changed();
    tell(paused ? 'It is paused.' : 'It goes on with the next event.');
  };
  const renew = async () => {
    await ask('POST /plugins', { from: p.one.id });
    await Promise.all([p.changed(), log.read()]);
    tell('The new version is installed.');
  };
  const drop = async () => {
    if (
      !(await sure(
        `Delete “${own(p.one.name)}”?`,
        'It stops at once. Its settings and everything it kept are deleted too. This cannot be undone.',
        'Delete',
      ))
    )
      return;
    await ask('DELETE /plugins/{id}', { id: p.one.id });
    await p.changed();
    go(href('plugins'), true);
    tell('The plugin is deleted.');
  };
  const GoOn = () => (
    <Show when={mayChange()}>
      <div class="row">
        <Act icon="play" run={pause(false)}>
          Go on
        </Act>
      </div>
    </Show>
  );
  return (
    <div class="page">
      <div>
        <button type="button" class="up" onClick={() => back(href('plugins'))}>
          <Icon name="left" size={18} />
          Plugins
        </button>
      </div>
      <Head title={own(p.one.name)} about={own(p.one.about)}>
        <Show when={mayChange()}>
          <button type="button" class="btn" onClick={() => setOpen('settings')}>
            Settings
          </button>
          <Show when={!p.one.paused}>
            <Act icon="pause" run={pause(true)}>
              Pause
            </Act>
          </Show>
          <Menu label="More for this plugin" button={() => <Icon name="more" />}>
            <button type="button" onClick={() => setOpen('file')}>
              <Icon name="plus" size={18} />
              New version
            </button>
            <button type="button" class="no" onClick={drop}>
              <Icon name="trash" size={18} />
              Delete
            </button>
          </Menu>
        </Show>
      </Head>
      <Switch fallback={<Note kind="good">It works. It starts by itself at each event it waits for.</Note>}>
        <Match when={p.one.paused_because}>
          {(why) => (
            <Note kind="bad">
              <b>Wigwag paused it.</b> {why()}
              <GoOn />
            </Note>
          )}
        </Match>
        <Match when={p.one.paused}>
          <Note kind="ask">
            You paused it. What comes in now is not answered later.
            <GoOn />
          </Note>
        </Match>
        <Match when={p.one.waits_for.length}>
          <Note kind="ask">
            It does nothing yet, because this is not filled in: {waits(p.one)}
            <Show when={mayChange()}>
              <div class="row">
                <button type="button" class="btn" onClick={() => setOpen('settings')}>
                  Fill it in
                </button>
              </div>
            </Show>
          </Note>
        </Match>
        <Match when={p.one.last_error}>
          {(why) => (
            <Note>
              It works, but it failed once {inText(p.one.last_error_at ?? 0)}: {why()}
            </Note>
          )}
        </Match>
      </Switch>
      <Show when={mayChange() && p.newest && p.newest !== p.one.version && p.newest}>
        {(version) => (
          <Note>
            Wigwag comes with version {version()} of it. The settings stay.
            <div class="row">
              <Act run={renew}>Install the new version</Act>
            </div>
          </Note>
        )}
      </Show>
      <section class="plug">
        <h2>Settings</h2>
        <Values of={p.one} />
      </section>
      <section class="plug">
        <h2>Log</h2>
        <Show when={missed()}>
          <Note kind="ask">It was too slow, so it never saw some events. Missed since Wigwag started: {count(missed())}</Note>
        </Show>
        <Listing of={log} high={32} empty={<p class="quiet">It has written nothing since Wigwag started.</p>}>
          <p class="quiet small">The newest line is at the top. Only the last 50 stay, until Wigwag starts again.</p>
          <ol class="wrote">
            <For each={log.all}>
              {(line) => (
                <li>
                  <time class="quiet small num">{moment(line.at)}</time>
                  <code dir="auto">{line.text}</code>
                </li>
              )}
            </For>
          </ol>
        </Listing>
      </section>
      <Show when={open() === 'settings'}>
        <SettingsSheet
          head={p.one}
          was={p.one}
          onClose={() => setOpen()}
          done={() => {
            tell('The settings are saved.');
            void p.changed();
          }}
        />
      </Show>
      <Show when={open() === 'file'}>
        <FileSheet
          was={p.one}
          all={p.all}
          onClose={() => setOpen()}
          done={() => {
            tell('The new version is installed.');
            void Promise.all([p.changed(), log.read()]);
          }}
        />
      </Show>
    </div>
  );
};

export const Plugins = () => {
  const [adding, setAdding] = createSignal<PluginHead | 'file'>();
  const list = reading<Plugin>(
    () => ask('GET /plugins', {}, { quiet: true }),
    () => '',
    (e) => e.event.startsWith('message'),
  );
  const catalog = reading<PluginHead>(
    () => ask('GET /plugins/catalog', {}, { quiet: true }),
    () => '',
  );
  const one = () => list.all.find((x) => x.id === parts()[1]);
  const left = () => (list.state() === 'here' ? catalog.all.filter((x) => !list.all.some((has) => has.id === x.id)) : []);
  const All = () => (
    <div class="page">
      <Head
        title="Plugins"
        about="A plugin does one job by itself when a message comes in. It runs inside Wigwag, so it needs no other server."
      />
      <Show when={!mayChange()}>
        <Note>
          {playground()
            ? 'Here you can see what there is. On a Wigwag of your own you can install it.'
            : 'You can look here. To install or change a plugin, sign in with a key that may do everything of the server.'}
        </Note>
      </Show>
      <Listing of={list} high={72} empty={null}>
        <section class="plug">
          <h2>Installed</h2>
          <ul class="rows">
            <For each={list.all}>
              {(x) => (
                <li>
                  <a class="cells rule" href={href('plugins', x.id)}>
                    <div>
                      <b>{own(x.name)}</b>
                      <p class="small">{own(x.about)}</p>
                      <p class="quiet small">{nameOf(x.device)}</p>
                      <Show when={x.paused_because || (!x.paused && !x.waits_for.length && x.last_error)}>
                        {(why) => <p class="bad small">{why()}</p>}
                      </Show>
                      <Show when={!x.paused && x.waits_for.length}>
                        <p class="small">Not filled in: {waits(x)}</p>
                      </Show>
                    </div>
                    <State of={x} />
                  </a>
                </li>
              )}
            </For>
          </ul>
        </section>
      </Listing>
      <Show when={list.state() === 'here'}>
        <Listing of={catalog} high={72} empty={null}>
          <Show when={left().length}>
            <section class="plug">
              <h2>Ready to install</h2>
              <ul class="rows">
                <For each={left()}>
                  {(x) => (
                    <li class="cells rule">
                      <div>
                        <b>{own(x.name)}</b>
                        <p class="small">{own(x.about)}</p>
                      </div>
                      <Show when={mayChange()}>
                        <button type="button" class="btn" aria-label={`Install “${own(x.name)}”`} onClick={() => setAdding(x)}>
                          Install
                        </button>
                      </Show>
                    </li>
                  )}
                </For>
              </ul>
            </section>
          </Show>
        </Listing>
        <Show when={mayChange()}>
          <section class="plug">
            <h2>Your own</h2>
            <p class="quiet">Whoever writes JavaScript can make a plugin. It is one file.</p>
            <div class="row">
              <button type="button" class="btn" onClick={() => setAdding('file')}>
                Install a file
              </button>
            </div>
          </section>
        </Show>
      </Show>
    </div>
  );
  const added = async (kept: Plugin) => {
    await list.read();
    go(href('plugins', kept.id));
    tell('The plugin is installed.');
  };
  return (
    <>
      <Show when={parts()[1]} fallback={<All />}>
        <Show
          when={one()}
          fallback={
            <div class="page">
              <Listing of={list} empty={<Gone />}>
                <Gone />
              </Listing>
            </div>
          }
        >
          {(x) => <Page one={x()} all={list.all} newest={catalog.all.find((c) => c.id === x().id)?.version} changed={list.read} />}
        </Show>
      </Show>
      <Show when={adding()} keyed>
        {(what) =>
          what === 'file' ? (
            <FileSheet all={list.all} onClose={() => setAdding()} done={added} />
          ) : (
            <SettingsSheet head={what} onClose={() => setAdding()} done={added} />
          )
        }
      </Show>
    </>
  );
};

const Gone = () => (
  <Empty icon="plug" title="This plugin is not installed">
    <a class="btn" href={href('plugins')}>
      See all plugins
    </a>
  </Empty>
);

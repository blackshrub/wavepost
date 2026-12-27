// Running the server: the settings it starts with, the proxies that numbers share, and who did what.
import { createResource, createSignal, For, onCleanup, Show } from 'solid-js';
import { createStore } from 'solid-js/store';
import { ask, miss, Refusal } from '../api';
import { devices, helpAt } from '../state';
import type { Active, Entry, Listed } from '../types';
import { Icon } from '../ui/icons';
import { Act, Field, Fold, Menu, Note, Sheet, sure, Tick, tell, wrong } from '../ui/parts';
import { nameOf } from '../ui/shell';
import { count, many, moment } from '../words';
import { tried } from './record';

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
/** When the program began, in seconds. It says for how long it runs. */
const began = async () => Date.now() / 1000 - (await ask('GET /server/metrics', {}, { quiet: true })).uptime_seconds;

const [waits, setWaits] = createSignal(false);
/** Asks for something after which the program starts again, and comes back when the new one answers. */
const over = async (work: () => Promise<unknown>, minutes = 1.5) => {
  const before = await began();
  await work();
  for (const until = Date.now() + minutes * 60_000; Date.now() < until; ) {
    await pause(400);
    const now = await began().catch(() => undefined);
    // Its clock counts whole seconds.
    if (now !== undefined && now > before + 1) {
      setWaits(false);
      return;
    }
  }
  throw new Error('WavePost does not start again. Look where you start it, for example with “docker logs”.');
};
export const restart = async () => {
  await over(() => ask('POST /server/restart', {}));
  tell('WavePost started again.');
};
const [installing, setInstalling] = createSignal<string>();

export { installing };
/** Installs the newest version. The page belongs to the version before, so it is loaded once more. */
export const install = async (version: string) => {
  const yes = await sure(
    `Update to WavePost ${version}?`,
    'The new version first opens a copy of your data. Then your numbers are away for a few seconds and stay linked. If it does not start, this version goes on.',
    'Update',
    false,
    'Not now',
  );
  if (!yes) return;
  setInstalling(version);
  try {
    await over(async () => {
      // Something between the page and WavePost may not wait that long. The work goes on without it.
      await ask('POST /server/update', {}).catch((e) => {
        if (!(e instanceof Refusal) || !['UNKNOWN', 'NO_CONNECTION'].includes(e.code)) throw e;
      });
    }, 15);
  } finally {
    setInstalling();
  }
  if ((await ask('GET /server', {}, { quiet: true })).version === version) location.reload();
  else throw new Error(`WavePost ${version} did not start here, so the version before goes on. Nothing was lost.`);
};
const askFirst = async () => {
  const yes = await sure(
    'Start WavePost again?',
    'Your numbers are back within seconds. What waits to be sent is kept.',
    'Start again',
    false,
    'Not now',
  );
  if (yes) await restart();
};

export type Changing = { name?: string; value?: string };
/** One setting, checked by the server before it is kept. */
export const ChangeSetting = (p: { of: Changing; onClose: () => void; done: () => void }) => {
  let form!: HTMLFormElement;
  const said = (name: string) => (form.elements.namedItem(name) as HTMLInputElement).value.trim();
  const save = async (now: boolean) => {
    const name = p.of.name ?? said('name').toUpperCase();
    if (!name) throw miss('name', 'Write the name of the setting.');
    try {
      await ask('PATCH /server/settings', { settings: { [name]: said('value') || null } });
    } catch (e) {
      if (!(e instanceof Refusal) || !e.code.startsWith('SETTING_')) throw e;
      throw miss(e.code === 'SETTING_UNKNOWN' && !p.of.name ? 'name' : 'value', e.message);
    }
    setWaits(true);
    if (now) await restart();
    else tell('Kept. It counts when WavePost starts again.');
    p.onClose();
    p.done();
  };
  return (
    <Sheet
      title={p.of.name ? 'Change a setting' : 'Add a setting'}
      onClose={p.onClose}
      foot={
        <>
          <Act class="go" run={() => save(true)}>
            Save and start again
          </Act>
          <Act run={() => save(false)}>Only save</Act>
        </>
      }
    >
      <form class="form" ref={form} onSubmit={(e) => e.preventDefault()}>
        <Show
          when={!p.of.name}
          fallback={
            <p>
              <code>{p.of.name}</code>
            </p>
          }
        >
          <Field
            label="Setting"
            hint={
              <a href={helpAt('https://github.com/blackshrub/wavepost#settings')} target="_blank" rel="noreferrer">
                Every setting there is
              </a>
            }
          >
            <input class="in mono" name="name" autocomplete="off" spellcheck={false} placeholder="WAVEPOST_KEEP_FILES_DAYS" />
          </Field>
        </Show>
        <Field label="Value" hint="Leave it empty to go back to what WavePost does by itself.">
          <input class="in mono" name="value" autocomplete="off" spellcheck={false} value={p.of.value ?? ''} />
        </Field>
        <p class="hint">
          WavePost checks it first, and keeps nothing that it could not start with. While it starts again, your numbers are away for a few
          seconds.
        </p>
      </form>
    </Sheet>
  );
};

export const StartSettings = (p: { of: Active[]; change: (what: Changing) => void }) => (
  <Fold
    title="Startup settings"
    now={
      waits() ? 'A change waits until WavePost starts again' : p.of.length ? `${count(p.of.length)} set by you` : 'All at their defaults'
    }
    open={waits()}
  >
    <Show when={waits()}>
      <Note kind="ask">
        <b>A change waits.</b> It counts when WavePost starts again.
      </Note>
    </Show>
    <Show when={p.of.length}>
      <dl class="facts set">
        <For each={p.of}>
          {(s) => (
            <div>
              <dt class="mono">{s.name}</dt>
              <dd class="with">
                <span>{s.value ?? <span class="quiet">Set, and not shown</span>}</span>
                <Show when={s.from === 'file'}>
                  <button
                    type="button"
                    class="btn small"
                    aria-label={`Change ${s.name}`}
                    onClick={() => p.change({ name: s.name, value: s.value ?? '' })}
                  >
                    Change
                  </button>
                </Show>
              </dd>
            </div>
          )}
        </For>
      </dl>
    </Show>
    <Show when={p.of.some((s) => s.from !== 'file')}>
      <p class="hint">Those without a button are set where WavePost is started, such as its compose file. Change them there.</p>
    </Show>
    <div class="row">
      <button type="button" class="btn" onClick={() => p.change({})}>
        Add a setting
      </button>
      <Act icon="again" run={askFirst}>
        Start WavePost again
      </Act>
    </div>
  </Fold>
);

const named = (id: string) => {
  const found = devices.find((d) => d.id === id);
  return found ? nameOf(found) : id;
};

export const Proxies = () => {
  const [list, { mutate, refetch }] = createResource(() => ask('GET /proxies', {}, { quiet: true }).catch(() => undefined));
  const [open, setOpen] = createSignal<{ is?: Listed }>();
  const [said, setSaid] = createStore<Record<string, string | undefined>>({});
  let form!: HTMLFormElement;
  const now = () => {
    const all = list();
    if (!all) return list.loading ? 'Reading' : 'This could not be read';
    return all.length ? many(all.length, 'proxy', 'proxies') : 'None. Numbers go out from this server';
  };
  const save = async () => {
    const address = (form.elements.namedItem('address') as HTMLInputElement).value.trim();
    if (!address) throw miss('address', 'Write the address of the proxy.');
    const most = Number((form.elements.namedItem('most') as HTMLInputElement).value) || undefined;
    const old = open()?.is;
    await (old ? ask('PUT /proxies/{proxy}', { proxy: old.id, address, most }) : ask('POST /proxies', { address, most }));
    setOpen();
    await refetch();
    tell(old ? 'Changed. Its numbers move to the new address.' : 'Added. Numbers without a proxy of their own use it.');
  };
  const test = async (one: Listed) => {
    setSaid(one.id, 'Trying');
    try {
      setSaid(one.id, tried(await ask('POST /proxies/{proxy}/test', { proxy: one.id })));
    } catch (e) {
      setSaid(one.id, undefined);
      wrong(e);
    }
  };
  const remove = async (one: Listed) => {
    const moves = one.devices.length ? `${many(one.devices.length, 'number')} will go out another way.` : 'No number uses it now.';
    if (!(await sure(`Remove ${one.address}?`, moves, 'Remove'))) return;
    await ask('DELETE /proxies/{proxy}', { proxy: one.id });
    mutate((all) => all?.filter((l) => l.id !== one.id));
    tell('Removed.');
  };
  return (
    <Fold title="Shared proxies" now={now()}>
      <p class="hint">Numbers without a proxy of their own are spread over these. A number keeps the one it has.</p>
      <Show when={list()?.length}>
        <ul class="people team">
          <For each={list()}>
            {(one) => (
              <li>
                <span class="names">
                  <span class="mono cut">{one.address}</span>
                  <small class="quiet">
                    {said[one.id] ??
                      [
                        one.devices.length ? `Used by ${one.devices.map(named).join(', ')}` : 'Not used yet',
                        one.most && `${many(one.most, 'number')} at most`,
                      ]
                        .filter(Boolean)
                        .join(', ')}
                  </small>
                </span>
                <Menu label={`More for ${one.address}`} button={() => <Icon name="more" />}>
                  <button type="button" onClick={() => void test(one)}>
                    <Icon name="again" />
                    Try it
                  </button>
                  <Show when={!one.from_environment}>
                    <button type="button" onClick={() => setOpen({ is: one })}>
                      <Icon name="edit" />
                      Change
                    </button>
                    <button type="button" class="no" onClick={() => remove(one).catch(wrong)}>
                      <Icon name="trash" />
                      Remove
                    </button>
                  </Show>
                </Menu>
              </li>
            )}
          </For>
        </ul>
      </Show>
      <div class="row">
        <button type="button" class="btn" onClick={() => setOpen({})}>
          Add a proxy
        </button>
      </div>
      <Show when={open()}>
        {(what) => (
          <Sheet
            title={what().is ? 'Change a proxy' : 'Add a proxy'}
            onClose={() => setOpen()}
            foot={
              <Act class="go" run={save}>
                {what().is ? 'Save' : 'Add'}
              </Act>
            }
          >
            <form class="form" ref={form} onSubmit={(e) => e.preventDefault()}>
              <Field
                label="Address"
                hint="Also http:// and https://. With a name and password: socks5://name:password@host:1080. They are kept and never shown again."
              >
                <input class="in mono" name="address" autocomplete="off" spellcheck={false} placeholder="socks5://host:1080" />
              </Field>
              <Field label="Numbers at most" hint="When every proxy is full, the emptiest one takes more. Empty means no limit.">
                <input class="in num" name="most" type="number" min="1" value={what().is?.most ?? ''} />
              </Field>
            </form>
          </Sheet>
        )}
      </Show>
    </Fold>
  );
};

/** Who did what in the last 90 days. It is read when somebody opens it. */
export const Deeds = () => {
  const [all, setAll] = createStore<{ is: Entry[] }>({ is: [] });
  const [next, setNext] = createSignal<number | null>();
  const [failed, setFailed] = createSignal(false);
  let turn = 0;
  const read = async (more = false) => {
    const mine = ++turn;
    const page = await ask(
      'GET /server/audit',
      { limit: 25, failed: failed() || undefined, before: more ? next() : undefined },
      { quiet: true },
    );
    if (mine !== turn) return;
    setAll('is', (had) => [...(more ? had : []), ...page.entries]);
    setNext(page.next_before);
  };
  let box!: HTMLDivElement;
  const seen = () => box.closest('details')?.open && read().catch(wrong);
  const ready = (el: HTMLDivElement) => {
    box = el;
    queueMicrotask(() => {
      const fold = el.closest('details');
      fold?.addEventListener('toggle', seen);
      onCleanup(() => fold?.removeEventListener('toggle', seen));
    });
  };
  return (
    <Fold title="Who did what" now="Every change of the last 90 days, by key">
      <div class="form" ref={ready}>
        <Tick on={failed()} set={(on) => (setFailed(on), void read().catch(wrong))} label="Only what was refused" />
        <Show when={next() !== undefined}>
          <Show when={all.is.length} fallback={<p class="hint">{failed() ? 'Nothing was refused.' : 'Nothing was changed yet.'}</p>}>
            <ol class="log">
              <For each={all.is}>
                {(e) => (
                  <li class={e.error ? 'bad' : ''}>
                    <span class="quiet small num">
                      {moment(e.at)} · {e.who}
                      {e.address ? ` · ${e.address}` : ''}
                    </span>
                    <span>
                      <code>{e.operation}</code>
                      {e.device ? ` on ${named(e.device)}` : ''}
                      {e.error ? `. Refused: ${e.error}` : ''}
                    </span>
                  </li>
                )}
              </For>
            </ol>
          </Show>
          <Show when={next()}>
            <div class="row">
              <Act run={() => read(true)}>Show older ones</Act>
            </div>
          </Show>
        </Show>
      </div>
    </Fold>
  );
};

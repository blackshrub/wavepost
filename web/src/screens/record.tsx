// What one number did, the way it goes out, and what went wrong with it.
import { createResource, createSignal, For, Show } from 'solid-js';
import { ask, miss } from '../api';
import { language } from '../phrase';
import { may } from '../state';
import type { Checked, Device, Line, ProxyInfo, Stats } from '../types';
import { Icon } from '../ui/icons';
import { Act, Field, Fold, Note, Tick, tell, wrong } from '../ui/parts';
import { count, dayOf, many, moment, titleOf } from '../words';

/** Warnings and errors, the newest first. */
export const Warnings = (p: { of: Line[] }) => (
  <ol class="log">
    <For each={p.of}>
      {(l) => (
        <li class={l.level === 'error' ? 'bad' : ''}>
          <span class="quiet small num">
            {moment(l.at)}
            {l.level === 'error' ? ' · error' : ''}
            {l.times > 1 ? ` · ${l.times} times` : ''}
          </span>
          <span>{l.text}</span>
        </li>
      )}
    </For>
  </ol>
);

const DAYS = 30;
/** Received below, sent on top of it, one column for each day. */
const Columns = (p: { of: Stats }) => {
  const [at, setAt] = createSignal<number>();
  const most = () => Math.max(1, ...p.of.times.map((t) => t.sent + t.received));
  const day = () => p.of.times[at() ?? -1];
  const last = () => p.of.times.length - 1;
  const part = (n: number) => `${(n / most()) * 100}%`;
  return (
    <div class="count">
      <p class="total num" aria-live="polite">
        <b>{day() ? dayOf(day().at) : `The last ${DAYS} days`}</b>
        <span class="received">{count(day()?.received ?? p.of.received)} received</span>
        <span class="sent">{count(day()?.sent ?? p.of.sent)} sent</span>
      </p>
      <div class="columns" aria-hidden="true" onPointerLeave={() => setAt()}>
        <For each={p.of.times}>
          {(t, n) => (
            <div classList={{ on: at() === n() }} onPointerEnter={() => setAt(n())} onPointerDown={() => setAt(n())}>
              <i class="sent" style={{ height: part(t.sent) }} />
              <i class="received" style={{ height: part(t.received) }} />
            </div>
          )}
        </For>
      </div>
      <p class="ends quiet small num" aria-hidden="true">
        <span>{p.of.times[0] && dayOf(p.of.times[0].at)}</span>
        <span>{many(most(), 'message')} on the busiest day</span>
        <span>{p.of.times[last()] && dayOf(p.of.times[last()].at)}</span>
      </p>
      <details class="door">
        <summary>
          <Icon name="right" size={18} />
          The same as a table
        </summary>
        <table class="days num">
          <thead>
            <tr>
              <th scope="col">Day</th>
              <th scope="col">Received</th>
              <th scope="col">Sent</th>
            </tr>
          </thead>
          <tbody>
            <For each={p.of.times.toReversed()}>
              {(t) => (
                <tr>
                  <th scope="row">{dayOf(t.at)}</th>
                  <td>{count(t.received)}</td>
                  <td>{count(t.sent)}</td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </details>
    </div>
  );
};

const Messages = (p: { device: string }) => {
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const [stats] = createResource(
    () => p.device,
    (device) =>
      ask('GET /devices/{device}/stats', { device, days: DAYS, time_zone: zone }, { quiet: true }).catch((e) => (e as Error).message),
  );
  const found = () => (typeof stats() === 'object' ? (stats() as Stats) : undefined);
  const none = () => found() && !found()!.sent && !found()!.received;
  const now = () => {
    const s = found();
    if (!s) return typeof stats() === 'string' ? 'This could not be read' : 'Counting';
    return none() ? `None in the last ${DAYS} days` : `${count(s.received)} received and ${count(s.sent)} sent in ${DAYS} days`;
  };
  return (
    <Fold title="Messages" now={now()}>
      <Show when={typeof stats() === 'string'}>
        <p>{stats() as string}</p>
      </Show>
      <Show when={none()}>
        <p class="hint">Each day gets a column here once messages come in or go out.</p>
      </Show>
      <Show when={!none() && found()}>
        {(s) => (
          <>
            <Columns of={s()} />
            <dl class="facts num">
              <div>
                <dt>Chats with a message</dt>
                <dd>{count(s().chats)}</dd>
              </div>
              <Show when={s().failed}>
                <div>
                  <dt>Not sent</dt>
                  <dd>{count(s().failed)}</dd>
                </div>
              </Show>
              <Show when={s().busiest.length}>
                <div>
                  <dt>Busiest chats</dt>
                  <dd>
                    <For each={s().busiest.slice(0, 3)}>
                      {(b) => (
                        <p class="with">
                          <span dir="auto">{titleOf(b)}</span>
                          <span class="quiet">{many(b.messages, 'message')}</span>
                        </p>
                      )}
                    </For>
                  </dd>
                </div>
              </Show>
            </dl>
          </>
        )}
      </Show>
    </Fold>
  );
};

/** The country in words, and the code when the browser does not know it. */
const land = (code: string) => {
  try {
    return new Intl.DisplayNames([language ?? 'en'], { type: 'region' }).of(code) ?? code;
  } catch {
    return code;
  }
};
export const tried = (c: Pick<Checked, 'reachable' | 'took_ms' | 'exit' | 'error'>) => {
  if (!c.reachable) return `WhatsApp cannot be reached this way. ${c.error ?? ''}`.trim();
  const from = c.exit ? `, from ${c.exit.address}${c.exit.country ? ` in ${land(c.exit.country)}` : ''}` : '';
  return `WhatsApp answered in ${count(c.took_ms)} ms${from}.`;
};

const OwnProxy = (p: { device: string }) => {
  let form!: HTMLFormElement;
  const [way, { mutate }] = createResource(
    () => p.device,
    (device) => ask('GET /devices/{device}/proxy', { device }, { quiet: true }).catch(() => undefined),
  );
  const [said, setSaid] = createSignal<Checked>();
  const address = () => (form.elements.namedItem('proxy') as HTMLInputElement).value.trim();
  const now = () => {
    const w = way();
    if (!w) return way.loading ? 'Reading' : 'This could not be read';
    if (w.direct) return 'None. It goes out from this server';
    if (w.proxy) return `Its own, ${w.proxy}`;
    return w.in_use ? `One of the shared list, ${w.in_use}` : 'None. It goes out from this server';
  };
  const change = async (proxy: string | null, word: string) => {
    const done: ProxyInfo = await ask('PUT /devices/{device}/proxy', { device: p.device, proxy });
    mutate(done);
    setSaid();
    form.reset();
    tell(done.reconnected ? `${word} The number connects again.` : word);
  };
  const save = () => {
    if (!address()) throw miss('proxy', 'Write the address of the proxy, such as socks5://host:1080.');
    return change(address(), 'Saved.');
  };
  const check = async () => {
    setSaid();
    setSaid(await ask('POST /devices/{device}/proxy/check', { device: p.device, proxy: address() || null }));
  };
  return (
    <Fold title="Proxy" now={now()}>
      <form class="form" ref={form} onSubmit={(e) => e.preventDefault()}>
        <Field
          label="A proxy only for this number"
          hint="Also http:// and https://. With a name and password: socks5://name:password@host:1080. They are kept and never shown again."
        >
          <input class="in mono" name="proxy" autocomplete="off" spellcheck={false} placeholder="socks5://host:1080" />
        </Field>
        <Show when={said()}>
          {(s) => (
            <Note kind={s().reachable ? 'good' : 'bad'}>
              <b>{s().through ?? 'Without a proxy'}</b> {tried(s())}
            </Note>
          )}
        </Show>
        <div class="row">
          <Act class="go" submit run={save}>
            Save
          </Act>
          <Act run={check}>Test the connection</Act>
        </div>
      </form>
      <Tick
        on={!!way()?.direct}
        set={(on) => change(on ? 'direct' : null, on ? 'It goes out without a proxy.' : 'It may use the shared list again.').catch(wrong)}
        label="Never use a proxy for this number"
        hint="Also when this server has a list that numbers share."
      />
      <Show when={way()?.proxy}>
        <div class="row">
          <Act class="no" run={() => change(null, 'Taken away.')}>
            Take its own proxy away
          </Act>
        </div>
      </Show>
    </Fold>
  );
};

const Troubles = (p: { device: string }) => {
  const [lines] = createResource(
    () => p.device,
    (device) => ask('GET /devices/{device}/log', { device }, { quiet: true }).catch(() => undefined),
  );
  const now = () => {
    const all = lines();
    if (!all) return lines.loading ? 'Reading' : 'This could not be read';
    return all.length
      ? `${count(all.length)} since this server started, the newest ${moment(all[0].at)}`
      : 'None since this server started';
  };
  return (
    <Fold title="Last warnings" now={now()}>
      <Show when={lines()?.length} fallback={<p class="hint">Problems with this number are listed here until WavePost restarts.</p>}>
        <Warnings of={lines()!} />
      </Show>
    </Fold>
  );
};

export const Record = (p: { of: Device }) => (
  <div class="folds">
    <Messages device={p.of.id} />
    <Show when={may('admin')}>
      <Show when={p.of.connection === 'phone'}>
        <OwnProxy device={p.of.id} />
      </Show>
      <Troubles device={p.of.id} />
    </Show>
  </div>
);

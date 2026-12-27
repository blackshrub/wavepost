// The server itself: whether it is well and up to date, what takes its space, what it warned about, and its settings.
import { createSignal, For, onCleanup, onMount, Show } from 'solid-js';
import { createStore, reconcile } from 'solid-js/store';
import { ask } from '../api';
import { onReturn } from '../live';
import { href } from '../route';
import { devices, may } from '../state';
import { save, table } from '../table';
import type { Active, Condition, Device, Line, Metrics, ServerInfo } from '../types';
import { Act, copy, Empty, Fold, Head, Waiting } from '../ui/parts';
import { doing, nameOf } from '../ui/shell';
import { count, inText, many, moment, phone } from '../words';
import { Checked, TITLES } from './health';

type All = { info: ServerInfo; health: Condition; use: Metrics; log: Line[]; settings: Active[] };
const GUIDE = 'https://github.com/blackshrub/wigwag/blob/main/docs/install.md#update';
/** What lets old things go by itself, with the line that turns it on. */
const GOES: [name: string, what: string][] = [
  ['WIGWAG_KEEP_FILES_DAYS', 'Files'],
  ['WIGWAG_KEEP_MESSAGES_DAYS', 'Messages'],
];
const TAKES: Record<string, string> = { database: 'Chats and messages', media: 'Files', sessions: 'Sign-in data of your numbers' };

/** In steps of 1024, the way the gateway says it. */
const size = (bytes: number) => {
  const steps: [number, string][] = [
    [2 ** 30, 'GB'],
    [2 ** 20, 'MB'],
    [2 ** 10, 'KB'],
  ];
  const [by, word] = steps.find(([by]) => bytes >= by) ?? [1, 'bytes'];
  const n = bytes / by;
  return `${n < 10 && by > 1 ? n.toFixed(1) : Math.round(n)} ${word}`;
};
const since = (seconds: number) =>
  seconds < 3600
    ? many(Math.max(1, Math.round(seconds / 60)), 'minute')
    : seconds < 172_800
      ? many(Math.round(seconds / 3600), 'hour')
      : many(Math.round(seconds / 86_400), 'day');

/** Of an address only the host, because the rest may hold a key. */
const host = (text: string) => text.replace(/(https?:\/\/)(?:[^@/\s]*@)?([^/\s?]+)\S*/g, '$1$2');
/** Where the log is, for whoever has to look beside this page. */
const Logs = () => (
  <>
    With Docker, <code>docker logs</code> and the name of the container shows the log. Without it, the log is in the window or the service
    that started Wigwag.
  </>
);
/** What somebody who helps needs to know. The names of the settings only, because an address may be private. */
const report = (a: All, silent: string) =>
  [
    ...(silent ? [`${silent} What follows is from then.`, ''] : []),
    `Wigwag ${a.info.version} on ${a.info.os} ${a.info.arch}, made for WhatsApp Web ${a.info.whatsapp_web_version}`,
    `Running for ${since(a.use.uptime_seconds)}. ${many(a.use.devices.length, 'number')}, ${a.use.devices.filter((d) => d.online).length} connected.`,
    `Requests: ${count(a.use.requests.answered)} answered, ${count(a.use.requests.refused)} refused, ${count(a.use.requests.failed)} failed.`,
    '',
    `Checked ${new Date().toISOString()}:`,
    ...a.health.facts.map((f) => `- ${TITLES[f.about] ?? f.about}: ${f.state}. ${host(f.text)}`),
    '',
    `Settings in use: ${a.settings.map((s) => s.name).join(', ') || 'none'}`,
    '',
    a.log.length ? 'Last warnings:' : 'No warnings since the start.',
    ...a.log
      .slice(0, 30)
      .map((l) => `- ${new Date(l.at * 1000).toISOString()} ${l.level}: ${host(l.text)}${l.times > 1 ? ` (${l.times} times)` : ''}`),
  ].join('\n');

const NUMBERS = ['id', 'name', 'phone', 'state', 'restricted_until', 'business', 'created_at'];
const numberRow = (d: Device) => {
  const time = (at?: number | null) => (at ? new Date(at * 1000).toISOString() : '');
  const digits = d.jid?.split(/[:@]/)[0];
  return [d.id, d.name, digits, d.state, time(d.restricted_until), d.is_business ? 'yes' : 'no', time(d.created_at)];
};
const linked = () => {
  const on = devices.filter((d) => d.state === 'logged_in').length;
  return devices.length ? `${on} of ${devices.length} connected` : 'None yet';
};

export const Server = () => {
  const [all, setAll] = createStore<{ is?: All }>({});
  const [wrong, setWrong] = createSignal('');
  const [at, setAt] = createSignal(0);
  const silent = () => (wrong() ? `No answer from the server since ${inText(at())}.` : '');
  const quiet = { quiet: true };
  const read = async () => {
    try {
      const [info, health, use, log, settings] = await Promise.all([
        ask('GET /server', {}, quiet),
        ask('GET /server/health', {}, quiet),
        ask('GET /server/metrics', {}, quiet),
        ask('GET /server/log', {}, quiet),
        ask('GET /server/settings', {}, quiet),
      ]);
      setAll('is', reconcile({ info, health, use, log, settings }, { key: 'about' }));
      setWrong('');
      setAt(Date.now() / 1000);
    } catch (e) {
      setWrong((e as Error).message);
    }
  };
  onMount(() => {
    if (!may('admin')) return;
    void read();
    const again = setInterval(() => document.visibilityState === 'visible' && read(), 15_000);
    onCleanup(() => clearInterval(again));
    onCleanup(onReturn(read));
  });
  return (
    <Show
      when={may('admin')}
      fallback={
        <Empty icon="key" title="Your key does not open this page">
          <p>It shows the settings and warnings of the whole server. Ask whoever runs it, or sign in with a key that may do everything.</p>
        </Empty>
      }
    >
      <Show
        when={all.is}
        fallback={
          <Show when={wrong()} fallback={<Waiting rows={4} high={64} />}>
            <div class="page narrow">
              <Head title="This server" />
              <Empty icon="warn" title="This could not be read">
                <p>{wrong()}</p>
                <p>
                  <Logs />
                </p>
                <Act run={read} icon="again">
                  Try again
                </Act>
              </Empty>
            </div>
          </Show>
        }
      >
        {(a) => {
          const sys = () => a().use.system;
          const taken = () => Object.values(sys().folders).reduce((sum, n) => sum + n, 0);
          return (
            <div class="page narrow">
              <Head
                title="This server"
                about={`Wigwag ${a().info.version}${wrong() ? '' : `, running for ${since(a().use.uptime_seconds)}`}.`}
              >
                <Act
                  icon="copy"
                  title="Version, health and last warnings as text, without the values of your settings"
                  run={() => copy(report(a(), silent()), 'Copied. It holds no messages, phone numbers or keys.')}
                >
                  Copy details for support
                </Act>
              </Head>
              <Checked
                facts={a().health.facts}
                good={a().info.update_checked_at ? 'This is the newest version.' : 'Nothing needs you.'}
                old={
                  wrong() && (
                    <>
                      <b>{silent()}</b> What you see below is from then. <Logs />
                      <p class="row">
                        <Act run={read} icon="again">
                          Try again
                        </Act>
                      </p>
                    </>
                  )
                }
              >
                <Show when={a().info.update}>
                  {(update) => (
                    <p class="row">
                      <a class="btn" href={update().page} target="_blank" rel="noreferrer">
                        What is new in {update().version}
                      </a>
                      <a class="btn go" href={GUIDE} target="_blank" rel="noreferrer">
                        How to update
                      </a>
                    </p>
                  )}
                </Show>
              </Checked>
              <div class="folds">
                <Fold title="Disk space" now={`Wigwag uses ${size(taken())}. ${size(sys().disk_free_bytes)} is free.`}>
                  <dl class="facts num">
                    <For each={Object.entries(TAKES)}>
                      {([name, word]) => (
                        <div>
                          <dt>{word}</dt>
                          <dd>{size(sys().folders[name] ?? 0)}</dd>
                        </div>
                      )}
                    </For>
                    <div>
                      <dt>Free on this disk</dt>
                      <dd>
                        {size(sys().disk_free_bytes)} of {size(sys().disk_total_bytes)}
                      </dd>
                    </div>
                  </dl>
                  <For each={GOES}>
                    {([name, what]) => (
                      <Show
                        when={a().settings.find((s) => s.name === name)?.value}
                        fallback={
                          <div class="keep">
                            <p>
                              <b>{what} stay until you say otherwise.</b> To let them go after 30 days, add this line to{' '}
                              <code>settings.env</code> in the data folder and start Wigwag again.
                            </p>
                            <div class="row">
                              <code>{name}=30</code>
                              <Act icon="copy" run={() => copy(`${name}=30`)}>
                                Copy
                              </Act>
                            </div>
                          </div>
                        }
                      >
                        {(days) => (
                          <p>
                            <b>{what} go after</b> {many(Number(days()), 'day')}.
                          </p>
                        )}
                      </Show>
                    )}
                  </For>
                </Fold>
                <Fold title="Numbers" now={linked()}>
                  <Show when={devices.length} fallback={<p class="hint">No number is linked yet.</p>}>
                    <ul class="people">
                      <For each={devices}>
                        {(d) => (
                          <li>
                            <span class="names">
                              <a class="cut" href={href('n', d.id, 'number')}>
                                {nameOf(d)}
                              </a>
                              <small class="cut quiet num">{d.jid ? phone(d.jid) : d.id}</small>
                            </span>
                            <span class={`small ${doing(d).kind || 'quiet'}`}>{doing(d).text}</span>
                          </li>
                        )}
                      </For>
                    </ul>
                    <div class="row">
                      <Act icon="down2" run={() => save('numbers.csv', table(NUMBERS, devices.map(numberRow)), 'text/csv')}>
                        Save the list as a file
                      </Act>
                      <span class="hint">CSV, for a spreadsheet.</span>
                    </div>
                  </Show>
                </Fold>
                <Fold
                  title="Last warnings"
                  now={a().log.length ? `${a().log.length} since the start, the newest ${inText(a().log[0].at)}` : 'None since the start'}
                >
                  <Show when={a().log.length} fallback={<p class="hint">Problems are listed here until Wigwag restarts.</p>}>
                    <ol class="log">
                      <For each={a().log}>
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
                  </Show>
                </Fold>
                <Fold
                  title="Startup settings"
                  now={
                    a().settings.length
                      ? `Only to read here. ${a().settings.length} set by you`
                      : 'Only to read here. All at their defaults'
                  }
                >
                  <Show when={a().settings.length}>
                    <dl class="facts set">
                      <For each={a().settings}>
                        {(s) => (
                          <div>
                            <dt class="mono">{s.name}</dt>
                            <dd>
                              {s.value ?? <span class="quiet">Set, and not shown</span>}
                              <Show when={s.from === 'file'}>
                                <span class="quiet small"> from a file</span>
                              </Show>
                            </dd>
                          </div>
                        )}
                      </For>
                    </dl>
                  </Show>
                  <p class="hint">
                    They cannot be changed here, because Wigwag reads them when it starts. Change them where you start it, or in{' '}
                    <code>settings.env</code> in the data folder.{' '}
                    <a href="https://github.com/blackshrub/wigwag#settings" target="_blank" rel="noreferrer">
                      Every setting there is
                    </a>
                  </p>
                </Fold>
              </div>
            </div>
          );
        }}
      </Show>
    </Show>
  );
};

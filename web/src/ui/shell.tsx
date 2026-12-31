// The frame around every screen: which number, where to go, and whether we still hear the gateway.
import { createEffect, createSignal, For, type JSX, type ParentProps, Show } from 'solid-js';
import { failures, followFailures } from '../failures';
import { connected } from '../live';
import { go, href, parts } from '../route';
import { choose, chosen, device, devices, followNumber, helpAt, id, isApart, may, me, signOut, speak } from '../state';
import type { Device } from '../types';
import { alerts, followUnread, turnAlerts, unread } from '../unread';
import { clock, phone } from '../words';
import { Icon, type IconName } from './icons';
import { Logo } from './logo';
import { Face, Menu, Sheet, wrong } from './parts';

/** How a number is doing, in words a person can act on. */
export const doing = (d: Device): { text: string; kind: 'good' | 'ask' | 'bad' | '' } => {
  if (d.restricted_until && d.restricted_until > Date.now() / 1000)
    return { text: `No new chats until ${clock(d.restricted_until)}`, kind: 'ask' };
  if (d.state === 'logged_in') return { text: 'Connected', kind: 'good' };
  if (!d.jid) return d.logged_out_at ? { text: 'Logged out', kind: 'bad' } : { text: 'Not linked yet', kind: 'ask' };
  if (d.state === 'stopped') return { text: 'Stopped', kind: '' };
  return { text: 'Connecting', kind: 'ask' };
};
export const nameOf = (d: Device) => d.name || d.id;
/** Two numbers may have the same name. Then the last four digits say which one it is. */
const alike = (d: Device) => !!d.jid && devices.some((x) => x.id !== d.id && nameOf(x) === nameOf(d));

type Tab = [to: string, word: string];
type Place = { word: string; icon: IconName; tabs: Tab[]; server?: boolean; admin?: boolean };
/** The menu. Screens about one matter share a place in it and stand side by side as tabs. */
const PLACES: Place[] = [
  {
    word: 'Inbox',
    icon: 'inbox',
    tabs: [
      ['inbox', 'Inbox'],
      ['calls', 'Calls'],
    ],
  },
  {
    word: 'Outbox',
    icon: 'outbox',
    tabs: [
      ['outbox', 'Outbox'],
      ['schedules', 'Schedules'],
    ],
  },
  {
    word: 'Blasts',
    icon: 'blast',
    tabs: [
      ['blasts', 'Blasts'],
      ['follow-ups', 'Follow-ups'],
    ],
  },
  {
    word: 'Replies and bots',
    icon: 'reply',
    tabs: [
      ['replies', 'Automatic replies'],
      ['bots', 'Bots'],
    ],
  },
  { word: 'Number', icon: 'number', tabs: [['number', 'Number']] },
  {
    word: 'Developers',
    icon: 'code',
    server: true,
    tabs: [
      ['api', 'API'],
      ['webhooks', 'Webhooks'],
      ['incoming', 'Incoming webhooks'],
      ['keys', 'Keys'],
    ],
  },
  { word: 'Plugins', icon: 'plug', server: true, tabs: [['plugins', 'Plugins']] },
  { word: 'This server', icon: 'server', server: true, admin: true, tabs: [['server', 'This server']] },
];
const link = (p: Place, to: string) => (p.server ? href(to) : href('n', id(), to));
const open = (p: Place, to: string) =>
  p.server ? parts()[0] === to : (!parts().length || parts()[0] === 'n') && (parts()[2] ?? 'inbox') === to;
const mine = (all: Place[]) => all.filter((p) => !p.admin || may('admin'));
const here = (p: Place) => p.tabs.some(([to]) => open(p, to));

/** The sisters of the screen that is open. Deeper pages have their own way back. */
const Tabs = () => {
  const place = () => PLACES.find(here);
  const deep = () => parts().length > (place()?.server ? 1 : 3);
  return (
    <Show when={(!deep() || parts()[2] === 'inbox') && place()} keyed>
      {(p) => (
        <Show when={p.tabs.length > 1}>
          <nav class="tabs" classList={{ deep: deep() }} aria-label={p.word}>
            <For each={p.tabs}>
              {([to, word]) => (
                <a href={link(p, to)} aria-current={open(p, to) ? 'page' : undefined}>
                  {word}
                </a>
              )}
            </For>
          </nav>
        </Show>
      )}
    </Show>
  );
};

/** On a phone these stand behind "More". */
const REST = PLACES.slice(3);

/** A newer WavePost is out. */
const Dot = () => (
  <Show when={me()?.update}>
    {(update) => (
      <i class="dot" title={`WavePost ${update().version} is out`}>
        <span class="hidden">WavePost {update().version} is out</span>
      </i>
    )}
  </Show>
);

const To = (p: { place: Place }) => (
  <a href={link(p.place, p.place.tabs[0][0])} aria-current={here(p.place) ? 'page' : undefined}>
    <Icon name={p.place.icon} />
    {p.place.word}
    <Show when={p.place.word === 'Outbox' && failures().fresh}>
      {(n) => (
        <span class="badge bad count">
          {n() > 99 ? '99+' : n()}
          <span class="hidden"> not sent</span>
        </span>
      )}
    </Show>
    <Show when={p.place.word === 'Inbox' && unread()}>
      {(n) => (
        <span class="badge count">
          {n() > 99 ? '99+' : n()}
          <span class="hidden"> unread</span>
        </span>
      )}
    </Show>
    <Show when={p.place.admin}>
      <Dot />
    </Show>
  </a>
);

const LOOKS = { computer: 'As the computer', light: 'Light', dark: 'Dark' } as const;
const look = () => chosen().look ?? (document.documentElement.dataset.look || 'computer');

/** Every language calls itself by its own name. @as-is */
const OWN_NAMES: Record<string, string> = {
  en: 'English',
  es: 'Español',
  id: 'Bahasa Indonesia',
  pt: 'Português (Brasil)',
  zh: '简体中文',
};
const languageName = (code: string) => {
  try {
    return OWN_NAMES[code] ?? new Intl.DisplayNames([code], { type: 'language' }).of(code) ?? code;
  } catch {
    return code;
  }
};
const Languages = (p: { onClose: () => void }) => {
  const [going, setGoing] = createSignal<string>();
  const now = document.documentElement.lang;
  const pick = (code: string) => {
    if (code === now) return p.onClose();
    if (going()) return;
    setGoing(code);
    speak(code).catch((e) => (setGoing(), wrong(e)));
  };
  return (
    <Sheet title="Language" onClose={p.onClose}>
      <p class="quiet">It goes with your key, so you find it again in every browser you sign in with.</p>
      <div class="pick" role="group" aria-label="Language">
        <For each={me()?.languages}>
          {(code) => (
            <button type="button" lang={code} aria-pressed={code === now} aria-busy={going() === code} onClick={() => pick(code)}>
              {languageName(code)}
              <Show when={going() === code}>
                <span class="busy" />
              </Show>
              <Show when={code === now}>
                <Icon name="check" />
              </Show>
            </button>
          )}
        </For>
      </div>
    </Sheet>
  );
};

const Numbers = () => (
  <Menu
    label="Choose a number"
    class="which"
    button={() => (
      <Show when={device()} fallback={<span class="cut">No number yet</span>}>
        {(d) => (
          <>
            <Face id={d().id} name={nameOf(d())} />
            <span class="names">
              <b class="cut">
                {nameOf(d())}
                <Show when={alike(d())}>
                  <span class="which-one num"> …{d().jid?.split(/[:@]/)[0].slice(-4)}</span>
                </Show>
              </b>
              <Show when={connected()} fallback={<small class="cut quiet">Not known right now</small>}>
                <small class={`cut ${doing(d()).kind}`}>
                  {doing(d()).kind === 'ask' && d().restricted_until ? 'No new chats now' : doing(d()).text}
                </small>
              </Show>
            </span>
            <Icon name="down" size={16} />
          </>
        )}
      </Show>
    )}
  >
    <For each={devices}>
      {(d) => (
        <a href={href('n', d.id, parts()[0] === 'n' ? (parts()[2] ?? 'inbox') : 'inbox')} aria-current={d.id === id() ? 'true' : undefined}>
          <Face id={d.id} name={nameOf(d)} />
          <span class="names">
            <b class="cut">{nameOf(d)}</b>
            <small class="cut quiet">
              {d.jid ? phone(d.jid) : doing(d).text}
              {d.name && d.name !== d.id ? ` · ${d.id}` : ''}
            </small>
          </span>
        </a>
      )}
    </For>
    <Show when={may('session') && me()?.all_devices}>
      <hr />
      <button type="button" onClick={() => go(href('link'))}>
        <Icon name="plus" />
        Link another number
      </button>
    </Show>
  </Menu>
);

export const Shell = (p: ParentProps<{ above?: JSX.Element }>) => {
  const [asksLanguage, setAsksLanguage] = createSignal(false);
  followNumber();
  followFailures();
  followUnread();
  createEffect(() => {
    const place = PLACES.find(here);
    const word = place?.tabs.find(([to]) => open(place, to))?.[1];
    const news = unread() ? `(${unread() > 99 ? '99+' : unread()}) ` : '';
    document.title = news + (word ? `${word} · WavePost` : 'WavePost');
  });
  return (
    <div class="shell">
      <button type="button" class="btn skip" onClick={() => document.getElementById('main')?.focus()}>
        Skip the menu
      </button>
      <aside>
        <Logo height={24} />
        <Numbers />
        <nav aria-label="Screens">
          <For each={mine(PLACES)}>{(x) => <To place={x} />}</For>
          <Menu
            label="More screens"
            class={REST.some(here) ? 'rest here' : 'rest'}
            up
            button={() => (
              <>
                <Icon name="more" />
                More
                <Dot />
              </>
            )}
          >
            <For each={mine(REST)}>{(x) => <To place={x} />}</For>
          </Menu>
        </nav>
        <Menu
          label="Your sign-in and the look of this page"
          class="mine-menu"
          up
          button={() => (
            <>
              <Icon name="person" />
              <span class="cut">{me()?.name}</span>
            </>
          )}
        >
          <For each={Object.entries(LOOKS) as [keyof typeof LOOKS, string][]}>
            {([name, word]) => (
              <button type="button" aria-current={look() === name ? 'true' : undefined} onClick={() => choose({ look: name })}>
                <Icon name={name === 'dark' ? 'moon' : 'sun'} />
                {word}
              </button>
            )}
          </For>
          <hr />
          <Show when={!isApart}>
            <button type="button" onClick={() => setAsksLanguage(true)}>
              <Icon name="globe" />
              Language
            </button>
          </Show>
          <Show when={may('read')}>
            <button type="button" onClick={turnAlerts}>
              <Icon name="bell" />
              {alerts() ? 'Stop the notifications' : 'Tell me about new messages'}
            </button>
          </Show>
          <a href={helpAt('https://wavepost.dev/docs')} target="_blank" rel="noreferrer">
            <Icon name="info" />
            Help
          </a>
          <button type="button" onClick={() => signOut().catch(wrong)}>
            <Icon name="out" />
            Sign out
          </button>
        </Menu>
      </aside>
      <main id="main" tabindex={-1}>
        {p.above}
        <Show when={!connected()}>
          <p class="lost" role="status">
            No connection to the gateway. This page tries again by itself.
          </p>
        </Show>
        <Show when={me()?.demo}>
          <p class="demo">Demo. Nothing reaches WhatsApp.</p>
        </Show>
        <Show
          when={parts()[0] === 'n' && device()?.state !== 'logged_in' && (!device()?.jid || device()?.state === 'logged_out') && device()}
        >
          {(d) => (
            <p class="lost" role="status">
              {d().jid ? 'WhatsApp logged this number out.' : 'This number is not linked yet.'} Nothing goes out or comes in.{' '}
              <Show when={may('manage')}>
                <a href={href('link', d().id)}>{d().jid || d().logged_out_at ? 'Link it again' : 'Link it now'}</a>
              </Show>
            </p>
          )}
        </Show>
        <Tabs />
        <div class="screen">{p.children}</div>
      </main>
      <Show when={asksLanguage()}>
        <Languages onClose={() => setAsksLanguage(false)} />
      </Show>
    </div>
  );
};

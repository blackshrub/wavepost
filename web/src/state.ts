// Who is signed in, which numbers there are, and which one is chosen.
import { createEffect, createMemo, createSignal, untrack } from 'solid-js';
import { createStore, reconcile } from 'solid-js/store';
import { address, ask, kept, lookAtDoor, Refusal, raw, setSignedOut } from './api';
import { forget } from './drafts';
import { follow, listen, onReturn, stop } from './live';
import { parts } from './route';
import type { Device, Scope } from './types';

/** How somebody wants the dashboard. The gateway keeps it with their key, so every browser they sign in with has it. */
export type Chosen = { look?: 'light' | 'dark' | 'computer'; language?: string; number?: string; code?: string };
export type Me = {
  name: string;
  permissions: Scope[];
  all_devices: boolean;
  limited: boolean;
  version: string;
  /** A newer WavePost, for somebody who may update it. */
  update: { version: string; page: string } | null;
  demo: { phone: string; about: string }[] | null;
  devices: Device[];
  chosen: Chosen;
  /** The language the page should have for this person, and all that can be chosen. */
  language: string;
  languages: string[];
  /** Where this gateway sends people who need help, when that is not our own page. */
  help: string | null;
};
const [me, setMe] = createSignal<Me | null | undefined>();
const [devices, setDevices] = createStore<Device[]>([]);

const [chosen, setChosen] = createSignal<Chosen>({});

export { chosen, devices, me };

const RELOADED = 'wavepost.reloaded';
/** These files lie on another server, which cannot write another language into the page. */
export const isApart = 'apart' in document.documentElement.dataset;
/** The words stand in the page itself, so another language needs it once more. True while it comes. */
const inTheirWords = (language: string) => {
  if (isApart) return false;
  if (language === document.documentElement.lang) sessionStorage.removeItem(RELOADED);
  else if (sessionStorage.getItem(RELOADED) !== language) {
    sessionStorage.setItem(RELOADED, language);
    location.reload();
    return true;
  }
  return false;
};
const showLook = (look: Chosen['look']) => {
  const name = look === 'computer' ? '' : (look ?? '');
  // For the page before the sign-in, which knows nobody yet.
  localStorage.setItem('wavepost.look', name);
  document.documentElement.dataset.look = name;
};
/** Keeps a choice on the gateway. */
export async function choose(what: Chosen) {
  setChosen((all) => ({ ...all, ...what }));
  if (what.look) showLook(what.look);
  await raw('PATCH', '/session', what, { quiet: true });
}
export async function speak(language: string) {
  await choose({ language });
  sessionStorage.removeItem(RELOADED);
  location.reload();
}

const enter = (who: Me) => {
  if (inTheirWords(who.language)) return;
  setChosen(who.chosen);
  if (who.chosen.look) showLook(who.chosen.look);
  setDevices(reconcile(who.devices, { key: 'id' }));
  setMe(who);
  setSignedOut(false);
  follow();
};

/** The first question of the page. Nothing means that somebody has to sign in. */
export async function begin(early: Promise<Response | null> | undefined) {
  const code = location.hash.match(/^#start=(\w+)/)?.[1];
  if (code) {
    history.replaceState(null, '', location.pathname);
    await signIn({ code });
    return firstLook();
  }
  let answer = await early;
  // A line that drops once is no reason to stop here.
  for (const wait of [300, 1200]) {
    if (answer && answer.status < 500) break;
    await new Promise((done) => setTimeout(done, wait));
    answer = await fetch(address('session'), { headers: { 'x-wavepost': '1' } }).catch(() => null);
  }
  if (!answer || answer.status >= 500) throw new Error('The gateway does not answer.');
  if (answer.ok) {
    enter(await answer.json());
    return greet();
  }
  lookAtDoor(answer);
  setMe(null);
}
/** The people who write first on a `--demo` server. @as-is */
const ANA = 'Ana Lopez';
/** @as-is */
const BEN = 'Ben Carter';
/** The first look at a `--demo` server finds a number that works and two people who wait for an answer. */
async function firstLook() {
  const who = me();
  if (!who?.demo || !who.all_devices || who.devices.length) return;
  const device = 'main';
  await ask('POST /devices', { id: device });
  await ask('GET /devices/{device}/qr', { device });
  for (let tries = 0; tries < 50 && !devices.some((d) => d.id === device && d.state === 'logged_in'); tries++) {
    await new Promise((done) => setTimeout(done, 100));
    await readDevices();
  }
  const [ana, ben] = who.demo;
  const write = (from: string, name: string, text: string) =>
    ask('POST /devices/{device}/messages/practice', { device, from, name, content: { type: 'text', text } });
  if (ben) await write(ben.phone, BEN, 'Can I pick up 12 rolls on Saturday morning?');
  if (ana) await write(ana.phone, ANA, 'Hi! Are you open on Sunday?');
}
/** Begins three chats for a guest who has none, so that there is something to look at. */
async function greet() {
  const who = me();
  const device = who?.devices[0]?.id;
  if (who?.name !== 'guest' || !who.demo || !device) return;
  const chats = await ask('GET /devices/{device}/chats', { device, limit: 1 }, { quiet: true });
  if (chats.chats.length) return;
  for (const { phone } of who.demo.slice(0, 3))
    await ask('POST /devices/{device}/messages/text', { device, to: phone, text: 'Your order is ready.' }, { quiet: true });
}
/** A number to try things with, on a server that gives them away. */
export async function practise() {
  const { key } = await (await raw('POST', '/guests', undefined, { quiet: true })).json();
  await signIn({ key });
  await greet();
  // The number linked itself in the meantime, before anybody listened.
  await readDevices();
}
export async function signIn(wish: { key?: string; code?: string }) {
  try {
    enter(await (await raw('POST', '/session', wish, { quiet: true })).json());
  } catch (e) {
    setMe(null);
    throw e;
  }
}
export async function signOut() {
  try {
    await raw('DELETE', '/session', undefined, { quiet: true });
  } catch (e) {
    if (!(e instanceof Refusal && e.status === 401)) throw e;
  }
  stop();
  forget();
  setMe(null);
}

export async function readDevices() {
  setDevices(reconcile(await ask('GET /devices', {}, { quiet: true }), { key: 'id' }));
}
listen((e) => {
  if (e.event.startsWith('device.') && !e.event.startsWith('device.qr')) readDevices().catch(() => {});
});
onReturn(() => readDevices().catch(() => {}));

export const may = (scope: Scope) => me()?.permissions.includes(scope) ?? false;
/** The number in the address, or the one used last, or the first. */
export const device = createMemo(() => {
  const named = parts()[0] === 'n' ? parts()[1] : (localStorage.getItem(kept('number')) ?? chosen().number);
  const found = devices.find((d) => d.id === named) ?? devices[0];
  if (found && parts()[0] === 'n') localStorage.setItem(kept('number'), found.id);
  return found as Device | undefined;
});
export const id = () => device()?.id ?? '';
/** Another browser opens the number that was open last. */
export const followNumber = () =>
  createEffect(() => {
    const now = parts()[0] === 'n' ? device()?.id : undefined;
    if (now && now !== untrack(chosen).number) choose({ number: now }).catch(() => {});
  });
/** A page that explains something. A gateway with a help page of its own leads there. */
export const helpAt = (page: string) => me()?.help ?? page;

const [minute, setMinute] = createSignal(Date.now());
setInterval(() => setMinute(Date.now()), 20_000);
/** Until when WhatsApp keeps this number from writing to new people, while that lasts. */
export const limited = () => {
  const until = device()?.restricted_until;
  return until && until * 1000 > Math.max(minute(), Date.now()) ? until : undefined;
};

// The chats with something new. The menu and the title of the tab count them, and the browser can tell about each message.
import { createEffect, createSignal, on, onCleanup } from 'solid-js';
import { ask } from './api';
import { awakeWhile, listen, onReturn, soon } from './live';
import { go, href } from './route';
import { devices, id, may } from './state';
import { tell } from './ui/parts';
import { kind, titleOf } from './words';

const [unread, setUnread] = createSignal(0);
const KEPT = 'wavepost.alerts';
const [alerts, setAlerts] = createSignal(!!localStorage.getItem(KEPT) && 'Notification' in window && Notification.permission === 'granted');

export { alerts, unread };

awakeWhile(alerts);

export const followUnread = () => {
  const read = async () => {
    const device = id();
    if (!device || !may('read')) return setUnread(0);
    const wish = { device, unread: true, archived: false, muted: false, limit: 1 };
    const { total } = await ask('GET /devices/{device}/chats', wish, { quiet: true });
    if (device === id()) setUnread(total);
  };
  const refresh = soon(read, 700);
  createEffect(on(id, () => (setUnread(0), refresh())));
  onCleanup(listen((e) => e.device === id() && (e.event.startsWith('message') || e.event.startsWith('chat')) && refresh()));
  onCleanup(onReturn(refresh));
  onCleanup(
    listen((e) => {
      if (e.event !== 'message' || !alerts() || (document.hasFocus() && e.device === id())) return;
      if (e.data.is_from_me || !/@(s\.whatsapp\.net|lid|g\.us)$/.test(String(e.data.chat_id))) return;
      void show(e.device, String(e.data.chat_id), e.data).catch(() => undefined);
    }),
  );
};

const show = async (device: string, chat: string, data: Record<string, unknown>) => {
  const about = await ask('GET /devices/{device}/chats/{chat}', { device, chat }, { quiet: true });
  if (about.muted_until || about.archived) return;
  const number = devices.length > 1 ? devices.find((d) => d.id === device) : undefined;
  const who = chat.endsWith('@g.us') && data.sender_display_name ? `${data.sender_display_name}: ` : '';
  const told = new Notification(titleOf(about) + (number ? ` (${number.name || number.id})` : ''), {
    body: who + (data.body || kind(String(data.type))),
    // A second message of the same chat takes the place of the first.
    tag: `${device} ${chat}`,
    icon: 'icon.svg',
  });
  told.onclick = () => {
    window.focus();
    go(href('n', device, 'inbox', chat));
    told.close();
  };
};

/** The button in the menu. The browser asks the person once. */
export const turnAlerts = async () => {
  if (alerts()) {
    localStorage.removeItem(KEPT);
    setAlerts(false);
    return tell('No more notifications in this browser.');
  }
  if (!('Notification' in window) || !isSecureContext)
    return tell('Browsers show notifications only for a page with https. Open the dashboard through one.', { bad: true });
  if ((await Notification.requestPermission()) !== 'granted')
    return tell('Your browser keeps notifications of this page off. Allow them beside the address, and press this again.', { bad: true });
  localStorage.setItem(KEPT, 'yes');
  setAlerts(true);
  tell('This browser now tells you about new messages while the page is open.');
};

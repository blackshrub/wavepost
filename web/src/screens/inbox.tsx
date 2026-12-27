// Chats on the left, the open one beside it. On a phone one of the two is on the screen.
import { batch, createEffect, createMemo, createSelector, createSignal, For, on, onCleanup, Show } from 'solid-js';
import { createStore, reconcile } from 'solid-js/store';
import { ask } from '../api';
import { draft } from '../drafts';
import { listen, onReturn, soon } from '../live';
import { go, href, parts } from '../route';
import { id, may, me } from '../state';
import type { Chat, Message } from '../types';
import { Line } from '../ui/content';
import { Icon, type IconName } from '../ui/icons';
import { Empty, Face, Mast, Menu, Waiting, wrong } from '../ui/parts';
import { isGroup, kind, titleOf, when } from '../words';
import { NewMessage } from './new';
import { Thread } from './thread';

const PAGE = 50;
const MOST = 500;
type View = 'all' | 'unread' | 'unanswered' | 'archived';
const VIEWS: [View, string][] = [
  ['all', 'All'],
  ['unread', 'Unread'],
  ['unanswered', 'Not answered'],
];
/** What stands there instead of a list. */
const NONE: Record<View, [string, string]> = {
  all: ['No chats yet', 'A chat appears here when somebody writes to this number, or when you write first.'],
  unread: ['Nothing unread', 'You have answered or read everything.'],
  unanswered: ['Nobody waits', 'People who wrote last stand here until somebody answers. Archive a chat that needs no answer.'],
  archived: ['Nothing archived', 'A chat you archive moves here until somebody writes again.'],
};

type Kind = 'person' | 'group' | 'channel';
type Only = Kind | 'pinned' | 'muted';
const ONLY: [Only, string, IconName][] = [
  ['person', 'People', 'person'],
  ['group', 'Groups', 'people'],
  ['channel', 'Channels', 'blast'],
  ['pinned', 'Pinned', 'pin'],
  ['muted', 'Muted', 'hush'],
];

export const Inbox = () => {
  const [chats, setChats] = createStore<Chat[]>([]);
  const [total, setTotal] = createSignal<number>();
  // Kept for this tab, so a reload or a look at another screen does not lose the choice.
  const kept = JSON.parse(sessionStorage.getItem('wigwag.chats') ?? '{}') as { view?: View; only?: Only };
  const [view, setView] = createSignal<View>(kept.view ?? 'all');
  const [only, setOnly] = createSignal(kept.only);
  createEffect(() => sessionStorage.setItem('wigwag.chats', JSON.stringify({ view: view(), only: only() })));
  const archive = () => view() === 'archived';
  const filter = () => ONLY.find(([name]) => name === only())?.[1] ?? (archive() ? 'Archived' : undefined);
  /** Back to the whole list, with the cursor in the search, because the button that was pressed goes away. */
  const everything = () => {
    search.value = '';
    batch(() => (setQuery(''), setPages(1), setOnly(), setView('all')));
    search.focus({ preventScroll: true });
  };
  const [query, setQuery] = createSignal('');
  const [words, setWords] = createSignal<Message[]>([]);
  const [names, setNames] = createSignal<Record<string, string>>({});
  const [pages, setPages] = createSignal(1);
  const [making, setMaking] = createSignal(false);
  let search!: HTMLInputElement;
  const open = createMemo(() => parts()[3]);
  /** Only the row that was open and the one that opens hear of it, however long the list is. */
  const isOpen = createSelector(open);
  const places = createMemo(() => new Map(chats.map((c, at) => [c.id, at])));
  let turn = 0;
  /** So many were asked for the last time that all of it came. */
  let held = 0;
  /** A look at everything is still under way. */
  let owed = false;

  /** All that is in view, or with `more` only the part that comes after it. */
  const read = async (more = false) => {
    const mine = ++turn;
    owed ||= !more;
    const device = id();
    if (!device) return;
    const wanted = {
      device,
      query: query() || undefined,
      unread: view() === 'unread' || undefined,
      unanswered: view() === 'unanswered' || undefined,
      archived: view() === 'archived' ? true : query() ? undefined : false,
      kind: only() === 'pinned' || only() === 'muted' ? undefined : (only() as Kind | undefined),
      pinned: only() === 'pinned' || undefined,
      muted: only() === 'muted' || undefined,
    };
    // The gateway gives at most 500 in one answer, so a long list is asked for in parts.
    const size = PAGE * pages();
    const from = more ? held : 0;
    const asked = Array.from({ length: Math.ceil((size - from) / MOST) }, (_, n) => from + n * MOST).map((offset) =>
      ask('GET /devices/{device}/chats', { ...wanted, limit: Math.min(MOST, size - offset), offset }, { quiet: turn > 1 && !query() }),
    );
    const [found, inside] = await Promise.all([
      Promise.all(asked),
      query().length > 1
        ? ask('GET /devices/{device}/messages/search', { device, query: query(), limit: 20 }).catch(() => ({ messages: [], names: {} }))
        : { messages: [] as Message[], names: {} },
    ]);
    // A slower answer to an older question must not replace a newer one.
    if (mine !== turn) return;
    // A message that comes between two parts moves a chat, and it may then stand in both.
    const all = new Map([...(more ? chats : []), ...found.flatMap((part) => part.chats)].map((c) => [c.id, c]));
    setChats(reconcile([...all.values()], { key: 'id' }));
    held = size;
    owed = false;
    setWords(inside.messages);
    setNames(inside.names);
    setTotal(found[0].total);
    // The end of the list may still be in view, and the browser only tells when that changes.
    if (end) {
      watch.unobserve(end);
      watch.observe(end);
    }
  };
  createEffect(on(id, () => (setChats([]), setTotal(undefined), setPages(1)), { defer: true }));
  createEffect(on([id, view, only], () => void read().catch(wrong)));
  createEffect(
    on(pages, (now, before = 1) => {
      if (now <= before) return;
      read(!owed && held === PAGE * before).catch((error) => {
        // The next touch of the list asks again.
        if (pages() === now) setPages(before);
        wrong(error);
      });
    }),
  );
  let typed: ReturnType<typeof setTimeout> | undefined;
  createEffect(on(query, () => (clearTimeout(typed), (typed = setTimeout(() => read().catch(wrong), 160))), { defer: true }));
  const refresh = soon(read);
  onCleanup(listen((e) => e.device === id() && e.event.startsWith('message') && refresh()));
  onCleanup(onReturn(refresh));

  const keys = (e: KeyboardEvent) => {
    const field = (e.target as Element).closest('input, textarea, select, dialog, [popover]');
    if (field || e.metaKey || e.ctrlKey || e.altKey) return;
    const at = places().get(open() ?? '') ?? -1;
    if (e.key === '/') search.focus();
    else if (e.key === 'n' && may('send')) setMaking(true);
    else if ((e.key === 'j' || e.key === 'k') && chats.length)
      go(href('n', id(), 'inbox', chats[Math.max(0, Math.min(chats.length - 1, at + (e.key === 'j' ? 1 : -1)))].id), true);
    else return;
    e.preventDefault();
  };
  document.addEventListener('keydown', keys);
  onCleanup(() => document.removeEventListener('keydown', keys));

  let end!: HTMLDivElement;
  // By what was asked for, and not by how many chats that gave: one that moved between two parts counts once.
  // A busy browser hands over several looks at once, and the last one is how it stands.
  const watch = new IntersectionObserver(
    (all) => all.at(-1)?.isIntersecting && held === PAGE * pages() && held < (total() ?? 0) && setPages(pages() + 1),
    { rootMargin: '400px' },
  );
  onCleanup(() => watch.disconnect());

  const chosen = () => chats[places().get(open() ?? '') ?? -1] as Chat | undefined;
  /** A chat that was just opened and has no message yet stands in the list too. */
  const begun = () => !query() && !only() && view() === 'all' && !chosen() && open();
  return (
    <div class="inbox" data-open={open() ? '' : undefined}>
      <section class="list" aria-label="Chats">
        <header>
          <h1>Inbox</h1>
          <Show when={may('send')}>
            <button type="button" class="btn go" onClick={() => setMaking(true)} title="New message (N)">
              <Icon name="plus" size={18} />
              New
            </button>
          </Show>
          <label class="find">
            <Icon name="search" size={18} />
            <input
              ref={search}
              type="search"
              placeholder="Search chats and messages"
              aria-label="Search chats and messages"
              value={query()}
              onInput={(e) => setQuery(e.currentTarget.value.trim())}
              onKeyDown={(e) => e.key === 'Escape' && ((e.currentTarget.value = ''), setQuery(''), e.currentTarget.blur())}
            />
          </label>
          <div class="views" role="group" aria-label="Which chats">
            <For each={VIEWS}>
              {([name, word]) => (
                <button
                  type="button"
                  aria-pressed={view() === name && !(name === 'all' && only())}
                  onClick={() => (setPages(1), name === 'all' && setOnly(), setView(name))}
                >
                  {word}
                </button>
              )}
            </For>
            <Menu
              label={filter() ? `Filter: ${filter()}` : 'Filter'}
              class={filter() ? 'only on' : 'only'}
              button={() => (
                <>
                  <Icon name="filter" size={16} />
                  {filter() ?? 'Filter'}
                </>
              )}
            >
              <For each={ONLY}>
                {([name, word, icon]) => (
                  <button type="button" aria-current={only() === name ? 'true' : undefined} onClick={() => (setPages(1), setOnly(name))}>
                    <Icon name={icon} />
                    {word}
                  </button>
                )}
              </For>
              <button
                type="button"
                aria-current={archive() ? 'true' : undefined}
                onClick={() => (setPages(1), setOnly(), setView('archived'))}
              >
                <Icon name="archive" />
                Archived
              </button>
              <Show when={filter()}>
                <hr />
                <button type="button" onClick={() => (setOnly(), archive() && setView('all'))}>
                  <Icon name="x" />
                  No filter
                </button>
              </Show>
            </Menu>
          </div>
        </header>
        <Show when={me()?.name === 'guest' && !query()}>
          <a class="try-bot" href={href('n', id(), 'bots', 'new')}>
            <Icon name="bot" size={18} />
            Try a bot that answers by itself
            <Icon name="right" size={18} />
          </a>
        </Show>
        <Show when={total() !== undefined} fallback={<Waiting rows={8} high={64} />}>
          <ul class="chats">
            <Show when={begun()}>
              {(chat) => (
                <li>
                  <a href={href('n', id(), 'inbox', chat())} aria-current="true">
                    <Face id={chat()} name={chosen()?.name} group={isGroup(chat())} />
                    <b class="cut" dir="auto">
                      {titleOf({ id: chat(), name: chosen()?.name })}
                    </b>
                    <time />
                    <span class="cut quiet">Open now</span>
                  </a>
                </li>
              )}
            </Show>
            <For each={chats}>
              {(c) => (
                <li>
                  <a
                    href={href('n', id(), 'inbox', c.id)}
                    aria-current={isOpen(c.id) ? 'true' : undefined}
                    classList={{ unread: c.unread > 0 }}
                  >
                    <Face id={c.id} name={c.name} group={isGroup(c.id)} />
                    <b class="cut" dir="auto">
                      {titleOf(c)}
                    </b>
                    <time class="num">{c.last_at ? when(c.last_at) : ''}</time>
                    <span class="cut quiet" dir="auto">
                      <Show
                        when={!isOpen(c.id) && draft(id(), c.id)}
                        fallback={
                          <>
                            <Show when={c.last_state}>{(state) => <Mast state={state()} />}</Show>
                            {c.last_by_bot ? 'Bot: ' : c.last_from_me ? 'You: ' : ''}
                            <Line text={c.last_text || kind(c.last_kind) || 'No messages yet'} />
                          </>
                        }
                      >
                        {(text) => (
                          <>
                            <b class="began">Draft:</b> {text()}
                          </>
                        )}
                      </Show>
                    </span>
                    <span class="marks">
                      <Show when={c.waits_for_person}>
                        <span class="tag ask">Wants a person</span>
                      </Show>
                      <Show when={c.pinned}>
                        <Icon name="pin" size={16} />
                      </Show>
                      <Show when={c.muted_until}>
                        <Icon name="mute" size={16} />
                      </Show>
                      <Show when={c.unread}>
                        <span class="badge">
                          {c.unread > 99 ? '99+' : c.unread}
                          <span class="hidden"> unread</span>
                        </span>
                      </Show>
                    </span>
                  </a>
                </li>
              )}
            </For>
          </ul>
          <Show when={words().length}>
            <h2 class="part">Messages with “{query()}”</h2>
            <ul class="chats">
              <For each={words()}>
                {(m) => (
                  <li>
                    <a href={href('n', id(), 'inbox', m.chat, m.id)}>
                      <Face id={m.chat} name={names()[m.chat]} group={isGroup(m.chat)} />
                      <b class="cut" dir="auto">
                        {titleOf({ id: m.chat, name: names()[m.chat] })}
                      </b>
                      <time class="num">{when(m.created_at)}</time>
                      <span class="cut quiet" dir="auto">
                        <Line text={m.text ?? ''} />
                      </span>
                    </a>
                  </li>
                )}
              </For>
            </ul>
          </Show>
          <Show when={!chats.length && !words().length && !begun()}>
            <Show
              when={query() || only()}
              fallback={
                <Empty icon="inbox" title={NONE[view()][0]}>
                  <p>{NONE[view()][1]}</p>
                </Empty>
              }
            >
              <Show
                when={only()}
                fallback={
                  <Empty icon="search" title="Nothing found">
                    <p>No chat and no message has “{query()}” in it.</p>
                  </Empty>
                }
              >
                <Empty icon="filter" title={query() ? 'Nothing found' : 'No chat fits this filter'}>
                  <Show when={query()}>
                    <p>
                      Nothing under {filter()} has “{query()}” in it.
                    </p>
                  </Show>
                  <button type="button" class="btn" onClick={everything}>
                    Show every chat
                  </button>
                </Empty>
              </Show>
            </Show>
          </Show>
          <div ref={end} />
        </Show>
      </section>
      <Show
        when={open()}
        keyed
        fallback={
          <section class="nothing">
            <Empty icon="reply" title="Choose a chat">
              <p>
                Or press <kbd>N</kbd> to write to somebody, <kbd>/</kbd> to search, <kbd>J</kbd> and <kbd>K</kbd> to go through the list.
              </p>
            </Empty>
          </section>
        }
      >
        {(chat) => <Thread chat={chat} known={chosen()} focus={parts()[4]} changed={refresh} />}
      </Show>
      <Show when={making()}>
        <NewMessage onClose={() => setMaking(false)} />
      </Show>
    </div>
  );
};

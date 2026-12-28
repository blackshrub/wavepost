// Picks several people from the chats at once.
import { createResource, createSignal, For, onMount, Show } from 'solid-js';
import { ask } from '../api';
import type { Person } from '../people';
import { id } from '../state';
import type { Chat } from '../types';
import { Act, Face, Field, Sheet, sofar } from '../ui/parts';
import { count, many, phone, titleOf } from '../words';

const PAGE = 100;
const numberOf = (chat: Chat) => chat.id.split('@')[0];

/** `there` are the numbers that stand in the list already. */
export const PickPeople = (p: { there: Set<string>; onClose: () => void; done: (people: Person[]) => void }) => {
  const [query, setQuery] = createSignal('');
  const [picked, setPicked] = createSignal<Record<string, Person>>({});
  let search!: HTMLInputElement;
  onMount(() => search.focus());
  // Without a number there is nothing to write into the list.
  const [found] = createResource(query, async (words) => {
    const wish = { device: id(), kind: 'person' as const, query: words || undefined, limit: PAGE };
    const page = await ask('GET /devices/{device}/chats', wish, { quiet: true });
    return { total: page.total, chats: page.chats.filter((c) => /^\d+@s\.whatsapp\.net$/.test(c.id)) };
  });
  const free = () => sofar(found)?.chats.filter((c) => !p.there.has(numberOf(c))) ?? [];
  const put = (chats: Chat[], on: boolean) => {
    const next = { ...picked() };
    for (const c of chats) {
      if (on) next[c.id] = { phone: numberOf(c), name: c.name ?? '' };
      else delete next[c.id];
    }
    setPicked(next);
  };
  const every = () => free().length > 0 && free().every((c) => picked()[c.id]);
  const chosen = () => Object.values(picked());
  let wait: ReturnType<typeof setTimeout> | undefined;
  return (
    <Sheet
      title="Pick from your chats"
      onClose={p.onClose}
      foot={
        <Act class="go" disabled={!chosen().length} run={() => (p.done(chosen()), p.onClose())}>
          {chosen().length ? `Add ${many(chosen().length, 'person', 'people')}` : 'Nobody chosen yet'}
        </Act>
      }
    >
      <div class="form">
        <Field label="Find a chat">
          <input
            class="in"
            ref={search}
            type="search"
            autocomplete="off"
            onInput={(e) => {
              // Looking for somebody is nothing that gets lost when the window closes.
              e.stopPropagation();
              clearTimeout(wait);
              wait = setTimeout(() => setQuery(search.value.trim()), 200);
            }}
          />
        </Field>
        <Show when={free().length > 1}>
          <div class="row">
            <button type="button" class="btn" onClick={() => put(free(), !every())}>
              {every() ? 'Choose none of these' : `Choose all ${count(free().length)}`}
            </button>
          </div>
        </Show>
        <ul class="people choose" aria-busy={found.loading}>
          <For
            each={sofar(found)?.chats}
            fallback={
              <Show when={!found.loading}>
                <li class="quiet">{query() ? 'Nobody with this name or number.' : 'No chat with a person yet.'}</li>
              </Show>
            }
          >
            {(c) => {
              const there = () => p.there.has(numberOf(c));
              return (
                <li>
                  <label>
                    <input
                      type="checkbox"
                      checked={there() || !!picked()[c.id]}
                      disabled={there()}
                      onChange={(e) => put([c], e.currentTarget.checked)}
                    />
                    <Face id={c.id} name={c.name} />
                    <span class="names">
                      <b class="cut" dir="auto">
                        {titleOf(c)}
                      </b>
                      <small class="cut quiet num">{there() ? 'Already in the list' : phone(c.id)}</small>
                    </span>
                  </label>
                </li>
              );
            }}
          </For>
        </ul>
        <Show when={(sofar(found)?.total ?? 0) > PAGE}>
          <p class="small quiet">These are the {PAGE} newest. Search to find the others.</p>
        </Show>
      </div>
    </Sheet>
  );
};

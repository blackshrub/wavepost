// Hands a message on to another chat.
import { createResource, createSignal, For, onMount, Show } from 'solid-js';
import { ask } from '../api';
import { id } from '../state';
import type { Chat, Message } from '../types';
import { Face, Field, Sheet, tell, wrong } from '../ui/parts';
import { isGroup, phone, titleOf } from '../words';

export const Forward = (p: { message: Message; onClose: () => void }) => {
  const [query, setQuery] = createSignal('');
  const [busy, setBusy] = createSignal('');
  let search!: HTMLInputElement;
  onMount(() => search.focus());
  const [found] = createResource(query, async (words) => {
    const page = await ask('GET /devices/{device}/chats', { device: id(), query: words || undefined, limit: 30 }, { quiet: true });
    return page.chats.filter((c) => c.id !== p.message.chat && !c.id.endsWith('@newsletter') && c.id !== 'status@broadcast');
  });
  const to = async (chat: Chat) => {
    if (busy()) return;
    setBusy(chat.id);
    try {
      await ask('POST /devices/{device}/messages/{id}/forward', { device: id(), id: p.message.id, to: chat.id, any_hour: true });
      p.onClose();
      tell(`Forwarded to ${titleOf(chat)}.`);
    } catch (e) {
      wrong(e);
    } finally {
      setBusy('');
    }
  };
  let wait: ReturnType<typeof setTimeout> | undefined;
  const type = () => {
    clearTimeout(wait);
    wait = setTimeout(() => setQuery(search.value.trim()), 200);
  };
  return (
    <Sheet title="Forward to" onClose={p.onClose}>
      <div class="form">
        <Field label="Find a chat">
          <input class="in" ref={search} type="search" autocomplete="off" onInput={type} />
        </Field>
        <ul class="people" aria-busy={found.loading}>
          <For
            each={found.latest}
            fallback={
              <Show when={!found.loading}>
                <li class="quiet">No other chat with this name.</li>
              </Show>
            }
          >
            {(c) => (
              <li>
                <button type="button" aria-busy={busy() === c.id} onClick={() => to(c)}>
                  <Face id={c.id} name={c.name} group={isGroup(c.id)} />
                  <span class="names">
                    <b class="cut" dir="auto">
                      {titleOf(c)}
                    </b>
                    <small class="cut quiet num">{isGroup(c.id) ? 'Group' : phone(c.id)}</small>
                  </span>
                </button>
              </li>
            )}
          </For>
        </ul>
      </div>
    </Sheet>
  );
};

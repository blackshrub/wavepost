// Texts that are used often. One goes into the message box, so that it can be changed before it goes out.
import { createResource, For, Show } from 'solid-js';
import { ask } from '../api';
import { href } from '../route';
import { id } from '../state';
import type { Rule } from '../types';
import { Empty, Note, Sheet, Waiting } from '../ui/parts';

export const textOf = (r: { reply?: Rule['reply'] }) =>
  (r.reply && 'text' in r.reply && r.reply.text) || (r.reply && 'caption' in r.reply && r.reply.caption) || '';

export const Saved = (p: { onClose: () => void; put: (text: string) => void }) => {
  const [list] = createResource(async () => {
    const all = await ask('GET /templates', {}, { quiet: true });
    return all.map((t) => ({ id: t.id, text: textOf({ reply: t.content }) })).filter((t) => t.text);
  });
  return (
    <Sheet title="Saved texts" onClose={p.onClose}>
      <Show when={!list.error} fallback={<Note kind="bad">{(list.error as Error).message}</Note>}>
        <Show when={list()} fallback={<Waiting rows={4} />}>
          <ul class="rows">
            <For
              each={list()}
              fallback={
                <Empty icon="reply" title="No saved texts yet">
                  <p>Save what you write often, such as a price or your address.</p>
                  <a class="btn" href={href('n', id(), 'replies')}>
                    Write one
                  </a>
                </Empty>
              }
            >
              {(t) => (
                <li>
                  <button type="button" class="saved" onClick={() => (p.onClose(), p.put(t.text))}>
                    <b>{t.id}</b>
                    <span class="brief" dir="auto">
                      {t.text}
                    </span>
                  </button>
                </li>
              )}
            </For>
          </ul>
        </Show>
      </Show>
    </Sheet>
  );
};

// Texts that are used often. One goes into the message box, so that it can be changed before it goes out.
import { createEffect, createResource, createSignal, For, Show } from 'solid-js';
import { address, ask, miss } from '../api';
import { href } from '../route';
import { id, may } from '../state';
import type { ContentAnswer, Rule } from '../types';
import { Icon } from '../ui/icons';
import { Act, Empty, Field, Fold, Note, Sheet, sure, tell, Waiting } from '../ui/parts';
import { kind } from '../words';

export const textOf = (r: { reply?: Rule['reply'] }) =>
  (r.reply && 'text' in r.reply && r.reply.text) || (r.reply && 'caption' in r.reply && r.reply.caption) || '';

/** A place to fill in, as in `Hi {{name}}`. */
export const GAP = /\{\{\s*([^{}]+?)\s*\}\}/;
const GAPS = new RegExp(GAP, 'g');

/** The text with what is known filled in, by names in small letters. A place without a value stays. */
export const fillIn = (text: string, known: Map<string, string>) =>
  text.replace(GAPS, (place, name: string) => known.get(name.toLowerCase()) || place);

/** The same for every text of a message. What is empty is left out. */
export const fillAll = (value: unknown, known: Map<string, string>): unknown => {
  if (typeof value === 'string') return fillIn(value, known);
  if (Array.isArray(value)) return value.map((v) => fillAll(v, known));
  if (!value || typeof value !== 'object') return value;
  const kept = Object.entries(value).filter(([name, v]) => v !== null && name !== 'facts');
  return Object.fromEntries(kept.map(([name, v]) => [name, fillAll(v, known)]));
};

export type Kept = {
  id: string;
  type: string;
  text: string;
  /** Only words, so nothing has to go along. */
  plain: boolean;
  picture?: string;
  /** What goes along, by the name of its file or its address. */
  what: string;
  content: ContentAnswer;
};

/** What goes along with the message box: everything but the words, which stand in the box. */
export type Along = Omit<Kept, 'content'> & { content: Record<string, unknown>; body?: string; asks: string[] };

export const keptTexts = async () =>
  (await ask('GET /templates', {}, { quiet: true })).map(({ id, content }): Kept => {
    const file = 'file' in content ? content.file : undefined;
    const seen = file?.id && (content.type === 'image' || content.type === 'sticker');
    return {
      id,
      content,
      type: content.type,
      text: textOf({ reply: content }),
      plain: content.type === 'text',
      picture: seen ? address(`media/${encodeURIComponent(file.id!)}`) : undefined,
      what: file?.name || ('url' in content && content.url) || id,
    };
  });

export const along = (t: Kept, known: Map<string, string>): Along => {
  const content = fillAll(t.content, known) as Record<string, unknown>;
  const body = 'caption' in t.content ? 'caption' : t.type === 'text' || t.type === 'link' ? 'text' : undefined;
  const text = body ? String(content[body] ?? '') : '';
  if (body) delete content[body];
  const left = [...JSON.stringify(content).matchAll(GAPS)].map((m) => [m[1].toLowerCase(), m[1]] as const);
  return { ...t, content, text, body, asks: [...new Map(left).values()] };
};

/** Names that begin with it come first, then other names, then what stands in the text. */
export const matching = (list: Kept[], what: string) => {
  const word = what.trim().toLowerCase();
  const place = (t: Kept) => {
    const name = t.id.toLowerCase();
    return name.startsWith(word) ? 0 : name.includes(word) ? 1 : t.text.toLowerCase().includes(word) ? 2 : 3;
  };
  return word ? [0, 1, 2].flatMap((n) => list.filter((t) => place(t) === n)) : list;
};

export const Shot = (p: { of: Pick<Kept, 'type' | 'picture'> }) => {
  const [lost, setLost] = createSignal(false);
  return (
    <span class="along-shot">
      <Show when={!lost() && p.of.picture} fallback={<Icon name={p.of.type === 'image' ? 'image' : 'file'} size={18} />}>
        {(src) => <img src={src()} alt="" loading="lazy" decoding="async" onError={() => setLost(true)} />}
      </Show>
    </span>
  );
};

const One = (p: { of: Kept }) => (
  <>
    <Show when={!p.of.plain}>
      <Shot of={p.of} />
    </Show>
    <span class="words">
      <b class="cut">{p.of.id}</b>
      <span class="brief" dir="auto">
        {p.of.text || p.of.what}
      </span>
    </span>
    <Show when={!p.of.plain}>
      <small class="tag">{kind(p.of.type)}</small>
    </Show>
  </>
);

export const QUICK = 'quick-texts';
/** The list above the message box after a slash. The box keeps the cursor and the keys, also after a press here. */
export const Quick = (p: { list: Kept[]; at: number; pick: (t: Kept) => void; close: () => void }) => {
  let box!: HTMLDivElement;
  createEffect(() => p.list.length && box.children[p.at]?.scrollIntoView({ block: 'nearest' }));
  return (
    <div class="quick" onMouseDown={(e) => e.preventDefault()}>
      <div class="top">
        <b class="small">Saved texts</b>
        <button type="button" class="icon" aria-label="Close the saved texts" onClick={p.close}>
          <Icon name="x" size={18} />
        </button>
      </div>
      <div class="list" id={QUICK} role="listbox" aria-label="Saved texts" ref={box}>
        <For each={p.list}>
          {(t, n) => (
            // biome-ignore lint/a11y/useKeyWithClickEvents: the keys are read in the message box.
            // biome-ignore lint/a11y/useFocusableInteractive: the box points at it with aria-activedescendant.
            <div id={`${QUICK}-${n()}`} role="option" aria-selected={n() === p.at} class="saved" onClick={() => p.pick(t)}>
              <One of={t} />
            </div>
          )}
        </For>
      </div>
    </div>
  );
};

/** `now` is what stands in the message box and can be kept. */
export const Saved = (p: { onClose: () => void; now: string; pick: (t: Kept) => void }) => {
  const [list] = createResource(keptTexts);
  const [query, setQuery] = createSignal('');
  let name!: HTMLInputElement;
  const save = async () => {
    const it = name.value.trim();
    if (!it) throw miss('name', 'Give it a name.');
    if (it.includes('/')) throw miss('name', 'Leave out the slash.');
    if (new TextEncoder().encode(it).length > 64) throw miss('name', 'Make it shorter, 64 characters at most.');
    if (
      (await keptTexts()).some((t) => t.id === it) &&
      !(await sure(`Replace “${it}”?`, 'There is a saved text with this name. What it holds now is gone then.', 'Replace it'))
    )
      return;
    await ask('PUT /templates/{id}', { id: it, content: { type: 'text', text: p.now } });
    p.onClose();
    tell(`Saved. Type /${it} to use it.`);
  };
  return (
    <Sheet title="Saved texts" onClose={p.onClose}>
      <Show when={!list.error} fallback={<Note kind="bad">{(list.error as Error).message}</Note>}>
        <Show when={list()} fallback={<Waiting rows={4} />}>
          {(kept) => (
            <>
              <Show when={p.now && may('manage')}>
                <Fold title="Save what you wrote" now={<span dir="auto">{p.now}</span>}>
                  <form class="form" onSubmit={(e) => (e.preventDefault(), e.currentTarget.querySelector<HTMLElement>('.btn')?.click())}>
                    <Field label="Name" hint="You find it by this name.">
                      <input class="in" name="name" ref={name} maxlength="64" autocomplete="off" placeholder="opening-hours" />
                    </Field>
                    <Act class="go" run={save}>
                      Save
                    </Act>
                  </form>
                </Fold>
              </Show>
              <Show when={kept().length > 8}>
                <Field label="Search">
                  <input
                    class="in"
                    type="search"
                    autocomplete="off"
                    // A search is nothing to lose, so the window closes without asking.
                    onInput={(e) => (e.stopPropagation(), setQuery(e.currentTarget.value))}
                    onChange={(e) => e.stopPropagation()}
                  />
                </Field>
              </Show>
              <ul class="rows">
                <For
                  each={matching(kept(), query())}
                  fallback={
                    <Show when={!kept().length} fallback={<li class="quiet">Nothing found. Try another word.</li>}>
                      <Empty icon="reply" title="No saved texts yet">
                        <p>Save what you write often, such as a price or your address.</p>
                        <p>Type / in the message box, and your saved texts open there.</p>
                        <a class="btn" href={href('n', id(), 'replies')}>
                          Write one
                        </a>
                      </Empty>
                    </Show>
                  }
                >
                  {(t) => (
                    <li>
                      <button type="button" class="saved" onClick={() => (p.onClose(), p.pick(t))}>
                        <One of={t} />
                      </button>
                    </li>
                  )}
                </For>
              </ul>
            </>
          )}
        </Show>
      </Show>
    </Sheet>
  );
};

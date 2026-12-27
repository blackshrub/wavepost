// A chat with a bot that never leaves this page.
import { createSignal, For, type JSX, Match, onCleanup, onMount, Show, Switch } from 'solid-js';
import { ask, type In, Refusal } from '../api';
import { id } from '../state';
import type { Content } from '../types';
import { labelOf, Text } from '../ui/content';
import { Icon } from '../ui/icons';
import { kind } from '../words';

/** The chats with each bot, and how the last test went, stay while somebody looks at something else. A reload keeps the second. */
const talks = new Map<string, { lines: Said[]; talk?: string; handed: boolean }>();
const mark = (bot: string) => `wavepost.tried.${bot}`;
export const tried = (bot: string) => {
  const went = sessionStorage.getItem(mark(bot));
  return went === null ? undefined : went === 'well';
};

type Said = { mine: boolean; text?: string; content?: Content; note?: JSX.Element; bad?: boolean };

const Taps = (p: { all: string[]; tap: (text: string) => void; last: boolean }) => (
  <div class="taps">
    <For each={p.all}>
      {(text) => (
        <button type="button" disabled={!p.last} onClick={() => p.tap(text)}>
          {text}
        </button>
      )}
    </For>
  </div>
);
/** The answer as a phone shows it. What can be tapped there can be tapped here. */
const Shown = (p: { of: Content; tap: (text: string) => void; last: boolean }) => {
  const c = p.of as Content & Record<string, unknown>;
  const rows = () => (c.type === 'list' ? c.sections.flatMap((s) => s.rows.map((r) => r.title)) : []);
  const words = () => String(c.text ?? c.caption ?? c.question ?? '');
  const link = () => ((c.file as { url?: string } | undefined)?.url ?? '').replace(/^data:.*/, '');
  return (
    <>
      <Show when={c.type === 'buttons' && c.title}>
        <b>{String(c.title)}</b>
      </Show>
      <Show when={!['text', 'buttons', 'list', 'poll', 'quiz'].includes(c.type)}>
        <span class="quiet small">
          {kind(c.type)}
          <Show when={link()}>
            {', '}
            <a href={link()} target="_blank" rel="noreferrer noopener">
              open it
            </a>
          </Show>
        </span>
      </Show>
      <Show when={words()}>
        <Text text={words()} />
      </Show>
      <Switch>
        <Match when={c.type === 'buttons'}>
          <Taps all={(c.type === 'buttons' ? c.buttons : []).map(labelOf)} tap={p.tap} last={p.last} />
        </Match>
        <Match when={c.type === 'list'}>
          <Taps all={rows()} tap={p.tap} last={p.last} />
        </Match>
        <Match when={c.type === 'poll' || c.type === 'quiz'}>
          <Taps all={(c.options as string[]) ?? []} tap={p.tap} last={p.last} />
        </Match>
      </Switch>
    </>
  );
};

const SILENT = { words: 'none of the words that start it is in there', hours: 'it is outside its hours' };

export const TryIt = (p: {
  bot: string;
  name: string;
  changes: () => Record<string, unknown> | undefined;
  may: boolean;
  went: (well: boolean) => void;
}) => {
  const before = talks.get(p.bot);
  const [lines, setLines] = createSignal<Said[]>(before?.lines ?? []);
  const [talk, setTalk] = createSignal<string | undefined>(before?.talk);
  const [busy, setBusy] = createSignal(false);
  const [took, setTook] = createSignal('');
  // The bot handed over, so a person would answer now.
  const [handed, setHanded] = createSignal(before?.handed ?? false);
  onCleanup(() => talks.set(p.bot, { lines: lines(), talk: talk(), handed: handed() }));
  const went = (well: boolean) => {
    sessionStorage.setItem(mark(p.bot), well ? 'well' : 'badly');
    p.went(well);
  };
  let list!: HTMLElement;
  onMount(() => before && list.scrollTo(0, list.scrollHeight));
  let field!: HTMLTextAreaElement;
  let turn = 0;
  onMount(() => matchMedia('(pointer: fine)').matches && field.focus({ preventScroll: true }));
  const add = (...more: Said[]) => setLines((all) => [...all, ...more]);
  const again = () => {
    turn++;
    setLines([]);
    setTalk();
    setTook('');
    setBusy(false);
    setHanded(false);
    field.focus();
  };
  const send = async (text = field.value.trim(), anyway = false) => {
    if (!text || busy() || handed()) return;
    const mine = ++turn;
    field.value = '';
    if (!anyway) add({ mine: true, text });
    setBusy(true);
    setTook('');
    try {
      const answer = await ask('POST /devices/{device}/bots/{id}/test', {
        device: id(),
        id: p.bot,
        text,
        conversation: talk(),
        changes: p.changes(),
        anyway,
      } as In<'POST /devices/{device}/bots/{id}/test'>);
      if (mine !== turn) return;
      setTalk(answer.conversation);
      if (answer.silent) {
        const why = SILENT[answer.silent];
        const ask = (
          <>
            The bot would not answer this: {why}.{' '}
            <button type="button" class="link" onClick={() => send(text, true)}>
              Ask it anyway
            </button>
          </>
        );
        return add({ mine: false, note: ask });
      }
      went(true);
      const seconds = (answer.took_ms / 1000).toFixed(answer.took_ms < 9950 ? 1 : 0);
      for (const step of answer.steps) {
        if (step.type === 'message') add({ mine: false, content: step.content });
        else if (step.type === 'person') {
          setHanded(true);
          add({ mine: false, note: 'Here the bot hands over. It is quiet now, and one of you answers.' });
        } else if (step.type === 'end') add({ mine: false, note: 'The conversation ends here.' });
      }
      if (!answer.steps.length) add({ mine: false, note: `It answered nothing, after ${seconds} s.` });
      else if (answer.took_ms) setTook(Number(seconds) ? `Answered in ${seconds} s` : 'Answered in less than 0.1 s');
    } catch (e) {
      if (mine !== turn) return;
      went(false);
      add({ mine: false, bad: true, note: e instanceof Refusal ? e.message : String((e as Error).message) });
      if (!field.value) field.value = text;
    } finally {
      if (mine === turn) setBusy(false);
    }
  };
  const lastOne = (n: number) =>
    !busy() &&
    !lines()
      .slice(n + 1)
      .some((l) => l.mine);
  return (
    <section class="try" aria-label={`Try ${p.name}`}>
      <header>
        <div>
          <h2>Try it</h2>
          <p class="quiet small">{p.changes() ? 'With your unsaved changes' : 'Nothing goes to WhatsApp'}</p>
        </div>
        <Show when={lines().length}>
          <button type="button" class="btn plain" onClick={again}>
            <Icon name="again" size={18} />
            Start again
          </button>
        </Show>
      </header>
      <div class="talk" ref={(e) => (list = e)}>
        <ol class="said" aria-live="polite">
          <Show when={!lines().length}>
            <li class="first quiet">Write what a customer would write. The bot answers here as it would on their phone.</li>
          </Show>
          <For each={lines()}>
            {(l, n) => (
              <Show
                when={!l.note}
                fallback={
                  <li class={l.bad ? 'aside bad' : 'aside'}>
                    <Show when={l.bad}>
                      <Icon name="warn" size={16} />
                    </Show>
                    <span>{l.note}</span>
                  </li>
                }
              >
                <li class="line new" classList={{ mine: l.mine }}>
                  <div class="bubble">
                    <Show when={l.content} fallback={<p class="text">{l.text}</p>}>
                      {(c) => <Shown of={c()} tap={send} last={lastOne(n())} />}
                    </Show>
                  </div>
                </li>
              </Show>
            )}
          </For>
          <Show when={took()}>
            <li class="aside">{took()}</li>
          </Show>
          <Show when={busy()}>
            <li class="line new">
              <div class="bubble dots" role="status" aria-label="The bot is thinking">
                <i />
                <i />
                <i />
              </div>
            </li>
          </Show>
        </ol>
      </div>
      <form class="write" onSubmit={(e) => (e.preventDefault(), send())}>
        <textarea
          ref={field}
          rows="1"
          dir="auto"
          disabled={!p.may || handed()}
          placeholder={handed() ? 'Start again to go on' : p.may ? 'Write to the bot' : 'Your key may read, not try'}
          aria-label="Write to the bot"
          onKeyDown={(e) => e.key === 'Enter' && !e.shiftKey && !e.isComposing && (e.preventDefault(), send())}
        />
        <button type="submit" class="icon go" aria-label="Send" disabled={!p.may || handed()}>
          <Icon name="send" />
        </button>
      </form>
    </section>
  );
};

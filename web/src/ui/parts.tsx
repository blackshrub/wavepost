// The parts every screen is made of. One of each.
import {
  children,
  createEffect,
  createSignal,
  createUniqueId,
  For,
  type JSX,
  onCleanup,
  onMount,
  type ParentProps,
  type Resource,
  Show,
  Suspense,
} from 'solid-js';
import { Refusal } from '../api';
import { said } from '../words';
import { Icon, type IconName } from './icons';

const STOPS = ['queued', 'sending', 'accepted', 'delivered', 'read'];
/** How far a message got: five dots, full up to the stop it reached. What failed says so in words. */
export const Dots = (p: { state: string; word?: boolean }) => (
  <span class="state" classList={{ worded: p.word }} data-state={p.state} title={said(p.state)}>
    <Show when={p.state !== 'failed'} fallback={<Icon name="warn" size={14} />}>
      <span class="stops" role="img" aria-label={said(p.state)} aria-hidden={p.word}>
        <For each={STOPS}>{(_, i) => <i classList={{ on: i() <= STOPS.indexOf(p.state) }} />}</For>
      </span>
    </Show>
    <Show when={p.word || p.state === 'failed'}>
      <span>{said(p.state)}</span>
    </Show>
  </span>
);

const tone = (id: string) => [...id].reduce((sum, c) => (sum * 31 + c.charCodeAt(0)) >>> 0, 7) % 6;
export const Face = (p: { id: string; name?: string | null; group?: boolean }) => (
  <span class={`face tone${tone(p.id)}`} aria-hidden="true">
    <Show when={p.name && /\p{L}/u.test(p.name)} fallback={<Icon name={p.group ? 'people' : 'person'} />}>
      {[...(p.name ?? '').trim()].find((c) => /\p{L}/u.test(c))?.toUpperCase()}
    </Show>
  </span>
);

export const Note = (p: ParentProps<{ kind?: 'ask' | 'bad' | 'good'; icon?: IconName }>) => (
  <div class={`note ${p.kind ?? ''}`} role={p.kind === 'bad' ? 'alert' : undefined}>
    <Icon name={p.icon ?? (p.kind === 'good' ? 'check' : p.kind ? 'warn' : 'info')} />
    <div>{p.children}</div>
  </div>
);
export const Empty = (p: ParentProps<{ icon?: IconName; title: string }>) => (
  <div class="empty">
    <Show when={p.icon}>{(name) => <Icon name={name()} size={28} />}</Show>
    <h2>{p.title}</h2>
    {p.children}
  </div>
);
export const Waiting = (p: { rows?: number; high?: number }) => {
  // Shown only when an answer takes longer than a moment, so a fast one does not flicker.
  const [late, setLate] = createSignal(false);
  const t = setTimeout(() => setLate(true), 250);
  onCleanup(() => clearTimeout(t));
  return (
    <div class="waits" role="status" aria-label="Loading">
      <Show when={late()}>
        <For each={Array.from({ length: p.rows ?? 6 })}>{() => <div class={`wait h${p.high ?? 56}`} />}</For>
      </Show>
    </div>
  );
};

type Toast = { id: number; text: string; bad?: boolean; act?: { word: string; run: () => void } };
const [toasts, setToasts] = createSignal<Toast[]>([]);
let last = 0;
export function tell(text: string, more: Omit<Toast, 'id' | 'text'> = {}) {
  const id = ++last;
  // The same words again take the place of the ones before, so that saving five things is not a pile of five.
  setToasts((all) => [...all.filter((t) => t.text !== text).slice(-2), { id, text, ...more }]);
  setTimeout(() => setToasts((all) => all.filter((t) => t.id !== id)), more.bad || more.act ? 8000 : 3500);
}
export const wrong = (e: unknown) => {
  if ((e as Error)?.name !== 'AbortError')
    tell(e instanceof Refusal ? e.message : `This did not work: ${(e as Error)?.message ?? e}`, { bad: true });
};
export const Toasts = () => {
  let box!: HTMLDivElement;
  // In the top layer, so that it is seen over an open window.
  createEffect(() => {
    if (toasts().length) {
      box.hidePopover();
      box.showPopover();
    }
  });
  return (
    <div class="toasts" popover="manual" ref={box} aria-live="polite">
      <For each={toasts()}>
        {(t) => (
          <div class={t.bad ? 'toast bad' : 'toast'}>
            <span>{t.text}</span>
            <Show when={t.act}>
              {(act) => (
                <button
                  type="button"
                  onClick={() => {
                    act().run();
                    setToasts((all) => all.filter((x) => x !== t));
                  }}
                >
                  {act().word}
                </button>
              )}
            </Show>
          </div>
        )}
      </For>
    </div>
  );
};
export const copy = (text: string, what = 'Copied') =>
  (navigator.clipboard?.writeText(text) ?? Promise.reject()).then(
    () => tell(what),
    () => {
      // Without HTTPS a browser has no clipboard for a page, and the old way still works.
      const area = Object.assign(document.createElement('textarea'), { value: text });
      (document.querySelector('dialog[open]') ?? document.body).append(area);
      area.select();
      document.execCommand('copy');
      area.remove();
      tell(what);
    },
  );

/**
 * Code to take along. Long lines wrap, and what wraps stands deeper than its line, so nothing is cut off on a phone. Each line is a block,
 * which ends it already: with a line feed of its own, code that is marked by hand would be copied with empty lines in between.
 */
export const Code = (p: { text: string; name?: string }) => (
  <div class="code">
    <div class="codehead">
      <span>{p.name}</span>
      <button type="button" onClick={() => copy(p.text)}>
        <Icon name="copy" size={18} />
        Copy
      </button>
    </div>
    <pre>
      <For each={p.text.split('\n')}>
        {(line) => <span style={{ '--in': `${Math.min(line.search(/\S|$/), 12)}ch` }}>{line || '\n'}</span>}
      </For>
    </pre>
  </div>
);

/** A button that says when its work goes on, cannot be pressed twice, and shows what went wrong. */
type Press = { run: () => unknown; class?: string; icon?: IconName; disabled?: boolean; title?: string; submit?: boolean };
/** With `submit` the Enter key in a field of its form presses it too. */
export const Act = (p: ParentProps<Press>) => {
  const [busy, setBusy] = createSignal(false);
  let button!: HTMLButtonElement;
  const press = async () => {
    if (busy()) return;
    setBusy(true);
    // What the last try said is over.
    setToasts((all) => all.filter((t) => !t.bad));
    try {
      await p.run();
    } catch (e) {
      const field = e instanceof Refusal && e.field && button.closest('dialog, .page')?.querySelector<HTMLElement>(`[name="${e.field}"]`);
      if (field) {
        field.dispatchEvent(new CustomEvent('missed', { detail: (e as Error).message, bubbles: true }));
        field.focus();
      } else wrong(e);
    } finally {
      setBusy(false);
    }
  };
  return (
    <button
      type={p.submit ? 'submit' : 'button'}
      ref={button}
      class={`btn ${p.class ?? ''}`}
      onClick={press}
      disabled={p.disabled}
      aria-busy={busy()}
      title={p.title}
    >
      <Show when={!busy()} fallback={<span class="busy" />}>
        <Show when={p.icon}>{(name) => <Icon name={name()} size={18} />}</Show>
      </Show>
      {p.children}
    </button>
  );
};

/** What a closed window leaves behind goes out the way it came. The window itself is gone by then, so the next one can open at once. */
/** Brings the keys back into the page when what they stood on is gone, also when the new page needs a moment. */
const settle = () => {
  for (const ms of [0, 250, 900])
    setTimeout(() => {
      if (document.activeElement && document.activeElement !== document.body) return;
      const top = [...document.querySelectorAll<HTMLElement>('dialog[open]')].at(-1) ?? document.getElementById('main');
      top?.focus({ preventScroll: true });
    }, ms);
};

const slideOut = (box: HTMLDialogElement) => {
  const at = box.querySelector('.body')?.scrollTop ?? 0;
  const under = [...document.querySelectorAll('dialog[open]')].filter((other) => other !== box).at(-1) ?? document.body;
  // Gives the focus back to what opened it.
  box.close();
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const rest = document.createElement('div');
  rest.className = box.className;
  rest.append(...box.childNodes);
  const veil = document.createElement('div');
  veil.className = 'leaves';
  veil.inert = true;
  veil.append(rest);
  under.append(veil);
  rest.querySelector('.body')?.scrollTo(0, at);
  setTimeout(() => veil.remove(), 150);
};

/** What has been read, or nothing yet. Asking for it any other way would hide everything around it until the answer comes. */
export const sofar = <T,>(r: Resource<T>) => (r.state === 'ready' || r.state === 'refreshing' ? r.latest : undefined);

/** A window from the side for making and changing things. Escape, the cross and the back button close it, and ask first
 *  when somebody has begun to fill it in. */
export const Sheet = (p: ParentProps<{ title: string; onClose: () => void; foot?: JSX.Element; wide?: boolean }>) => {
  let box!: HTMLDialogElement;
  let begun = false;
  let asking = false;
  let gone = false;
  const mine = createUniqueId();
  const step = () => history.pushState({ ...history.state, window: mine }, '');
  const leave = async () => {
    if (asking) return;
    asking = true;
    const yes = !begun || (await sure('Close without saving?', 'What you filled in here is not kept.', 'Close it', true, 'Go on writing'));
    asking = false;
    if (yes) p.onClose();
    return yes;
  };
  const back = async () => {
    if (history.state?.window !== mine && !(await leave())) step();
  };
  const unsaved = (e: Event) => begun && e.preventDefault();
  // The browser goes to the cross. With a mouse and keys the first field is better, on a phone it would open the keyboard.
  const begin = () => {
    const at = document.activeElement;
    if (!at || at === document.body || at === box || at.closest('dialog > header')) {
      const field = matchMedia('(pointer: fine)').matches
        ? box.querySelector<HTMLElement>('.body :is(input, textarea, select):enabled')
        : null;
      const visible = field?.checkVisibility?.() ?? !!field?.getClientRects().length;
      const target = field && visible && field.getBoundingClientRect().bottom < innerHeight ? field : box;
      target.focus({ preventScroll: true });
    }
  };
  // What is inside may still wait for an answer. The window is there at once, and so is the page behind it.
  const Inside = () => {
    onMount(begin);
    return p.children;
  };
  const Foot = () => {
    const foot = children(() => p.foot);
    return (
      <Show when={foot()}>
        <footer>{foot()}</footer>
      </Show>
    );
  };
  onMount(() => {
    box.showModal();
    step();
    addEventListener('popstate', back);
    addEventListener('beforeunload', unsaved);
  });
  onCleanup(() => {
    gone = true;
    slideOut(box);
    removeEventListener('popstate', back);
    removeEventListener('beforeunload', unsaved);
    settle();
    // Later, because whoever saved may go to a new address right now, and that takes the place of this step.
    setTimeout(() => history.state?.window === mine && history.back());
  });
  return (
    <dialog
      class={p.wide ? 'sheet wide' : 'sheet'}
      ref={box}
      // @ts-expect-error A window may take the focus itself, so that no field opens the keyboard of a phone.
      tabindex={-1}
      onCancel={(e) => e.target === box && (e.preventDefault(), leave())}
      onKeyDown={(e) => e.key === 'Escape' && !box.querySelector(':popover-open') && (e.preventDefault(), leave())}
      onInput={() => {
        begun = true;
      }}
      onChange={() => {
        begun = true;
      }}
      onClose={(e) => !gone && e.target === box && p.onClose()}
      aria-label={p.title}
    >
      <header>
        <h2>{p.title}</h2>
        <button type="button" class="icon" aria-label="Close" onClick={leave}>
          <Icon name="x" />
        </button>
      </header>
      <div class="body">
        <Suspense fallback={<p class="quiet">One moment.</p>}>
          <Inside />
        </Suspense>
      </div>
      <Suspense>
        <Foot />
      </Suspense>
    </dialog>
  );
};

type Question = { title: string; text: string; word: string; bad?: boolean; stay: string; answer: (yes: boolean) => void };
const [question, setQuestion] = createSignal<Question>();
/** Only for what nothing can undo. */
export const sure = (title: string, text: string, word: string, bad = true, stay = 'Keep it') =>
  new Promise<boolean>((answer) => setQuestion({ title, text, word, bad, stay, answer }));
export const Questions = () => (
  <Show when={question()} keyed>
    {(q) => {
      let box!: HTMLDialogElement;
      let yes = false;
      onMount(() => box.showModal());
      return (
        <dialog class="ask-box" ref={box} onClose={() => (setQuestion(), q.answer(yes), settle())} aria-label={q.title}>
          <h2>{q.title}</h2>
          <p class="quiet">{q.text}</p>
          <div class="row end">
            <button type="button" class="btn" onClick={() => box.close()}>
              {q.stay}
            </button>
            <button type="button" class={q.bad ? 'btn no' : 'btn go'} onClick={() => ((yes = true), box.close())}>
              {q.word}
            </button>
          </div>
        </dialog>
      );
    }}
  </Show>
);

/** A button with choices behind it. The browser closes it, and keeps it above everything. */
export const Menu = (p: ParentProps<{ button: (open: () => boolean) => JSX.Element; label: string; class?: string; up?: boolean }>) => {
  const id = createUniqueId();
  const [open, setOpen] = createSignal(false);
  let button!: HTMLButtonElement;
  let box!: HTMLDivElement;
  const place = () => {
    const at = button.getBoundingClientRect();
    const size = box.getBoundingClientRect();
    const below = at.bottom + size.height + 8 < innerHeight && !p.up;
    box.style.top = `${below ? at.bottom + 4 : Math.max(8, at.top - size.height - 4)}px`;
    box.style.left = `${Math.max(8, Math.min(at.left, innerWidth - size.width - 8))}px`;
  };
  const move = (e: KeyboardEvent) => {
    const all = [...box.querySelectorAll<HTMLElement>('button, a')];
    const at = all.indexOf(document.activeElement as HTMLElement);
    const to = e.key === 'ArrowDown' ? at + 1 : e.key === 'ArrowUp' ? at - 1 : undefined;
    if (to === undefined) return;
    e.preventDefault();
    all.at(to % all.length)?.focus();
  };
  return (
    <>
      <button type="button" ref={button} class={p.class ?? 'icon'} popovertarget={id} aria-expanded={open()} aria-label={p.label}>
        {p.button(open)}
      </button>
      <div
        class="menu"
        popover
        id={id}
        ref={box}
        onKeyDown={move}
        onClick={(e) => (e.target as Element).closest('button, a') && box.hidePopover()}
        onToggle={(e) => (setOpen(e.newState === 'open'), open() && (place(), box.querySelector<HTMLElement>('button, a')?.focus()))}
      >
        <Show when={open()}>{p.children}</Show>
      </div>
    </>
  );
};

export const Field = (p: ParentProps<{ label: string; hint?: JSX.Element; wrong?: string | false }>) => {
  const [missed, setMissed] = createSignal('');
  const mark = (e: Event, text: string) => {
    setMissed(text);
    (e.target as Element).setAttribute('aria-invalid', String(!!text));
  };
  return (
    // biome-ignore lint/a11y/noLabelWithoutControl: the field is what the caller puts inside.
    <label
      class="field"
      ref={(box) => box.addEventListener('missed', (e) => mark(e, (e as CustomEvent<string>).detail))}
      onInput={(e) => missed() && mark(e, '')}
    >
      <span>{p.label}</span>
      {p.children}
      <Show
        when={p.wrong || missed()}
        fallback={
          <Show when={p.hint}>
            <span class="hint">{p.hint}</span>
          </Show>
        }
      >
        <span class="wrong" role="alert">
          {p.wrong || missed()}
        </span>
      </Show>
    </label>
  );
};
/** A number from 0 on. What does not fit stays in the field, with the reason under it, and is not saved. */
export const Amount = (p: {
  label: string;
  hint?: JSX.Element;
  value: number | null | undefined;
  least?: number;
  most?: number;
  set: (n: number | null) => void;
}) => {
  const [wrong, setWrong] = createSignal('');
  const check = (e: Event & { currentTarget: HTMLInputElement }) => {
    const box = e.currentTarget;
    const fits = box.checkValidity();
    setWrong(fits ? '' : p.most ? `Write a whole number from ${p.least ?? 0} to ${p.most}.` : 'Write a whole number, 0 or more.');
    if (fits) p.set(box.value === '' ? null : Number(box.value));
  };
  return (
    <Field label={p.label} hint={p.hint} wrong={wrong()}>
      <input
        class="in num"
        type="number"
        inputmode="numeric"
        min={p.least ?? 0}
        max={p.most}
        aria-invalid={wrong() ? 'true' : undefined}
        value={p.value ?? ''}
        onChange={check}
      />
    </Field>
  );
};
export const Switch = (p: ParentProps<{ on: boolean; set: (on: boolean) => void; label: string; hint?: string; disabled?: boolean }>) => (
  <label class="switch">
    <span>
      <b>{p.label}</b>
      <Show when={p.hint}>
        <br />
        <span class="quiet small">{p.hint}</span>
      </Show>
    </span>
    <input
      type="checkbox"
      role="switch"
      aria-checked={p.on}
      checked={p.on}
      disabled={p.disabled}
      onChange={(e) => p.set(e.currentTarget.checked)}
    />
  </label>
);
export const Tick = (p: { on: boolean; set: (on: boolean) => void; label: JSX.Element; hint?: string }) => (
  <label class="tick">
    <input type="checkbox" checked={p.on} onChange={(e) => p.set(e.currentTarget.checked)} />
    <span>{p.label}</span>
    <Show when={p.hint}>
      <small>{p.hint}</small>
    </Show>
  </label>
);
/** The head of a screen: what it is, one line about it, and the one thing to do. */
export const Head = (p: ParentProps<{ title: string; about?: JSX.Element }>) => (
  <header class="head">
    <div>
      <h1>{p.title}</h1>
      <Show when={p.about}>
        <p class="quiet">{p.about}</p>
      </Show>
    </div>
    <div class="row">{p.children}</div>
  </header>
);

/** One group of settings: closed it says what is set, open it can be changed. */
export const Fold = (p: ParentProps<{ title: string; now: JSX.Element; open?: boolean }>) => {
  let box!: HTMLDetailsElement;
  onMount(() =>
    box.addEventListener('missed', () => {
      box.open = true;
    }),
  );
  return (
    <details class="fold" ref={box} open={p.open}>
      <summary>
        <span>
          <b>{p.title}</b>
          <small class="quiet now">{p.now}</small>
        </span>
        <Icon name="down" />
      </summary>
      <div class="form">{p.children}</div>
    </details>
  );
};

// A program sent somebody here to be let in. It goes back with a key of its own, like any other in the list of keys.
import { createResource, createSignal, Match, Show, Switch } from 'solid-js';
import { raw } from '../api';
import { may } from '../state';
import type { Scope } from '../types';
import { Act, Empty, Note, Waiting } from '../ui/parts';
import { keyForm } from './keys';

/** `place` is where the key goes, and nothing for a program on this computer. */
type Who = { name: string; place: string | null; permissions: Scope[]; refuse: string };

const asked = () => Object.fromEntries(new URLSearchParams(location.search));

const Decide = (p: { who: Who }) => {
  const { wish, Fields } = keyForm(undefined, p.who);
  const [done, setDone] = createSignal(false);
  // A program with an address of its own opens beside this page, and the page stays.
  const leave = (to: string) => {
    setDone(true);
    location.assign(to);
  };
  const allow = async () => {
    const answer = await raw('POST', '/oauth/allow', { asked: asked(), key: wish() }, { quiet: true });
    leave((await answer.json()).go);
  };
  return (
    <Show
      when={!done()}
      fallback={
        <Empty icon="check" title="Go back to the program">
          <p>You can close this page.</p>
        </Empty>
      }
    >
      <div class="form page">
        <img src="icon.svg" alt="" width="56" height="56" />
        <h1>
          <Show when={p.who.name} fallback="A program wants to use your WhatsApp">
            {(name) => <>{name()} wants to use your WhatsApp</>}
          </Show>
        </h1>
        <p>
          <Show when={p.who.place} fallback="It says that it runs on this computer.">
            {(place) => (
              <>
                Its key goes to <b>{place()}</b>.
              </>
            )}
          </Show>{' '}
          You can change or end the key at any time, under Keys.
        </p>
        <Note kind="ask">Go on only if you started this yourself, just now.</Note>
        <Fields />
        <div class="row">
          <Act class="go" run={allow}>
            Allow
          </Act>
          <button type="button" class="btn" onClick={() => leave(p.who.refuse)}>
            Refuse
          </button>
        </div>
      </div>
    </Show>
  );
};

export const Allow = () => {
  const [who] = createResource(async (): Promise<Who> => (await raw('POST', '/oauth/look', asked(), { quiet: true })).json());
  return (
    <main class="door allow">
      <Switch fallback={<Waiting rows={3} />}>
        <Match when={!may('admin')}>
          <Empty icon="key" title="Only for whoever runs the gateway">
            <p>Your key may not let a program in. Sign in with one that may do everything.</p>
          </Empty>
        </Match>
        <Match when={who.error}>
          <Empty icon="warn" title="This program cannot be let in">
            <p>{(who.error as Error).message}</p>
          </Empty>
        </Match>
        <Match when={who()} keyed>
          {(one) => <Decide who={one} />}
        </Match>
      </Switch>
    </main>
  );
};

// A group: what it is called, who is in it, and what an admin can change.
import { createMemo, createResource, createSignal, For, Show } from 'solid-js';
import { ask, miss } from '../api';
import { id, may } from '../state';
import type { Change, Group, GroupState, Participant } from '../types';
import { Icon } from '../ui/icons';
import { Act, copy, Face, Field, Menu, Switch, sure, tell, Waiting, wrong } from '../ui/parts';
import { many, phone } from '../words';

type Wish = 'only_admins_send' | 'only_admins_edit' | 'approve_members';
const WISHES: [Wish, string, string][] = [
  ['only_admins_send', 'Only admins can write', 'Everybody else can read along.'],
  ['only_admins_edit', 'Only admins can change the name and the picture', 'Otherwise everybody in the group can.'],
  ['approve_members', 'Admins let new people in', 'Who opens the link waits until an admin says yes.'],
];
const isAdmin = (p: { role?: string | null }) => p.role === 'admin' || p.role === 'owner';
/** The words of a list of numbers, however somebody wrote it. */
const numbers = (text: string) =>
  text
    .split(/[\n,;，、]+/)
    .map((n) => n.replace(/[^\d@a-z.]/gi, ''))
    .filter(Boolean);

export const Team = (p: { group: string }) => {
  const at = { device: id(), group: p.group };
  const [team, { refetch, mutate }] = createResource(() => ask('GET /devices/{device}/groups/{group}', at));
  const [names] = createResource(async () => {
    const { contacts } = await ask('GET /devices/{device}/contacts', { device: id(), limit: 500 }, { quiet: true }).catch(() => ({
      contacts: [],
    }));
    return new Map(contacts.flatMap((c) => [c.id, c.lid].filter(Boolean).map((one) => [one, c.saved_name || c.name] as const)));
  });
  const admin = () => isAdmin(team.latest ?? {}) && may('manage');
  const [waiting, waits] = createResource(
    () => admin() && team.latest?.settings?.approve_members,
    () => ask('GET /devices/{device}/groups/{group}/requests', at).catch(() => []),
  );
  const [filter, setFilter] = createSignal('');
  const [adding, setAdding] = createSignal(false);
  let name!: HTMLInputElement;
  let about!: HTMLTextAreaElement;
  let more!: HTMLTextAreaElement;

  const called = (one: Participant) => names()?.get(one.id) || names()?.get(one.lid ?? '') || one.username || '';
  const people = createMemo(() => {
    const words = filter().toLowerCase();
    const all = team.latest?.participants ?? [];
    const digits = words.replace(/\D/g, '');
    const found = all.filter((x) => called(x).toLowerCase().includes(words) || (digits && `${x.phone ?? x.id}`.includes(digits)));
    return [...(words ? found : all)].sort((a, b) => Number(isAdmin(b)) - Number(isAdmin(a)));
  });

  /** WhatsApp answers for each person apart. */
  const done = async (changes: Change[], word: (n: number) => string) => {
    const lost = changes.filter((c) => !c.ok);
    const good = changes.length - lost.length;
    if (good) tell(word(good));
    if (lost.length)
      tell(
        lost.some((c) => c.invite_code)
          ? `${lost.map((c) => phone(c.id)).join(', ')} can only join by the link. Copy it above and send it.`
          : `Not for ${lost.map((c) => `${phone(c.id)} (${c.error ?? 'WhatsApp said no'})`).join(', ')}.`,
        { bad: true },
      );
    await refetch();
  };
  const nameOf = (one: Participant) => called(one) || phone(one.phone ?? one.id);
  const change = (what: 'promote' | 'demote' | 'remove', one: Participant, word: string) =>
    ask(`POST /devices/{device}/groups/{group}/participants/${what}`, { ...at, participants: [one.id] }).then((c) =>
      done(c, () => `${nameOf(one)} ${word}.`),
    );
  const wish = (which: Wish, on: boolean) => {
    const was = team.latest as Group;
    mutate({ ...was, settings: { ...(was.settings as GroupState), [which]: on } });
    return ask('PATCH /devices/{device}/groups/{group}/settings', { ...at, [which]: on }).then(
      () => tell('Saved.'),
      (e) => (mutate(was), wrong(e)),
    );
  };

  return (
    <Show
      when={team.latest}
      fallback={
        <Show when={team.error} fallback={<Waiting rows={4} />}>
          <p class="quiet">{team.error.message}</p>
        </Show>
      }
    >
      {(g) => (
        <>
          <Show
            when={admin()}
            fallback={
              <Show when={g().description}>
                <p class="text" dir="auto">
                  {g().description}
                </p>
              </Show>
            }
          >
            <Field label="Name of the group">
              <input class="in" name="name" ref={name} value={g().name ?? ''} maxlength={100} />
            </Field>
            <Field label="Description" hint="Everybody in the group can read it.">
              <textarea class="in" ref={about}>
                {g().description ?? ''}
              </textarea>
            </Field>
            <div class="row">
              <Act
                class="go"
                run={async () => {
                  const [called, words] = [name.value.trim(), about.value.trim()];
                  if (!called) throw miss('name', 'A group needs a name.');
                  if (called !== g().name) await ask('PUT /devices/{device}/groups/{group}/name', { ...at, name: called });
                  if (words !== (g().description ?? ''))
                    await ask('PUT /devices/{device}/groups/{group}/description', { ...at, description: words });
                  await refetch();
                  tell('Saved.');
                }}
              >
                Save
              </Act>
            </div>
            <div class="switches">
              <For each={WISHES}>
                {([which, word, hint]) => <Switch label={word} hint={hint} on={!!g().settings?.[which]} set={(on) => wish(which, on)} />}
              </For>
            </div>
          </Show>

          <Show when={admin() || g().settings?.members_can_share_link}>
            <div class="row">
              <Act
                icon="copy"
                run={async () => copy((await ask('GET /devices/{device}/groups/{group}/invite', at)).link, 'The link is copied.')}
              >
                Copy the invite link
              </Act>
              <Show when={admin()}>
                <Act
                  class="plain"
                  run={async () => {
                    if (!(await sure('Make a new link?', 'The old link stops working for everybody who has it.', 'Make a new one'))) return;
                    copy((await ask('POST /devices/{device}/groups/{group}/invite/reset', at)).link, 'The new link is copied.');
                  }}
                >
                  Make a new link
                </Act>
              </Show>
            </div>
          </Show>

          <Show when={waiting()?.length}>
            <h3>{many(waiting()?.length ?? 0, 'person wants', 'people want')} to join</h3>
            <ul class="people">
              <For each={waiting()}>
                {(one) => {
                  const say = (what: 'approve' | 'reject', word: string) =>
                    ask(`POST /devices/{device}/groups/{group}/requests/${what}`, { ...at, participants: [one.id] })
                      .then((c) => done(c, () => `${phone(one.id)} was ${word}.`))
                      .then(() => waits.refetch());
                  return (
                    <li>
                      <span class="num">{phone(one.id)}</span>
                      <span class="row">
                        <Act class="slim" run={() => say('approve', 'let in')}>
                          Let in
                        </Act>
                        <Act class="plain slim" run={() => say('reject', 'turned away')}>
                          Turn away
                        </Act>
                      </span>
                    </li>
                  );
                }}
              </For>
            </ul>
          </Show>

          <div class="row head">
            <h3>{many(g().participant_count ?? g().participants?.length ?? 0, 'person', 'people')}</h3>
            <Show when={admin() && !adding()}>
              <button type="button" class="btn slim" onClick={() => (setAdding(true), more.focus())}>
                <Icon name="plus" size={16} />
                Add people
              </button>
            </Show>
          </div>
          <Show when={adding()}>
            <Field label="Their numbers" hint="With the country code, one on each line.">
              <textarea class="in" name="people" ref={more} placeholder={'62812…\n62813…'} />
            </Field>
            <div class="row">
              <Act
                class="go"
                run={async () => {
                  const participants = numbers(more.value);
                  if (!participants.length) throw miss('people', 'Write at least one number.');
                  await done(
                    await ask('POST /devices/{device}/groups/{group}/participants', { ...at, participants }),
                    (n) => `${many(n, 'person', 'people')} added.`,
                  );
                  setAdding(false);
                }}
              >
                Add
              </Act>
              <button type="button" class="btn plain" onClick={() => setAdding(false)}>
                Not now
              </button>
            </div>
          </Show>
          <Show when={(g().participants?.length ?? 0) > 12}>
            <input
              class="in"
              type="search"
              placeholder="Find somebody by name or number"
              aria-label="Find somebody by name or number"
              onInput={(e) => setFilter(e.currentTarget.value.trim())}
            />
          </Show>
          <ul class="people team">
            <For each={people()}>
              {(one) => (
                <li>
                  <Face id={one.phone ?? one.id} name={called(one)} />
                  <span class="names">
                    <b class="cut" dir="auto">
                      {nameOf(one)}
                    </b>
                    <Show when={called(one)}>
                      <small class="cut quiet num">{phone(one.phone ?? one.id)}</small>
                    </Show>
                  </span>
                  <Show when={isAdmin(one)}>
                    <span class="tag">{one.role === 'owner' ? 'Owner' : 'Admin'}</span>
                  </Show>
                  <Show when={admin() && one.role !== 'owner'}>
                    <Menu label={`What to do with ${nameOf(one)}`} class="icon" button={() => <Icon name="more" size={18} />}>
                      <button
                        type="button"
                        onClick={() =>
                          (isAdmin(one) ? change('demote', one, 'is no longer an admin') : change('promote', one, 'is now an admin')).catch(
                            wrong,
                          )
                        }
                      >
                        <Icon name="key" />
                        {isAdmin(one) ? 'No longer admin' : 'Make admin'}
                      </button>
                      <button
                        type="button"
                        class="bad"
                        onClick={async () => {
                          if (
                            await sure(
                              `Remove ${nameOf(one)}?`,
                              'They see that they were removed, and no new messages of the group.',
                              'Remove',
                            )
                          )
                            change('remove', one, 'was removed').catch(wrong);
                        }}
                      >
                        <Icon name="x" />
                        Remove from the group
                      </button>
                    </Menu>
                  </Show>
                </li>
              )}
            </For>
          </ul>
          <Show when={!people().length && filter()}>
            <p class="quiet">Nobody here has “{filter()}” in their name or number.</p>
          </Show>
          <Show when={may('manage')}>
            <div class="row">
              <Act
                icon="out"
                class="no"
                run={async () => {
                  if (!(await sure('Leave this group?', 'Nothing new of it arrives. Somebody has to add this number again.', 'Leave')))
                    return;
                  await ask('POST /devices/{device}/groups/{group}/leave', at);
                  tell('You left the group.');
                }}
              >
                Leave the group
              </Act>
            </div>
          </Show>
        </>
      )}
    </Show>
  );
};

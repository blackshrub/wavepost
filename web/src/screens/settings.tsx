// What a number does by itself. Each change is saved at once.
import { createResource, createSignal, For, onMount, Show } from 'solid-js';
import { createStore, reconcile, unwrap } from 'solid-js/store';
import { ask } from '../api';
import type { DeviceSettings, Icon, ServerInfo } from '../types';
import { Amount, Field, Fold, Switch, tell, wrong } from '../ui/parts';
import { devices } from '../state';
import { many } from '../words';
import { Days, here } from './schedules';

const ICONS: [Icon, string][] = [
  ['chrome', 'Chrome'],
  ['firefox', 'Firefox'],
  ['safari', 'Safari'],
  ['edge', 'Edge'],
  ['opera', 'Opera'],
  ['mac', 'Mac'],
  ['windows', 'Windows'],
];

export const Settings = (p: { device: string; way: string; may: boolean }) => {
  /** Some things only a linked phone has. */
  const byPhone = () => p.way === 'phone';
  const [s, set] = createStore({} as DeviceSettings);
  const [ready] = createResource(
    () => p.device,
    (device) => ask('GET /devices/{device}/settings', { device }, { quiet: true }).then((all) => (set(reconcile(all)), true)),
  );
  // Only what was changed is drawn again, so an answer never wipes what somebody is typing in another field.
  const save = (change: Partial<DeviceSettings>) => {
    const same = (from: DeviceSettings) =>
      Object.fromEntries(Object.keys(change).map((k) => [k, from[k as keyof DeviceSettings]])) as Partial<DeviceSettings>;
    const before = same(unwrap(s));
    set(change);
    return ask('PATCH /devices/{device}/settings', { device: p.device, ...change }).then(
      (all) => (set(same(all)), tell('Saved.')),
      (e) => (wrong(e), set(before)),
    );
  };
  /** Devices with a way of their own. A second linked number is none. */
  const others = () => devices.filter((d) => d.id !== p.device && d.connection !== 'phone');
  const official = () => devices.some((d) => d.id === s.important_via && d.connection === 'cloud');
  const template = (change: { name?: string; language?: string }) => {
    const all = { name: s.important_template?.name ?? '', language: s.important_template?.language ?? 'en', ...change };
    // The language alone names no template.
    if (all.name || s.important_template) save({ important_template: all.name ? all : null });
  };
  const words = (e: Event) =>
    (e.currentTarget as HTMLInputElement).value
      .split(',')
      .map((w) => w.trim())
      .filter(Boolean);
  const hours = (change: Partial<NonNullable<DeviceSettings['send_hours']>>) =>
    s.send_hours && save({ send_hours: { ...unwrap(s.send_hours), ...change } });
  /** What is on, in a few words, for a group that is closed. */
  const said = (all: [unknown, string][], none: string) => {
    const on = all.filter(([is]) => is).map(([, word]) => word);
    return on.map((word, at) => (at ? word[0].toLowerCase() + word.slice(1) : word)).join(', ') || none;
  };
  const byItself = () =>
    said(
      [
        [s.reject_calls, 'Refuses calls'],
        [s.mark_read, 'Marks messages as read'],
        [!s.mark_read && s.read_on_answer, 'Marks a chat as read when you answer'],
        [s.show_online, 'Always online'],
      ],
      'Nothing happens by itself',
    );
  const keeps = () =>
    s.only_send
      ? 'Nothing, it only sends'
      : said(
          [
            [s.ignore_groups, 'No groups'],
            [s.ignore_statuses, 'No status updates'],
            [s.ignore_channels, 'No channels'],
            [s.keep_deleted, 'Deleted messages too'],
            [s.refused_files?.length, `No ${s.refused_files?.join(', ')} files`],
            [s.history_days === 0, 'No old messages when linked'],
            [s.history_days, `${many(s.history_days ?? 0, 'day')} of old messages when linked`],
            [s.fetch_files_mb, `Downloads files up to ${s.fetch_files_mb} MB`],
          ],
          'Everything',
        );
  const [server, setServer] = createSignal<ServerInfo>();
  onMount(() => ask('GET /server', {}, { quiet: true }).then(setServer, () => {}));
  /** What counts while the fields are empty. */
  const byServer = () => {
    const info = server();
    if (!byPhone()) return p.way === 'cloud' ? 'The limit that Meta gives this number' : 'No limit';
    if (!info) return 'The limit of the server';
    if (info.new_chats_per_day === 0 && !info.new_chats_per_minute) return 'No limit';
    const day =
      info.new_chats_per_day === null ? '20 on the first day, more each week' : `${info.new_chats_per_day || 'any number'} each day`;
    return `At most ${day}${info.new_chats_per_minute ? `, and ${info.new_chats_per_minute} each minute` : ''}`;
  };
  const newPeople = () => {
    const most = (n: number | null | undefined, word: string) => (n == null ? '' : n === 0 ? `No limit ${word}` : `At most ${n} ${word}`);
    return [most(s.new_chats_per_day, 'each day'), most(s.new_chats_per_minute, 'each minute')].filter(Boolean).join(', ') || byServer();
  };
  return (
    <Show when={ready()}>
      <fieldset class="settings folds" disabled={!p.may}>
        <Fold title="Calls and read receipts" now={byItself()}>
          <Switch
            label="Refuse calls"
            hint="The other side hears that nobody answers."
            on={!!s.reject_calls}
            set={(on) => save({ reject_calls: on })}
          />
          <Show when={s.reject_calls}>
            <Field label="And write them">
              <input
                class="in"
                value={s.reject_call_reply ?? ''}
                placeholder="We cannot take calls. Please write to us."
                onChange={(e) => save({ reject_call_reply: e.currentTarget.value.trim() || null })}
              />
            </Field>
          </Show>
          <Switch
            label="Mark messages as read by itself"
            hint="People see at once that it was read, also when nobody looked."
            on={!!s.mark_read}
            set={(on) => save({ mark_read: on })}
          />
          <Show when={!s.mark_read}>
            <Switch
              label="Mark a chat as read when you answer it"
              hint="As on a phone: whoever writes back has read what stood there."
              on={!!s.read_on_answer}
              set={(on) => save({ read_on_answer: on })}
            />
          </Show>
          <Show when={byPhone()}>
            <Switch
              label="Show this number as online all the time"
              hint="Its phone stays silent for new messages then."
              on={!!s.show_online}
              set={(on) => save({ show_online: on })}
            />
          </Show>
        </Fold>
        <Fold title="What is kept here" now={keeps()}>
          <Switch
            label="Keep groups out"
            hint="Messages of groups are not stored and not told to your programs."
            on={!!s.ignore_groups}
            set={(on) => save({ ignore_groups: on })}
          />
          <Switch label="Keep status updates out" on={!!s.ignore_statuses} set={(on) => save({ ignore_statuses: on })} />
          <Switch label="Keep channels out" on={!!s.ignore_channels} set={(on) => save({ ignore_channels: on })} />
          <Switch
            label="Keep messages that people delete"
            hint="They stay here with a mark, also when their writer deleted them for everyone."
            on={!!s.keep_deleted}
            set={(on) => save({ keep_deleted: on })}
          />
          <Switch
            label="Only send from this number"
            hint={
              byPhone()
                ? 'What people write to it stays on the phone. It is not stored here, not told to your programs, and no reply goes out by itself.'
                : 'What people write to it is not stored here, not told to your programs, and no reply goes out by itself.'
            }
            on={!!s.only_send}
            set={(on) => save({ only_send: on })}
          />
          <Amount
            label="Download files automatically, up to so many MB each"
            most={2048}
            hint="Empty or 0: a file is fetched when somebody opens it, and WhatsApp removes old ones."
            value={s.fetch_files_mb || null}
            set={(n) => save({ fetch_files_mb: n ?? 0 })}
          />
          <Field label="Files that nobody may open" hint="By ending, such as exe or apk. WavePost never downloads them.">
            <input
              class="in mono"
              value={(s.refused_files ?? []).join(', ')}
              placeholder="exe, apk, bat"
              onChange={(e) => save({ refused_files: e.currentTarget.value.split(/[\s,]+/).filter(Boolean) })}
            />
          </Field>
          <Show when={byPhone()}>
            <Amount
              label="Days of old messages to load when you link again"
              hint="It counts when you link the number again. Empty lets WhatsApp choose, 0 loads none."
              most={1095}
              value={s.history_days}
              set={(n) => save({ history_days: n })}
            />
            <Amount
              label="Megabytes of old messages to load at most"
              hint="It counts when you link the number again. Empty lets WhatsApp choose."
              least={1}
              most={102400}
              value={s.history_mb}
              set={(n) => save({ history_mb: n })}
            />
          </Show>
        </Fold>
        <Fold title="Sending hours" now={s.send_hours ? `${s.send_hours.from} to ${s.send_hours.until}` : 'At any time'}>
          <Switch
            label="Write to people only at certain hours"
            hint="Outside of them a message waits for the next opening. Answers to somebody who wrote in the last 24 hours go out at any time."
            on={!!s.send_hours}
            set={(on) => save({ send_hours: on ? { days: [], from: '08:00', until: '20:00', timezone: here, outside: false } : null })}
          />
          {/* Read from the settings and not from an argument, which is gone the moment the switch goes off. */}
          <Show when={s.send_hours}>
            <div class="two">
              <For
                each={
                  [
                    ['from', 'From'],
                    ['until', 'Until'],
                  ] as const
                }
              >
                {([name, word]) => (
                  <Field label={word} hint={name === 'until' ? s.send_hours?.timezone : undefined}>
                    <input
                      class="in num"
                      type="time"
                      value={s.send_hours?.[name]}
                      onChange={(e) => e.currentTarget.value && hours({ [name]: e.currentTarget.value })}
                    />
                  </Field>
                )}
              </For>
            </div>
            <Days
              on={s.send_hours?.days?.length ? s.send_hours.days : [1, 2, 3, 4, 5, 6, 7]}
              set={(days) => days.length && hours({ days })}
            />
          </Show>
        </Fold>
        <Show when={byPhone()}>
          <Fold title="Important messages" now={s.important_via ? `Also through ${s.important_via}` : 'Only through this number'}>
            <Field
              label="When this number is restricted or logged out, send them through"
              hint={
                others().length
                  ? 'Only messages your program marks as important, such as login codes. All others wait or are refused.'
                  : 'Link a number on the official API or your own program first, for SMS for example. It then stands here.'
              }
            >
              <select class="in" onChange={(e) => save({ important_via: e.currentTarget.value || null })}>
                <option value="" selected={!s.important_via}>
                  Nothing else
                </option>
                <For each={others()}>
                  {(d) => (
                    <option value={d.id} selected={s.important_via === d.id}>
                      {d.id} ({d.connection === 'cloud' ? 'official API' : 'your program'})
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Show when={official()}>
              <div class="two">
                <Field label="Template at Meta" hint="It needs one blank, which takes the whole text.">
                  <input
                    class="in"
                    value={s.important_template?.name ?? ''}
                    placeholder="notice"
                    onChange={(e) => template({ name: e.currentTarget.value.trim() })}
                  />
                </Field>
                <Field label="Its language" hint="As Meta writes it, such as en or pt_BR.">
                  <input
                    class="in"
                    value={s.important_template?.language ?? 'en'}
                    onChange={(e) => template({ language: e.currentTarget.value.trim() || 'en' })}
                  />
                </Field>
              </div>
            </Show>
          </Fold>
        </Show>
        <Fold title="New people" now={newPeople()}>
          <div class="two">
            <Amount
              label="New people each day"
              hint={`Empty means: ${byServer()}. 0 means no limit.`}
              value={s.new_chats_per_day}
              set={(n) => save({ new_chats_per_day: n })}
            />
            <Amount
              label="New people each minute"
              hint="WhatsApp punishes writing to many strangers fast. 0 means no limit."
              value={s.new_chats_per_minute}
              set={(n) => save({ new_chats_per_minute: n })}
            />
          </div>
        </Fold>
        <Fold title="Words to get no more blasts" now={s.opt_out_words?.join(', ') || 'None'}>
          <Field
            label="What a person writes to get no more blasts"
            hint="Any one of these words is enough. You can still write to that person yourself."
          >
            <input class="in" value={s.opt_out_words?.join(', ') ?? ''} onChange={(e) => save({ opt_out_words: words(e) })} />
          </Field>
          <Field label="What they get as an answer">
            <input
              class="in"
              value={s.opt_out_reply ?? ''}
              onChange={(e) => save({ opt_out_reply: e.currentTarget.value.trim() || null })}
            />
          </Field>
          <Field label="What a person writes to get your blasts again">
            <input class="in" value={s.opt_in_words?.join(', ') ?? ''} onChange={(e) => save({ opt_in_words: words(e) })} />
          </Field>
        </Fold>
        <Fold
          title="Connection"
          now={
            s.self_test_hours ||
            s.tell_offline_after ||
            s.allow_other_number ||
            s.name_on_phone ||
            (s.icon_on_phone ?? 'chrome') !== 'chrome'
              ? 'Changed by you'
              : 'As usual'
          }
        >
          <Show when={byPhone()}>
            <Field label="Name on the phone" hint="What WhatsApp shows under Linked devices. It counts the next time you link the number.">
              <input
                class="in"
                maxlength="40"
                placeholder="WavePost"
                value={s.name_on_phone ?? ''}
                onChange={(e) => save({ name_on_phone: e.currentTarget.value.trim() || null })}
              />
            </Field>
            <Field
              label="Picture beside that name"
              hint={
                (s.history_days ?? 0) > 90
                  ? 'It is the one of Windows, because only that gets more than 90 days of old messages.'
                  : 'It counts the next time you link the number.'
              }
            >
              <select
                class="in"
                disabled={(s.history_days ?? 0) > 90}
                onChange={(e) => save({ icon_on_phone: e.currentTarget.value as Icon })}
              >
                <For each={ICONS}>
                  {([name, word]) => (
                    <option value={name} selected={(s.icon_on_phone ?? 'chrome') === name}>
                      {word}
                    </option>
                  )}
                </For>
              </select>
            </Field>
            <Switch
              label="Let another number take over this device"
              hint="It gets the chats that are here. Without this, another number that scans the code is unlinked again."
              on={!!s.allow_other_number}
              set={(on) => save({ allow_other_number: on })}
            />
          </Show>
          <Amount
            label="Test this number every so many hours"
            hint={
              byPhone()
                ? 'It sends a message to itself and deletes it. Without an answer it connects again. Empty or 0 means never.'
                : `It asks ${p.way === 'cloud' ? 'Meta' : 'your program'} whether all is well, and sends no message. Empty or 0 means never.`
            }
            most={168}
            value={s.self_test_hours || null}
            set={(n) => save({ self_test_hours: n ?? 0 })}
          />
          <Amount
            label="Report a lost connection after so many seconds"
            hint="Your programs hear nothing of one that is back sooner. Empty or 0 reports each one at once."
            value={s.tell_offline_after || null}
            set={(n) => save({ tell_offline_after: n ?? 0 })}
          />
        </Fold>
      </fieldset>
    </Show>
  );
};

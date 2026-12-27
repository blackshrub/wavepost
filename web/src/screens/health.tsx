// How one number is doing, fact by fact, and a test that sends a message to the number itself.
import { For, type JSX, type ParentProps, Show } from 'solid-js';
import { ask } from '../api';
import { href } from '../route';
import { may } from '../state';
import type { Fact } from '../types';
import { Icon } from '../ui/icons';
import { Act, Note, tell } from '../ui/parts';
import { reading } from '../ui/reading';
import { inText } from '../words';

export const TITLES: Record<string, string> = {
  connection: 'Connection',
  incoming: 'Incoming messages',
  restriction: 'Restriction',
  queue: 'Waiting to go out',
  messages: 'Last 24 hours',
  new_chats: 'New people',
  whatsapp_limit: 'WhatsApp’s limit',
  answers: 'Answers',
  self_test: 'Test',
  webhooks: 'Webhooks',
  version: 'Version',
  update: 'Update',
  disk: 'Disk',
  memory: 'Memory',
  numbers: 'Numbers',
  faults: 'Errors',
  bucket: 'Bucket',
  postgres: 'PostgreSQL',
  mysql: 'MySQL',
};
const LOOK = { good: 'good', attention: 'ask', stopped: 'bad' } as const;
type Seen = Omit<Fact, 'state'> & { state: keyof typeof LOOK };
/** The gateway calls a few failures good. The line that tells of them still has no tick. */
const signOf = (f: Seen) => LOOK[f.state === 'good' && f.about === 'messages' && /\d (of .+ )?failed/.test(f.text) ? 'attention' : f.state];

const says = (f: Seen) => {
  if (!f.at) return f.text;
  if (f.about === 'restriction') return `${f.text} It ends ${inText(f.at)}.`;
  if (f.about === 'version') return f.state === 'good' ? `${f.text} Looked up ${inText(f.at)}.` : f.text;
  return f.about === 'whatsapp_limit' ? `${f.text} They renew ${inText(f.at)}.` : f.text;
};

/** The page where a fact is put right. */
const Way = (p: { of: Seen; device?: string }) => (
  <Show
    when={p.of.about === 'webhooks'}
    fallback={
      <Show when={p.device && p.of.next && ['messages', 'queue'].includes(p.of.about)}>
        <a href={href('n', p.device, 'outbox')}>Open the outbox</a>
      </Show>
    }
  >
    <a href={href('webhooks')}>Open the webhooks</a>
  </Show>
);

/** The fact that decides, in words somebody can act on, and behind a door everything else that was looked at. */
export const Checked = (
  // `old` says why all of this is not from now.
  p: ParentProps<{ facts: Seen[]; good: string; device?: string; after?: JSX.Element; old?: JSX.Element }>,
) => {
  const worst = () => p.facts.find((f) => f.state === 'stopped') ?? p.facts.find((f) => f.state === 'attention');
  return (
    <div class="checked">
      <Show when={!p.old} fallback={<Note kind="bad">{p.old}</Note>}>
        <Note kind={worst() ? LOOK[worst()!.state] : 'good'} icon={worst()?.about === 'version' ? 'info' : undefined}>
          <b>{worst() ? says(worst()!) : 'Everything works.'}</b> {worst() ? worst()!.next : p.good}{' '}
          <Show when={worst()}>{(f) => <Way of={f()} device={p.device} />}</Show>
          {p.children}
        </Note>
      </Show>
      <details class="door" open={!!worst()}>
        <summary>
          <Icon name="right" size={18} />
          What was checked
        </summary>
        <ul class="health">
          <For each={p.facts.filter((f) => p.old || f !== worst())}>
            {(f) => (
              <li>
                <span class={signOf(f)}>
                  <Icon name={signOf(f) === 'good' ? 'check' : 'warn'} size={18} />
                </span>
                <b>{TITLES[f.about] ?? f.about}</b>
                <div>
                  <p>{says(f)}</p>
                  <Show when={f.next}>
                    <p class="quiet small">
                      {f.next} <Way of={f} device={p.device} />
                    </p>
                  </Show>
                </div>
              </li>
            )}
          </For>
        </ul>
        {p.after}
      </details>
    </div>
  );
};

export const Health = (p: { device: string; linked: boolean; way: string }) => {
  const list = reading<Seen>(
    async () => {
      const found = await ask('GET /devices/{device}/health', { device: p.device }, { quiet: true });
      return found.facts as Seen[];
    },
    () => p.device,
    (e) => e.device === p.device && (e.event.startsWith('device.') || e.event === 'message.failed'),
    'about',
  );
  const asked = () => ({ cloud: 'Meta', relay: 'Your program' })[p.way as string] ?? 'WhatsApp';
  const test = async () => {
    const said = await ask('POST /devices/{device}/test', { device: p.device });
    if (said.ok)
      tell(p.way === 'phone' ? `WhatsApp took the message in ${said.took_ms} ms.` : `${asked()} answered in ${said.took_ms} ms.`);
    else tell(said.error ?? `${asked()} gave no answer.`, { bad: true });
    await list.read();
  };
  return (
    <Show when={list.all.length}>
      <Checked
        facts={list.all}
        device={p.device}
        good="Messages go out and come in."
        after={
          <Show when={p.linked && may('session')}>
            <div class="row">
              <Act icon="send" run={test}>
                Test this number
              </Act>
              <span class="quiet small">
                {p.way === 'phone'
                  ? 'Sends a message to the number itself and deletes it again.'
                  : `${asked()} is asked, and no message goes out.`}
              </span>
            </div>
          </Show>
        }
      />
    </Show>
  );
};

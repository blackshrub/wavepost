// One number: how it is doing, and what can be done about it.
import { Show } from 'solid-js';
import { ask } from '../api';
import { go, href } from '../route';
import { device, may, readDevices } from '../state';
import { Icon } from '../ui/icons';
import { Act, copy, Empty, Head, Menu, sure, tell, wrong } from '../ui/parts';
import { doing, nameOf } from '../ui/shell';
import { phone } from '../words';
import { Chatwoot } from './chatwoot';
import { Health } from './health';
import { Record } from './record';
import { Settings } from './settings';
import { Way } from './way';

export const NumberScreen = () => (
  <Show
    when={device()}
    keyed
    fallback={
      <Empty icon="number" title="No number is linked yet">
        <p>Link the phone number that sends and receives. It takes about a minute.</p>
        <Show when={may('session')}>
          <a class="btn go" href={href('link')}>
            Link a number
          </a>
        </Show>
      </Empty>
    }
  >
    {(d) => {
      const leave = async () => {
        if (
          !(await sure(
            d.connection === 'phone' ? `Log out ${nameOf(d)}?` : `Disconnect ${nameOf(d)}?`,
            {
              cloud:
                'Chats stay here. New messages no longer come in from Meta. To use the number again, connect it with a token once more.',
              relay: 'Chats stay here. Your program gets no more messages. To use the number again, connect the program once more.',
            }[d.connection as string] ?? 'Chats stay here. To use the number again, somebody has to scan a new code with the phone.',
            d.connection === 'phone' ? 'Log out' : 'Disconnect',
          ))
        )
          return;
        const { todo } = await ask('POST /devices/{device}/logout', { device: d.id });
        await readDevices();
        if (todo) return tell(`Logged out here, but the phone still lists it. ${todo}`);
        tell(d.connection === 'phone' ? 'Logged out.' : 'Disconnected.');
      };
      const remove = async () => {
        if (
          !(await sure(
            `Remove ${nameOf(d)}?`,
            'Its chats, messages, schedules and blasts are deleted from this gateway. This cannot be undone. The chats on the phone stay.',
            'Remove for good',
          ))
        )
          return;
        const { todo } = await ask('DELETE /devices/{device}', { device: d.id });
        await readDevices();
        go(href(), true);
        tell(todo ? `Removed here, but the phone still lists it. ${todo}` : 'Removed.');
      };
      const again = async () => {
        await ask('POST /devices/{device}/reconnect', { device: d.id });
        tell('Connecting.');
      };
      const stop = async () => {
        await ask('POST /devices/{device}/stop', { device: d.id });
        tell('Stopped. Messages wait here.');
      };
      return (
        <div class="page narrow one-number">
          <Head
            title={nameOf(d)}
            about={
              <>
                {d.jid ? phone(d.jid) : doing(d).text}. In the API it is{' '}
                <button type="button" class="mono link" onClick={() => copy(d.id)} title="Copy">
                  {d.id}
                </button>
              </>
            }
          >
            <Show when={may('session')}>
              <Show when={!d.jid}>
                <a class="btn go" href={href('link', d.id)}>
                  {d.logged_out_at ? 'Link it again' : 'Link it now'}
                </a>
              </Show>
              <Show when={d.jid && d.state === 'stopped'}>
                <Act class="go" run={again}>
                  Start
                </Act>
              </Show>
              <Menu label="More for this number" button={() => <Icon name="more" />}>
                <Show when={d.jid && d.state !== 'stopped'}>
                  <button type="button" onClick={() => again().catch(wrong)}>
                    <Icon name="again" />
                    Connect again
                  </button>
                  <button type="button" onClick={() => stop().catch(wrong)}>
                    <Icon name="stop" />
                    Stop
                  </button>
                </Show>
                <Show when={d.jid}>
                  <button type="button" class="no" onClick={() => leave().catch(wrong)}>
                    <Icon name="out" />
                    {d.connection === 'phone' ? 'Log out' : 'Disconnect'}
                  </button>
                </Show>
                <button type="button" class="no" onClick={() => remove().catch(wrong)}>
                  <Icon name="trash" />
                  Remove
                </button>
              </Menu>
            </Show>
          </Head>
          <Show when={may('read')}>
            <Health device={d.id} linked={!!d.jid} way={d.connection} />
          </Show>
          <Way of={d} />
          <Show when={may('read')}>
            <Settings device={d.id} way={d.connection} may={may('manage')} />
          </Show>
          <Show when={may('read')}>
            <Record of={d} />
          </Show>
          <Show when={d.jid && may('admin')}>
            <Chatwoot device={d.id} />
          </Show>
        </div>
      );
    }}
  </Show>
);

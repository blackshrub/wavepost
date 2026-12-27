// Above the field where somebody writes: who answers in this chat, the bot or you.
import { createSignal, onCleanup, Show } from 'solid-js';
import { ask } from '../api';
import { listen, onReturn, soon } from '../live';
import type { Talk } from '../types';
import { Icon } from '../ui/icons';
import { Act } from '../ui/parts';
import { inText } from '../words';

export const BotHere = (p: { device: string; chat: string }) => {
  const [talk, setTalk] = createSignal<Talk>();
  const read = () =>
    ask('GET /devices/{device}/bot-conversations', { device: p.device, chat: p.chat }, { quiet: true }).then(
      ([found]) => setTalk(found?.paused_by === 'ended' ? undefined : found),
      () => {},
    );
  read();
  const refresh = soon(read, 100);
  onCleanup(listen((e) => e.device === p.device && e.event.startsWith('bot.') && e.data.chat_id === p.chat && refresh()));
  onCleanup(onReturn(refresh));
  // The other button comes up under the same finger, so a double tap must not take the first one back.
  let turned = 0;
  const turn = async (what: 'pause' | 'resume') => {
    if (performance.now() - turned < 700) return;
    await ask(`POST /devices/{device}/bot-conversations/{chat}/${what}` as 'POST /devices/{device}/bot-conversations/{chat}/pause', {
      device: p.device,
      chat: p.chat,
    });
    await read();
    turned = performance.now();
  };
  const asked = () => talk()?.paused && ['word', 'bot'].includes(talk()?.paused_by ?? '');
  return (
    <Show when={talk()}>
      {(t) => (
        <div class="bot-here" classList={{ ask: !!asked() }} role="status">
          <Icon name={t().paused ? 'person' : 'bot'} size={18} />
          <Show
            when={t().paused}
            fallback={
              <>
                <span>
                  <b>{t().bot_name}</b> answers here. When you write, it goes quiet.
                </span>
                <Act run={() => turn('pause')}>Take over</Act>
              </>
            }
          >
            <span>
              {asked() ? <b>A person is asked for. </b> : null}
              {t().paused_until
                ? `The bot is quiet here until ${inText(t().paused_until!)}.`
                : 'The bot is quiet here until you give the chat back.'}
            </span>
            <Act run={() => turn('resume')}>Give back to the bot</Act>
          </Show>
        </div>
      )}
    </Show>
  );
};

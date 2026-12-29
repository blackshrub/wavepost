import { Show } from 'solid-js';
import { helpAt } from '../state';
import { Act } from './parts';

// What to press on the phone. The same words in the dashboard and on the page of a link.
const There = (p: { phone: string }) => (
  <>
    <li>
      Open WhatsApp on {p.phone}. On an iPhone go to <b>Settings</b>, on Android tap the three dots at the top.
    </li>
    <li>
      Choose <b>Linked devices</b>, then <b>Link a device</b>. The phone may ask you to confirm that it is you.
    </li>
  </>
);
export const ScanSteps = () => (
  <ol class="steps">
    <There phone="the phone you want to link" />
    <li>Scan this code.</li>
  </ol>
);
export const PairSteps = () => (
  <ol class="steps">
    <There phone="your phone" />
    <li>
      Tap <b>Link with phone number</b> and type the code above.
    </li>
  </ol>
);

/** Nobody can scan the screen they hold in their hand. */
export const inHand = () => matchMedia('(pointer: coarse) and (max-width: 700px)').matches;

/** WhatsApp Web with the link page in its address, for integrations/passkey-helper. What stands behind the # is sent to no server. */
export const atWhatsApp = (page: string) => {
  const packed = btoa(JSON.stringify({ page })).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  return `https://web.whatsapp.com/#wavepost=${packed}`;
};

/** WhatsApp wants the passkey of the number. `code` is there when somebody has to compare it. */
export const PasskeySteps = (p: { compare: boolean; code?: string | null; open: () => unknown; confirm: () => unknown }) => (
  <div class="form" role="status">
    <Show
      when={p.compare}
      fallback={
        <>
          <h2>WhatsApp asks for a passkey</h2>
          <p>
            A browser can use the passkey of a number only on WhatsApp Web, so a small helper passes it on from there. It needs Chrome or
            Edge on a computer. If you are on a phone, open this page on a computer.
          </p>
          <p>Add the passkey helper to this browser first. That is needed only once.</p>
          <div class="row">
            <Act class="go" run={async () => p.open()}>
              Open WhatsApp Web
            </Act>
            <a
              class="btn"
              href={helpAt('https://github.com/blackshrub/wavepost/blob/main/docs/passkey.md')}
              target="_blank"
              rel="noreferrer"
            >
              How to get the helper
            </a>
          </div>
        </>
      }
    >
      <Show
        when={p.code}
        fallback={
          <>
            <h2>WhatsApp has your passkey</h2>
            <p>There is no code to compare this time.</p>
          </>
        }
      >
        <h2>Compare this code with your phone</h2>
        <p>WhatsApp on your phone shows a code. Go on only if it is this one.</p>
        <p class="pair mono">{p.code}</p>
      </Show>
      <div class="row">
        <Act class="go" run={async () => p.confirm()}>
          {p.code ? 'The codes match' : 'Finish linking'}
        </Act>
      </div>
    </Show>
  </div>
);

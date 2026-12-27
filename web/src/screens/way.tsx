// The two ways besides a phone: Meta's official API, and a program of the owner. Setting one up, seeing it and changing it.
import { createResource, createSignal, For, Match, Show, Switch } from 'solid-js';
import { ask, miss, root } from '../api';
import { language } from '../phrase';
import { helpAt, may } from '../state';
import type { CloudAccount, Device, Relay } from '../types';
import { Icon } from '../ui/icons';
import { Act, copy, Field, Fold, Note, Sheet, tell } from '../ui/parts';
import { inText, phone } from '../words';
import { Templates } from './templates';

/** The address in front of /v1/, as this browser knows it. */
const here = () => root.replace(/\/v1\/$/, '');
/** Meta only calls an address that the internet knows, and only over https. */
const outside = () => /^https:/.test(here()) && !/^https:\/\/(localhost|127\.|10\.|192\.168\.|\[)/.test(here());

type Read = (name: string) => string;
export const reader =
  (form: () => HTMLElement): Read =>
  (name) =>
    form().querySelector<HTMLInputElement>(`[name=${name}]`)?.value.trim() ?? '';
const need = (read: Read, name: string, why: string) => {
  const value = read(name);
  if (!value) throw miss(name, why);
  return value;
};
const web = (read: Read, name: string, why: string) => {
  const value = need(read, name, why);
  if (!/^https?:\/\/[^\s/]+/.test(value)) throw miss(name, 'Write the whole address, with https:// at the front.');
  return value;
};

export const MetaFields = (p: { now?: CloudAccount }) => (
  <>
    <p>
      You find these in{' '}
      <a href="https://developers.facebook.com/apps" target="_blank" rel="noreferrer">
        your app at Meta
      </a>
      , under WhatsApp and then API Setup.
    </p>
    <Field label="Phone number ID" hint="A long number. It is not the phone number itself.">
      <input class="in num" name="phone_number_id" inputmode="numeric" autocomplete="off" value={p.now?.phone_number_id ?? ''} />
    </Field>
    <Field label="WhatsApp Business account ID" hint="On the same page.">
      <input class="in num" name="account_id" inputmode="numeric" autocomplete="off" value={p.now?.account_id ?? ''} />
    </Field>
    <Field
      label="Access token"
      hint="Take the one of a system user. The token on that page ends after a day. It needs the rights whatsapp_business_messaging and whatsapp_business_management."
    >
      <input class="in mono" name="token" type="password" autocomplete="off" />
    </Field>
    <Field label="App secret" hint="Under App settings, Basic. It proves that a message really comes from Meta.">
      <input class="in mono" name="app_secret" type="password" autocomplete="off" />
    </Field>
    <Field
      label="Address of this gateway"
      hint={
        outside()
          ? 'Meta brings new messages here. WavePost tells Meta this address by itself.'
          : 'Meta brings new messages here, so it has to be an https address that the internet can reach. Leave it empty to only send for now.'
      }
    >
      <input class="in" name="gateway" type="url" placeholder="https://whatsapp.example.com" value={outside() ? here() : ''} />
    </Field>
  </>
);
export const connectMeta = (device: string, read: Read, now?: CloudAccount) =>
  ask('PUT /devices/{device}/cloud', {
    device,
    // What has no field here was set through the API, and stays.
    catalog_id: now?.catalog_id,
    server: now?.server,
    phone_number_id: need(read, 'phone_number_id', 'Copy it from API Setup.'),
    account_id: need(read, 'account_id', 'Copy it from API Setup.'),
    token: need(read, 'token', 'Meta makes one for you under System users.'),
    app_secret: need(read, 'app_secret', 'Copy it from App settings, Basic.'),
    gateway: read('gateway') || undefined,
  });

export const ProgramFields = (p: { now?: Relay }) => (
  <>
    <Field label="Address of your program" hint="Every message that goes out arrives there as a POST with JSON.">
      <input class="in" name="url" type="url" placeholder="https://chat.example.com/wavepost" value={p.now?.url ?? ''} />
    </Field>
    <Field label="Phone number" hint="The number this one stands for, with its country code.">
      <input class="in num" name="number" type="tel" autocomplete="off" value={p.now ? `+${p.now.number.split('@')[0]}` : ''} />
    </Field>
    <Field label="Name people see" hint="You can leave it empty.">
      <input class="in" name="shown" maxlength="60" placeholder="Harbour Bakery" value={p.now?.name ?? ''} />
    </Field>
    <Field label="Address of this gateway" hint="It stands in front of the links to pictures and files, so your program can fetch them.">
      <input class="in" name="gateway" type="url" value={p.now?.gateway ?? here()} />
    </Field>
  </>
);
export const connectProgram = (device: string, read: Read) => {
  const digits = need(read, 'number', 'Write a phone number.').replace(/\D/g, '');
  if (digits.length < 7 || digits.startsWith('0')) throw miss('number', 'Write it with its country code, for example 62 812 3456 7890.');
  return ask('PUT /devices/{device}/relay', {
    device,
    url: web(read, 'url', 'Write where your program takes messages.'),
    number: digits,
    name: read('shown') || undefined,
    gateway: read('gateway') || undefined,
  });
};

/** What the owner's program needs once, right after it was connected. */
const [secret, setSecret] = createSignal<{ device: string; text: string }>();
export const keepSecret = (device: string, made: Relay) => made.secret && setSecret({ device, text: made.secret });

const QUALITY: Record<string, [string, 'good' | 'ask' | 'bad']> = {
  GREEN: ['High', 'good'],
  YELLOW: ['Medium. People block or report some of your messages', 'ask'],
  RED: ['Low. Meta may lower your limit', 'bad'],
};
/** TIER_1K, TIER_10K and so on. */
const most = (tier?: string | null) => {
  const n = tier?.match(/^TIER_(\d+)(K?)$/);
  if (n) return `${(Number(n[1]) * (n[2] ? 1000 : 1)).toLocaleString(language ?? 'en')} people in 24 hours`;
  return tier === 'TIER_UNLIMITED' ? 'No limit' : undefined;
};

const Facts = (p: { of: [string, string | null | undefined, string?][] }) => (
  <dl class="facts">
    <For each={p.of.filter(([, value]) => value)}>
      {([word, value, kind]) => (
        <div>
          <dt>{word}</dt>
          <dd class={kind}>{value}</dd>
        </div>
      )}
    </For>
  </dl>
);
/** A value that has to be typed over somewhere else. */
const Give = (p: { label: string; value: string }) => (
  <div class="keep">
    <span class="quiet small">{p.label}</span>
    <div class="row">
      <code>{p.value}</code>
      <Act icon="copy" run={() => copy(p.value)}>
        Copy
      </Act>
    </div>
  </div>
);

const Meta = (p: { device: string }) => {
  const [now, { mutate, refetch }] = createResource(
    () => p.device,
    (device) => ask('GET /devices/{device}/cloud', { device }, { quiet: true }),
  );
  const [open, setOpen] = createSignal<'change' | 'pin'>();
  let form!: HTMLDivElement;
  const read = reader(() => form);
  const asleep = () => {
    const kind = now()?.number?.platform_type;
    return !!kind && kind !== 'CLOUD_API';
  };
  const change = async () => {
    mutate(await connectMeta(p.device, read, now()));
    setOpen();
    tell('Saved. Meta took the new token.');
  };
  const register = async () => {
    const pin = read('pin');
    if (!/^\d{6}$/.test(pin)) throw miss('pin', 'Write 6 digits.');
    await ask('POST /devices/{device}/cloud/register', { device: p.device, pin });
    setOpen();
    await refetch();
    tell('The number is registered.');
  };
  const quality = () => QUALITY[now()?.number?.quality_rating ?? ''];
  return (
    <Show when={now()}>
      {(a) => (
        <>
          <Show when={asleep()}>
            <Note kind="ask">
              <b>Meta does not let this number send yet.</b> It has to be registered once, with a PIN of 6 digits.
              <Show when={may('session')}>
                <p class="row">
                  <button type="button" class="btn go" onClick={() => setOpen('pin')}>
                    Register the number
                  </button>
                </p>
              </Show>
            </Note>
          </Show>
          <Show when={!a().number}>
            <Note kind="bad">
              <b>Meta does not answer for this number.</b> The token may have ended. Give a new one below.
            </Note>
          </Show>
          <Fold title="Meta’s official API" now={a().number?.verified_name ?? 'Connected'} open={!a().number || (!asleep() && !!a().todo)}>
            <Facts
              of={[
                ['Name people see', a().number?.verified_name],
                ['Phone number', a().number?.display_phone_number],
                ['Quality', quality()?.[0], quality()?.[1]],
                ['May write first to', most(a().number?.messaging_limit_tier)],
                ['Phone number ID', a().phone_number_id],
                ['Account ID', a().account_id],
                ['Connected since', inText(a().since)],
              ]}
            />
            <Show when={!asleep() && a().todo}>
              <p>
                Enter these two in your app at Meta, under WhatsApp and then Configuration. Or press “Change” and give the address of this
                gateway, and WavePost does it.
              </p>
              <Give label="Callback URL" value={a().webhook.startsWith('/') ? here() + a().webhook : a().webhook} />
              <Give label="Verify token" value={a().verify_token} />
            </Show>
            <Show when={may('session')}>
              <div class="row">
                <button type="button" class="btn" onClick={() => setOpen('change')}>
                  Change
                </button>
              </div>
            </Show>
          </Fold>
          <Templates device={p.device} />
          <Show when={open() === 'change'}>
            <Sheet
              title="Change the connection to Meta"
              onClose={() => setOpen()}
              foot={
                <Act class="go" run={change}>
                  Save
                </Act>
              }
            >
              <div class="form" ref={form}>
                <MetaFields now={a()} />
              </div>
            </Sheet>
          </Show>
          <Show when={open() === 'pin'}>
            <Sheet
              title="Register the number"
              onClose={() => setOpen()}
              foot={
                <Act class="go" run={register}>
                  Register
                </Act>
              }
            >
              <div class="form" ref={form}>
                <Field
                  label="PIN of 6 digits"
                  hint="The one you set at Meta for two-step verification. If there is none yet, choose one now and keep it: Meta asks for it again when the number moves."
                >
                  <input class="in num" name="pin" inputmode="numeric" maxlength="6" autocomplete="off" />
                </Field>
              </div>
            </Sheet>
          </Show>
        </>
      )}
    </Show>
  );
};

const Program = (p: { device: string }) => {
  const [now, { mutate }] = createResource(
    () => p.device,
    (device) => ask('GET /devices/{device}/relay', { device }, { quiet: true }),
  );
  const [open, setOpen] = createSignal(false);
  let form!: HTMLDivElement;
  const change = async () => {
    const { secret: _, ...kept } = await connectProgram(
      p.device,
      reader(() => form),
    );
    mutate(kept);
    setOpen(false);
    tell('Saved. The secret stays the same.');
  };
  return (
    <Show when={now()}>
      {(r) => (
        <>
          <Fold title="Your own program" now={r().url}>
            <Facts
              of={[
                ['Address', r().url],
                ['Phone number', phone(r().number)],
                ['Name people see', r().name],
                ['Links to files begin with', r().gateway],
                ['Connected since', inText(r().since)],
              ]}
            />
            <p class="hint">
              What your program sends and gets is in{' '}
              <a href={helpAt('https://github.com/blackshrub/wavepost/blob/main/docs/relay.md')} target="_blank" rel="noreferrer">
                the guide
              </a>
              .
            </p>
            <Show when={may('session')}>
              <div class="row">
                <button type="button" class="btn" onClick={() => setOpen(true)}>
                  Change
                </button>
              </div>
            </Show>
          </Fold>
          <Show when={open()}>
            <Sheet
              title="Change the program"
              onClose={() => setOpen(false)}
              foot={
                <Act class="go" run={change}>
                  Save
                </Act>
              }
            >
              <div class="form" ref={form}>
                <ProgramFields now={r()} />
              </div>
            </Sheet>
          </Show>
        </>
      )}
    </Show>
  );
};

/** How the messages of a number travel. A linked phone needs no words about it. */
export const Way = (p: { of: Device }) => (
  <>
    <Show when={secret()?.device === p.of.id && secret()}>
      {(s) => (
        <Note kind="good" icon="key">
          <b>Copy the secret for your program now.</b> It is shown only this once. Your program checks the header X-Hub-Signature-256 with
          it.
          <div class="secret">
            <code>{s().text}</code>
            <button type="button" class="btn go" onClick={() => copy(s().text, 'The secret is copied')}>
              <Icon name="copy" size={18} />
              Copy
            </button>
            <button type="button" class="btn" onClick={() => setSecret()}>
              I have it
            </button>
          </div>
        </Note>
      )}
    </Show>
    <Show when={p.of.connection !== 'phone' && may('manage')}>
      <div class="folds">
        <Switch>
          <Match when={p.of.connection === 'cloud'}>
            <Meta device={p.of.id} />
          </Match>
          <Match when={p.of.connection === 'relay'}>
            <Program device={p.of.id} />
          </Match>
        </Switch>
      </div>
    </Show>
  </>
);

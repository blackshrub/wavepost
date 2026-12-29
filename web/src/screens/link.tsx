// Linking a number. The code on the screen is always one that still works.
import { createSignal, For, onCleanup, onMount, Show } from 'solid-js';
import { ask, kept, miss, type Out, Refusal, root } from '../api';
import { listen, onReturn } from '../live';
import { go, href, parts } from '../route';
import { devices, helpAt, readDevices } from '../state';
import { Icon, type IconName } from '../ui/icons';
import { Act, copy, Field, Head, Note, Sheet, tell, wrong } from '../ui/parts';
import { atWhatsApp, inHand, PairSteps, PasskeySteps, ScanSteps } from '../ui/steps';
import { inText, many } from '../words';
import { connectMeta, connectProgram, keepSecret, MetaFields, ProgramFields, reader } from './way';

type Page = Out<'GET /devices/{device}/link-page'>;

/** The phone is with somebody else, who gets a page of their own for it. */
const Elsewhere = (p: { device: string }) => {
  const [page, setPage] = createSignal<Page>();
  const [open, setOpen] = createSignal(false);
  const [address, setAddress] = createSignal('');
  let who!: HTMLInputElement;
  const works = () => page() && !page()!.linked_at && page()!.tries_left > 0;
  onMount(() =>
    ask('GET /devices/{device}/link-page', { device: p.device }, { quiet: true }).then(setPage, (e) => {
      if (!(e instanceof Refusal && e.status === 404)) wrong(e);
    }),
  );
  const make = async () => {
    const made = await ask('POST /devices/{device}/link-page', { device: p.device, name: who.value.trim() || undefined });
    setPage(made);
    setOpen(false);
    setAddress(new URL(made.path!, location.origin).href);
  };
  const end = async () => {
    await ask('DELETE /devices/{device}/link-page', { device: p.device });
    setPage();
    setAddress('');
    tell('The link no longer works.');
  };
  return (
    <div class="elsewhere">
      <div>
        <h2>Is the phone with somebody else?</h2>
        <p class="quiet">
          <Show when={works()} fallback="Send them a link. They link the number themselves, and see nothing of this dashboard.">
            A link works until {inText(page()!.expires_at)}. It can give {many(page()!.tries_left, 'more code')}.
          </Show>
        </p>
      </div>
      <div class="row">
        <button type="button" class="btn" onClick={() => setOpen(true)}>
          {works() ? 'Make a new link' : 'Make a link'}
        </button>
        <Show when={works()}>
          <Act class="plain" run={end}>
            Cancel the link
          </Act>
        </Show>
      </div>
      <Show when={open()}>
        <Sheet
          title="A link for somebody else"
          onClose={() => setOpen(false)}
          foot={
            <Act class="go" run={make}>
              Make the link
            </Act>
          }
        >
          <div class="form">
            <Field label="Your business name" hint="The page shows it, so they know who asks. You can leave it empty.">
              <input class="in" ref={who} name="name" maxlength="60" placeholder="Harbour Bakery" />
            </Field>
            <Show when={works()}>
              <Note kind="ask">The link from before stops working.</Note>
            </Show>
          </div>
        </Sheet>
      </Show>
      <Show when={address()}>
        <Sheet
          title="Send this link"
          onClose={() => setAddress('')}
          foot={
            <Act class="go" run={() => copy(address(), 'Link copied')}>
              Copy the link
            </Act>
          }
        >
          <div class="form">
            <Field label="The link" hint="It is shown only now.">
              <textarea class="in mono fixed" rows="4" readonly onFocus={(e) => e.currentTarget.select()}>
                {address()}
              </textarea>
            </Field>
            <p>
              It works once, until {inText(page()!.expires_at)}. Whoever has it can link their number here, so send it only to the person
              you mean.
            </p>
          </div>
        </Sheet>
      </Show>
    </div>
  );
};

type How = 'cloud' | 'relay';
const HOW: [How, IconName, string, string][] = [
  ['cloud', 'cloud', 'Meta’s official API', 'For a number you registered at Meta. Meta charges for some messages.'],
  ['relay', 'code', 'Your own program', 'It carries the messages, for example for a web chat or SMS.'],
];

/** What a person wrote, as a name that fits into an address. */
const asId = (text: string) =>
  text
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9_-]+/g, '-')
    .replace(/^-+|-+$/g, '');
const newId = (text: string) => {
  const id = asId(text);
  if (!id) throw miss('id', 'Give it a short name, such as shop.');
  if (devices.some((d) => d.id === id)) throw miss('id', `There is a number with the name ${id} already.`);
  return id;
};
const freeId = () => {
  for (let n = 1; ; n++) {
    const id = n === 1 ? 'main' : `number-${n}`;
    if (!devices.some((d) => d.id === id)) return id;
  }
};
/** The number this browser began and has not linked yet. Coming back goes on with it, so none is left over. */
const BEGUN = kept('begun');
// While somebody types the code in WhatsApp, a phone may drop this page. It comes back with the same code.
const PAIR = kept('pair');
const pairOf = (id: string) => {
  const [device, code] = (sessionStorage.getItem(PAIR) ?? '').split(' ');
  return id && device === id ? code : '';
};
const begun = () => devices.find((d) => d.id === localStorage.getItem(BEGUN) && d.connection === 'phone' && !d.jid)?.id;

/** A number that does not travel through a linked phone. */
export const Connect = () => {
  const [how, setHow] = createSignal<How>('cloud');
  let form!: HTMLFormElement;
  let name!: HTMLInputElement;
  const make = async () => {
    const id = newId(name.value);
    await ask('POST /devices', { id });
    const read = reader(() => form);
    try {
      if (how() === 'cloud') await connectMeta(id, read);
      else keepSecret(id, await connectProgram(id, read));
    } catch (e) {
      // Nothing half done stays behind, so the same name can be tried again.
      await ask('DELETE /devices/{device}', { device: id }, { quiet: true }).catch(() => {});
      throw e;
    }
    const left = begun();
    if (left) await ask('DELETE /devices/{device}', { device: left }, { quiet: true }).catch(() => {});
    await readDevices();
    go(href('n', id, 'number'), true);
  };
  return (
    <div class="page narrow">
      <Head title="Connect a number without a phone" about="Choose how its messages come in and go out." />
      <form class="form" ref={form} onSubmit={(e) => e.preventDefault()}>
        <fieldset class="ways">
          <legend class="hidden">How it connects</legend>
          <For each={HOW}>
            {([value, icon, word, what]) => (
              <label>
                <input type="radio" name="how" value={value} checked={how() === value} onChange={() => setHow(value)} />
                <Icon name={icon} />
                <span>
                  <b>{word}</b>
                  <small class="quiet">{what}</small>
                </span>
              </label>
            )}
          </For>
        </fieldset>
        <Field label="Name" hint="Only for you and your programs. It stands in every address of the API.">
          <input class="in" ref={name} name="id" maxlength="40" placeholder="shop" autocapitalize="none" autocomplete="off" />
        </Field>
        <Show when={how() === 'cloud'} fallback={<ProgramFields />}>
          <MetaFields />
        </Show>
        <div class="row">
          <Act class="go" submit run={make}>
            Connect
          </Act>
          <a class="btn plain" href={href('link')}>
            Link a phone instead
          </a>
        </div>
      </form>
    </div>
  );
};

export const Link = () => {
  const [device, setDevice] = createSignal(parts()[1] ?? '');
  const [picture, setPicture] = createSignal('');
  const [code, setCode] = createSignal(pairOf(device()));
  const [way, setWay] = createSignal<'scan' | 'type'>(code() || inHand() ? 'type' : 'scan');
  const [error, setError] = createSignal('');
  const [failed, setFailed] = createSignal<{ message: string; todo: string }>();
  const [stuck, setStuck] = createSignal('');
  const [naming, setNaming] = createSignal(false);
  const [passkey, setPasskey] = createSignal<Out<'GET /devices/{device}/passkey'>>();
  const waits = () => !!passkey() && passkey()!.status !== 'none';
  const fresh = () => !!device() && begun() === device();
  let name!: HTMLInputElement;
  let number!: HTMLInputElement;
  let next: ReturnType<typeof setTimeout> | undefined;
  onCleanup(() => clearTimeout(next));

  const done = async () => {
    clearTimeout(next);
    localStorage.removeItem(BEGUN);
    sessionStorage.removeItem(PAIR);
    await readDevices();
    go(href('n', device(), 'number'), true);
  };
  /** Somebody who types the code is in WhatsApp meanwhile, where this page hears nothing. */
  const back = async () => {
    if (way() !== 'type' || !device()) return;
    await readDevices();
    if (devices.find((d) => d.id === device())?.state === 'logged_in') await done();
  };
  const scan = async () => {
    clearTimeout(next);
    // A new code would end the connection that waits for the passkey.
    if (!device() || way() !== 'scan' || waits()) return;
    try {
      const qr = await ask('GET /devices/{device}/qr', { device: device() }, { quiet: true });
      if (qr.linked) return done();
      if (qr.picture) setPicture(new URL(qr.picture, root).href);
      // Asked again just after the old one ends, also when the event about it is lost.
      next = setTimeout(scan, Math.max(2, (qr.expires_at ?? 0) - Date.now() / 1000 + 0.5) * 1000);
    } catch (e) {
      wrong(e);
      next = setTimeout(scan, 5000);
    }
  };
  const readPasskey = async () => {
    const before = waits();
    setPasskey(await ask('GET /devices/{device}/passkey', { device: device() }, { quiet: true }));
    if (waits()) clearTimeout(next);
    else if (before) await scan();
  };
  /** The helper works with the link of a link page, so this makes one for a short time. */
  const openWeb = async () => {
    // Opened with the press, since a browser stops a window that comes later.
    const tab = window.open('', '_blank');
    try {
      const made = await ask('POST /devices/{device}/link-page', { device: device(), hours: 1, tries: 1 });
      const to = atWhatsApp(new URL(made.path!, location.origin).href);
      if (!tab) return location.assign(to);
      tab.opener = null;
      tab.location.href = to;
    } catch (e) {
      tab?.close();
      throw e;
    }
  };
  /** A code is gone once it was scanned, and the news of that can come before this page listens. */
  const gone = () => {
    setPicture('');
    clearTimeout(next);
    next = setTimeout(scan, 1000);
  };
  onCleanup(
    listen((e) => {
      if (e.device !== device()) return;
      if (e.event === 'device.qr') scan();
      if (e.event === 'device.link_failed') setFailed(e.data as { message: string; todo: string });
      if (e.event === 'device.passkey') readPasskey().catch(wrong);
      if (e.event === 'device.connected') done().catch(wrong);
    }),
  );
  /** The code comes first. The name fills itself in and can be changed under the code. */
  const begin = async (id = begun() ?? freeId()) => {
    setStuck('');
    try {
      if (!devices.some((d) => d.id === id)) {
        await ask('POST /devices', { id }, { quiet: true });
        localStorage.setItem(BEGUN, id);
        await readDevices();
      }
      setDevice(id);
      go(href('link', id), true);
      await scan();
    } catch (e) {
      setStuck(e instanceof Refusal ? e.message : 'The gateway does not answer.');
    }
  };
  onMount(() => (device() ? readPasskey().then(scan, scan).then(back) : begin()));
  onCleanup(onReturn(() => back().catch(() => {})));

  const rename = async () => {
    const id = newId(name.value);
    const before = device();
    clearTimeout(next);
    setPicture('');
    setCode('');
    setNaming(false);
    await begin(id);
    if (device() === id) await ask('DELETE /devices/{device}', { device: before }, { quiet: true });
    await readDevices();
  };
  const type = async () => {
    const digits = number.value.replace(/\D/g, '');
    if (digits.length < 7 || digits.startsWith('0')) return setError('Write the number with its country code, for example 44 7700 900123.');
    setError('');
    setCode((await ask('POST /devices/{device}/pair-code', { device: device(), phone: digits })).code);
    sessionStorage.setItem(PAIR, `${device()} ${code()}`);
  };
  return (
    <div class="page narrow">
      <Head
        title="Link a number"
        about="Your phone stays the owner of the number. WavePost becomes one of its linked devices, like WhatsApp Web."
      />
      <Show
        when={!stuck()}
        fallback={
          <>
            <Note kind="bad">{stuck()}</Note>
            <div class="row">
              <Act class="go" run={() => begin()}>
                Try again
              </Act>
            </div>
          </>
        }
      >
        <Show when={failed()}>
          {(f) => (
            <Note kind="bad">
              {f().message} {f().todo}
            </Note>
          )}
        </Show>
        <Show when={passkey()?.error}>
          <Note kind="bad">The passkey step did not work. Try again with a new code.</Note>
        </Show>
        <Show
          when={!waits()}
          fallback={
            <PasskeySteps
              compare={passkey()?.status === 'awaiting_confirmation'}
              code={passkey()?.skip_code ? null : passkey()?.code}
              open={openWeb}
              confirm={() => ask('POST /devices/{device}/passkey/confirm', { device: device() })}
            />
          }
        >
          <Show
            when={way() === 'scan'}
            fallback={
              <form class="form" onSubmit={(e) => e.preventDefault()}>
                <Field label="Phone number" hint="With its country code." wrong={error()}>
                  <input class="in" ref={number} type="tel" inputmode="tel" autocomplete="tel" onInput={() => setError('')} />
                </Field>
                <div class="row">
                  <Act class="go" submit run={type}>
                    {code() ? 'New code' : 'Show the code'}
                  </Act>
                  <button type="button" class="btn plain" onClick={() => (setWay('scan'), scan())}>
                    Scan a code instead
                  </button>
                </div>
                <Show when={code()}>
                  <button type="button" class="pair mono" onClick={() => copy(code())} aria-label={`Copy the code ${code()}`}>
                    {code()}
                  </button>
                  <PairSteps />
                </Show>
              </form>
            }
          >
            <div class="scan">
              <div class="qr">
                <Show when={picture()} fallback={<span class="busy" role="status" aria-label="Asking WhatsApp for a code" />}>
                  <img src={picture()} alt="Code to scan with WhatsApp" width="264" height="264" onError={gone} />
                </Show>
              </div>
              <div class="form">
                <ScanSteps />
                <p class="quiet small">A new code appears here by itself when this one ends.</p>
                <button type="button" class="btn" onClick={() => (clearTimeout(next), setWay('type'))}>
                  Type a code instead
                </button>
              </div>
            </div>
          </Show>
        </Show>
        <Show when={device()}>
          <Elsewhere device={device()} />
        </Show>
        <Show when={fresh()}>
          <ul class="other">
            <li>
              In the API this number is called <code>{device()}</code>.{' '}
              <button type="button" class="link" onClick={() => setNaming(true)}>
                Change the name
              </button>
            </li>
            <li>
              Coming from another gateway?{' '}
              <a href={helpAt('https://github.com/blackshrub/wavepost/blob/main/docs/move.md')} target="_blank" rel="noreferrer">
                Bring your numbers along
              </a>
            </li>
            <li>
              No phone for this number? <a href={href('connect')}>Use Meta’s official API or your own program</a>
            </li>
          </ul>
        </Show>
        <Note kind="ask">
          WhatsApp may restrict numbers that use unofficial programs.{' '}
          <a href={helpAt('https://github.com/blackshrub/wavepost/blob/main/docs/keep-your-number.md')} target="_blank" rel="noreferrer">
            How to keep yours
          </a>
        </Note>
        <Show when={naming()}>
          <Sheet
            title="Name in the API"
            onClose={() => setNaming(false)}
            foot={
              <Act class="go" run={rename}>
                Save
              </Act>
            }
          >
            <div class="form">
              <Field
                label="Name"
                hint="Only for you and your programs. It stands in every address of the API, and stays once the number is linked."
              >
                <input class="in" ref={name} name="id" maxlength="40" value={device()} autocapitalize="none" autocomplete="off" />
              </Field>
            </div>
          </Sheet>
        </Show>
      </Show>
    </div>
  );
};

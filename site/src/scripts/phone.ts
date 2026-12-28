import { person } from './names';

export interface Word { id: string; mine: boolean; content: any }
export type Face = 'lock' | 'note' | 'chat' | 'off' | 'none';

const make = (tag: string, name = '', ...inside: (Node | string)[]) => {
  const node = document.createElement(tag);
  if (name) node.className = name;
  node.append(...inside);
  return node;
};
const textOf = (one: any): string => (typeof one === 'string' ? one : (one?.text ?? one?.title ?? one?.name ?? ''));
/** What a message is called in the list below, when it has no words. */
export const words = (content: any): string =>
  content?.text || content?.caption || content?.question || content?.title || content?.name || textOf(content?.file) || String(content?.type ?? 'message').replaceAll('_', ' ');

/** The inside of a bubble. It goes by what a message holds and not by its kind, so every one of the kinds shows something true. */
function inside(content: any): Node[] {
  const all: Node[] = [];
  const { file, type } = content;
  if (file || type === 'sticker') {
    const [kind = ''] = String(file?.mime ?? type).split('/');
    const data = file?.base64 ? `data:${file.mime ?? (file.base64.startsWith('UklG') ? 'image/webp' : 'image/png')};base64,${file.base64}` : file?.facts?.thumbnail && `data:image/jpeg;base64,${file.facts.thumbnail}`;
    if (['voice', 'audio'].includes(type) || kind === 'audio') all.push(make('span', 'sound', make('i', 'play'), ...Array.from({ length: 18 }, (_, i) => { const bar = make('i'); bar.style.height = `${5 + Math.abs(Math.sin(i * 1.7)) * 15}px`; return bar; })));
    else if (type === 'document') all.push(make('span', 'paper', make('i'), file?.name ?? 'File'));
    else {
      const seen = make('span', `seen ${type}`);
      if (data) seen.append(Object.assign(new Image(), { src: data, alt: '' }));
      if (['video', 'gif', 'video_note'].includes(type) || kind === 'video') seen.append(make('i', 'play'));
      all.push(seen);
    }
  }
  if (content.latitude !== undefined) all.push(make('span', 'map', make('i')));
  const said = content.text ?? content.caption ?? content.question ?? content.title ?? content.name ?? content.address;
  if (said) all.push(make('span', content.question ? 'asks' : '', said));
  for (const one of [content.contacts ?? []].flat()) all.push(make('span', 'card', textOf(one)));
  if (content.url) all.push(make('span', 'far', content.url));
  for (const option of content.options ?? []) all.push(make('span', 'option', make('i'), textOf(option)));
  for (const press of [content.buttons ?? [], content.button ?? []].flat()) all.push(make('span', 'press', textOf(press)));
  if (!all.length) all.push(make('span', 'kind', String(type ?? 'message').replaceAll('_', ' ')));
  return all;
}

/** The phone of one practice person. The site has it in parts/Phone.astro. */
export class Phone {
  readonly #box: HTMLElement;
  readonly #talk: HTMLElement;
  constructor(box: HTMLElement) {
    this.#box = box;
    this.#talk = box.querySelector('.talk')!;
    box.querySelector('.hour')!.textContent = new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  }
  /** Shows this person's phone the way it is now, with what was said before. */
  show(to: string, said: Word[], face: Face, note = '') {
    const who = person(to);
    this.#talk.replaceChildren();
    for (const word of said) this.say(word, false);
    this.face(face, note || (who?.phone.endsWith('404') ? 'Nobody uses WhatsApp on this number.' : ''));
  }
  say(word: Word, fresh = true) {
    if ([...this.#talk.children].some((one) => (one as HTMLElement).dataset.id === word.id)) return;
    const item = make('li', `${word.mine ? 'mine' : ''}${fresh ? ' fresh' : ''}`, ...inside(word.content));
    item.dataset.id = word.id;
    this.#talk.append(item);
    this.#talk.scrollTop = this.#talk.scrollHeight;
  }
  face(face: Face, note = '') {
    this.#box.dataset.face = face;
    this.#box.querySelector(face === 'note' ? '.what' : '.why')!.textContent = note;
  }
}

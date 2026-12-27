// The words of the pages in the language and under the name that this gateway was given. The build puts these calls around
// every text by itself, see scripts/phrases.mjs. Without a translation the English words are the answer.
type Face = { language?: string; words?: Record<string, string>; name?: string };
declare global {
  interface Window {
    /** Written by the gateway in front of the page, when it has another language or name. */
    face?: Face;
  }
}
const { words = {}, name, language: chosen }: Face = globalThis.window?.face ?? {};
/** Of times and numbers. Without one that somebody chose, it is the one of the browser. */
export const language = chosen;

const own = (text: string) => (name ? text.replaceAll('WavePost', name) : text);
const inWords = (english: string) => own(words[english] ?? english);

/** One text, with what belongs into its gaps: `phrase('{0} of {1} connected', 2, 3)`. */
export const phrase = (english: string, ...parts: unknown[]) =>
  parts.length ? inWords(english).replace(/\{(\d+)\}/g, (_, n) => String(parts[+n] ?? '')) : inWords(english);

/** The same for a page, where links and other elements stand in the gaps. */
export const pieces = (english: string, ...parts: unknown[]) =>
  inWords(english)
    .split(/\{(\d+)\}/)
    .map((piece, i) => (i % 2 ? parts[+piece] : piece)) as never;

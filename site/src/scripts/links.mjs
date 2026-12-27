// The documents link to each other as files, the way GitHub wants it. On the site those are pages.
import { posix } from 'node:path';
const CODE = 'https://github.com/blackshrub/wavepost/blob/main/';
/** @param {string} href @param {string} from the document, such as docs/switch/waha.md */
export function page(href, from) {
  if (/^(https?:|mailto:|#|\/)/.test(href)) return href;
  const [file, hash] = href.split('#');
  const at = posix.normalize(posix.join(posix.dirname(from), file));
  const end = hash ? `#${hash}` : '';
  if (at === 'docs/comparison.md') return `/comparison${end}`;
  if (at === 'docs/routes.md') return `/docs/switch${end}`;
  const release = at.match(/^docs\/releases\/(.+)\.md$/);
  if (release) return `/releases#v${release[1]}`;
  if (/^docs\/.+\.md$/.test(at)) return `/${at.slice(0, -3)}${end}`;
  return `${CODE}${at}${end}`;
}
/** For the page made from a document: links to pages, wide tables in a box that scrolls, no comments. */
export const pages = (/** @type {string} */ html, /** @type {string} */ from) =>
  html
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/(<a [^>]*?href=")([^"]+)"/g, (_, start, href) => `${start}${page(href, from)}"`)
    .replaceAll('<table>', '<div class="table" tabindex="0"><table>')
    .replaceAll('</table>', '</table></div>');

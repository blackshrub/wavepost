// @ts-expect-error The site has no types of Node, and this is its only use.
import { execFileSync } from 'node:child_process';
import type { APIContext } from 'astro';
import { getCollection } from 'astro:content';
import { slug } from '../scripts/shelf';

/** The day each file last changed, as git knows it. Google only trusts a day that is true. */
const days = new Map<string, string>();
let one = '';
for (const line of execFileSync('git', ['log', '--format=@%cs', '--name-only', '--', 'docs', 'site'], { cwd: '..', encoding: 'utf8', maxBuffer: 1 << 28 }).split('\n')) {
  if (line[0] === '@') one = line.slice(1);
  else if (line && !days.has(line)) days.set(line, one);
}
/** The last day of everything that begins with one of these paths. */
const day = (...paths: string[]) => [...days].filter(([file]) => paths.some((path) => file.startsWith(path))).reduce((last, [, on]) => (on > last ? on : last), '');

/** Every page a search engine may show. */
export async function GET({ site }: APIContext) {
  const docs = await getCollection('docs');
  const rows: [string, string][] = [
    ['/', day('site/src/pages/index.astro', 'site/src/parts')],
    ['/console', day('site/src/pages/console.astro', 'site/public/operations.json')],
    ['/comparison', day('docs/comparison.md')],
    ['/releases', day('docs/releases')],
    ['/docs', day('docs')],
    ['/docs/reference', day('site/public/operations.json')],
    ...docs.filter((doc) => doc.id !== 'comparison').map((doc): [string, string] => [`/docs/${slug(doc.id)}`, day(`docs/${doc.id}.md`)]),
  ];
  const list = rows.map(([at, last]) => `<url><loc>${new URL(at, site).href}</loc>${last && `<lastmod>${last}</lastmod>`}</url>`);
  return new Response(`<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${list.join('\n')}\n</urlset>\n`);
}

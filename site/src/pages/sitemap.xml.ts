import type { APIContext } from 'astro';
import { getCollection } from 'astro:content';
import { day } from '../scripts/days';
import { slug } from '../scripts/shelf';

/** Every page a search engine may show. */
export async function GET({ site }: APIContext) {
  const docs = await getCollection('docs');
  const rows: [string, string][] = [
    ['/', day('site/src/pages/index.astro', 'site/src/parts')],
    ['/console', day('site/src/pages/console.astro', 'site/public/operations.json')],
    ['/comparison', day('docs/comparison.md')],
    ['/fit', day('site/src/pages/fit.astro', 'docs/switch/routes')],
    ['/today', new Date().toISOString().slice(0, 10)],
    ['/releases', day('docs/releases')],
    ['/docs', day('docs')],
    ['/docs/reference', day('site/public/operations.json')],
    ...docs.filter((doc) => doc.id !== 'comparison').map((doc): [string, string] => [`/docs/${slug(doc.id)}`, day(`docs/${doc.id}.md`)]),
  ];
  const list = rows.map(([at, last]) => `<url><loc>${new URL(at, site).href}</loc>${last && `<lastmod>${last}</lastmod>`}</url>`);
  return new Response(`<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${list.join('\n')}\n</urlset>\n`);
}

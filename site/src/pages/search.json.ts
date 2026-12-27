import { getCollection, render } from 'astro:content';
import operations from '../../public/operations.json';
import { slug, title } from '../scripts/shelf';

/** What the search looks through: [address, name, words]. Pages, their parts, and operations. */
export async function GET() {
  const rows: [string, string, string][] = [];
  for (const doc of await getCollection('docs')) {
    const at = doc.id === 'comparison' ? '/comparison' : `/docs/${slug(doc.id)}`;
    const { headings } = await render(doc);
    rows.push([at, title(doc), doc.body?.replace(/^#.*$/m, '').replace(/```[\s\S]*?```|<!--.*?-->|[*`|#\[\]]|\(\S+?\)/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 220) ?? '']);
    if (!/^(switch|start|parity)/.test(doc.id)) for (const one of headings) if (one.depth > 1) rows.push([`${at}#${one.slug}`, one.text, title(doc)]);
  }
  for (const list of Object.values(operations.areas)) for (const op of list) rows.push([`/console#${op.id}`, op.about.replaceAll('`', ''), `${op.verb} ${op.path}`]);
  return new Response(JSON.stringify(rows));
}

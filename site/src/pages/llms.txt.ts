import type { APIContext } from 'astro';
import { getCollection } from 'astro:content';
import { total } from '../scripts/facts';
import { about, shelf, slug } from '../scripts/shelf';

/** The site in one page for an assistant that writes code: what WavePost is, and which page answers what. */
export async function GET({ site }: APIContext) {
  const docs = await getCollection('docs');
  const says = new Map(docs.map((doc) => [`/docs/${slug(doc.id)}`, about(doc)]));
  const link = (name: string, to: string, text?: string) => `- [${name}](${new URL(to, site).href})${text ? `: ${text}` : ''}`;
  const rows = shelf(docs).map((row) => `## ${row.name}\n\n${row.list.map((one) => link(one.name, one.to, says.get(one.to))).join('\n')}`);
  return new Response(`# WavePost

> A free, open source WhatsApp gateway for your own server. It gives a program a REST API with ${total} operations, webhooks, live events and an MCP server, for a linked phone or for Meta's Cloud API. It is unofficial and not affiliated with WhatsApp or Meta.

Start one with practice people, without a phone: \`docker run -p 127.0.0.1:3000:3000 ghcr.io/blackshrub/wavepost --demo\`
Send a message: \`POST /v1/devices/{device}/messages/text\` with \`{"to": "447700900001", "text": "Hello"}\` and the header \`Authorization: Bearer KEY\`.
A running gateway describes its whole API at \`/v1/openapi.json\`.

${rows.join('\n\n')}

## More

${link('Comparison with eight other gateways', '/comparison')}
${link('Does it work today: every check against the real WhatsApp', '/today')}
${link('Does your app fit: paste a log of another gateway', '/fit')}
${link('Console: try every request in the browser', '/console')}
${link('Source', 'https://github.com/blackshrub/wavepost')}
`);
}

// Makes docs/complaints.md from docs/complaints.json and says how far we are.
//   node scripts/complaints.mjs          write the page and print the progress
//   node scripts/complaints.mjs open     list what is still to do, most issues first
import { readFileSync, writeFileSync } from 'node:fs';

const at = (path) => new URL(`../${path}`, import.meta.url);
const { read, projects, areas, troubles } = JSON.parse(readFileSync(at('docs/complaints.json'), 'utf8'));
const count = (t) => Object.values(t.issues).flat().length;
const sum = (list) => list.reduce((n, t) => n + count(t), 0);
const many = (n) => n.toLocaleString('en');
const of = (state) => troubles.filter((t) => t.state === state);
const all = sum(troubles);

const progress = [
  ['done', 'Works here, with a test'],
  ['open', 'Still to do'],
  ['outside', 'Outside WavePost, with the reason'],
].map(([state, words]) => ({ state, words, kinds: of(state).length, issues: sum(of(state)) }));
for (const p of progress) console.log(`${p.words}: ${p.kinds} kinds, ${many(p.issues)} issues (${((p.issues / all) * 100).toFixed(1)}%)`);

if (process.argv[2] === 'open') {
  for (const t of of('open').sort((a, b) => count(b) - count(a))) console.log(`${String(count(t)).padStart(4)}  ${t.area.padEnd(10)} ${t.id}: ${t.trouble}`);
  process.exit();
}

const link = (key, n) => `[${projects[key].short} ${n}](https://github.com/${projects[key].repo}/issues/${n})`;
function where(t) {
  // One of each project first, so a trouble the whole field has is seen as one.
  const lists = Object.entries(t.issues).sort((a, b) => b[1].length - a[1].length);
  const shown = lists.slice(0, 3).map(([key, ns]) => link(key, ns[0]));
  const rest = count(t) - shown.length;
  return shown.join(', ') + (rest > 0 ? ` and ${many(rest)} more` : '');
}
const mark = { done: 'Yes.', open: '**Not yet.**', outside: 'Outside WavePost.' };
const cell = (s) => s.replaceAll('|', '\\|').replaceAll('\n', ' ');

let page = `# What people asked other gateways for

We read ${many(all)} issues of ${Object.keys(projects).length} open source WhatsApp gateways on ${read}, open and closed ones, and put each under the trouble
behind it. This page says what WavePost does about every one of them. "Yes" means there is a test for it.

| | Kinds of trouble | Issues |
| --- | ---: | ---: |
${progress.map((p) => `| ${p.words} | ${p.kinds} | ${many(p.issues)} |`).join('\n')}

Most of these issues were solved over there as well, often within days. They are here because the same thing can go wrong in any gateway.
All numbers are in [complaints.json](complaints.json). Is yours missing, or is an answer wrong? [Tell us](https://github.com/blackshrub/wavepost/issues).
`;
for (const [area, title] of Object.entries(areas)) {
  const here = troubles.filter((t) => t.area === area && !t.quiet).sort((a, b) => count(b) - count(a));
  if (!here.length) continue;
  page += `\n## ${title}\n\n| What people ran into | Where | In WavePost |\n| --- | --- | --- |\n`;
  page += here.map((t) => `| ${cell(t.trouble)} | ${where(t)} | ${mark[t.state]} ${cell(t.answer ?? '')} |`).join('\n') + '\n';
}
writeFileSync(at('docs/complaints.md'), page);

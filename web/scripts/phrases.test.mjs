import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { found, languages, phrases } from './phrases.mjs';

const own = createRequire(import.meta.url);
const babel = createRequire(own.resolve('vite-plugin-solid'))('@babel/core');
const rewrite = (code, filename) =>
  babel.transformSync(code, {
    filename,
    babelrc: false,
    configFile: false,
    plugins: [phrases],
    parserOpts: { plugins: ['jsx', 'typescript'] },
  }).code;
const texts = (code) => {
  const before = new Set(found.keys());
  rewrite(code, fileURLToPath(new URL('../src/try.tsx', import.meta.url)));
  const now = [...found.keys()].filter((text) => !before.has(text));
  for (const text of now) found.delete(text);
  return now;
};

test('a sentence stays whole, with a gap for everything that changes', () => {
  assert.deepEqual(texts('const a = <p>{x()} of {y()} are <b>away</b> now.</p>;'), ['{0} of {1} are {2} now.', 'away']);
  assert.deepEqual(texts('const a = <p>You may <a href="x">Look here</a> first.</p>;').sort(), ['Look here', 'You may {0} first.']);
  // biome-ignore lint/suspicious/noTemplateCurlyInString: this is the source of a screen.
  assert.deepEqual(texts('tell(`Sent to ${n} people.`);'), ['Sent to {0} people.']);
});

test('what a machine reads is no text', () => {
  for (const code of [
    'const a = <i class="Big One" data-x="Some words" />;',
    'const a = <code>Some words here</code>;',
    'localStorage.setItem("Some words", x);',
    'if (e.key === "Escape") stop();',
    '/** @as-is */ const a = { en: "English words" };',
  ])
    assert.deepEqual(texts(code), [], code);
});

test('every language has every text, with the same gaps', () => {
  const src = fileURLToPath(new URL('../src/', import.meta.url));
  for (const file of readdirSync(src, { recursive: true }).filter((f) => /\.tsx?$/.test(f)))
    rewrite(readFileSync(src + file, 'utf8'), src + file);
  const all = [...found.keys()];
  assert.ok(all.length > 1000, `${all.length} texts`);
  const gaps = (text) => (text.match(/\{\d+\}/g) ?? []).sort().join();
  const known = languages();
  assert.deepEqual(Object.keys(known), ['es', 'id', 'pt', 'zh']);
  for (const [code, words] of Object.entries(known)) {
    const wrong = all.filter((text) => !words[text] || gaps(words[text]) !== gaps(text));
    assert.deepEqual(wrong, [], `web/words/${code}.json lacks these, or has other gaps in them`);
    const old = Object.keys(words).filter((text) => !found.has(text));
    assert.deepEqual(old, [], `web/words/${code}.json has texts that no page says`);
  }
  // What the build leaves out stays English on the page, whatever a translator wrote.
  const built = fileURLToPath(new URL('../dist/words/en.json', import.meta.url));
  if (existsSync(built)) {
    const there = JSON.parse(readFileSync(built, 'utf8'));
    assert.deepEqual(
      all.filter((text) => !(text in there)),
      [],
      'web/dist lacks these, build it again',
    );
  }
});

import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';
import { defineConfig, type Plugin } from 'vite';
import solid from 'vite-plugin-solid';
import { found, languages, phrases } from './scripts/phrases.mjs';

/** The gateway sends these as they are, so it never packs anything itself. Browsers take br only over HTTPS. */
const packed: Plugin = {
  name: 'packed',
  apply: 'build',
  closeBundle() {
    const all = readdirSync('dist', { recursive: true, withFileTypes: true }).filter((f) => f.isFile() && /\.(js|css|svg|webmanifest)$/.test(f.name));
    for (const f of all) {
      const at = join(f.parentPath, f.name);
      const plain = readFileSync(at);
      writeFileSync(`${at}.br`, brotliCompressSync(plain, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }));
      writeFileSync(`${at}.gz`, gzipSync(plain, { level: 9 }));
    }
  },
};

/** Every text of the pages for translators, `words/en.json`, and the languages we have, without what no page says any more. */
const words: Plugin = {
  name: 'words',
  // The server for writing pages sees only the files somebody opened, and would write a shorter list.
  apply: 'build',
  closeBundle() {
    mkdirSync('dist/words', { recursive: true });
    const all = [...found.keys()].sort();
    const file = (code: string, of: Record<string, string>) => writeFileSync(`dist/words/${code}.json`, JSON.stringify(of));
    file('en', Object.fromEntries(all.map((text) => [text, text])));
    for (const [code, known] of Object.entries(languages())) {
      const missing = all.filter((text) => !known[text]);
      if (missing.length) this.warn(`${code} has no words for ${missing.length} texts, such as: ${missing.slice(0, 3).join(' | ')}`);
      file(code, Object.fromEntries(all.filter((text) => known[text]).map((text) => [text, known[text]])));
    }
  },
};

const to = process.env.GATEWAY ?? 'http://127.0.0.1:3000';
export default defineConfig(({ command }) => ({
  base: command === 'serve' ? '/dashboard/' : './',
  // Files without elements have texts too.
  plugins: [solid({ extensions: [['.ts', { typescript: true }]], babel: { plugins: [phrases] } }), words, packed],
  build: { target: 'es2023', modulePreload: { polyfill: false }, assetsInlineLimit: 0, rolldownOptions: { input: ['index.html', 'link.html'] } },
  server: {
    proxy: {
      '/v1': { target: to, ws: true },
      '/statics': to,
      '^/in/': to,
      '/link': { target: to, bypass: (asked) => (asked.method === 'GET' ? '/dashboard/link.html' : undefined) },
    },
  },
}));

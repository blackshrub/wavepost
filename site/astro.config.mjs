import { defineConfig } from 'astro/config';

const gateway = process.env.GATEWAY ?? 'http://127.0.0.1:3000';
const to = { target: gateway };

export default defineConfig({
  site: 'https://wavepost.dev',
  compressHTML: false,
  build: { inlineStylesheets: 'always' },
  markdown: { shikiConfig: { themes: { light: 'github-light-high-contrast', dark: 'github-dark-high-contrast' } } },
  redirects: { '/api': '/console' },
  // Scripts stay in files, so that the page can forbid all others.
  vite: { build: { assetsInlineLimit: 0 }, server: { fs: { allow: ['..'] }, proxy: { '/v1': to, '/mcp': to, '/statics': to } } },
  devToolbar: { enabled: false },
});

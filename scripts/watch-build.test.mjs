import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { candidate, checkRelease } from './watch-build.mjs';

const manifest = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8');
const lock = readFileSync(new URL('../Cargo.lock', import.meta.url), 'utf8');

test('a library trial selects the exact release without our local copies', () => {
  const trial = candidate(manifest, '1.10.3');
  assert.match(trial, /^whatsapp-rust = \{ version = "=1\.10\.3", default-features = false, features = \[.*"voip"/m);
  assert.match(trial, /^whatsapp-rust-tokio-transport = \{ version = "=1\.10\.3", .*"tcp"/m);
  assert.doesNotMatch(trial, /path = "vendor\//);
  assert.match(trial, /^rustls-acme = \{ path = "libraries\/rustls-acme" \}/m);
  assert.throws(() => candidate(manifest.replace('whatsapp-rust = { version', 'whatsapp-rust = {version'), '1.0.0'));
  assert.throws(() => candidate(manifest, undefined));
});

test('a local build, a stale lock or a second version cannot count as a passing release', () => {
  const release = (name, version) => '[[package]]\nname = "' + name + '"\nversion = "' + version + '"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n';
  const library = release('whatsapp-rust', '1.10.3');
  const transport = release('whatsapp-rust-tokio-transport', '1.10.3');
  const current = lock.match(/name = "whatsapp-rust"\nversion = "([^"]+)"/)[1];
  assert.throws(() => checkRelease(lock, current));
  assert.throws(() => checkRelease(library, '1.10.3'));
  assert.throws(() => checkRelease(library + transport, '1.10.2'));
  assert.throws(() => checkRelease(library + transport + release('whatsapp-rust', '1.10.2'), '1.10.3'));
  checkRelease(library + transport, '1.10.3');
});

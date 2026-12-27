// Runs every example of both README files against the gateway at WAVEPOST_URL. clients/try.sh calls it.
//   node clients/try-examples.mjs FOLDER PYTHON     FOLDER has the TypeScript client in its node_modules
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { setTimeout as sleep } from 'node:timers/promises';
import { WavePost } from './typescript/dist/index.js';

const [folder, python] = process.argv.slice(2);
const { WAVEPOST_URL: url, WAVEPOST_KEY: key } = process.env;
const wavepost = new WavePost({ url, key });
await wavepost.devices.create({ id: 'shop' });
await wavepost.devices.qr({ device: 'shop' });
while ((await wavepost.devices.get({ device: 'shop' })).state !== 'logged_in') await sleep(100);
writeFileSync(`${folder}/offer.pdf`, '%PDF-1.4\n%%EOF\n');

async function free() {
  const server = createServer().listen(0);
  await new Promise((done) => server.once('listening', done));
  const { port } = server.address();
  await new Promise((done) => server.close(done));
  return port;
}

for (const [client, program, ending] of [['typescript', process.execPath, 'mjs'], ['python', python, 'py']]) {
  const text = readFileSync(new URL(`${client}/README.md`, import.meta.url), 'utf8');
  const examples = [...text.matchAll(/```(?:js|python)\n(.*?)```/gs)].map(([, code]) => code);
  // What each example has to print, in the order of the page.
  const words = [/queued|sent|3EB0/, /I read: /, /I read: /, /DEVICE_NOT_FOUND/];
  if (examples.length !== words.length) throw new Error(`${client}: ${examples.length} examples, ${words.length} expected`);
  for (let i = 0, tries = 1; i < examples.length; i++) {
    const code = examples[i];
    const port = await free();
    const file = `${folder}/example-${i + 1}.${ending}`;
    writeFileSync(file, code.replaceAll('http://localhost:3000', url).replaceAll('8080', port));
    const hook = code.includes('8080') && (await wavepost.webhooks.create({ url: `http://127.0.0.1:${port}`, device: 'shop', events: ['message'], secret: 'a long secret' }));
    let said = '';
    const run = spawn(program, [file], { cwd: folder, env: { ...process.env, PYTHONUNBUFFERED: '1' } });
    run.stdout.on('data', (d) => (said += d));
    run.stderr.on('data', (d) => (said += d));
    for (let n = 0; n < 30 && !words[i].test(said); n++) {
      await sleep(500);
      if (words[i].test('I read: ')) await wavepost.messages.sendText({ device: 'shop', to: '6281200000001', text: 'Example' });
    }
    run.kill();
    if (hook) await wavepost.webhooks.delete({ id: hook.id });
    // On a busy machine another program can take the port before the example does.
    if (/in use|EADDRINUSE/.test(said) && tries++ < 5) {
      i--;
      continue;
    }
    if (!words[i].test(said)) throw new Error(`${client}, example ${i + 1} did not print ${words[i]}:\n${said}`);
    console.log(`${client}, example ${i + 1}: ${said.trim().split('\n').at(-1).slice(0, 100)}`);
  }
}

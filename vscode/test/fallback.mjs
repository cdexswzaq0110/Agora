// Agora's fallback port (v0.6.1: Windows may reserve 4717 for Hyper-V / WSL at boot).
//   1. Nothing answers anywhere: launching a server that exits at once retries on 47170.
//   2. An Agora answers on 47170 while the configured URL is dead: the panel finds and uses it.
// Usage: node vscode/test/fallback.mjs <a git repo folder> <step: retry|discover>
// For `discover`, run `agora-server --demo --port 47170 --data <temp>` first; nothing may
// listen on the configured port (4798).
import assert from 'node:assert/strict';
import { copyFileSync, linkSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { loadExtension } from './stub.mjs';

const [folder, step] = process.argv.slice(2);
const dead = 'http://127.0.0.1:4798';

if (step === 'retry') {
  // A stand-in named agora-server(.exe): node, which exits at once on `--port N` — the same
  // shape as a server that cannot bind its port.
  const dir = mkdtempSync(join(tmpdir(), 'agora-fallback-'));
  const fake = join(dir, process.platform === 'win32' ? 'agora-server.exe' : 'agora-server');
  try { linkSync(process.execPath, fake); } catch { copyFileSync(process.execPath, fake); }
  const { provider, posted } = loadExtension({ base: dead, folder, settings: { serverPath: fake } });
  const up = await provider.startServer();
  assert.equal(up, false, 'nothing really started');
  const messages = posted.filter((m) => m.type === 'state').map((m) => m.server.message);
  assert.ok(messages.some((m) => m.includes('改用 47170')), `retried on the fallback port: ${JSON.stringify(messages)}`);
  console.log('ok: retry on 47170 after the first launch exited');
} else if (step === 'discover') {
  const { provider, lastState } = loadExtension({ base: dead, folder });
  await provider.onMessage({ type: 'ready' });
  const s = lastState().server;
  assert.equal(s.state, 'up', JSON.stringify(s));
  assert.ok(s.message.includes('備用連接埠 47170'), s.message);
  assert.equal(provider.client.base, 'http://127.0.0.1:47170');
  console.log('ok: found Agora on the fallback port:', s.version, s.message);
} else {
  console.error('usage: node fallback.mjs <folder> retry|discover');
  process.exit(2);
}
// No process.exit() here: on Windows it can abort while a fetch handle is still closing.

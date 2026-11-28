// Drives extension.js's real controller (activate → the registered webview provider →
// onMessage) with a stub `vscode` module, against a running Agora in demo mode.
// Covers what clicking in VS Code cannot: starting a task from the panel.
//   node vscode/test/controller.mjs http://127.0.0.1:4799 <a git repo folder>
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { loadExtension } from './stub.mjs';

const [base, folder] = process.argv.slice(2);
if (!base || !folder) { console.error('usage: node controller.mjs <base-url> <git-repo-folder>'); process.exit(2); }
const { provider, posted, shown, lastState, until } = loadExtension({ base, folder });

await provider.onMessage({ type: 'ready' });
assert.equal(lastState().server.state, 'up', JSON.stringify(lastState().server));
assert.ok(lastState().preview, 'preview loaded');
console.log('panel state: server', lastState().server.version, '| verify', lastState().preview.verify && lastState().preview.verify.command);

// The exact message panel.js sends for 快速修改 with an untouched verify suggestion.
await provider.onMessage({ type: 'start', preset: 'fast', prompt: '[mock:write] 從 VS Code 面板交辦的工作', verify: null });
assert.ok(posted.some((m) => m.type === 'started'), 'the panel was told to clear the draft');
await until(() => lastState().active && lastState().active.status === 'done' && lastState().active.files, 'fast to finish');
const a = lastState().active;
console.log('active:', a.statusZh, a.verdict && a.verdict.headline, '| files', a.files.map((f) => f.path).join(', '));
assert.equal(a.preset, 'fast');
assert.ok(a.files.some((f) => f.path.endsWith('agora-mock.txt')));
assert.ok(shown.some((m) => m.includes('Agora')), 'a completion notification was shown');

await provider.onMessage({ type: 'apply' });
assert.ok(existsSync(join(folder, 'agora-mock.txt')), 'applied to the folder');
await until(() => lastState().active.workspace.state === 'applied', 'apply');
rmSync(join(folder, 'agora-mock.txt'));
execFileSync('git', ['-C', folder, 'reset', '-q', '--', 'agora-mock.txt']);
provider.detach();
console.log('ok: controller test passed');
process.exit(0);

// Drives extension.js's real controller (activate → the registered webview provider →
// onMessage) with a minimal stub of the `vscode` module, against a running Agora in demo mode.
// Covers what clicking in VS Code cannot: starting a task from the panel.
//   node vscode/test/controller.mjs http://127.0.0.1:4799 <a git repo folder>
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const Module = require('module');
const [base, folder] = process.argv.slice(2);
if (!base || !folder) { console.error('usage: node controller.mjs <base-url> <git-repo-folder>'); process.exit(2); }

const settings = { serverUrl: base, serverPath: '', builder: '', reviewer: '', isolate: true };
const posted = [];
const shown = [];
let provider = null;
const disposable = { dispose() {} };
const vscodeStub = {
  StatusBarAlignment: { Left: 1 },
  ConfigurationTarget: { Global: 1 },
  Uri: { joinPath: (...p) => ({ p }), parse: (s) => ({ s }), file: (f) => ({ f }) },
  workspace: {
    workspaceFolders: [{ uri: { fsPath: folder }, name: 'repo' }],
    getConfiguration: () => ({ get: (k) => settings[k], update: async () => {} }),
    getWorkspaceFolder: () => null,
    registerTextDocumentContentProvider: () => disposable,
    onDidChangeConfiguration: () => disposable,
    onDidChangeWorkspaceFolders: () => disposable,
  },
  window: {
    activeTextEditor: null,
    createStatusBarItem: () => ({ show() {}, hide() {}, dispose() {} }),
    registerWebviewViewProvider: (_id, p) => { provider = p; return disposable; },
    showInformationMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
    showWarningMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
    showErrorMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
  },
  commands: { registerCommand: () => disposable, executeCommand: async () => {} },
  env: { openExternal: async () => {} },
};
const load = Module._load;
Module._load = function (req, ...rest) { return req === 'vscode' ? vscodeStub : load.call(this, req, ...rest); };
const ext = require('../extension.js');

const store = new Map();
ext.activate({ subscriptions: [], extensionUri: {}, workspaceState: { get: (k) => store.get(k), update: async (k, v) => store.set(k, v) } });
assert.ok(provider, 'the panel provider was registered');
provider.view = { webview: { postMessage: (m) => posted.push(m) } };

const lastState = () => [...posted].reverse().find((m) => m.type === 'state');
const until = async (ok, ms = 30000) => {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) { if (ok()) return; await new Promise((r) => setTimeout(r, 100)); }
  throw new Error('timeout; last state: ' + JSON.stringify(lastState() && lastState().active && lastState().active.status));
};

await provider.onMessage({ type: 'ready' });
assert.equal(lastState().server.state, 'up', JSON.stringify(lastState().server));
assert.ok(lastState().preview, 'preview loaded');
console.log('panel state: server', lastState().server.version, '| verify', lastState().preview.verify && lastState().preview.verify.command);

// The exact message panel.js sends for 快速修改 with an untouched verify suggestion.
await provider.onMessage({ type: 'start', preset: 'fast', prompt: '[mock:write] 從 VS Code 面板交辦的工作', verify: null });
assert.ok(posted.some((m) => m.type === 'started'), 'the panel was told to clear the draft');
await until(() => lastState() && lastState().active && lastState().active.status === 'done' && lastState().active.files);
const a = lastState().active;
console.log('active:', a.statusZh, a.verdict && a.verdict.headline, '| files', a.files.map((f) => f.path).join(', '));
assert.equal(a.preset, 'fast');
assert.ok(a.files.some((f) => f.path.endsWith('agora-mock.txt')));
assert.ok(shown.some((m) => m.includes('Agora')), 'a completion notification was shown');

await provider.onMessage({ type: 'apply' });
assert.ok(existsSync(join(folder, 'agora-mock.txt')), 'applied to the folder');
await until(() => lastState().active.workspace.state === 'applied');
rmSync(join(folder, 'agora-mock.txt'));
execFileSync('git', ['-C', folder, 'reset', '-q', '--', 'agora-mock.txt']);
provider.detach();
console.log('ok: controller test passed');
process.exit(0);

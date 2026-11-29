// 這個檔案 (v0.8.1): with a delivered project, the panel shows the conditions the open file is
// tied to; a problem reported from the editor lands on the backlog and starts a fix with the
// delivery's context; a regression check runs from the panel.
// Usage: node vscode/test/maintenance.mjs <server base> <a temp folder>
// Run against `agora-server --demo` (mock models); the folder may be empty.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { editorFor, loadExtension } from './stub.mjs';

const require = createRequire(import.meta.url);
const { AgoraClient } = require('../lib/client.js');

const [base, root] = process.argv.slice(2);
const repo = join(root, `vsc-maint-${Date.now()}`);
mkdirSync(repo, { recursive: true });
const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', ...a], { cwd: repo });
writeFileSync(join(repo, 'README.md'), '# demo\n');
git('init', '-q', '-b', 'main');
git('add', '-A');
git('commit', '-q', '-m', 'init');

const client = new AgoraClient(base);
const wait = async (id, ok, what) => {
  for (let i = 0; i < 600; i++) {
    const r = await client.session(id);
    if (ok(r)) return r;
    await new Promise((res) => setTimeout(res, 200));
  }
  throw new Error(`timeout: ${what}`);
};

// 1. A delivery: 完整流程 → approve → accepted → applied → committed by you.
const q = await client.start({ path: repo, preset: 'deliver', prompt: '[mock:write] 匯出 CSV', verify_command: 'git status --short' });
await wait(q.session.id, (r) => r.status === 'awaiting_approval', 'approval gate');
await client.decide(q.session.id, { action: 'approve' });
const done = await wait(q.session.id, (r) => !['running', 'awaiting_approval'].includes(r.status), 'delivery');
assert.equal(done.status, 'done', done.error);
await client.apply(q.session.id);
git('add', '-A');
git('commit', '-q', '-m', 'csv export');

// 2. The panel with src/feature.rs open (task T1's file → AC1, AC2), lines 3–5 selected.
const answers = { quickPick: [], input: [] };
const { provider, lastState, until, stub } = loadExtension({ base, folder: repo, editor: editorFor(join(repo, 'src', 'feature.rs'), [3, 5]), answers });
await provider.onMessage({ type: 'ready' });
await until(() => lastState() && lastState().file && lastState().file.hits.length, 'the file context');
const file = lastState().file;
assert.equal(file.path, 'src/feature.rs');
const hit = file.hits[0];
assert.deepEqual(hit.conditions.map((c) => c.id), ['AC1', 'AC2']);
assert.ok(hit.conditions.every((c) => c.verdict === 'pass'), JSON.stringify(hit.conditions));
assert.equal(hit.kind, '初次交付');
console.log('ok: 這個檔案 →', hit.title, hit.conditions.map((c) => `${c.id}:${c.verdict}`).join(' '));

// 3. A file no delivery touches; a file outside the folder hides the section.
stub.window.activeTextEditor = editorFor(join(repo, 'README.md'));
await provider.loadFileContext();
provider.pushNow();
assert.deepEqual(lastState().file.hits, []);
stub.window.activeTextEditor = editorFor(join(root, 'elsewhere.txt'));
await provider.loadFileContext();
provider.pushNow();
assert.equal(lastState().file, null);
console.log('ok: untouched file → no hits; outside the folder → hidden');

// 4. Report a problem in the selection and hand it to Agora: a 快速修改 fix with the context.
stub.window.activeTextEditor = editorFor(join(repo, 'src', 'feature.rs'), [3, 5]);
await provider.loadFileContext();
answers.quickPick.push('修正', '交給 Agora 處理');
answers.input.push('匯出的 CSV 少了表頭', '重現：匯出任一清單');
await provider.onMessage({ type: 'reportFile' });
await until(() => lastState() && lastState().active, 'the fix session');
const fix = await client.session(lastState().active.id);
assert.equal(fix.spec.maintenance.kind, 'corrective');
assert.equal(fix.spec.maintenance.delivery_id, hit.id);
assert.ok(fix.spec.maintenance.item_id, 'tied to the backlog item');
assert.ok(fix.spec.prompt.includes('位置：src/feature.rs 第 3–5 行') && fix.spec.prompt.includes('相關條件：AC1、AC2') && fix.spec.prompt.includes('## 維護背景'), fix.spec.prompt);
console.log('ok: reported from the editor → item → 修正 session', fix.id);

// 5. A regression check from the panel: read-only, judged, written back.
await provider.onMessage({ type: 'recheck', id: hit.id });
await until(() => lastState() && lastState().active && lastState().active.id !== fix.id, 'the regression check');
const check = await wait(lastState().active.id, (r) => !['running', 'awaiting_approval'].includes(r.status), 'regression check');
assert.equal(check.spec.recheck, hit.id);
assert.equal(check.spec.access, 'read_only');
assert.ok(check.verdict.headline.startsWith('回歸驗收：'), check.verdict.headline);
console.log('ok: 回歸驗收 →', check.verdict.headline);
provider.detach();
console.log('ok: maintenance test passed');
process.exit(0);

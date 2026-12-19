// 完整流程 through the real extension controller, against a running Agora in demo mode:
// panel → requirements → design and task split → the document opens in an editor tab →
// you edit it → approve → builders per task → acceptance table → discard.
//   node vscode/test/deliver.mjs http://127.0.0.1:4799 <a git repo folder>
import assert from 'node:assert/strict';
import { loadExtension } from './stub.mjs';

const [base, folder] = process.argv.slice(2);
if (!base || !folder) { console.error('usage: node deliver.mjs <base-url> <git-repo-folder>'); process.exit(2); }
const { provider, shown, opened, lastState, until } = loadExtension({ base, folder });

await provider.onMessage({ type: 'ready' });
assert.equal(lastState().server.state, 'up');

await provider.onMessage({ type: 'start', preset: 'deliver', prompt: '[mock:write] 加一個匯出 CSV 的功能，空資料要回傳錯誤', verify: 'echo ok' });
await until(() => lastState().active && lastState().active.status === 'awaiting_approval', 'the document');
let a = lastState().active;
assert.equal(a.preset, 'deliver');
assert.deepEqual(a.turns.map((t) => t.role), ['需求分析師', '架構師']);
assert.ok(a.plan.text.includes('### 驗收標準') && a.plan.text.includes('## 任務分派'));
assert.deepEqual(a.tasks.map((t) => [t.id, t.statusZh]), [['T1', '等待'], ['T2', '等待']]);
console.log('gate: tasks', a.tasks.map((t) => `${t.id} ${t.title}（${t.who}）`).join('、'));

// The document opened beside the code; you add a requirement to it.
await until(() => opened.length > 0, 'the document tab');
assert.ok(shown.some((m) => m.includes('等你核准')), 'a notification asked for approval');
const doc = opened[opened.length - 1];
assert.ok(doc.getText().includes('## 需求分析'));
doc.text = doc.getText().replace('### 驗收標準\n', '### 驗收標準\n0. 匯出的檔案名稱包含日期（驗證：以固定日期匯出並比對檔名）\n');
await provider.onMessage({ type: 'decide', action: 'approve', verify: 'echo ok' });

const settled = () => { const x = lastState().active; return x.status === 'done' && x.files && x.acceptance && x.acceptance.every((c) => c.mark !== '…') && x.acceptance.every((c) => c.mark === '✅'); };
await until(settled, 'acceptance with every criterion passed', 90000);
a = lastState().active;
assert.equal(a.status, 'done', a.error);
assert.ok(a.plan.text.includes('匯出的檔案名稱包含日期'), 'your edit is the approved version');
assert.equal(a.acceptance.length, 4, 'four criteria sealed, including yours');
assert.ok(a.acceptance.every((c) => c.mark === '✅'), JSON.stringify(a.acceptance));
assert.ok(a.tasks.every((t) => t.status === 'done'), JSON.stringify(a.tasks));
assert.ok(a.docs.some((d) => d.endsWith('需求分析與設計.md')));
assert.ok(a.files.some((f) => f.path.endsWith('需求分析與設計.md')), 'the document is part of the change, readable path');
console.log('done:', a.verdict.headline, `(${a.verdict.grade})`);
console.log('acceptance:', a.acceptance.map((c) => `${c.mark}${c.id}`).join(' '));

await provider.onMessage({ type: 'discard' }); // the stub's modal returns undefined → nothing discarded
assert.equal(lastState().active.workspace.state, 'active', 'discard needs your confirmation');

// 全自動 (v0.9): unticking 「核准後才實作」 sends auto → the gate is skipped, no stop.
const firstId = a.id;
const seen = new Set();
await provider.onMessage({ type: 'start', preset: 'deliver', prompt: '[mock:write] 加一個匯入 CSV 的功能', verify: 'echo ok', auto: true });
await until(() => {
  const x = lastState().active;
  if (!x || x.id === firstId) return false;
  seen.add(x.status);
  return x.status === 'done' && x.acceptance && x.acceptance.every((c) => c.mark !== '…');
}, 'the auto-approved delivery', 90000);
a = lastState().active;
assert.ok(!seen.has('awaiting_approval'), `no stop at the gate: ${[...seen]}`);
assert.ok(a.tasks.every((t) => t.status === 'done'), JSON.stringify(a.tasks));
console.log('auto:', a.verdict.headline, '| statuses', [...seen].join(' → '));
provider.detach();
console.log('ok: deliver test passed');
process.exit(0);

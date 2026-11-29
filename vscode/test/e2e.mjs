// End-to-end check of the extension's client against a running Agora in demo mode
// (mock models: no CLI, no quota). Usage:
//   agora-server --demo --port 4799 --data <temp>
//   node vscode/test/e2e.mjs http://127.0.0.1:4799 <a git repo folder>
// The repo is left clean: the applied file is removed at the end.
import assert from 'node:assert/strict';
import { existsSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';

const require = createRequire(import.meta.url);
const { AgoraClient, reduce, viewModel, diffSides } = require('../lib/client.js');

const [base, folder] = process.argv.slice(2);
if (!base || !folder) { console.error('usage: node e2e.mjs <base-url> <git-repo-folder>'); process.exit(2); }
const c = new AgoraClient(base);

/** Follow a session until `until(rec)`; also returns the record rebuilt purely from events. */
function followUntil(id, until, ms = 60000) {
  return new Promise((resolve, reject) => {
    let rec = null;
    const timer = setTimeout(() => { stop(); reject(new Error(`timeout waiting on ${id}: ${rec && rec.status}`)); }, ms);
    const stop = c.follow(id, (ev) => {
      rec = reduce(rec, ev);
      if (rec && until(rec)) { clearTimeout(timer); stop(); resolve(rec); }
    }, (e) => { clearTimeout(timer); stop(); reject(e); });
  });
}

const who = await c.whoami();
assert.equal(who.local, true, 'loopback client is trusted');
console.log('server', who.version, 'demo', who.demo);

const pv = await c.preview(folder);
assert.ok(pv.presets.some((p) => p.id === 'fast') && pv.presets.some((p) => p.id === 'full'));
console.log('preview: verify =', pv.verify && pv.verify.command, '| cast =', pv.builder, '→', pv.reviewer);

// ---- 快速修改: no gate, build → verify → review, then apply.
const fast = await c.start({ path: folder, preset: 'fast', prompt: '[mock:write] 修好空白密碼的登入錯誤' });
assert.equal(fast.session.spec.mode, 'relay');
let rec = await followUntil(fast.session.id, (r) => r.status !== 'running' && r.status !== 'awaiting_approval');
const server = await c.session(fast.session.id);
assert.equal(rec.status, 'done', rec.error);
assert.equal(rec.turns.length, server.turns.length, 'event-rebuilt record matches the server');
assert.equal(rec.verdict.outcome, server.verdict.outcome);
assert.equal(rec.turns.map((t) => t.text).join(), server.turns.map((t) => t.text).join(), 'deltas + turn_ended rebuild the same text');
const vm = viewModel(rec);
assert.equal(vm.preset, 'fast');
assert.ok(vm.turns.length >= 2 && vm.verdict);
console.log('fast:', vm.statusZh, vm.verdict.headline, `(${vm.verdict.grade})`, vm.verify ? `verify ${vm.verify.command} ok=${vm.verify.ok}` : 'no verify');

const d = await c.diff(fast.session.id);
const f = d.files.find((x) => x.path.endsWith('agora-mock.txt'));
assert.ok(f, JSON.stringify(d.files));
const sides = diffSides(fast.project.path, rec.workspace, f.path);
assert.ok(existsSync(sides.changed), `changed side exists: ${sides.changed}`);
assert.ok(!existsSync(sides.original), 'not in the folder before apply');
await c.apply(fast.session.id);
assert.ok(existsSync(join(folder, 'agora-mock.txt')), 'applied');
rmSync(join(folder, 'agora-mock.txt'));
execFileSync('git', ['-C', folder, 'reset', '-q', '--', 'agora-mock.txt']); // apply stages the change
console.log('fast: diff', d.files.length, 'file(s), applied and cleaned up');

// ---- 完整交付: stops at the gate, approve, build, then discard.
const full = await c.start({ path: folder, preset: 'full', prompt: '[mock:write] 加一個匯出功能', verify_command: 'echo ok' });
rec = await followUntil(full.session.id, (r) => r.status === 'awaiting_approval' || (r.status !== 'running'));
assert.equal(rec.status, 'awaiting_approval', rec.error);
assert.ok(viewModel(rec).plan.text.includes('驗收標準'));
console.log('full: plan ready, revision', rec.plan.revision);
await c.decide(full.session.id, { action: 'approve' });
rec = await followUntil(full.session.id, (r) => r.status !== 'running' && r.status !== 'awaiting_approval');
assert.equal(rec.status, 'done', rec.error);
console.log('full:', viewModel(rec).verdict.headline);
await c.discard(full.session.id);
assert.equal((await c.session(full.session.id)).workspace.state, 'discarded');

const listed = await c.sessions(fast.project.id);
assert.ok(listed.some((s) => s.id === fast.session.id) && listed.some((s) => s.id === full.session.id));
console.log('ok: e2e passed');

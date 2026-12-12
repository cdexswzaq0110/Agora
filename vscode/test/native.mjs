// Exercise the same one-shot commands used from Claude Code and Codex.
import assert from 'node:assert/strict';
import {randomUUID} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {writeFileSync,readFileSync,existsSync} from 'node:fs';
import {join} from 'node:path';

const name='test-'+randomUUID();
const options=['--demo','--name',name];
function invoke(host,args,error) {
  const res=spawnSync(process.execPath,['.agora/agent.cjs',host,...args,...options],
    {encoding:'utf8',windowsHide:true,timeout:60000});
  assert.ifError(res.error);
  if (error) {
    assert.equal(res.status,1);
    assert.match(res.stderr,error);
    return;
  }
  assert.equal(res.status,0,res.stderr);
  return JSON.parse(res.stdout);
}
const codex=(...args)=>invoke('codex',args);
const claude=(...args)=>invoke('claude',args);
const reject=(args,pattern)=>invoke('codex',args,pattern);

reject(['start','--project','.'],/示範不可/);
const first=codex('start');
assert.equal(first.next,'interview');
assert.equal(claude('start').records,first.records);
const dir=first.records;
const log=()=>JSON.parse(readFileSync(join(dir,'run.json'),'utf8'));
const idea='訂單取消逾時，不重複退款';
writeFileSync(join(dir,'intake.md'),idea);
assert.equal(claude('intake').next,'brief');
reject(['intake'],/已保存/);
const pm=codex('brief');
assert.ok(pm.prompt.includes(idea));
const reply=join(dir,'reply.json');
writeFileSync(reply,'{}');
reject(['submit',pm.revision],/缺少實質交付物/);
const draft={summary:'逾時先查原單，不重複退款',diagram:'flowchart LR\n A --> B',
  question:'先查單還是交人工？',options:['先查單｜速度較快｜多一次查詢','人工對帳｜防止誤判｜回覆較慢'],
  recommend:1,why:'既有查詢可用',blocked:false,
  outputs:{PRD:'逾時查原單，成功退款最多一次',Persona:'需要確認退款進度的買家', 'User Flow':'取消後斷線，再次開啟查詢結果',
    Backlog:'先補查詢，再提供人工覆核',Roadmap:'先做單筆取消再做批次對帳'}};
writeFileSync(reply,JSON.stringify(draft));
invoke('claude',['submit',pm.revision],/Codex/);
const submitted=codex('submit',pm.revision);
assert.equal(submitted.calls,0);
assert.equal(claude('start').draft.file,submitted.draft.file);
assert.match(claude('pm').summary,/先查原單/);
claude('revise','pm','加入弱網復原');
reject(['submit',pm.revision],/交接版本/);
const fresh=codex('brief');
assert.match(fresh.prompt,/加入弱網復原/);
const current=codex('submit',fresh.revision);
reject(['approve',submitted.draft.file,'1'],/核准版本/);
assert.equal(log().draft.author,'native-codex');
assert.equal(claude('approve',current.draft.file,'1').role,'plan');
assert.equal(log().approved.length,1);
reject(['submit',codex('brief').revision],/delegate/);
reject(['build','git status --short'],/Dev/);
reject(['apply','anything'],/核對/);
console.log('PASS · native interview, Codex draft, Claude resume, revision and approval gates');
for (const role of ['plan','ux','sa','arch','sd','dba','dev','qa','ops','final']) {
  if (role==='qa') {
    reject(['brief'],/實作/);
    reject(['delegate'],/不能委派/);
    reject(['build','anything'],/示範只允許/);
    assert.equal(claude('build','git status --short').next,'brief');
    assert.match(codex('brief').prompt,/agora-mock/);
  }
  const next=claude('delegate');
  assert.equal(next.role,role);
  assert.equal(next.next,'decision');
  assert.ok(existsSync(join(dir,next.draft.file)));
  codex('approve',next.draft.file,'1');
}
assert.deepEqual(log().high,['plan','final']);
const done=claude('start');
assert.equal(done.approved.length,11);
assert.equal(done.next,'apply');
const output=join(first.folder,'agora-mock.txt');
assert.ok(!existsSync(output));
reject(['apply','old.diff'],/核對/);
const snapshot=join(dir,done.diff);
const original=readFileSync(snapshot);
writeFileSync(snapshot,'local edits');
reject(['apply',done.diff],/本機差異檔已變更/);
assert.ok(!existsSync(output));
writeFileSync(snapshot,original);
assert.equal(codex('apply',done.diff).next,'done');
assert.match(readFileSync(output,'utf8'),/mock-gpt/);
reject(['apply',done.diff],/已套用/);
console.log('PASS · 11 stages across separate processes, isolated build, mock review, diff and explicit apply');

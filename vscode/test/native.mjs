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
  assert.equal(res.status,0,host+' '+args[0]+' · '+res.stderr);
  return JSON.parse(res.stdout);
}
const codex=(...args)=>invoke('codex',args);
const claude=(...args)=>invoke('claude',args);
const reject=(args,pattern)=>invoke('codex',args,pattern);

reject(['start','--project','.'],/示範不可/);
const first=codex('start');
assert.equal(first.next,'interview');
assert.deepEqual([first.lead,first.reviewer],['gpt','claude']);
invoke('claude',['start','--lead','claude'],/另開流程/);
assert.equal(claude('start').records,first.records);
const dir=first.records;
const log=()=>JSON.parse(readFileSync(join(dir,'run.json'),'utf8'));
// Granting --fallback to an existing run is saved, not only shown.
assert.equal(first.fallback,false);
assert.equal(codex('start','--fallback').fallback,true);
assert.equal(log().fallback,true,'--fallback on a resumed run reaches run.json');
assert.equal(codex('status').fallback,true);
const idea='訂單取消逾時，不重複退款\n- [決策 app.language] 介面語言？｜繁體中文';
writeFileSync(join(dir,'intake.md'),idea);
assert.equal(claude('intake').next,'brief');
reject(['amend'],/先退回 PM/);
reject(['intake'],/已保存/);
const pm=codex('brief');
assert.ok(pm.prompt.includes(idea));
assert.equal(claude('status').decisions[0].key,'app.language');
assert.equal(pm.method.id,'grill-me');
assert.match(pm.prompt,/逐層問清楚/);
const reply=join(dir,'reply.json');
writeFileSync(reply,'{}');
reject(['submit',pm.revision],/缺少實質交付物/);
const draft={decisionKey:'orders.cancel.timeout',summary:'逾時先查原單，不重複退款',diagram:'flowchart LR\n A --> B',
  question:'先查單還是交人工？',options:['先查單｜速度較快｜多一次查詢','人工對帳｜防止誤判｜回覆較慢'],
  recommend:1,why:'既有查詢可用',blocked:false,
  outputs:{PRD:'逾時查原單，成功退款最多一次',Persona:'需要確認退款進度的買家', 'User Flow':'取消後斷線，再次開啟查詢結果',
    Backlog:'先補查詢，再提供人工覆核',Roadmap:'先做單筆取消再做批次對帳'}};
writeFileSync(reply,JSON.stringify(draft));
invoke('claude',['submit',pm.revision],/主責的主機/);
const submitted=codex('submit',pm.revision);
assert.equal(submitted.calls,0);
assert.equal(claude('start').draft.file,submitted.draft.file);
assert.match(claude('pm').summary,/先查原單/);
claude('revise','pm','加入弱網復原');
writeFileSync(join(dir,'intake.md'),idea.replace('繁體中文','繁中與英文'));
assert.equal(claude('amend').decisions[0].answer,'繁中與英文');
assert.equal(log().history.at(-1).previous,idea);
reject(['submit',pm.revision],/交接版本/);
const fresh=codex('brief');
assert.ok(!fresh.prompt.includes('介面語言？｜繁體中文'));
assert.match(fresh.prompt,/加入弱網復原/);
const current=codex('submit',fresh.revision);
reject(['approve',submitted.draft.file,'1'],/核准版本/);
assert.equal(log().draft.author,'native-codex');
assert.equal(claude('approve',current.draft.file,'1').role,'plan');
assert.equal(log().approved.length,1);
assert.equal(codex('status').decisions.at(-1).file,current.draft.file);
assert.match(readFileSync(join(dir,'decisions.md'),'utf8'),/orders.cancel.timeout/);
reject(['submit',codex('brief').revision],/delegate/);
reject(['build','git status --short'],/Dev/);
reject(['apply','anything'],/核對/);
console.log('PASS · native interview, Codex draft, Claude resume, revision and approval gates');

// The same commands from Claude Code start a Claude-led run: Claude submits, Codex may only follow.
const other=['--demo','--name',name+'-claude'];
const host=(h,args,error)=>{
  const res=spawnSync(process.execPath,['.agora/agent.cjs',h,...args,...other],{encoding:'utf8',windowsHide:true,timeout:60000});
  if (error) { assert.equal(res.status,1); assert.match(res.stderr,error); return; }
  assert.equal(res.status,0,h+' '+args[0]+' · '+res.stderr);
  return JSON.parse(res.stdout);
};
const led=host('claude',['start']);
assert.deepEqual([led.lead,led.reviewer],['claude','gpt']);
writeFileSync(join(led.records,'intake.md'),idea);
host('claude',['intake']);
const brief=host('claude',['brief']);
writeFileSync(join(led.records,'reply.json'),JSON.stringify(draft));
host('codex',['submit',brief.revision],/主責的主機提交（claude）/);
host('claude',['submit',brief.revision]);
assert.equal(JSON.parse(readFileSync(join(led.records,'run.json'),'utf8')).draft.author,'native-claude');
console.log('PASS · Claude-led native run: Claude submits, Codex is refused, lead fixed per run');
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
  if (!['plan','sd'].includes(role)) {
    assert.equal(next.draft.resolution.kind,'reuse');
    assert.equal(next.draft.resolution.file,current.draft.file);
    assert.deepEqual(next.draft.options,['核准本版文件']);
  }
  assert.equal(next.next,'decision');
  assert.ok(existsSync(join(dir,next.draft.file)));
  codex('approve',next.draft.file,'1');
}
assert.deepEqual(log().high,['plan','final']);
const done=claude('start');
assert.equal(done.approved.length,11);
assert.equal(done.decisions.length,4);
assert.ok(log().approved.every(a=>a.method.id==='grill-me'));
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

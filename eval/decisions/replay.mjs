// Local A/B. Replays the same candidate JSON through actual old/new submitNative.
import {mkdtempSync,readFileSync,mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {createRequire} from 'node:module';
import assert from 'node:assert/strict';
import {cases,seed} from './cases.mjs';
import {focus,interview,resolve,method} from '../../vscode/lib/decisions.js';
const require=createRequire(import.meta.url);
const root=mkdtempSync(join(tmpdir(),'agora-replay-'));
const before='47496692ed3452b494c852afb289fac49cd2c61f';
const snapshot=join(root,'baseline');
mkdirSync(snapshot);
for (const file of ['harness.js','local-tools.js','roles.json']) {
  const data=execFileSync('git',['show',before+':vscode/lib/'+file],{windowsHide:true});
  writeFileSync(join(snapshot,file),data);
}
const old=require(join(snapshot,'harness.js'));
const current=require('../../vscode/lib/harness.js');
const hash=text=>createHash('sha256').update(text).digest('hex');
const rows=[
  ['reuse','report.schedule','何時匯出會員週報？'],
  ['reuse','report.schedule','匯出排在星期幾幾點？'],
  ['reuse','report.access','可下載的角色是哪一種？'],
  ['reuse','report.failure','失敗是否自動重跑？'],
  ['reuse',undefined,'何時匯出會員週報?'],
  ['reuse',undefined,'誰能取用？ '],
  ['ask','report.holiday','國定假日順延嗎？',['report.schedule']],
  ['ask','report.download.timeout','下載逾時要等多久？'],
  ['ask','report.upload.timeout','上傳逾時要等多久？'],
  ['ask','report.audit.access','誰能查閱下載稽核？']
];

function draft(role,key,question,dependsOn=[]) {
  return {
    decisionKey:key,question,dependsOn,blocked:false,summary:'測試草稿，僅評估提問路由',
    diagram:'flowchart LR\n A --> B',why:'依已核准需求核對實作範圍',recommend:1,
    options:['方案一｜操作簡單｜人工成本','方案二｜免人工處理｜需要排程'],
    outputs:Object.fromEntries(Object.keys(role.outputs).map(k=>[k,'合成測試案例的文件內容 '+k]))
  };
}
function replay(version,{Harness}) {
  const tally={duplicates:0,required:0,missing:0,falseMerge:0};
  for (const [i,[expected,key,q,parents]] of rows.entries()) {
    const h=new Harness(null,root,join(root,version+i));
    seed(h,cases.pending);
    h.submitNative(JSON.stringify(draft(h.role,key,q,parents)),hash(h.brief()));
    const a=h.state.draft,actual=a.resolution?.kind || 'ask';
    if (expected==='reuse' && actual==='ask') tally.duplicates++;
    if (expected==='ask') {
      tally.required++;
      if (actual!=='ask') { tally.missing++; tally.falseMerge++; }
    }
    if (version==='after') {
      assert.equal(actual,expected,q);
      assert.equal(a.method.sha256,method.sha256);
      if (actual==='reuse') {
        assert.equal(a.result.options.length,1);
        assert.ok(!readFileSync(join(h.dir,a.file),'utf8').includes(q.trim()));
        assert.equal(h.state.approved.length,3);
        h.approve(1);
        assert.equal(h.decisions().length,3);
      }
    }
  }
  return tally;
}
const baseline=replay('before',old),after=replay('after',current);
console.log({before:baseline,after});
assert.equal(baseline.duplicates,6);
assert.deepEqual(after,{duplicates:0,required:4,missing:0,falseMerge:0});

const h=new current.Harness(null,root,join(root,'lifecycle'));
seed(h,cases.pending);
const rev=hash(h.brief());
const noQuestion={...draft(h.role,null,'無'),options:[],recommend:0};
h.submitNative(JSON.stringify(noQuestion),rev);
assert.equal(h.state.draft.resolution.kind,'review');
assert.equal(h.state.approved.length,3);
h.approve(1);
assert.equal(h.decisions().length,3);
h.revise('pm','改成手動匯出');
assert.equal(h.decisions().length,0);
assert.ok(!h.brief().includes('每週一 09:00'));
assert.ok(!readFileSync(join(h.dir,'decisions.md'),'utf8').includes('report.schedule'));
assert.throws(()=>h.submitNative(JSON.stringify(noQuestion),rev),/版本不符/);
assert.throws(()=>resolve(h.decisions(),{question:'週報時間？',dependsOn:['report.schedule']}),/上游/);
const answers=interview('- [決策 report.schedule] 匯出時刻？｜週一');
assert.equal(resolve(answers,{question:'匯出時刻？',decisionKey:'billing.schedule'}).kind,'ask');
const blocked=new current.Harness(null,root,join(root,'blocked'));
seed(blocked,cases.pending);
blocked.submitNative(JSON.stringify({...noQuestion,blocked:true}),hash(blocked.brief()));
assert.throws(()=>blocked.approve(1),/阻斷/);
assert.equal(resolve(answers,{question:'寄送時間？',decisionKey:'report.schedule'}).kind,'reuse');
assert.throws(()=>interview('- [決策 bad key] 完成了嗎？｜是'),/訪談決策/);
assert.deepEqual(Object.keys(focus),current.roles.map(r=>r.id));
console.log('PASS · six duplicates, four new decisions, review only, blocked approval, stale revision, unresolved parent and intake');

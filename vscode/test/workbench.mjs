// Workbench integration: isolated demo server, real extension message handler and filesystem.
import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,writeFileSync,existsSync,mkdirSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {once} from 'node:events';
import {loadExtension} from './stub.mjs';
import {proposedFix} from '../lib/workbench.js';

const root=mkdtempSync(join(tmpdir(),'agora-wb-'));
const folder=join(root,'AgoraDemo');
mkdirSync(folder);
const exe=process.env.AGORA_DEMO_EXE||resolve('target/debug/agora-server'+(process.platform==='win32'?'.exe':''));
const server=spawn(exe,['--demo','--port','0','--data',join(root,'data')],{windowsHide:true,stdio:['ignore','pipe','inherit']});
const lines=createInterface({input:server.stdout});
try {
  const [line]=await once(lines,'line',{signal:AbortSignal.timeout(20000)});
  const base=line.match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
  assert.ok(base);
  const ui=loadExtension({base,folder});
  const {provider,until}=ui;
  const board=provider.board;
  const send=(action,args={})=>provider.onMessage({type:'team',action,...args});
  const ready=()=>{assert.equal(board.error,'');assert.ok(!board.task);};
  const file=join(root,'sample.md');
  writeFileSync(file,'取消訂單逾時，只退款一次。');
  const start=send('start',{demo:true,lead:'gpt',idea:'@'+file,name:'test'});
  await until(()=>board.run?.state.active,'PM active');
  const r=board.run,s=r.state;
  assert.equal(r.leader.mock&&r.reviewer.mock,true);
  const first=s.active;
  await send('comment',{role:'sd',text:'區分回應遺失和明確失敗'});
  await send('ask',{text:'現在做什麼？'});
  assert.equal(s.active,first);
  const aside=send('ask',{text:'請簡述取消風險'});
  await Promise.all([aside,start]);
  ready();
  assert.equal(s.chat.length,5);
  assert.equal(s.draft.id,'pm');
  assert.ok(board.deadline>Date.now()+50000);
  await send('timer',{paused:true});
  assert.equal(board.deadline,0);
  const approve=()=>send('approve',{file:s.draft.file,choice:s.draft.result.recommend,
    choices:Object.fromEntries(Object.entries(s.draft.result.stack||{}).map(([k,row])=>[k,row[0]]))});
  await approve();
  ready();
  const ux=approve();
  await until(()=>s.active,'UX started');
  const interrupted=s.active;
  await send('revise',{role:'plan',text:'補一個斷線切片'});
  await ux;
  ready();
  assert.equal(s.draft.id,'plan');
  assert.equal(s.approved.length,1);
  assert.ok(s.history.find(h=>h.stopped===interrupted));
  const old=s.history.find(h=>h.reopen==='plan').stale;
  assert.equal(old[0].id,'plan');
  assert.ok(existsSync(join(r.dir,old[0].file)));
  assert.ok(!s.draft.inputs.includes(old[0].file));
  assert.match((await r.api.session(s.draft.session)).spec.prompt,/補一個斷線切片/);
  console.log('PASS · progress and parallel question, timer pause, directed note, cancel, reopen, stale version');
  while (r.role) {
    if(r.role.id==='qa'&&!s.build) {
      await send('build',{verify:'git status --short'});
      ready();
    }
    assert.equal(s.draft.result.review.status,'passed');
    if(s.draft.id==='arch') assert.equal(Object.keys(s.draft.result.stack).length,5);
    if(s.draft.id==='sd'){
      const rec=await r.api.session(s.draft.session);
      assert.match(rec.spec.prompt,/區分回應遺失/);
      assert.equal(s.inbox.sd.length,0);
      assert.match(rec.spec.prompt,/PostgreSQL/);
      await send('revise',{role:'sd',extra:'失敗矩陣',text:'逐項標示可否重試'});
      ready();
      assert.ok(s.draft.result.outputs['失敗矩陣']);
    }
    await approve();
    ready();
  }
  assert.equal(s.approved.length,11);
  assert.equal(s.high.length,2);
  assert.ok(s.calls<=36);
  assert.ok(s.build.files.length);
  assert.equal(s.applied,undefined);
  assert.ok(!existsSync(join(folder,'agora-mock.txt')));
  assert.equal(s.history.filter(e=>e.review).length,13);
  const last=ui.posted.filter(m=>m.type==='workbench').at(-1).run;
  assert.equal(last.stages.every(x=>x.models.length>0&&x.elapsed>0&&x.tokens>0),true);
  assert.match(proposedFix({draft:{result:{blocked:true,review:{objections:[{severity:'high',output:'API',claim:'重複退款'}]}}}}),/重複退款/);
  console.log('PASS · 11 reviewed stages, stack, additional output, diff, repair, metrics',s.calls,'reserved',root);
  board.clear();
} finally {
  lines.close();
  server.kill();
}

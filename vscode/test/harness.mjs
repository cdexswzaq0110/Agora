import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,existsSync,readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawn} from 'node:child_process';
import {setTimeout as delay} from 'node:timers/promises';
import {AgoraClient} from '../lib/client.js';
import {Harness,route,roles,validate} from '../lib/harness.js';
import {loadExtension} from './stub.mjs';
import {selectDigest} from '../../scripts/export-digest.mjs';

const digest={date:'2026-12-12',items:[{n:1,title:'Example',url:'https://example.com/',private:'omit'}]};
assert.deepEqual(selectDigest(digest,[1]).items,[{title:'Example',url:'https://example.com/'}]);
for(const url of ['http://127.0.0.1','https://host.local/','https://example.com/?private=yes','javascript:alert(1)']) {
  assert.throws(()=>selectDigest({...digest,items:[{...digest.items[0],url}]},[1]));
}

const info = {id:'codex', models:[{id:'gpt-6.2-sol',efforts:['high']}],unsupported_models:[]};
assert.equal(route(info,1).model,'gpt-6.2-sol');
assert.equal(route(info,2,true).effort,'high');
assert.throws(()=>route(info,3));
assert.throws(()=>validate(roles[0],'{"outputs":{"PRD":"TODO"}}'));
assert.equal(roles.filter(r=>r.level===3).length,2);

function testDesign(sd) {
  const role=roles.find(r=>r.id==='sd');
  const check=patch=>validate(role,JSON.stringify({...sd.result,...patch}));
  const budget=sd.result.budget;
  assert.match(check({}).budgetSummary,/1800 ms/);
  assert.match(check({budget:{...budget,deadlineMs:1800}}).budgetSummary,/1800 ms/);
  assert.match(check({budget:{...budget,backoffMs:[]}}).budgetSummary,/800 ms，上限/);
  assert.throws(()=>check({budget:{...budget,deadlineMs:1799}}),/超出時間預算/);
  assert.throws(()=>check({budget:{...budget,backoffMs:[-1]}}),/backoffMs/);
  assert.throws(()=>check({budget:{...budget,timeoutMs:'800'}}),/timeoutMs/);
  assert.throws(()=>check({budget:null}),/noBudgetReason/);
  assert.match(check({budget:null,blocked:true}).budgetSummary,/未定/);
  assert.match(check({budget:null,noBudgetReason:'離線純函式沒有遠端依賴'}).budgetSummary,/不適用/);
  const outputs=sd.result.outputs;
  for (const key of Object.keys(role.outputs))
    assert.throws(()=>check({outputs:{...outputs,[key]:undefined}}),/缺少實質交付物/);
  for (const [key,labels] of Object.entries(role.sections)) {
    for (const label of labels) {
      const changed=outputs[key].split('\n').filter(line=>!line.startsWith(label+'：')).join('\n');
      assert.throws(()=>check({outputs:{...outputs,[key]:changed}}),new RegExp(label));
    }
  }
  for (const key of ['Class Diagram','Sequence Diagram'])
    assert.throws(()=>check({outputs:{...outputs,[key]:outputs[key].replace('```mermaid','')}}),/Mermaid/);
}

for (const scenario of ['journey','ui']) {
const root=mkdtempSync(join(tmpdir(),'agora-v1-'));
const folder=join(root,'orders');
mkdirSync(folder);
const port=Number(process.env.AGORA_TEST_PORT || 4799)+(scenario==='ui'?1:0);
const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(path|pathext|systemroot|windir|temp|tmp|home|userprofile|localappdata|appdata|comspec)$/i.test(k)));
const server=spawn(resolve('target/debug/agora-server'+(process.platform==='win32'?'.exe':'')),['--demo','--port',String(port),'--data',join(root,'data')],{windowsHide:true,env,stdio:['ignore','ignore','inherit']});
const api=new AgoraClient('http://127.0.0.1:'+port);
try {
  for(let i=0;i<60;i++){
    if(server.exitCode!==null) throw Error('demo server failed');
    if(await api.whoami().catch(()=>null)) break;
    await delay(200);
  }
  const run=new Harness(api,folder,join(root,'history'),console.log);
  await assert.rejects(run.connect(false));
  await run.connect(true);
  assert.equal(run.gpt.mock && run.claude.mock,true);
  run.state.idea='訂單取消逾時，不重複退款';
  if (scenario==='ui') {
    const question = run.ask('現在做什麼？');
    await run.draft();
    assert.ok(await question);
    assert.equal(run.state.approved.length,0);
    const ui=loadExtension({base:api.base,folder,answers:{input:['viewtest','訂單取消逾時'],quickPick:['全程模擬','★ 查原單｜避免重複退款｜多一次查詢']}});
    await ui.stub.commands.executeCommand('agora.team');
    await ui.stub.commands.executeCommand('agora.teamPM');
    assert.match(ui.opened.at(-1).text,/2-plan\.md/);
    assert.match(ui.opened.at(-1).text,/查原單/);
    console.log('PASS · concurrent side question, extension PM interview, decision picker and PM summary');
    continue;
  }
  await run.draft();
  assert.throws(()=>run.approve(0));
  run.approve(1);
  await run.draft();
  run.approve(2);
  run.revise('pm','補充無網路情境');
  assert.equal(run.state.history.at(-1).stale.length,2);
  while(run.role) {
    if(run.role.id==='qa') await run.build('git status --short');
    await run.draft();
    assert.match(readFileSync(join(run.dir,run.state.draft.file),'utf8'),/mermaid/);
    run.approve(1);
  }
  assert.deepEqual(run.state.high,['plan','final']);
  const {approved,history,build}=run.state;
  const sd=approved.find(a=>a.id==='sd');
  testDesign(sd);
  const stale=history.find(h=>h.reopen==='pm').stale;
  assert.ok(stale.every(a=>!sd.inputs.includes(a.file)));
  const sdPrompt=(await api.session(sd.session)).spec.prompt;
  assert.equal(run.decisions().length,3);
  assert.equal(approved.filter(a=>a.resolution.kind==='reuse').length,8);
  assert.ok(approved.every(a=>a.method.id==='grill-me' && a.method.sha256.length===64));
  for(const a of approved) {
    const sent=(await api.session(a.session)).spec.prompt;
    assert.match(sent,/方法 grill-me/);
    assert.match(sent,/逐層問清楚/);
    if (a.id!=='pm') assert.match(sent,/orders.cancel.timeout/);
  }
  assert.ok(sdPrompt.includes('補充無網路情境'));
  assert.ok(sdPrompt.includes('已核准決策 · '+approved[0].decision));
  const doc=a=>readFileSync(join(run.dir,a.file),'utf8');
  for (const a of approved) assert.equal(createHash('sha256').update(doc(a)).digest('hex'),a.hash);
  const implementation=await api.session(build.session);
  assert.ok(implementation.spec.prompt.includes('orders.lookup.retry'));
  assert.ok(implementation.spec.prompt.includes(doc(sd)));
  assert.equal(implementation.turns.filter(t=>t.provider==='mock-claude' && t.role==='reviewer').length,2);
  assert.deepEqual(implementation.verify_runs.map(v=>v.ok),[true,true]);
  const copy=new Harness(api,folder,join(root,'copy'));
  copy.state=structuredClone(run.state);
  copy.save();
  for (const a of approved) writeFileSync(join(copy.dir,a.file),doc(a));
  assert.equal(copy.context(),run.context());
  writeFileSync(join(copy.dir,sd.file),doc(sd)+'edited');
  assert.throws(()=>copy.context(),/已核准文件被改動/);
  const records=history.filter(h=>h.memory).length;
  console.log('PASS · SD outputs, sections, diagrams, retry budget, PM → SD → Dev, hashes and tamper rejection · memory records',records);
  assert.match(run.summary(),/退款/);
  assert.equal(existsSync(join(folder,'agora-mock.txt')),false);
  const resumed=new Harness(api,folder,run.dir);
  await resumed.connect(true);
  await resumed.apply();
  assert.match(readFileSync(join(folder,'agora-mock.txt'),'utf8'),/mock-gpt/);
  await assert.rejects(resumed.apply());
  await assert.rejects(resumed.ask('額度觸頂時應停止'),/額度保護/);
  console.log('PASS · 11 stages, stale revisions, model budget, real isolation, mock review, local verification, resume, apply',root);
} finally { server.kill(); }
}

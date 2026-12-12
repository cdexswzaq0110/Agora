import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,existsSync,readFileSync} from 'node:fs';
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

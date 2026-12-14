// Real-model acceptance run of the V1 harness: all 11 stages with the subscription CLIs.
//   node eval/v1_real.mjs gpt|claude [outDir] [--resume 先前的暫存根目錄]
// Uses a throwaway server data folder and a fresh Git project, approves the recommended option at
// each stage, revises up to three times while the other family raises high objections, re-runs a failed review
// once, then builds in isolation and verifies with pytest. Nothing is applied to a real project.
// It spends real subscription quota (about 20 calls per lead).
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawn,execFileSync} from 'node:child_process';
import {setTimeout as delay} from 'node:timers/promises';
import {createRequire} from 'node:module';
const require=createRequire(import.meta.url);
const {AgoraClient}=require('../vscode/lib/client.js');
const {Harness,reviewStatus}=require('../vscode/lib/harness.js');
const roles=require('../vscode/lib/roles.json');

const args=process.argv.slice(2);
const at=args.indexOf('--resume');
const resume=at>=0 ? args.splice(at,2)[1] : null;
const [lead,outArg]=args;
if (!['gpt','claude'].includes(lead)) throw Error('用法 node eval/v1_real.mjs gpt|claude [輸出目錄] [--resume 暫存根目錄]');
const MAX_REVISIONS=Number(process.env.AGORA_MAX_REVISIONS||3);
const root=resume || mkdtempSync(join(tmpdir(),'agora-real-'+lead+'-'));
const out=resolve(outArg||join('eval','results','v1-real'));
mkdirSync(out,{recursive:true});
const folder=join(root,'project');
if (!resume) {
  mkdirSync(folder);
  execFileSync('git',['init','-q',folder]);
  writeFileSync(join(folder,'README.md'),'# refund-guard\n');
  execFileSync('git',['-C',folder,'add','.']);
  execFileSync('git',['-C',folder,'-c','user.name=agora','-c','user.email=agora@localhost','commit','-qm','init']);
}
process.env.AGORA_TOOL_ROOT=resolve('target');

const IDEA=`做一個 Python 小套件 refund_guard：電商訂單取消時決定是否退款。
- 同一訂單只能全額退款一次，重送請求或逾時重試都不可重複退款。
- 呼叫支付商退款 API 可能逾時，需要逾時、重試與冪等鍵設計，外部狀態不明時標成待對帳。
- 不需要網頁介面，提供函式介面與 CLI；資料用 SQLite。
- 驗收：pytest 測試涵蓋重複請求、逾時重試、支付商回應不明三種情境。`;
const SIMPLIFY='下游 Architect 多次修訂仍被獨立審查擋下，異議都是多程序 lease、fencing、對帳權杖的競爭條件。請縮小範圍：以單一 SQLite 交易（BEGIN IMMEDIATE）加上 order_id 唯一鍵保證同一訂單只退款一次；移除多程序 lease、fencing token 與對帳權杖；待對帳由 CLI 人工處理。仍需保留的保證請逐條列出。';
const VERIFY='uv run --no-project --with pytest python -m pytest -q';

const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(path|pathext|systemroot|windir|temp|tmp|home|userprofile|localappdata|appdata|comspec)$/i.test(k)));
const port=4900+(lead==='claude'?1:0);
const server=spawn(resolve('target/debug/agora-server'+(process.platform==='win32'?'.exe':'')),
  ['--port',String(port),'--data',join(root,'data')],{windowsHide:true,env,stdio:['ignore','ignore','inherit']});
const api=new AgoraClient('http://127.0.0.1:'+port);
const started=Date.now();
const log=[];
const note=m=>{const line=`${((Date.now()-started)/1000).toFixed(0).padStart(5)}s ${m}`;console.log(line);log.push(line);};
const previous=resume ? JSON.parse(readFileSync(join(out,`v1-real-${lead}.json`),'utf8')) : null;
const report={lead,root,folder,idea:IDEA,verify:VERIFY,stages:previous?.stages||[],build:previous?.build,outcome:'running',
  resumedAfter:previous ? (previous.resumedAfter||0)+previous.seconds : undefined};
const save=()=>writeFileSync(join(out,`v1-real-${lead}.json`),JSON.stringify({...report,seconds:Math.round((Date.now()-started)/1000),log},null,2));

try {
  for (let i=0;i<100 && !(await api.whoami().catch(()=>null));i++) {
    if (server.exitCode!==null) throw Error('server failed');
    await delay(200);
  }
  const run=new Harness(api,folder,join(root,'records'),note);
  run.setLead(lead);
  await run.connect(false);
  if (!resume) {
    run.state.idea=IDEA;
    run.save({intake:true});
  }
  // Keep only stages that were approved before the stop; the blocked one runs again.
  report.stages=report.stages.filter(s=>run.state.approved.some(a=>a.id===s.id));
  while (run.role) {
    const role=run.role, t0=Date.now(), stage={id:role.id,revisions:0,rereviews:0};
    if (role.id==='qa' && !run.state.build) {
      note('build · '+VERIFY);
      await run.build(VERIFY);
      const rec=await api.session(run.state.build.session);
      report.build={session:rec.id,verdict:rec.verdict?.outcome,verify:rec.verify_runs.map(v=>v.ok),
        turns:rec.turns.map(t=>[t.role,t.provider,t.model]),files:(await api.diff(rec.id)).files};
      save();
    }
    // Runs written before the round counter existed take it from their own history.
    run.state.rounds ??= {[role.id]:run.state.history.filter(h=>h.reopen===role.id).length};
    stage.revisions=run.state.rounds[role.id]||0;
    if (!run.state.draft) await run.draft();
    for (;;) {
      const d=run.state.draft, status=reviewStatus(d.result.review);
      if (status==='failed' && stage.rereviews<1) { stage.rereviews++; await run.rereview(); continue; }
      if (d.result.blocked && stage.revisions>=MAX_REVISIONS && !report.upstream) {
        // Acting as the engineer: narrow the upstream scope once, as the harness suggests.
        const at=roles.findIndex(r=>r.id===role.id), up=roles[at-1].id;
        report.upstream={from:role.id,to:up,after:stage.revisions};
        note(`${role.id} 修訂 ${stage.revisions} 次仍被擋，退回 ${up} 縮小範圍`);
        run.revise(up,SIMPLIFY);
        report.stages=report.stages.filter(s=>run.state.approved.some(a=>a.id===s.id));
        save();
        break;
      }
      if (d.result.blocked && stage.revisions<MAX_REVISIONS) {
        const high=(d.result.review?.objections||[]).filter(o=>o.severity==='high').map(o=>o.output+'：'+o.claim).join('；');
        stage.revisions=(run.state.rounds?.[role.id]||0)+1;
        note(role.id+' 被擋，第 '+stage.revisions+' 次修訂 · '+(high||'主責自行標示阻斷').slice(0,200));
        run.revise(role.id,'請處理獨立審查的高嚴重度異議：'+(high||'草稿自標 blocked，請解除阻斷'));
        await run.draft();
        continue;
      }
      break;
    }
    const d=run.state.draft;
    if (!d) continue;
    Object.assign(stage,{file:d.file,model:d.model,status:reviewStatus(d.result.review),blocked:d.result.blocked,
      objections:(d.result.review?.objections||[]).map(o=>o.severity),reviewer:d.result.review?.by,
      seconds:Math.round((Date.now()-t0)/1000),bytes:readFileSync(join(run.dir,d.file)).length});
    report.stages.push(stage);
    save();
    run.approve(d.result.recommend||1);
    note(`${role.id} 核准 · ${stage.model||''} · 審查 ${stage.status} · ${stage.seconds}s`);
  }
  report.calls=run.state.calls;
  report.high=run.state.high;
  report.outcome='done';
} catch (error) {
  report.outcome='stopped';
  report.error=error.message;
  note('停止 · '+error.message);
} finally {
  save();
  server.kill();
}

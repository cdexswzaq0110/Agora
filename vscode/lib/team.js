'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {createHash} = require('node:crypto');
const {AgoraClient} = require('./client');
const {Harness,reviewStatus,roles} = require('./harness');

function openTeam(folder, base, demo, progress, name='default') {
  if (!/^http:\/\/(localhost|127\.0\.0\.1|\[::1\]):\d+\/?$/.test(base)) throw Error('只接受本機伺服器');
  if (!/^[a-zA-Z0-9_-]+$/.test(name)) throw Error('流程名稱只使用英文、數字、底線和短橫線');
  const id = createHash('sha256').update(fs.realpathSync(folder)).digest('hex').slice(0,16);
  const dir = path.join(demo?os.tmpdir():os.homedir(),'.agora-data','v1',id,name);
  return new Harness(new AgoraClient(base),folder,dir,progress);
}

function input(text) {
  if (!text.startsWith('@')) return text;
  const file = text.slice(1).trim();
  if (!/\.(md|txt)$/i.test(file) || fs.statSync(file).size>60000) throw Error('限 60 KB 以內 Markdown 或純文字');
  return fs.readFileSync(file,'utf8');
}

async function advance(run, verify) {
  if (run.role?.id==='qa' && !run.state.build) {
    if (!verify) throw Error('請先確認本機測試指令');
    await run.build(verify);
  }
  if (run.role) await run.draft();
}

async function terminal() {
  const args = process.argv.slice(2);
  const demo=args.includes('--demo');
  const [folder, name] = args.filter(a=>!a.startsWith('--'));
  const lead = args.find(a=>a.startsWith('--lead='))?.slice(7);
  if (!folder) throw Error('用法 node vscode/lib/team.js <目標專案資料夾> [流程名稱] [--demo] [--lead=gpt|claude] [--fallback]');
  const run = openTeam(folder,process.env.AGORA_URL || (demo?'http://127.0.0.1:4799':'http://127.0.0.1:4717'),demo,console.log,name);
  // A new run takes the requested lead (GPT by default); an existing run keeps its own.
  if (!run.state.project) run.setLead(lead || 'gpt');
  else if (lead && lead!==run.lead) throw Error('此流程由 '+run.lead+' 主責，換主責請另開流程名稱');
  if (args.includes('--fallback')) run.state.fallback = true;
  const suggested = await run.connect(demo);
  const s = run.state;
  const rl = require('node:readline').createInterface({input:process.stdin,output:process.stdout});
  let busy = false;
  function show() {
    console.log('紀錄 · '+run.dir);
    if (s.applied) return console.log('已套用，另開專案請指定新流程名稱。');
    if (s.active) return console.log('執行中 '+s.active+' · /ask 問題、/pause 停止本輪');
    if (!s.idea) return console.log('PM · 誰遇到什麼問題？希望看到什麼改變？可輸入一句線索，或 @需求文件.md');
    if (s.draft) {
      console.log(fs.readFileSync(path.join(run.dir,s.draft.file),'utf8'));
      const review=reviewStatus(s.draft.result.review);
      if (['failed','skipped'].includes(review)) console.log('獨立審查'+(review==='failed'?'失敗':'未執行')+'，可輸入 /rereview 只重審不重寫');
      console.log('輸入方案編號核准並繼續，或 /revise 角色代號 修改意見');
    } else if (run.role?.id==='qa' && !s.build) {
      console.log('核准實作會建立初始快照或以 Git HEAD 為準。輸入 /build 本機驗證指令，建議 '+(suggested||'依專案指定'));
    } else if (run.role) console.log(run.role.name+' · /next 開始');
    else console.log('請檢視 '+path.join(run.dir,s.build.file)+'，輸入 /apply 套用至原資料夾，不會推送。');
  }
  async function act(line) {
    if (line==='/pm') return console.log(run.summary());
    if (line==='/decisions') return console.table(run.decisions());
    if (line.startsWith('/memory ')) return console.log(require('./local-tools').memory(run.dir,['recall','--limit','5','--',line.slice(8)]) || '請先安裝本機工具');
    if (line==='/status') return show();
    if (line==='/pause') return run.pause();
    if (line.startsWith('/ask ')) return console.log(await run.ask(line.slice(5)));
    if (busy || s.active) return console.log('執行中，可用 /ask 或 /pause');
    busy=true;
    try {
      if (line==='/apply') await run.apply();
      else if (line.startsWith('/revise ') || line.startsWith('/add ')) {
        const [cmd,id,...parts]=line.split(' ');
        const extra=cmd==='/add'?parts.shift():undefined;
        run.revise(id,parts.join(' '),extra);
      } else if (line==='/rereview') await run.rereview();
      else if (!s.idea) {
        s.idea=input(line).trim();
        if (!s.idea || s.idea.length>12000) { delete s.idea; throw Error('請輸入 1–12000 字需求'); }
        run.save({intake:true});
        await run.draft();
      } else if (/^\d+$/.test(line)) {
        run.approve(Number(line));
        if (run.role?.id!=='qa') await advance(run);
      } else if (line==='/next' || line.startsWith('/build ')) await advance(run,line.slice(7));
      else console.log('可用 /status、/next、/ask、/pause、/pm、/decisions、/revise、/rereview、/add、/build、/apply');
    } finally { busy=false; show(); }
  }
  console.log('角色 · '+roles.map(r=>r.id).join(' '));
  show();
  rl.on('line',line=>{if(line.trim()) act(line.trim()).catch(e=>console.error(e.message));});
}
if (require.main===module) terminal().catch(e=>{console.error(e.message);process.exitCode=1;});
module.exports = {openTeam,input,advance,terminal};

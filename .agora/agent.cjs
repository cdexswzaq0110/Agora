'use strict';
// One operation per tool call. The conversation stays with the native agent.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {createHash} = require('node:crypto');
const {spawn,execFileSync} = require('node:child_process');
const {parseArgs} = require('node:util');
const {createInterface} = require('node:readline');
const {once} = require('node:events');
const {Harness,REVIEWED,reviewStatus} = require('../vscode/lib/harness');
const decisions = require('../vscode/lib/decisions');
const {AgoraClient} = require('../vscode/lib/client');

const root = path.resolve(__dirname,'..');
const hostLead = {codex:'gpt',claude:'claude'};
const digest = text=>createHash('sha256').update(text).digest('hex');
const env = Object.fromEntries(Object.entries(process.env).filter(([key])=>
  /^(PATH|PATHEXT|SYSTEMROOT|WINDIR|TEMP|TMP|HOME|USERPROFILE|LOCALAPPDATA|APPDATA|COMSPEC|LANG|CODEX_HOME)$/i.test(key)));
const emit = value=>console.log(JSON.stringify(value,null,2));
process.env.AGORA_TOOL_ROOT = path.join(root,'target');

async function engine(run, action) {
  const exe = path.join(root,'target/debug/agora-server'+(process.platform==='win32'?'.exe':''));
  if (!fs.existsSync(exe)) throw Error('缺少本機引擎，請使用完整範本或 cargo build --locked -p agora-server --bin agora-server');
  const args = ['--bind','127.0.0.1','--port','0','--data',path.join(run.dir,'.agora-data')];
  if (run.state.demo) args.push('--demo');
  const child = spawn(exe,args,{env,windowsHide:true,stdio:['ignore','pipe','ignore']});
  const lines = createInterface({input:child.stdout});
  const closed = once(child,'close').catch(()=>{});
  const stop = ()=>{ if(child.exitCode===null) child.kill(); };
  process.once('exit',stop);
  let timeout;
  try {
    const base = await new Promise((resolve,reject)=>{
      timeout = setTimeout(()=>reject(Error('本機引擎啟動逾時')),15000);
      child.once('error',reject);
      child.once('exit',()=>reject(Error('本機引擎已退出')));
      lines.on('line',line=>{
        const url = line.match(/^Agora .* (http:\/\/127\.0\.0\.1:[1-9]\d*)\/$/);
        if (url) resolve(url[1]);
      });
    });
    clearTimeout(timeout);
    run.api = new AgoraClient(base);
    await run.connect(run.state.demo);
    await action();
  } finally {
    clearTimeout(timeout);
    process.off('exit',stop);
    stop();
    lines.close();
    await closed;
  }
}

function view(run) {
  const s = run.state, role = run.role, draft = s.draft;
  const next = s.applied ? 'done' : s.active ? 'recover' : !s.idea ? 'interview' :
    draft ? 'decision' : !role ? 'apply' : role.id==='qa' && !s.build ? 'build' : 'brief';
  return {next,lead:run.lead,reviewer:run.lead==='gpt'?'claude':'gpt',fallback:!!s.fallback,demo:s.demo,folder:run.folder,records:run.dir,role:role?.id,active:s.active,
    approved:s.approved.map(a=>a.file),calls:s.calls,feedback:s.feedback.at(-1),
    decisions:run.decisions(),method:decisions.method,
    intake:next==='interview' ? s.idea || '誰遇到什麼問題？怎樣算改善？' : undefined,
    draft:draft && {file:draft.file,resolution:draft.resolution,summary:draft.result.summary,question:draft.result.question,
      options:draft.result.options,recommend:draft.result.recommend,why:draft.result.why,blocked:draft.result.blocked,
      review:draft.result.review && {status:reviewStatus(draft.result.review),...draft.result.review}},
    diff:s.build?.file,session:s.build?.session};
}

function read(dir,file,limit) {
  const p = path.join(dir,file);
  const stat = fs.lstatSync(p);
  if (!stat.isFile() || stat.size>limit) throw Error(file+' 只接受大小限制內的普通檔案');
  return fs.readFileSync(p,'utf8').replace(/^\uFEFF/,'').trim();
}

async function act(run, host, command, args) {
  const s = run.state;
  if (command==='status' || command==='start') return emit(view(run));
  if (command==='pm') return emit({demo:s.demo,summary:run.summary()});
  if (s.applied) throw Error('已套用，請另開流程');
  if (s.active && command!=='recover') throw Error('前輪中斷，請先核對 session 再 recover');
  switch (command) {
    case 'intake':
    case 'amend': {
      if (s.draft || s.approved.length || (command==='intake' && s.idea)) throw Error('需求已保存，請使用 revise');
      if (command==='amend' && (!s.idea || s.history.at(-1)?.reopen!=='pm'))
        throw Error('修正訪談前請先退回 PM');
      const idea = read(run.dir,'intake.md',60000);
      if (!idea || idea.length>12000) throw Error('需求限 1 至 12000 字');
      s.interview=decisions.interview(idea);
      const previous=s.idea;
      s.idea=idea;
      run.save({intake:true,host,previous});
      break;
    }
    case 'brief': {
      if (!s.idea) throw Error('請先完成訪談');
      const prompt = run.brief();
      return emit({revision:digest(prompt),prompt,method:decisions.method,record:run.dir});
    }
    case 'submit': {
      if (!s.idea || hostLead[host]!==run.lead || run.role?.level===3)
        throw Error('一般草稿須由主責的主機提交（'+run.lead+'），規劃與終審請使用 delegate');
      const reply = read(run.dir,'reply.json',200000);
      // Core design documents are cross-reviewed by the other family, which needs the engine.
      if (REVIEWED.includes(run.role.id)) await engine(run,()=>run.submitNative(reply,args[0],host));
      else await run.submitNative(reply,args[0],host);
      break;
    }
    case 'approve':
      if (!s.draft || args[0]!==s.draft.file) throw Error('核准版本不符，請重新確認');
      run.approve(Number(args[1]),args.slice(2).join(' '));
      break;
    case 'revise':
    case 'add': {
      const [id,...rest] = args;
      const extra = command==='add' ? rest.shift() : undefined;
      if (!s.idea || (command==='add' && !extra)) throw Error('請提供角色、交付物名稱及原因');
      run.revise(id,rest.join(' '),extra);
      break;
    }
    case 'rereview':
      if (!s.draft || args[0]!==s.draft.file) throw Error('重審版本不符，請重新確認');
      await engine(run,()=>run.rereview());
      break;
    case 'delegate':
      if (!s.idea || view(run).next!=='brief') throw Error('此階段不能委派');
      await engine(run,()=>run.draft());
      break;
    case 'build':
      if (view(run).next!=='build' || !args[0]?.trim() || args.length!==1)
        throw Error('Dev 核准後須指定一條已確認的本機驗證指令');
      if (s.demo && args[0]!=='git status --short') throw Error('示範只允許 git status --short');
      await engine(run,()=>run.build(args[0]));
      break;
    case 'apply':
      if (view(run).next!=='apply' || s.build.file!==args[0]) throw Error('請先核對完整流程與差異版本');
      await engine(run,()=>run.apply());
      break;
    case 'recover':
      if (!s.active || s.active!==args[0]) throw Error('請核對中斷的 session ID');
      await engine(run,()=>run.pause());
      break;
    default: throw Error('未知動作，請先讀取專案內的 start Skill');
  }
  emit(view(run));
}

async function main() {
  const {values,positionals:[host,command,...args]} = parseArgs({allowPositionals:true,options:{
    name:{type:'string',default:'default'},project:{type:'string'},demo:{type:'boolean',default:false},
    lead:{type:'string'},fallback:{type:'boolean',default:false}}});
  if (!['claude','codex'].includes(host) || !command || !/^[a-z0-9_-]{1,60}$/i.test(values.name))
    throw Error('用法 node .agora/agent.cjs codex|claude start [--name 流程名] [--project 目錄] [--lead gpt|claude] [--fallback]');
  if (values.demo && values.project) throw Error('示範不可指定真實目錄');
  const base = values.demo ? path.join(os.tmpdir(),'agora-native-'+digest(root+'|'+values.name).slice(0,16)) : root;
  const dir = path.join(base,'docs','agora',values.name);
  const file = path.join(dir,'run.json');
  const previous = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file,'utf8')) : null;
  const workspace = path.join(base,'workspace');
  const folder = values.project ? path.resolve(values.project) : previous?.folder || workspace;
  if (!previous && command!=='start') throw Error('請先 start');
  if (values.demo && folder!==workspace) throw Error('示範目錄不符');
  if (!previous && !values.project && !fs.existsSync(folder)) {
    fs.mkdirSync(folder,{recursive:true});
    execFileSync('git',['init','-q',folder],{env,windowsHide:true});
  }
  if (!values.project && !previous && !fs.existsSync(path.join(folder,'.git')))
    throw Error('已有 workspace 缺少獨立 Git，請明確指定目標專案');
  if (fs.realpathSync(folder)===fs.realpathSync(root)) throw Error('請勿以 Agora 自身為開發目標');
  fs.mkdirSync(dir,{recursive:true});
  const run = new Harness(null,folder,dir,message=>console.error(message));
  if (previous && run.state.demo!==values.demo) throw Error('流程模式不符');
  run.state.demo=values.demo;
  // The lead is fixed on the first start; older runs without one stay GPT-led whichever host resumes them.
  if (!previous) run.setLead(values.lead || hostLead[host]);
  else if (values.lead && values.lead!==run.lead) throw Error('此流程由 '+run.lead+' 主責，換主責請另開流程名稱');
  if (values.fallback) run.state.fallback = true;
  // Granting --fallback to an existing run must be saved under the lock, not only shown.
  if (previous && ['status','start','pm'].includes(command) && !(values.fallback && !previous.fallback)) return act(run,host,command,args);
  const lock = path.join(dir,'busy');
  if (fs.existsSync(lock)) {
    const pid=Number(fs.readFileSync(lock,'utf8'));
    if (!Number.isSafeInteger(pid) || pid<1) throw Error('無法確認流程鎖');
    try { process.kill(pid,0); throw Error('此流程忙碌中，請用 status'); }
    catch (error) { if (error.code!=='ESRCH') throw error; }
    fs.unlinkSync(lock);
  }
  fs.writeFileSync(lock,String(process.pid),{flag:'wx'});
  try {
    if (!previous) run.save({started:host,lead:run.lead});
    else if (values.fallback) run.save({fallback:true});
    await act(run,host,command,args);
  } finally { fs.unlinkSync(lock); }
}
main().catch(error=>{console.error(error.message);process.exitCode=1;});

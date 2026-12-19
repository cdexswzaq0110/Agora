'use strict';
const path=require('node:path');
const fs=require('node:fs');
const {setTimeout:delay}=require('node:timers/promises');
const {openTeam,input}=require('./team');
const {reviewStatus,roles,route}=require('./harness');

function proposedFix(s) {
  const r=s.draft?.result;
  if (s.attempt && !s.build) return '依失敗紀錄修正實作與回歸測試，再執行原驗證指令。'+String(s.attempt.reason||'請核對審查結論').slice(-1200);
  if (!r?.blocked) return '';
  const issues=(r.review?.objections||[]).filter(o=>o.severity==='high');
  return issues.length?issues.map(o=>'修正 '+o.output+' 的「'+o.claim+'」，依據「'+(o.evidence||'請補查原始依據')+'」補上具體行為和對應反例，再交叉審查。').join('\n'):
    '請釐清「'+r.question+'」，依「'+r.why+'」補齊驗收條件並重新審查。';
}

function snapshot(run,busy) {
  const s=run.state;
  const closed=s.applied||s.discarded;
  const building=run.role?.id==='qa' && !s.build;
  const active=building?'dev':run.role?.id;
  const stale=s.history.flatMap(e=>e.stale||[]);
  const stages=roles.map(role=>{
    const id=role.id, current=id===active, doc=s.approved.find(a=>a.id===id) || (s.draft?.id===id?s.draft:null);
    const old=stale.filter(a=>a.id===id).map(a=>a.file);
    const records=s.history.filter(h=>h.stage===id && h.status);
    const live=run.live?.stage===id ? run.live : null;
    const usage=records.flatMap(h=>h.usage||[]);
    let plan='';
    try { plan=route(run.leader,role.level,false,s.fallback).model || run.leader.name; } catch { plan='尚未確認'; }
    const models=Array.from(new Set(records.flatMap(h=>h.models.map(([p,m])=>m||p))));
    const status=current && (busy||s.active)?'進行中':current && (s.draft||building)?'等你決定':doc?'已核准':old.length?'被退回':'等待';
    return {...role,outputs:{...role.outputs,...s.extras[id]},status,old,doc,plan,models,
      elapsed:records.reduce((t,h)=>t+h.ms,0),started:live?.started,
      tokens:usage.length?usage.reduce((n,t)=>n+t.input_tokens+t.output_tokens,0):null,
      inbox:s.inbox?.[id]||[]};
  });
  const b=s.build || s.attempt;
  const live=run.live?.record;
  return {name:path.basename(run.dir),folder:run.folder,dir:run.dir,demo:s.demo,lead:run.lead,reviewer:run.reviewer?.name,
    calls:s.calls,stages,count:s.approved.length,active,building,applied:s.applied,discarded:s.discarded,closed:!!closed,
    build:s.build&&{file:b.file,files:b.files,verify:b.verify},workspace:live?.workspace?.path || b?.workspace,
    phase:live?.phase,session:s.active,draft:s.draft?.file,fix:proposedFix(s),
    verification:s.attempt?.verify,feedback:s.feedback.slice(-1),decisions:run.decisions(),chat:s.chat||[]};
}

class Workbench {
  constructor(host) {
    this.host=host;
    this.visible=true;
  }
  update() {
    const r=this.run;
    this.host.post({type:'workbench',busy:!!this.task,stopping:!!r?.stopping,asking:!!this.asking,
      run:r?.leader?snapshot(r,this.task):null,info:this.info,error:this.error,deadline:this.deadline,
      suggested:this.suggested,paused:this.paused});
  }
  clear() {
    clearTimeout(this.timer);
    this.deadline=0;
  }
  schedule() {
    this.clear();
    const s=this.run?.state,a=s?.draft;
    if (!a || this.paused || !this.visible || this.task || this.error || a.result.blocked ||
        a.resolution?.kind!=='ask' || reviewStatus(a.result.review)!=='passed') return;
    this.deadline=Date.now()+60000;
    this.timer=setTimeout(()=>this.handle({action:'approve',file:a.file,choice:a.result.recommend,
      choices:Object.fromEntries(Object.entries(a.result.stack||{}).map(([k,v])=>[k,v[0]])),automatic:true}),60000);
  }
  visibility(visible) {
    this.visible=visible;
    if(!visible) this.clear();
    else this.schedule();
    this.update();
  }
  async start(m) {
    if(this.asking || this.run?.state.active) throw Error('先等待旁問或停止目前工作');
    const folder=this.host.defaultFolder();
    if(!folder) throw Error('請開啟目標專案資料夾');
    if(!await this.host.refreshTeam()) throw Error('請啟動本機 Agora');
    const r=openTeam(folder,this.host.client.base,!!m.demo,msg=>{this.info=msg;this.update();},m.name||'default');
    const s=r.state;
    if(!s.project) {
      r.setLead(m.lead);
      s.engineering=m.engineering==='tier2'?'tier2':'auto';
    }
    if(r.lead!==m.lead) throw Error('此流程的主責是 '+r.lead+'，請切換主責或另取流程名稱');
    if(m.fallback) s.fallback=true;
    const suggested=await r.connect(!!m.demo);
    if(!s.idea) {
      const idea=input(String(m.idea||'').trim()).trim();
      if(!idea || idea.length>12000) throw Error('PM 想了解誰遇到什麼問題，如何算改善？請提供 1–12000 字。');
      s.idea=idea;
      s.workbench=true;
      r.save({intake:true});
    }
    this.run=r;
    this.suggested=s.demo?'git status --short':suggested;
    this.paused=false;
    this.info='';
    if(s.active) throw Error('上次工作尚有執行紀錄，請先停止並核對後重做');
    await this.advance();
  }
  async advance() {
    const r=this.run,s=r.state;
    if (!r.role || s.applied || s.discarded || s.draft || r.stopping || (r.role.id==='qa'&&!s.build)) return;
    await r.draft();
  }
  async stop(m) {
    const r=this.run,s=r.state;
    if (r.stopping || s.applied || s.discarded || this.locked) throw Error('目前無法中斷');
    const at=roles.findIndex(x=>x.id===m.role);
    if(m.action==='revise' && (at<0 || at>s.approved.length || !m.text?.trim())) throw Error('請選已到達的角色，填寫要修正的地方');
    this.clear();
    this.error='';
    r.stopping=true;
    this.update();
    try {
      const id=s.active;
      if (id) {
        const rec=await r.api.session(id);
        if(rec.status==='running') await r.api.cancel(id);
      }
      if (this.task) await this.task.catch(()=>{});
      if (s.active) {
        let rec=await r.api.session(s.active);
        for(let i=0;rec.status==='running' && i<60;i++){await delay(250);rec=await r.api.session(s.active);}
        if (rec.status==='running') throw Error('尚未確認工作停止，請稍後再試');
        delete s.active;
        delete r.live;
      }
      r.save({stopped:id||'pending',target:m.role});
      this.info='已停止，保留歷史版本';
      if (m.action==='revise') r.revise(m.role,m.text.trim(),m.extra);
    } finally {r.stopping=false;}
    if(m.action==='revise') await this.handle({action:'next'});
  }
  chat(who,text) {
    const s=this.run.state;
    (s.chat??=[]).push({who,text,at:Date.now()});
    this.run.save();
    this.update();
  }
  async message(m) {
    const r=this.run,s=r.state;
    const text=String(m.text||'').trim();
    if (!text||text.length>3000) throw Error('請輸入 1–3000 字');
    const role=roles.find(x=>x.id===m.role);
    if (m.action==='comment') {
      if(!role||s.applied||s.discarded) throw Error('無法加入意見');
      const inbox=s.inbox??={};
      (inbox[role.id]??=[]).push(text);
      r.save({comment:role.id,text});
      return this.chat('給 '+role.name+' 的下一版',text);
    }
    if(this.asking) throw Error('上次旁問還在進行');
    this.asking=true;
    this.chat('旁問',text);
    try {
      if (/^(現在|目前|正在|你在).*(做什麼|做啥|進度)|^進度/.test(text)) {
        const vm=snapshot(r,this.task);
        this.chat('即時進度',(vm.stages.find(x=>x.id===vm.active)?.name||'交付')+' · '+(vm.phase||vm.stages.find(x=>x.id===vm.active)?.status||'完成')+'，已核准 '+vm.count+'/11。'+(vm.session||''));
      } else this.chat('唯讀回答',await r.ask(text));
    } finally {this.asking=false;}
  }
  async perform(m) {
    const r=this.run,s=r?.state;
    if(m.action==='start') return this.start(m);
    if(!r || s.applied || s.discarded || s.active) throw Error('請先核對流程狀態');
    switch(m.action) {
      case 'next': break;
      case 'rereview':
        if(!s.draft || m.file!==s.draft.file) throw Error('審查版本已變更');
        return r.rereview();
      case 'approve': {
        const a=s.draft;
        if(!a || m.file!==a.file) throw Error('核准版本已變更');
        if(m.automatic && (this.paused || !this.visible || a.resolution.kind!=='ask' ||
          m.choice!==a.result.recommend || reviewStatus(a.result.review)!=='passed')) throw Error('自動採用已停止');
        if(a.id==='arch' && s.workbench && ['language','framework','storage','http','testing'].some(k=>m.choices?.[k]!==a.result.stack[k][0])) {
          if(m.automatic) throw Error('自動採用僅能使用預設選型');
          const selected=Object.fromEntries(['language','framework','storage','http','testing'].map(k=>{
            if(!a.result.stack[k].slice(0,2).includes(m.choices?.[k])) throw Error('選型已改變，請重新核對');
            return [k,m.choices[k]];
          }));
          r.revise('arch','依工程師選型調整設計、以此為新的推薦並重新審查 '+JSON.stringify(selected)+' '+(m.note||''));
          break;
        }
        r.approve(m.choice,m.automatic?'60 秒採用預設':String(m.note||'').trim(),m.choices);
        break;
      }
      case 'build':
        if(!m.verify?.trim() || (s.demo && m.verify!=='git status --short')) throw Error('請確認驗證指令，示範只允許 git status --short');
        await r.build(m.verify);
        break;
      case 'apply':
      case 'discard': {
        if(!s.build || r.role || m.file!==s.build.file) throw Error('交付版本已改變');
        const apply=m.action==='apply';
        this.locked=true;
        try {
          if(!await this.host.confirm(apply?'套用':'丟棄',apply?r.folder:s.build.workspace)) return;
          if(apply) await r.apply();
          else {
            await r.api.discard(s.build.session);
            s.discarded=true;
            r.save({discarded:s.build.session});
          }
        } finally {this.locked=false;}
        return;
      }
      default: throw Error('未知工作台操作');
    }
    await this.advance();
  }
  async handle(m) {
    try {
      if (!this.host.trusted()) throw Error('請先確認工作區可信任');
      const r=this.run,s=r?.state;
      if (m.action==='open') {
        const files=[s.draft?.file,s.build?.file,...s.approved.map(a=>a.file),...s.history.flatMap(h=>(h.stale||[]).map(a=>a.file))];
        if (!files.includes(m.file) || !/^\d+-[a-z]+\.(md|diff)$/.test(m.file)) throw Error('無效的文件版本');
        return await this.host.open(path.join(r.dir,m.file));
      }
      if(m.action==='source') {
        const ws=s.build?.workspace;
        if (!ws || !s.build.files.some(f=>f.path===m.file)) throw Error('這個檔案不在差異內');
        const dest=fs.realpathSync(path.resolve(ws,m.file)),rel=path.relative(fs.realpathSync(ws),dest);
        if (rel.startsWith('..') || path.isAbsolute(rel)) throw Error('超出工作區');
        return await this.host.open(dest);
      }
      if (m.action==='timer') {
        this.paused=!!m.paused;
        this.schedule();
        return;
      }
      if (m.action==='ask'||m.action==='comment') return await this.message(m);
      if (m.action==='pause'||m.action==='revise') return await this.stop(m);
      if (this.task || r?.stopping) throw Error('正在執行另一個動作');
      this.error='';
      this.clear();
      this.task=this.perform(m);
      this.update();
      try { await this.task; }
      finally { this.task=null; }
      if (!this.run?.stopping) this.schedule();
    } catch(e) {
      if (!this.run?.stopping) {this.error=e.message;this.clear();}
    } finally { this.update(); }
  }
}
module.exports={Workbench,snapshot,proposedFix};

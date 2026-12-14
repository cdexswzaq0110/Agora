'use strict';
const vscode = require('vscode');
const path = require('node:path');
const {openTeam, input, advance} = require('./team');
const {reviewStatus,roles} = require('./harness');

function registerTeam(ctx, controller) {
  let run, working=false;
  const ui=vscode.window;
  const command=(id,fn)=>ctx.subscriptions.push(vscode.commands.registerCommand('agora.'+id,async()=>{
    try {
      if (!vscode.workspace.isTrusted) throw Error('請先確認工作區可信任');
      if (id!=='team' && !run) throw Error('請先開啟 Agora 團隊');
      await fn();
    } catch(e) { ui.showErrorMessage('Agora · '+e.message); }
  }));
  const open=file=>ui.showTextDocument(vscode.Uri.file(path.join(run.dir,file)),{preview:false});
  const note=message=>ui.setStatusBarMessage('Agora · '+message,12000);
  const text=async body=>ui.showTextDocument(await vscode.workspace.openTextDocument({language:'markdown',content:body}));
  command('teamAsk',async()=>{
    const q=await ui.showInputBox({prompt:'唯讀旁問 · 不修改需求或中斷主工作'});
    if(q) await text(await run.ask(q));
  });
  command('teamStop',()=>run.pause());
  command('teamPM',()=>text(run.summary()||'PM 訪談尚未完成'));
  command('team',async()=>{
    if(working) return note('團隊執行中，可用「唯讀旁問」或「停止本輪」');
    working=true;
    try {
      const folder=controller.defaultFolder();
      if (!folder) throw Error('請先開啟目標專案資料夾');
      const base=controller.client.base;
      const name=await ui.showInputBox({prompt:'流程名稱 · 同名接續，換名稱開新需求',value:'default'});
      if(!name) return;
      const modes=[{label:'全程模擬',demo:true},{label:'GPT 主責，Claude 審查（使用訂閱額度）',lead:'gpt'},
        {label:'Claude 主責，GPT 審查（使用訂閱額度）',lead:'claude'}];
      const mode=await ui.showQuickPick(modes,{title:'確認模式與本機伺服器 '+base+' · 既有流程沿用原本的主責'});
      if(!mode) return;
      run=openTeam(folder,base,!!mode.demo,note,name);
      if(!run.state.project) run.setLead(mode.lead||'gpt');
      else if(mode.lead && mode.lead!==run.lead) throw Error('此流程由 '+run.lead+' 主責，換主責請另開流程名稱');
      const suggested=await run.connect(!!mode.demo);
      const s=run.state;
      if(s.applied) return note('已套用，請以不同流程名稱開新案');
      if(!s.idea) {
        const line=await ui.showInputBox({prompt:'PM · 誰遇到什麼問題？希望看到什麼改變？也能貼 @需求文件完整路徑'});
        if(!line) return;
        const idea=input(line).trim();
        if(!idea || idea.length>12000) throw Error('請輸入 1–12000 字需求');
        s.idea=idea;
        run.save({intake:true});
      }
      for (;;) {
        if(s.active) throw Error('上次工作尚未結束，請先查看伺服器紀錄或停止本輪');
        let verify;
        if(run.role?.id==='qa' && !s.build) {
          verify=await ui.showInputBox({prompt:'確認啟動隔離實作並執行本機驗證 · 以 Git HEAD 或新建初始快照為準',value:suggested});
          if(!verify) return;
        }
        await ui.withProgress({location:vscode.ProgressLocation.Notification,title:'Agora · '+(verify?'Dev 與獨立審查':run.role?.name || '交付')},()=>advance(run,verify));
        if(verify) await open(s.build.file);
        if(!run.role) {
          await open(s.build.file);
          if(await ui.showWarningMessage('確認把差異套用至 '+folder+'？',{modal:true},'套用')==='套用') await run.apply();
          return;
        }
        const a=s.draft;
        await open(a.file);
        const items=a.result.options.map((o,i)=>({label:(i+1===a.result.recommend?'★ ':'')+o,description:'核准並繼續',choice:i+1}));
        if(['failed','skipped'].includes(reviewStatus(a.result.review))) items.unshift({label:'重新執行獨立審查',description:'不重寫草稿',rereview:true});
        items.push({label:'退回修訂或變更語言'},{label:'增加角色交付物',extra:true});
        const pick=await ui.showQuickPick(items,{title:run.role.name+' · '+a.result.question,placeHolder:a.result.why,ignoreFocusOut:true});
        if(!pick) return;
        if(pick.rereview) { await ui.withProgress({location:vscode.ProgressLocation.Notification,title:'Agora · 獨立審查'},()=>run.rereview()); continue; }
        if(pick.choice) { run.approve(pick.choice); continue; }
        const role=await ui.showQuickPick(roles.slice(0,s.approved.length+1).map(r=>({label:r.name,id:r.id})),{title:'從哪個角色重做？舊版會保留'});
        if(!role) return;
        const extra=pick.extra && await ui.showInputBox({prompt:'新增交付物名稱'});
        if(pick.extra && !extra) return;
        const reason=await ui.showInputBox({prompt:'要解決什麼問題？請說明修改意見或交付要求'});
        if(!reason) return;
        run.revise(role.id,reason,extra);
      }
    } finally { working=false; }
  });
}
module.exports = {registerTeam};

'use strict';
const vscode=require('vscode');
const {Workbench}=require('./workbench');

function registerTeam(ctx,controller) {
  const ui=vscode.window;
  const board=new Workbench({
    get client(){return controller.client;},
    defaultFolder:()=>controller.folder||controller.defaultFolder(),
    post:m=>controller.post(m),
    trusted:()=>vscode.workspace.isTrusted,
    refreshTeam:()=>controller.startServer(),
    open:file=>ui.showTextDocument(vscode.Uri.file(file),{preview:false}),
    confirm:async(label,folder)=>
      await ui.showWarningMessage(label+'工作區變更？ '+folder,{modal:true},label)===label
  });
  controller.board=board;
  const register=(id,fn)=>ctx.subscriptions.push(vscode.commands.registerCommand('agora.'+id,fn));
  const focus=async action=>{
    await controller.focus();
    board.update();
    controller.post({type:'teamFocus',action});
  };
  register('team',()=>focus('start'));
  register('teamAsk',()=>focus('ask'));
  register('teamStop',()=>board.run?board.handle({action:'pause'}):focus('start'));
  register('teamPM',()=>focus('pm'));
  ctx.subscriptions.push({dispose:()=>board.clear()});
}
module.exports={registerTeam};

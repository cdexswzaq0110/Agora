'use strict';
// Portable entry point. Keep server data outside the application being built.
const path = require('node:path');
const fs = require('node:fs');
const os = require('node:os');
const {spawn,execFileSync} = require('node:child_process');
const {setTimeout:delay}=require('node:timers/promises');
const {AgoraClient}=require('./vscode/lib/client');
const {terminal}=require('./vscode/lib/team');
const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(PATH|PATHEXT|SYSTEMROOT|WINDIR|TEMP|TMP|HOME|USERPROFILE|LOCALAPPDATA|APPDATA|COMSPEC|LANG|CODEX_HOME)$/i.test(k)));

async function start() {
  const demo=process.argv.includes('--demo');
  process.env.AGORA_TOOL_ROOT=path.join(__dirname,'target');
  const root=demo?fs.mkdtempSync(path.join(os.tmpdir(),'agora-demo-')):__dirname;
  const port=demo?4799:4717;
  process.env.AGORA_URL='http://127.0.0.1:'+port;
  const api=new AgoraClient(process.env.AGORA_URL);
  const server=path.join(__dirname,'target/debug/agora-server'+(process.platform==='win32'?'.exe':''));
  const live=await api.whoami().catch(()=>null);
  if (!live) {
    if (!fs.existsSync(server)) throw Error('請先執行 cargo build -p agora-server --bin agora-server');
    const child=spawn(server,['--port',String(port),'--data',path.join(root,'.agora-data'),...(demo?['--demo']:[])],
      {env,windowsHide:true,stdio:['ignore','ignore','inherit']});
    child.on('error',e=>console.error(e.message));
    child.unref();
    process.on('exit',()=>{if(child.exitCode===null)child.kill();});
    for(let i=0;i<60;i++){
      if(child.exitCode!==null) throw Error('本機伺服器啟動失敗');
      if(await api.whoami().catch(()=>null)) break;
      await delay(200);
    }
  }
  if (!process.argv.slice(2).some(a=>!a.startsWith('--'))) {
    const folder=path.join(root,'workspace');
    if(!fs.existsSync(folder)) {
      fs.mkdirSync(folder);
      execFileSync('git',['init','-q',folder],{env,windowsHide:true});
    }
    if(!fs.existsSync(path.join(folder,'.git'))) throw Error('workspace 已存在且沒有獨立的 Git，請指定專案根目錄');
    process.argv.push(folder);
    console.log('目標 · '+folder);
  }
  if (demo && !process.argv.includes(path.join(root,'workspace'))) throw Error('示範模式僅使用新的暫存資料夾，請執行 node agora.cjs --demo');
  await terminal();
}
start().catch(e=>{console.error(e.message);process.exitCode=1;});

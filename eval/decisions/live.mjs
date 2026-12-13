// Explicit opt-in only. No retry, no real project, no fallback provider.
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {once} from 'node:events';
import {setTimeout as delay} from 'node:timers/promises';
import {mkdirSync,mkdtempSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {createRequire} from 'node:module';
import {createHash} from 'node:crypto';
import {AgoraClient} from '../../vscode/lib/client.js';
import {cases,seed} from './cases.mjs';
const require=createRequire(import.meta.url);
const [mode,baseline]=process.argv.slice(2);
if (!baseline || !['--preflight','--subscription-4'].includes(mode)) throw Error('Specify --preflight or --subscription-4 and an extracted baseline');
const versions={before:require(resolve(baseline,'vscode/lib/harness.js')),after:require('../../vscode/lib/harness.js')};
const root=mkdtempSync(join(tmpdir(),'agora-paired-'));
const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(path|pathext|systemroot|windir|temp|tmp|home|userprofile|localappdata|appdata|comspec|lang|codex_home)$/i.test(k)));
const server=spawn(resolve('target/debug/agora-server'+(process.platform==='win32'?'.exe':'')),
 ['--demo','--port','0','--data',join(root,'data')],{cwd:root,env,windowsHide:true,stdio:['ignore','pipe','ignore']});
const reader=createInterface({input:server.stdout});
const model='gpt-6.2-sol';
try {
  const [line]=await once(reader,'line',{signal:AbortSignal.timeout(15000)});
  const base=line.match(/http:\/\/127\.0\.0\.1:[1-9]\d*/)?.[0];
  if(!base) throw Error('missing private loopback address');
  const api=new AgoraClient(base);
  let provider;
  for(let i=0;i<60;i++) {
    provider=(await api.providers()).find(p=>p.id==='codex' && !p.mock);
    if(provider?.health && provider.quota) break;
    await delay(1000);
  }
  if(!provider?.health?.ok || !provider.models.some(m=>m.id===model) || provider.unsupported_models.includes(model))
    throw Error('Codex subscription health or requested model unavailable, no calls');
  console.log('Codex health OK, model listed',model);
  if (mode==='--subscription-4') {
    console.log('Local evidence',root);
    for(const [key,version] of [['pending','before'],['pending','after'],['settled','after'],['settled','before']]) {
      const {Harness,validate}=versions[version];
      const folder=join(root,key,version,'project');
      mkdirSync(folder,{recursive:true});
      const run=new Harness(api,folder,join(root,key,version,'history'));
      seed(run,cases[key]);
      const project=await api.request('/api/projects',{method:'POST',body:{name:'fixture',path:folder}});
      run.state.project=project.id;
      const prompt=run.brief();
      if (run.role.id!=='sa' || prompt.includes(process.cwd()) || !prompt.includes(cases[key].idea)) throw Error('fixture mismatch');
      const start=Date.now();
      const record=await run.call('SA',prompt,{provider:'codex',model});
      const turn=record.turns.at(-1);
      if(record.turns.length!==1 || turn.provider!=='codex' || turn.rerouted_from) throw Error('unexpected turn');
      const row={key,version,model:turn.model,ms:Date.now()-start,usage:turn.usage,promptChars:prompt.length};
      try {
        const result=validate(run.role,turn.text);
        row.question=result.question;
        run.submitNative(turn.text,createHash('sha256').update(prompt).digest('hex'));
        row.shown=run.state.draft.resolution?.kind || 'ask';
        row.valid=true;
      } catch (error) {
        row.valid=false;
        row.reason=error.message.slice(0,120);
      }
      writeFileSync(join(root,key,version,'metrics.json'),JSON.stringify(row));
      console.log(JSON.stringify(row));
    }
  }
} finally {
  reader.close();
  server.kill();
}

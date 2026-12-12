'use strict';
const {existsSync,readFileSync} = require('node:fs');
const {join} = require('node:path');
const {createHash} = require('node:crypto');
const {execFileSync} = require('node:child_process');

// Never execute a tool from the target project. Only the trusted launcher sets this root.
function ponytail() {
  if (!process.env.AGORA_TOOL_ROOT) return '';
  const file = join(process.env.AGORA_TOOL_ROOT,'vendor/ponytail/skills/ponytail/SKILL.md');
  if (!existsSync(file)) return '';
  const skill = readFileSync(file,'utf8');
  if (createHash('sha256').update(skill).digest('hex')!=='9badd22a32e19cb884e46dfa8d3aae82bb81dfa5484105b8b4f0262df823a509')
    throw Error('Ponytail 版本已變更，請重新掃描');
  return skill.slice(skill.indexOf('## Before you write'),skill.indexOf('## Levels'));
}

function memory(dir,args) {
  const root=process.env.AGORA_TOOL_ROOT;
  if (!root) return null;
  const exe=join(root,'memory-src/.venv',process.platform==='win32'?'Scripts/mem.exe':'bin/mem');
  if (!existsSync(exe)) return null;
  const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(PATH|SYSTEMROOT|HOME|USERPROFILE|APPDATA|LOCALAPPDATA|TEMP|TMP)$/i.test(k)));
  env.AGENT_MEMORY_STORE=join(dir,'memory');
  env.PYTHONUTF8='1';
  return execFileSync(exe,args,{windowsHide:true,env,encoding:'utf8',timeout:15000});
}
module.exports={ponytail,memory};

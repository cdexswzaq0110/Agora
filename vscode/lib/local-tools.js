'use strict';
const {existsSync,readFileSync,writeFileSync,mkdirSync} = require('node:fs');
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
// One upstream skill per role, chosen for that role's pain point. Only the sections a model can act on
// (Overview, Red Flags, Verification) are injected, so the brief stays within the prompt budget.
// Skills SkillSpector flagged on 2026-12-14 are not used: security-and-hardening and ci-cd-and-automation (HIGH),
// spec-driven-development and test-driven-development (MEDIUM findings). DevOps security is enforced by its own
// Security Test deliverable instead.
const ROLE_SKILLS = {pm:'interview-me', plan:'planning-and-task-breakdown', ux:'accessibility-engineering',
  sa:'constraint-driven-development', arch:'documentation-and-adrs', sd:'api-and-interface-design', dba:'deprecation-and-migration',
  dev:'incremental-implementation', qa:'debugging-and-error-recovery', ops:'observability-and-instrumentation', final:'code-review-and-quality'};

// Read a vendored file only if it matches the hash pinned in scripts/tools.lock.json.
function pinned(name, file) {
  const root = process.env.AGORA_TOOL_ROOT;
  const lockFile = join(__dirname,'../../scripts/tools.lock.json');
  if (!root || !existsSync(lockFile)) return '';
  const digest = JSON.parse(readFileSync(lockFile,'utf8'))[name]?.files?.[file];
  const path = join(root,'vendor',name,file);
  if (!digest || !existsSync(path)) return '';
  const text = readFileSync(path,'utf8');
  if (createHash('sha256').update(text).digest('hex')!==digest) throw Error(name+' '+file+' 與鎖定版本不同，請重新執行 tools.py install');
  return text;
}

function sections(text, names, limit) {
  const parts = text.split(/^(?=## )/m).filter(s=>names.some(n=>s.startsWith('## '+n)));
  const out = parts.join('\n').trim();
  return out.length > limit ? out.slice(0,limit)+'\n[節錄]' : out;
}

function roleSkill(id) {
  const skill = ROLE_SKILLS[id];
  const text = skill && pinned('agent-skills',`skills/${skill}/SKILL.md`);
  return text ? `參考技能 ${skill}（addyosmani/agent-skills）：\n`+sections(text,['Overview','Red Flags','Verification'],2400) : '';
}

// Karpathy's coding guidelines: think first, keep it simple, change surgically, define success.
function karpathy() {
  const text = pinned('karpathy','CLAUDE.md');
  return text ? '程式行為準則（andrej-karpathy-skills）：\n'+text.trim() : '';
}

// Graphify maps an existing codebase with local tree-sitter parsing, no model and no key. The map is
// rebuilt only when the project's commit changes and is written to the run's records, never the project.
function graph(folder, out) {
  const root = process.env.AGORA_TOOL_ROOT;
  const exe = root && join(root,'bin',process.platform==='win32'?'graphify.exe':'graphify');
  if (!exe || !existsSync(exe)) return '';
  let head;
  try { head = execFileSync('git',['-C',folder,'rev-parse','HEAD'],{encoding:'utf8',windowsHide:true,stdio:['ignore','pipe','ignore']}).trim(); }
  catch { return ''; }
  // A new project has nothing to map yet; Graphify fails on an empty code set.
  const files = execFileSync('git',['-C',folder,'ls-files'],{encoding:'utf8',windowsHide:true}).split('\n');
  if (!files.some(f=>/\.(py|js|mjs|cjs|ts|tsx|jsx|rs|go|java|kt|cs|rb|php|swift|c|cc|cpp|h|hpp|sql)$/i.test(f))) return '';
  const report = join(out,'graphify-out','GRAPH_REPORT.md'), stamp = join(out,'commit');
  if (!existsSync(report) || !existsSync(stamp) || readFileSync(stamp,'utf8')!==head) {
    mkdirSync(out,{recursive:true});
    // No API keys reach Graphify and its model backend is off, so nothing leaves the machine or uses quota.
    const env = Object.fromEntries(Object.entries(process.env).filter(([k])=>/^(PATH|PATHEXT|SYSTEMROOT|WINDIR|COMSPEC|HOME|USERPROFILE|APPDATA|LOCALAPPDATA|TEMP|TMP)$/i.test(k)));
    env.PYTHONUTF8 = '1';
    // Without this, Graphify names communities through the `claude` CLI when no key is set.
    env.GRAPHIFY_BACKEND = 'none';
    const opts = {env,windowsHide:true,timeout:300000,stdio:'ignore'};
    execFileSync(exe,['extract',folder,'--code-only','--out',out,'--no-viz'],opts);
    if (!existsSync(join(out,'graphify-out','graph.json'))) return '';
    execFileSync(exe,['cluster-only',out,'--no-viz'],opts);
    writeFileSync(stamp,head);
  }
  if (!existsSync(report)) return '';
  return '既有程式碼地圖（Graphify，本機 AST，commit '+head.slice(0,8)+'）：\n'+
    sections(readFileSync(report,'utf8'),['Summary','Community Hubs','God Nodes','Import Cycles'],2400);
}

module.exports={ponytail,memory,roleSkill,karpathy,graph,ROLE_SKILLS};

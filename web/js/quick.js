// 新專案 (v0.9, docs/design/2026-11-30-simplify): a 專案 is work whose "done" you can say. One
// main button hands it to the Agent team (完整流程: requirements → vertical-slice design → your
// approval, unless 全自動 → build and test per slice → criteria-by-criteria acceptance); 小修改
// is the shortcut for small, clear changes (build → test → review, no document, no stop).
// Both write in an isolated worktree; the session page shows the diff and the 套用 button.
import { $, $$, api, esc, store, toast } from './util.js';
import { S, providerById } from './state.js';

let preview = null;
let previewSeq = 0;
let starting = false;

function who(id) {
  return providerById(id)?.name || id;
}

// The built-in 沙盒 is for questions; a 專案 belongs in its own folder, so the form opens on
// 「新資料夾或其他資料夾」 instead of preselecting it.
const isSandbox = (p) => p?.name === '沙盒';

export function quickHtml(proj) {
  const toPath = !proj || isSandbox(proj);
  const options = S.projects.map((p) => `<option value="${esc(p.id)}"${!toPath && p.id === proj.id ? ' selected' : ''}>${esc(p.name)}</option>`).join('');
  return `
  <section class="composer quick" aria-labelledby="quickTitle">
    <div class="quick-head">
      <h2 id="quickTitle" class="quick-title">新專案：交給 Agent 團隊</h2>
      <span class="hint">講得出「做完長什麼樣」就是專案；講不出來先寫成<a href="#/issues">議題</a>。</span>
    </div>
    <div class="quick-row">
      <label class="field inline"><span>程式庫（資料夾）</span><select id="qProj">${options}<option value="__path"${toPath ? ' selected' : ''}>新資料夾或其他資料夾…</option></select></label>
      <button class="btn small quiet" type="button" id="removeProj" title="只從 Agora 移除，不會刪除資料夾裡的任何檔案"${toPath ? ' hidden' : ''}>移除程式庫…</button>
      <label class="field inline grow" id="qPathBox"${toPath ? '' : ' hidden'}><span>資料夾路徑（不存在就建立；不是 git 會先存一份初始快照，再在隔離工作區實作）</span><input type="text" id="qPath" placeholder="C:\\Users\\你\\my-app" autocomplete="off" spellcheck="false"></label>
    </div>
    <label class="field"><span>做完長什麼樣</span><textarea id="quickPrompt" class="prompt quick-prompt" placeholder="要做什麼、做完長什麼樣（可以直接貼題目）。例：提供 POST /ask，答案引用 docs/ 的段落，沒有答案要拒答，一個指令跑完全部測試。">${esc(store.get('quickDraft', ''))}</textarea></label>
    <div class="quick-row">
      <label class="field inline grow"><span>驗證指令（選填）</span><input type="text" id="quickVerify" placeholder="偵測中…" autocomplete="off" spellcheck="false"></label>
      <label class="check"><input type="checkbox" id="quickGate" checked> 核准後才實作（建議）</label>
    </div>
    <div class="quick-actions">
      <button class="btn primary" type="button" data-preset="deliver">交給 Agent 團隊 ↗</button>
      <button class="btn quiet" type="button" data-preset="fast" title="很小、很明確的改動：直接實作 → 測試 → 審查，不寫需求文件、不停下來">小修改 ↗</button>
      <span class="hint" id="quickWho" aria-live="polite"></span>
    </div>
    <p class="hint quick-flow">需求分析（Claude）→ 切片設計（Codex）→ 你核准 → 每片實作並跑測試 → 逐條驗收 → 你套用。Agora 不替你 commit。</p>
  </section>`;
}

async function loadPreview() {
  const mine = ++previewSeq;
  const input = $('#quickVerify');
  if (!input || !S.projectId || $('#qProj')?.value === '__path') {
    if (input && $('#qProj')?.value === '__path') input.placeholder = '新資料夾：留空會用設計文件寫的驗證指令';
    return;
  }
  try {
    const p = await api(`/api/quick/preview?project_id=${encodeURIComponent(S.projectId)}`);
    if (mine !== previewSeq || !$('#quickVerify')) return;
    preview = p;
    input.value = p.verify?.command || '';
    input.placeholder = p.verify ? '' : '沒偵測到：留空會用設計文件寫的驗證指令';
    input.title = p.verify ? `自動偵測：${p.verify.reason}` : '';
    const cast = p.builder === p.reviewer ? `${who(p.builder)} 實作並自我審查` : `${who(p.builder)} 實作 · ${who(p.reviewer)} 審查`;
    $('#quickWho').textContent = cast + (p.notes?.length ? `（${p.notes.join(' ')}）` : '');
  } catch (e) {
    if (mine === previewSeq && $('#quickWho')) $('#quickWho').textContent = `無法讀取：${e.message}`;
  }
}

async function start(preset, btn) {
  if (starting) return;
  const prompt = $('#quickPrompt').value.trim();
  if (!prompt) { toast('請先寫下要做的事', true); $('#quickPrompt').focus(); return; }
  const usePath = $('#qProj').value === '__path';
  const path = $('#qPath').value.trim();
  if (usePath && !path) { toast('請填資料夾路徑', true); $('#qPath').focus(); return; }
  const typed = $('#quickVerify').value.trim();
  // Unchanged suggestion → detect again; edited → as typed; empty → the document's command (專案)
  // or none (小修改).
  const verify = !usePath && preview?.verify && typed === preview.verify.command ? null : typed;
  const body = { preset, prompt, verify_command: verify };
  if (usePath) { body.path = path; body.create_folder = true; } else body.project_id = S.projectId;
  if (preset === 'deliver' && !$('#quickGate').checked) body.auto_approve = true;
  starting = true;
  $$('.quick [data-preset]').forEach((b) => { b.disabled = true; });
  try {
    const r = await api('/api/quick', { method: 'POST', body });
    if (usePath && r.project) {
      S.projects = await api('/api/projects');
      S.projectId = r.project.id; store.set('project', S.projectId);
    }
    (r.notes || []).forEach((n) => toast(n));
    toast(preset === 'fast' ? '已開始：完成後檢查 diff 再決定是否套用' : body.auto_approve ? '已開始：全自動，做完會停在「套用」前' : '已開始：需求分析與設計好了會停下來等你核准');
    store.set('quickDraft', '');
    location.hash = `#/s/${r.session.id}`;
  } catch (e) {
    toast(e.message, true);
  } finally {
    starting = false;
    $$('.quick [data-preset]').forEach((b) => { b.disabled = false; });
    btn?.focus();
  }
}

export function bindQuick(onProject) {
  if (!$('#quickPrompt')) return;
  $$('.quick [data-preset]').forEach((b) => b.addEventListener('click', () => start(b.dataset.preset, b)));
  $('#quickPrompt').addEventListener('input', (e) => store.set('quickDraft', e.target.value));
  $('#quickPrompt').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); start('deliver'); }
  });
  $('#qProj').addEventListener('change', (e) => {
    const other = e.target.value === '__path';
    $('#qPathBox').hidden = !other;
    $('#removeProj').hidden = other;
    if (other) { $('#qPath').focus(); $('#quickVerify').value = ''; $('#quickVerify').placeholder = '新資料夾：留空會用設計文件寫的驗證指令'; return; }
    S.projectId = e.target.value; store.set('project', S.projectId);
    if (onProject) onProject();
  });
  loadPreview();
}

// 一鍵交辦 (v0.7): hand a coding task to the agents in one click, without choosing a mode, a
// cast and options first. Two presets from POST /api/quick:
//   快速修改 — build → verify → cross-review (≤ 1 revision), no gate;
//   完整交付 — plan with acceptance criteria → your approval → build → verify → criteria review.
// Both write in an isolated worktree; the session page shows the diff and the 套用 button.
import { $, $$, api, esc, toast } from './util.js';
import { S, providerById } from './state.js';

let preview = null;
let previewSeq = 0;
let starting = false;

function who(id) {
  return providerById(id)?.name || id;
}

export function quickHtml(proj) {
  if (!proj) return '';
  return `
  <section class="composer quick" aria-labelledby="quickTitle">
    <div class="quick-head">
      <h2 id="quickTitle" class="quick-title">一鍵交辦給 agent</h2>
      <span class="hint">程式庫：<b>${esc(proj.name)}</b>（和下方共用）</span>
    </div>
    <label class="field"><span class="sr">要交辦的工作</span><textarea id="quickPrompt" class="prompt quick-prompt" placeholder="要改什麼？例：修好空白密碼時登入頁的錯誤，並補上測試"></textarea></label>
    <div class="quick-row">
      <label class="field inline grow"><span>驗證指令</span><input type="text" id="quickVerify" placeholder="偵測中…" autocomplete="off" spellcheck="false"></label>
      <span class="hint" id="quickWho" aria-live="polite"></span>
    </div>
    <div class="quick-actions">
      <button class="btn primary" type="button" data-preset="deliver">完整流程（需求→設計→分派→驗收）↗</button>
      <button class="btn" type="button" data-preset="fast">快速修改 ↗</button>
      <button class="btn" type="button" data-preset="full">完整交付 ↗</button>
      <span class="hint" id="quickDesc"></span>
    </div>
  </section>`;
}

async function loadPreview() {
  const mine = ++previewSeq;
  const input = $('#quickVerify');
  if (!input || !S.projectId) return;
  try {
    const p = await api(`/api/quick/preview?project_id=${encodeURIComponent(S.projectId)}`);
    if (mine !== previewSeq || !$('#quickVerify')) return;
    preview = p;
    input.value = p.verify?.command || '';
    input.placeholder = p.verify ? '' : '沒有偵測到測試指令（留空＝不驗證，結論最高「推論」）';
    input.title = p.verify ? `自動偵測：${p.verify.reason}` : '';
    const cast = p.builder === p.reviewer ? `${who(p.builder)} 實作並自我審查` : `${who(p.builder)} 實作 · ${who(p.reviewer)} 審查`;
    $('#quickWho').textContent = cast + (p.notes?.length ? `（${p.notes.join(' ')}）` : '');
    const first = p.presets.find((x) => x.id === 'deliver') || p.presets[0];
    $('#quickDesc').textContent = first ? first.description : '';
  } catch (e) {
    if (mine === previewSeq && $('#quickWho')) $('#quickWho').textContent = `無法讀取：${e.message}`;
  }
}

async function start(preset, btn) {
  if (starting) return;
  const prompt = $('#quickPrompt').value.trim();
  if (!prompt) { toast('請先寫下要交辦的工作', true); $('#quickPrompt').focus(); return; }
  const typed = $('#quickVerify').value.trim();
  // Unchanged suggestion → let the server detect again (recorded as "detected"); edited → as typed;
  // cleared → "" (run no verification).
  const verify = preview?.verify && typed === preview.verify.command ? null : typed;
  starting = true;
  $$('.quick [data-preset]').forEach((b) => { b.disabled = true; });
  try {
    const r = await api('/api/quick', { method: 'POST', body: { project_id: S.projectId, preset, prompt, verify_command: verify } });
    toast(preset === 'fast' ? '已開始：完成後在專案頁檢查 diff 再決定是否套用' : '已開始：文件整理好之後會停下來等你核准');
    location.hash = `#/s/${r.session.id}`;
  } catch (e) {
    toast(e.message, true);
  } finally {
    starting = false;
    $$('.quick [data-preset]').forEach((b) => { b.disabled = false; });
    btn?.focus();
  }
}

export function bindQuick() {
  if (!$('#quickPrompt')) return;
  $$('.quick [data-preset]').forEach((b) => b.addEventListener('click', () => start(b.dataset.preset, b)));
  $$('.quick [data-preset]').forEach((b) => b.addEventListener('focus', () => {
    const p = preview?.presets.find((x) => x.id === b.dataset.preset);
    if (p) $('#quickDesc').textContent = p.description;
  }));
  $('#quickPrompt').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); start('fast'); }
  });
  loadPreview();
}

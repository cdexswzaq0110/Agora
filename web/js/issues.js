// 議題 (v0.9, docs/design/2026-11-30-simplify): an idea that cannot yet say what "done" looks
// like. Write it down → let Claude and Codex discuss it → turn it into a 專案 (完整流程).
import { $, $$, api, esc, rel, store, toast } from './util.js';
import { S } from './state.js';

const view = () => $('#view');
const STATUS = { idea: '想法', discussing: '討論中', promoted: '已轉成專案', closed: '擱置' };

function projectOptions() {
  return S.projects.map((p) => `<option value="${esc(p.id)}"${p.id === S.projectId ? ' selected' : ''}>${esc(p.name)}</option>`).join('');
}

function issueCard(i) {
  const discussed = i.discussions.length;
  const last = i.discussions[i.discussions.length - 1];
  const actions = [];
  if (i.status !== 'promoted') {
    actions.push(`<button class="btn small primary" type="button" data-promote="${esc(i.id)}" title="交給 Agent 團隊：需求分析 → 切片設計 → 你核准 → 實作與測試 → 逐條驗收">轉成專案 ↗</button>`);
    actions.push(`<button class="btn small" type="button" data-discuss="${esc(i.id)}" title="Claude 和 Codex 各自提出看法、互相回應，最後整理出「做完長什麼樣」">${discussed ? '再討論一次' : '請 Claude 和 Codex 討論'} ↗</button>`);
  }
  else actions.push(`<button class="btn small quiet" type="button" data-promote="${esc(i.id)}" title="上次的專案失敗、被停止或想重做時：帶著同樣的想法與討論結論再開一個專案">再轉一次 ↗</button>`);
  if (i.status === 'closed') actions.push(`<button class="btn small quiet" type="button" data-status="idea" data-issue="${esc(i.id)}">重新打開</button>`);
  else if (i.status !== 'promoted') actions.push(`<button class="btn small quiet" type="button" data-status="closed" data-issue="${esc(i.id)}">先擱置</button>`);
  actions.push(`<button class="btn small quiet" type="button" data-del-issue="${esc(i.id)}" data-title="${esc(i.title)}">刪除</button>`);
  return `<article class="idea idea-${esc(i.status)}">
    <div class="idea-main">
      <p class="idea-tags"><span class="idea-status">${esc(STATUS[i.status] || i.status)}</span><span class="muted">${esc(rel(i.updated_at))}</span></p>
      <h3>${esc(i.title)}</h3>
      <p class="idea-text">${esc(i.text)}</p>
      <p class="idea-links">${last ? `<a href="#/s/${esc(last)}">討論紀錄${discussed > 1 ? `（第 ${discussed} 次）` : ''} ↗</a>` : ''}${i.project_session ? `<a href="#/s/${esc(i.project_session)}">專案 ↗</a>` : ''}</p>
    </div>
    <div class="idea-actions">${actions.join('')}</div>
  </article>`;
}

async function loadIssues() {
  const box = $('#issueList');
  if (!box) return;
  try {
    const list = await api(`/api/issues?project=${encodeURIComponent(S.projectId || '')}`);
    if (!$('#issueList')) return;
    box.innerHTML = list.length ? list.map(issueCard).join('') : '<div class="empty-state wide">還沒有議題。想到什麼、但還說不出「做完長什麼樣」，就先寫在上面。</div>';
  } catch (e) { box.innerHTML = `<div class="empty-state wide">讀取失敗：${esc(e.message)}</div>`; }
}

export async function renderIssues() {
  if (!S.projects.some((p) => p.id === S.projectId)) S.projectId = S.projects[0]?.id || null;
  view().innerHTML = `<section class="hero"><p class="eyebrow">Issues · 議題</p><h1 class="display zh">先把想法記下來</h1>
      <p class="lede"><b>議題</b>是一個還說不出「做完長什麼樣」的想法。寫下來，請 Claude 和 Codex 討論到講得出驗收標準，再<b>轉成專案</b>交給 Agent 團隊實作。已經講得出來？直接到<a href="#/">專案</a>。</p></section>
    <section class="composer idea-form" aria-labelledby="newIssueTitle">
      <h2 id="newIssueTitle" class="quick-title">新議題</h2>
      <div class="idea-grid">
        <label class="field"><span>程式庫</span><select id="issueProject">${projectOptions()}</select></label>
        <label class="field"><span>標題（選填）</span><input id="issueTitle" type="text" maxlength="120" placeholder="例如：員工知識庫問答"></label>
      </div>
      <label class="field"><span>想法</span><textarea id="issueText" maxlength="8000" placeholder="想解決什麼問題？給誰用？想到的限制或做法都可以寫。"></textarea></label>
      <div class="composer-foot"><button class="btn primary" type="button" id="createIssue">記下議題</button><span class="hint">記下之後可以討論、轉成專案，或先擱置。</span></div>
    </section>
    <section class="block" aria-labelledby="issueListTitle"><div class="block-head"><span class="index">Issues</span><h2 id="issueListTitle">這個程式庫的議題</h2></div>
      <div id="issueList" class="idea-list"><div class="empty-state wide">載入中…</div></div>
    </section>
    <section class="block deep-plan"><div class="block-head"><span class="index">Advanced</span><h2>深入規劃</h2></div>
      <p class="muted">大案子想先由 18 個角色分五個階段（構想收斂 → 可行性 → 需求與體驗 → 技術設計 → 任務拆分）把文件做完整，再交給工作坊實作：<a href="#/team">專案團隊（深入規劃）↗</a></p>
    </section>`;
  $('#issueProject').addEventListener('change', (e) => { S.projectId = e.target.value; store.set('project', S.projectId); loadIssues(); });
  $('#createIssue').addEventListener('click', async (e) => {
    const b = e.currentTarget;
    const text = $('#issueText').value.trim();
    if (!text) { toast('請先寫下想法', true); $('#issueText').focus(); return; }
    b.disabled = true;
    try {
      await api('/api/issues', { method: 'POST', body: { project_id: S.projectId, title: $('#issueTitle').value.trim() || undefined, text } });
      $('#issueText').value = ''; $('#issueTitle').value = '';
      toast('已記下議題');
      loadIssues();
    } catch (err) { toast(err.message, true); }
    finally { b.disabled = false; }
  });
  $('#issueList').addEventListener('click', async (e) => {
    const t = e.target.closest('[data-promote],[data-discuss],[data-status],[data-del-issue]');
    if (!t) return;
    t.disabled = true;
    try {
      if (t.dataset.promote) {
        const auto = confirm('要「全自動」嗎？\n\n確定＝需求分析與設計完成後直接實作，不停下來等你核准。\n取消＝停在核准關卡，讓你看過驗收標準與切片再開始（建議）。');
        const r = await api(`/api/issues/${encodeURIComponent(t.dataset.promote)}/promote`, { method: 'POST', body: { auto_approve: auto } });
        (r.notes || []).forEach((n) => toast(n));
        location.hash = `#/s/${r.session.id}`;
        return;
      }
      if (t.dataset.discuss) {
        const s = await api(`/api/issues/${encodeURIComponent(t.dataset.discuss)}/discuss`, { method: 'POST', body: {} });
        location.hash = `#/s/${s.id}`;
        return;
      }
      if (t.dataset.status) {
        await api(`/api/issues/${encodeURIComponent(t.dataset.issue)}`, { method: 'POST', body: { status: t.dataset.status } });
        loadIssues();
        return;
      }
      if (t.dataset.delIssue) {
        if (!confirm(`刪除議題「${t.dataset.title}」？\n\n只刪除議題本身；它的討論紀錄與專案都會保留。`)) { t.disabled = false; return; }
        await api(`/api/issues/${encodeURIComponent(t.dataset.delIssue)}`, { method: 'DELETE' });
        toast('已刪除議題');
        loadIssues();
      }
    } catch (err) { toast(err.message, true); t.disabled = false; }
  });
  loadIssues();
}

export function issuesShown() { return Boolean($('#issueList')); }
export { loadIssues };

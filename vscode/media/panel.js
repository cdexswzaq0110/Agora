// Agora panel (webview). Renders the state the extension posts; every user action is a
// message back to the extension. No inline handlers (CSP), every dynamic value escaped.
(function () {
  'use strict';
  const vscode = acquireVsCodeApi();
  const app = document.getElementById('app');
  const saved = vscode.getState() || {};
  let state = null;
  let draft = saved.draft || '';
  let verifyTouched = false;
  let lastSuggestion = null;
  let busy = false;

  const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const $ = (sel) => app.querySelector(sel);
  const send = (msg) => vscode.postMessage(msg);
  const keep = () => vscode.setState({ draft });

  // Skeleton: built once so typing is never interrupted by a state update.
  app.innerHTML = `
    <div id="server"></div>
    <section class="card" id="composer">
      <div class="row between"><b>新專案</b><span class="muted small" id="folderBox"></span></div>
      <textarea id="task" rows="4" placeholder="要做什麼、做完長什麼樣？例：修好空白密碼時登入頁的錯誤，並補上測試（Ctrl+Enter＝小修改）"></textarea>
      <label class="small muted" for="verify">驗證指令</label>
      <input id="verify" type="text" spellcheck="false" autocomplete="off" placeholder="偵測中…">
      <p class="small muted" id="who"></p>
      <label class="small check"><input id="gate" type="checkbox" checked> 核准後才實作（建議）</label>
      <div class="row wrap">
        <button id="deliver" class="primary" type="button">交給 Agent 團隊</button>
        <button id="fast" type="button">小修改</button>
      </div>
      <p class="small muted" id="desc">交給 Agent 團隊：需求分析 → 切片設計 → 你核准 → 每片實作並測試 → 逐條驗收。小修改：很小、很明確的改動，直接實作 → 測試 → 審查，不停下來。</p>
    </section>
    <div id="flash" class="flash" hidden></div>
    <section id="file"></section>
    <section id="active"></section>
    <section id="recent"></section>`;

  const task = $('#task');
  const verify = $('#verify');
  task.value = draft;
  task.addEventListener('input', () => { draft = task.value; keep(); });
  task.addEventListener('keydown', (e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); start('fast'); } });
  verify.addEventListener('input', () => { verifyTouched = true; });
  $('#deliver').addEventListener('click', () => start('deliver'));
  $('#fast').addEventListener('click', () => start('fast'));

  function start(preset) {
    if (busy) return;
    const prompt = task.value.trim();
    if (!prompt) { flash('請先寫下要交辦的工作', true); task.focus(); return; }
    const typed = verify.value.trim();
    const sugg = lastSuggestion && lastSuggestion.command;
    busy = true;
    setButtons();
    // Untouched suggestion → server detects again; edited → as typed; cleared → none.
    send({ type: 'start', preset, prompt, verify: !verifyTouched && typed === (sugg || '') ? null : typed, auto: preset === 'deliver' && !$('#gate').checked });
    setTimeout(() => { busy = false; setButtons(); }, 1500);
  }

  function setButtons() {
    const up = state && state.server.state === 'up' && state.folder;
    $('#deliver').disabled = busy || !up;
    $('#fast').disabled = busy || !up;
  }

  let flashTimer = null;
  function flash(text, bad) {
    const el = $('#flash');
    el.textContent = text;
    el.className = 'flash' + (bad ? ' bad' : '');
    el.hidden = false;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => { el.hidden = true; }, bad ? 8000 : 4000);
  }

  // ------------------------------------------------------------------ render

  function renderServer(s) {
    const el = $('#server');
    if (s.state === 'up') {
      el.innerHTML = `<div class="row between small muted"><span><span class="dot ok"></span>Agora ${esc(s.version)}${s.message ? '・' + esc(s.message) : ''}</span>
        <span class="row"><a href="#" data-act="openWeb">完整介面</a><a href="#" data-act="refresh">重新整理</a></span></div>`;
      return;
    }
    const busyStart = s.state === 'starting';
    el.innerHTML = `<div class="card warn">
      <b>${s.state === 'old' ? 'Agora 版本太舊' : busyStart ? '正在啟動 Agora…' : 'Agora 伺服器沒有在執行'}</b>
      <p class="small">${esc(s.message || '可以開啟 Agora 桌面版，或讓我在背景啟動 agora-server。')}</p>
      <div class="row wrap"><button class="primary" type="button" data-act="startServer"${busyStart ? ' disabled' : ''}>啟動伺服器</button><button type="button" data-act="settings">設定</button><button type="button" data-act="refresh">重試</button></div></div>`;
  }

  function renderComposer(st) {
    const folders = st.folders || [];
    const box = $('#folderBox');
    const folderKey = JSON.stringify([folders, st.folder]);
    if (box.dataset.key === folderKey) {
      // unchanged: leave the select alone (it may be open)
    } else if (folders.length > 1) {
      box.dataset.key = folderKey;
      box.innerHTML = `<select id="folderSel" aria-label="資料夾">${folders.map((f) => `<option value="${esc(f.path)}"${f.path === st.folder ? ' selected' : ''}>${esc(f.name)}</option>`).join('')}</select>`;
      $('#folderSel').addEventListener('change', (e) => send({ type: 'folder', path: e.target.value }));
    } else {
      box.dataset.key = folderKey;
      box.textContent = folders[0] ? folders[0].name : '尚未開啟資料夾';
    }
    const p = st.preview;
    const sugg = p ? p.verify : null;
    const changed = JSON.stringify(sugg) !== JSON.stringify(lastSuggestion);
    if (changed) {
      lastSuggestion = sugg;
      if (!verifyTouched) verify.value = sugg ? sugg.command : '';
    }
    verify.placeholder = p && !sugg ? '沒有偵測到測試指令（留空＝不驗證）' : '';
    verify.title = sugg ? `自動偵測：${sugg.reason}` : '';
    $('#who').textContent = p
      ? (p.builder === p.reviewer ? `${p.builder} 實作並自我審查` : `${p.builder} 實作 · ${p.reviewer} 審查`) + (st.isolate ? '・隔離 worktree' : '・直接寫入（隔離已關閉）') + (p.notes && p.notes.length ? `（${p.notes.join(' ')}）` : '')
      : '';
    setButtons();
  }

  const planHtml = (text) => esc(text).split('\n').map((l) => (/^#{1,4}\s/.test(l) ? `<div class="h">${l.replace(/^#{1,4}\s/, '')}</div>` : `<div>${l || '&nbsp;'}</div>`)).join('');

  let activeId = null;

  /** Re-render without losing what the user is doing: focus, caret, scroll, open <details>. */
  function preserve(el, sameSession, paint) {
    const f = document.activeElement;
    const focusId = f && el.contains(f) && f.id ? f.id : null;
    const sel = focusId && typeof f.selectionStart === 'number' ? [f.selectionStart, f.selectionEnd] : null;
    const planTop = sameSession && el.querySelector('.plan') ? el.querySelector('.plan').scrollTop : 0;
    const open = sameSession && el.querySelector('details') ? el.querySelector('details').open : null;
    paint();
    if (planTop && el.querySelector('.plan')) el.querySelector('.plan').scrollTop = planTop;
    if (open !== null && el.querySelector('details')) el.querySelector('details').open = open;
    const back = focusId && document.getElementById(focusId);
    if (back) { back.focus(); if (sel && back.setSelectionRange) back.setSelectionRange(sel[0], sel[1]); }
  }

  function renderActive(a) {
    const el = $('#active');
    if (!a) { el.innerHTML = ''; activeId = null; return; }
    const same = activeId === a.id;
    activeId = a.id;
    preserve(el, same, () => paintActive(el, a, same));
  }

  function paintActive(el, a, same) {
    const keepFeedback = same && $('#feedback') ? $('#feedback').value : '';
    const keepInterject = same && $('#interjectText') ? $('#interjectText').value : '';
    const keepApproveVerify = same && $('#approveVerify') ? $('#approveVerify').value : null;
    const turns = a.turns.map((t) => `
      <li class="turn${t.running ? ' running' : ''}${!t.running && !t.ok ? ' failed' : ''}">
        <div class="row between small"><b>${esc(t.role)}・${esc(t.who)}</b><span class="muted">${t.running ? '進行中…' : t.ok ? '完成' : '失敗'}</span></div>
        ${t.tools.length && t.running ? `<div class="small muted mono">${t.tools.map(esc).join('<br>')}</div>` : ''}
        ${t.text ? `<pre class="text">${esc(t.text)}</pre>` : ''}
        ${t.error ? `<p class="small bad">${esc(t.error)}</p>` : ''}
      </li>`).join('');
    const notes = a.notes.map((n) => `<li class="note ${esc(n.level)}">${esc(n.text)}</li>`).join('');
    const v = a.verify;
    const verifyHtml = v ? `<div class="verify ${v.ok ? 'ok' : 'bad'}"><b>${v.ok ? '✓' : '✗'} 驗證</b> <code>${esc(v.command)}</code>${v.ok ? '' : ` exit ${esc(v.exit)}${v.timedOut ? '（逾時）' : ''}`}${!v.ok && v.output ? `<pre class="text">${esc(v.output)}</pre>` : ''}</div>` : '';

    const board = a.tasks ? `<div class="board"><div class="small muted">任務分派</div><ol class="tasks">${a.tasks.map((t) => `<li class="task ${esc(t.status)}"><b>${esc(t.id)}</b> ${esc(t.title)}<br><span class="small muted">${esc(t.who)}・${esc(t.statusZh)}${t.verifyOk === true ? '・測試通過' : t.verifyOk === false ? '・測試失敗' : ''}${t.acceptance ? '・驗收 ' + esc(t.acceptance) : ''}</span></li>`).join('')}</ol></div>` : '';
    const accept = a.acceptance ? `<div class="board"><div class="small muted">驗收標準（已封存）</div><ul class="acs">${a.acceptance.map((c) => `<li><span class="mark">${esc(c.mark)}</span> <b>${esc(c.id)}</b> ${esc(c.text)}${c.evidence ? `<br><span class="small muted">${esc(c.evidence)}</span>` : ''}</li>`).join('')}</ul></div>` : '';
    const docs = a.docs && a.docs.length ? `<p class="small">文件：${a.docs.map((d) => `<a href="#" data-doc="${esc(d)}">${esc(d.split('/').pop())}</a>`).join('、')}</p>` : '';
    let gate = '';
    if (a.status === 'awaiting_approval' && a.plan) {
      gate = `<div class="card gate">
        <b>${a.preset === 'deliver' ? '需求分析與設計文件' : '方案'}（第 ${a.plan.revision + 1} 版）等你核准</b>
        ${a.preset === 'deliver' ? '<p class="small muted">文件已在旁邊的編輯器打開，可以直接修改；按「核准並實作」會用你改過的版本。<a href="#" data-act="openPlan">重新打開</a></p>' : ''}
        <div class="plan">${planHtml(a.plan.text)}</div>
        <label class="small muted" for="approveVerify">驗證指令</label>
        <input id="approveVerify" type="text" spellcheck="false" value="${esc(keepApproveVerify != null ? keepApproveVerify : a.plan.verify)}">
        <div class="row wrap"><button class="primary" type="button" data-act="approve">核准並實作</button><button type="button" data-act="reject">只保留方案</button></div>
        <textarea id="feedback" rows="2" placeholder="要修改哪裡？寫下意見後按「要求修訂」">${esc(keepFeedback)}</textarea>
        <div class="row"><button type="button" data-act="revise">要求修訂</button></div></div>`;
    }

    let result = '';
    if (!a.live) {
      const vd = a.verdict;
      const files = a.files;
      const ws = a.workspace;
      const canApply = ws && ws.kind === 'worktree' && ws.state === 'active' && files && files.length;
      result = `<div class="card result">
        <div class="row wrap">${vd ? `<b>${esc(vd.headline)}</b> <span class="chip">${esc(vd.grade)}</span>` : `<b>${esc(a.statusZh)}</b>`}</div>
        ${a.error ? `<p class="small bad">${esc(a.error)}</p>` : ''}
        ${vd && vd.issues.length ? `<ul class="issues small">${vd.issues.map((i) => `<li>${esc(i)}</li>`).join('')}</ul>` : ''}
        ${ws ? `<p class="small muted">${ws.kind === 'worktree' ? `worktree：${ws.state === 'active' ? '尚未套用' : ws.state === 'applied' ? '已套用到資料夾（未 commit）' : '已丟棄'}` : '直接寫入資料夾'}${ws.message ? '・' + esc(ws.message) : ''}</p>` : ''}
        ${files ? (files.length ? `<ul class="files">${files.map((f) => `<li><a href="#" data-file="${esc(f.path)}">${esc(f.path)}</a> <span class="small muted">${f.added == null ? '二進位' : `+${f.added} −${f.removed}`}</span></li>`).join('')}</ul>${a.diffTruncated ? '<p class="small muted">diff 太長，已截斷。</p>' : ''}` : '<p class="small muted">沒有檔案變更。</p>') : ws && ws.state === 'active' ? '<p class="small muted">讀取變更中…</p>' : ''}
        ${a.diffError ? `<p class="small bad">${esc(a.diffError)}</p>` : ''}
        <div class="row wrap">
          ${canApply ? '<button class="primary" type="button" data-act="apply">套用到資料夾</button><button type="button" data-act="discard">丟棄</button>' : ''}
          ${files && files.length ? '<button type="button" data-act="openPatch">看完整 patch</button>' : ''}
        </div></div>`;
    }

    const running = a.status === 'running' ? `<div class="row wrap">
        <input id="interjectText" type="text" placeholder="插話：補充給下一則發言" value="${esc(keepInterject)}">
        <button type="button" data-act="interject">送出</button><button type="button" class="danger" data-act="cancel">停止</button></div>` : '';

    el.innerHTML = `<div class="card">
      <div class="row between"><b class="title">${esc(a.title)}</b><span class="chip ${esc(a.status)}">${esc(a.statusZh)}</span></div>
      <p class="small muted">${a.preset === 'deliver' ? 'Agent 團隊' : a.preset === 'full' ? '完整交付' : a.preset === 'fast' ? '小修改' : esc(a.preset)}${a.phase ? '・' + esc(a.phase) : ''}・<a href="#" data-act="openWeb">在 Agora 開啟</a>・<a href="#" data-act="clear">收起</a></p>
      ${running}
      ${gate}
      ${board}
      ${accept}
      ${docs}
      ${result}
      ${verifyHtml}
      ${notes ? `<ul class="notes small">${notes}</ul>` : ''}
      <details${a.live ? ' open' : ''}><summary class="small">發言（${a.turns.length}）</summary><ol class="turns">${turns}</ol></details>
    </div>`;
    const live = el.querySelector('.turn.running pre');
    if (live) live.scrollTop = live.scrollHeight;
  }

  /** 這個檔案 (v0.8.1): the deliveries and conditions the active editor's file is tied to. */
  function renderFile(f) {
    const el = $('#file');
    if (!f) { el.innerHTML = ''; el.dataset.key = ''; return; }
    const key = JSON.stringify(f);
    if (el.dataset.key === key) return; // unchanged: keep focus and scroll
    el.dataset.key = key;
    const mark = { pass: ['✓', 'ok'], fail: ['✗', 'bad'], cannot_verify: ['?', 'warn'], none: ['?', 'warn'] };
    const hits = f.hits.map((h) => `
      <li class="hit">
        <div class="row between"><a href="#" data-delivery="${esc(h.id)}" title="在 Agora 開啟交付紀錄">${esc(h.title)}</a><span class="chip">${esc(h.kind)}</span></div>
        ${h.conditions.length ? `<ul class="acs">${h.conditions.map((c) => { const [m, cls] = mark[c.verdict] || mark.none; return `<li><span class="mark ${cls}">${m}</span> <b>${esc(c.id)}</b> ${esc(c.text)}</li>`; }).join('')}</ul>` : `<p class="small muted">${h.changed ? '這次交付改過這個檔案，沒有對應的驗收條件' : '沒有對應的驗收條件'}${h.tasks.length ? `（任務 ${esc(h.tasks.join('、'))}）` : ''}</p>`}
        <div class="row wrap"><button type="button" data-recheck="${esc(h.id)}" title="唯讀：對照目前的程式碼重驗這條功能線的條件">回歸驗收</button></div>
      </li>`).join('');
    el.innerHTML = `<div class="card filectx">
      <div class="row between"><b>這個檔案</b><span class="small muted mono path" title="${esc(f.path)}">${esc(f.path)}</span></div>
      ${f.hits.length ? `<p class="small muted">改它之前，這些條件要重新驗證：</p><ul class="hits">${hits}</ul>` : '<p class="small muted">沒有交付紀錄涉及這個檔案。</p>'}
      <div class="row wrap"><button type="button" data-act="reportFile">回報這個檔案的問題…</button></div>
    </div>`;
  }

  function renderRecent(st) {
    const el = $('#recent');
    const list = (st.sessions || []).filter((s) => !st.active || s.id !== st.active.id);
    if (!list.length) { el.innerHTML = ''; return; }
    const zh = { running: '進行中', awaiting_approval: '等你核准', done: '完成', failed: '失敗', cancelled: '已停止' };
    el.innerHTML = `<div class="small muted head">這個資料夾最近的專案</div><ul class="recent">${list.map((s) => `<li><a href="#" data-attach="${esc(s.id)}">${esc(s.title)}</a> <span class="chip ${esc(s.status)}">${esc(zh[s.status] || s.status)}</span></li>`).join('')}</ul>`;
  }

  // One delegated click handler for everything rendered with innerHTML.
  app.addEventListener('click', (e) => {
    const t = e.target.closest('[data-act],[data-file],[data-attach],[data-doc],[data-recheck],[data-delivery]');
    if (!t) return;
    e.preventDefault();
    if (t.dataset.recheck) return send({ type: 'recheck', id: t.dataset.recheck });
    if (t.dataset.delivery) return send({ type: 'openDelivery', id: t.dataset.delivery });
    if (t.dataset.file) return send({ type: 'openDiff', path: t.dataset.file });
    if (t.dataset.doc) return send({ type: 'openDoc', path: t.dataset.doc });
    if (t.dataset.attach) return send({ type: 'attach', id: t.dataset.attach });
    const act = t.dataset.act;
    if (act === 'approve') return send({ type: 'decide', action: 'approve', verify: ($('#approveVerify') || {}).value || '' });
    if (act === 'revise') {
      const fb = ($('#feedback') || {}).value || '';
      if (!fb.trim()) { flash('請先寫下要修改的地方', true); return; }
      return send({ type: 'decide', action: 'revise', feedback: fb });
    }
    if (act === 'reject') return send({ type: 'decide', action: 'reject', feedback: ($('#feedback') || {}).value || '' });
    if (act === 'interject') {
      const text = ($('#interjectText') || {}).value || '';
      if (!text.trim()) return;
      $('#interjectText').value = '';
      return send({ type: 'interject', text });
    }
    return send({ type: act });
  });

  window.addEventListener('message', (e) => {
    const m = e.data;
    if (m.type === 'state') {
      state = m;
      renderServer(m.server);
      renderComposer(m);
      renderFile(m.file);
      renderActive(m.active);
      renderRecent(m);
    } else if (m.type === 'flash') {
      flash(m.text, m.bad);
    } else if (m.type === 'started') {
      task.value = '';
      draft = '';
      keep();
      verifyTouched = false;
    } else if (m.type === 'prefill') {
      task.value = m.text + (task.value ? '\n' + task.value : '');
      draft = task.value;
      keep();
      task.focus();
      task.setSelectionRange(m.text.length, m.text.length);
    }
  });

  send({ type: 'ready' });
})();

// 程式庫維護 (v0.8, ADR-0008): after a delivery is applied — health, backlog, deliveries,
// impact; and one delivery's traceability matrix, history and the maintenance actions.
import { $, $$, api, esc, rel, stamp, store, toast } from './util.js';
import { S } from './state.js';

const view = () => $('#view');

const KIND = { initial: '初次交付', corrective: '修正', adaptive: '調適', perfective: '改善', preventive: '預防' };
const KIND_HINT = {
  corrective: '缺陷：先寫會失敗的測試再修，舊條件全部仍要成立（小修改）',
  adaptive: '環境、相依套件或外部介面改變：功能不變（Agent 團隊）',
  perfective: '新功能或行為改變：需求只寫差異，舊條件仍要成立（Agent 團隊）',
  preventive: '重構、補測試、還技術債：外部行為不能改變（Agent 團隊）',
};
const SOURCE = { ac_failed: '驗收未通過', ac_unverified: '沒有驗證證據', review_issue: '審查意見', verify_failed: '驗證指令失敗', regression: '回歸失敗', user: '你回報的' };
const ITEM_STATUS = { open: '待處理', in_progress: '處理中', done: '已完成', dismissed: '不處理' };
const VERDICT = { pass: ['通過', 'ok'], fail: ['未通過', 'bad'], cannot_verify: ['無法確認', 'warn'], none: ['沒有證據', 'warn'] };
const GRADE = { confirmed: '已確認', inferred: '推論', candidate: '候選', unverified: '未驗證', unknown: '未知' };
const DRIFT = { modified: '交付後被修改', deleted: '交付後被刪除', restored: '交付時刪除，現在又出現' };

let current = null; // { kind: 'repo' | 'delivery', id }
let refreshQueued = false;

const short = (c) => (c ? String(c).slice(0, 7) : '—');
const verdictBadge = (last) => {
  const [label, cls] = VERDICT[last?.verdict] || VERDICT.none;
  return `<span class="ac-verdict v-${cls}"><i class="dot ${cls}"></i>${label}</span>`;
};
const kindTag = (k) => `<span class="kind-tag kind-${esc(k)}">${esc(KIND[k] || k)}</span>`;
const passCount = (d) => d.criteria.filter((c) => c.last?.verdict === 'pass').length;

function lineGroups(deliveries) {
  // deliveries arrive newest first; a line is shown under its root, oldest change first.
  const byId = new Map(deliveries.map((d) => [d.id, d]));
  const lines = new Map();
  for (const d of [...deliveries].reverse()) {
    const key = byId.has(d.lineage) ? d.lineage : d.id;
    if (!lines.has(key)) lines.set(key, []);
    lines.get(key).push(d);
  }
  return [...lines.values()].sort((a, b) => Math.max(...b.map((x) => x.created_at)) - Math.max(...a.map((x) => x.created_at)));
}

function ownerOf(line) {
  return [...line].filter((d) => d.criteria.length).sort((a, b) => b.created_at - a.created_at)[0] || null;
}

// ------------------------------------------------------------------ 程式庫維護

export async function renderRepo() {
  current = { kind: 'repo' };
  if (!S.projects.some((p) => p.id === S.projectId)) S.projectId = S.projects[0]?.id || null;
  if (!S.projectId) { view().innerHTML = '<section class="hero"><h1 class="display zh">程式庫維護</h1><p class="lede">還沒有程式庫。</p></section>'; return; }
  let v;
  try { v = await api(`/api/projects/${encodeURIComponent(S.projectId)}/maintenance`); }
  catch (e) { view().innerHTML = `<section class="hero"><h1 class="display zh">程式庫維護</h1><p class="lede">讀取失敗：${esc(e.message)}</p></section>`; return; }
  if (current?.kind !== 'repo') return;
  const saved = { scroll: window.scrollY, impact: $('#impactPath')?.value || store.get('impactPath') || '', reportOpen: !!$('#reportForm:not([hidden])') };
  const h = v.health;
  const open = v.items.filter((i) => i.status === 'open' || i.status === 'in_progress');
  const closed = v.items.filter((i) => !(i.status === 'open' || i.status === 'in_progress'));
  const projectOptions = S.projects.map((p) => `<option value="${esc(p.id)}"${p.id === S.projectId ? ' selected' : ''}>${esc(p.name)}</option>`).join('');
  const pct = h.criteria ? Math.round((h.pass / h.criteria) * 100) : 0;
  view().innerHTML = `<section class="hero repo-hero"><p class="eyebrow">Maintenance · 程式庫維護</p><h1 class="display zh">交付之後</h1>
      <p class="lede">每次「套用」都會留下一筆交付紀錄：驗收條件對應哪些任務與檔案、最近一次的判定與證據。改程式前先看影響，改完用回歸驗收確認舊條件仍成立；問題與技術債都在待辦裡，可以直接交給 Agora。</p></section>
    <div class="repo-bar">
      <label class="field inline"><span>程式庫</span><select id="repoProject">${projectOptions}</select></label>
      <code class="repo-path" title="${esc(v.project.path)}">${esc(v.project.path)}</code>
      ${v.is_repo ? `<span class="repo-head"><b>${esc(v.branch || '（分離的 HEAD）')}</b> @ <code>${esc(short(v.head))}</code></span>` : '<span class="repo-head warn">不是 git repo：無法記錄交付與偵測漂移</span>'}
    </div>
    ${v.imported ? `<p class="notice">從程式庫的 <code>docs/agora/</code> 匯入了 ${v.imported} 筆交付紀錄。</p>` : ''}
    <section class="repo-health" aria-label="健康狀態">
      <div class="stat"><span>驗收條件</span><strong>${h.pass}<small>／${h.criteria}</small></strong><div class="hbar" role="img" aria-label="通過 ${pct}%"><i style="width:${pct}%"></i></div><small>${h.lines} 條功能線的目前條件</small></div>
      <div class="stat${h.fail ? ' bad' : ''}"><span>未通過</span><strong>${h.fail}</strong><small>最近一次判定失敗</small></div>
      <div class="stat${h.unverified ? ' warn' : ''}"><span>沒有證據</span><strong>${h.unverified}</strong><small>無法確認或從未判定</small></div>
      <div class="stat${v.drift.length ? ' warn' : ''}"><span>交付後被改過</span><strong>${v.drift.length}</strong><small>個檔案（內容指紋不同）</small></div>
      <div class="stat"><span>維護待辦</span><strong>${h.open_items}</strong><small>${h.last_check_at ? `最近回歸 ${esc(rel(h.last_check_at))}` : '還沒有回歸驗收'}</small></div>
    </section>
    ${v.drift.length ? `<details class="drift-box"${v.drift.length <= 5 ? ' open' : ''}><summary>${v.drift.length} 個交付過的檔案在交付後被改過——建議回歸驗收</summary><ul>${v.drift.map((f) => `<li><code>${esc(f.path)}</code><span class="muted">${esc(DRIFT[f.state] || f.state)} · <a href="#/d/${esc(f.delivery_id)}">${esc(titleOf(v.deliveries, f.delivery_id))}</a></span></li>`).join('')}</ul></details>` : ''}

    <section class="block" aria-labelledby="backlogTitle"><div class="block-head"><span class="index">Backlog</span><h2 id="backlogTitle">維護待辦</h2><span class="aside">${open.length} 項待處理</span><button class="btn small" type="button" id="reportBtn" aria-expanded="false" aria-controls="reportForm">＋ 回報問題</button></div>
      ${reportForm(v.deliveries)}
      <div class="item-list">${open.length ? open.map(itemRow).join('') : '<div class="empty-state wide">沒有待處理的項目。交付時未通過或沒有證據的條件、審查意見、回歸失敗，以及你回報的問題，都會出現在這裡。</div>'}</div>
      ${closed.length ? `<details class="closed-items"><summary>已完成或不處理（${closed.length}）</summary><div class="item-list">${closed.map(itemRow).join('')}</div></details>` : ''}
    </section>

    <section class="block" aria-labelledby="deliveriesTitle"><div class="block-head"><span class="index">Deliveries</span><h2 id="deliveriesTitle">交付紀錄</h2><span class="aside">依功能線分組；紀錄也在 <code>docs/agora/INDEX.md</code></span></div>
      <div class="line-list">${v.deliveries.length ? lineGroups(v.deliveries).map(lineCard).join('') : '<div class="empty-state wide">還沒有交付紀錄。在專案頁按「套用到資料夾」後，交付就會記錄在這裡，並寫進程式庫的 <code>docs/agora/</code>。</div>'}</div>
    </section>

    <section class="block" aria-labelledby="impactTitle"><div class="block-head"><span class="index">Impact</span><h2 id="impactTitle">影響分析</h2><span class="aside">改一個檔案前，先知道要重驗哪些條件</span></div>
      <form id="impactForm" class="impact-form"><label class="field"><span>檔案或資料夾（相對於程式庫）</span><input id="impactPath" type="text" placeholder="例如 src/acl.rs 或 src/api" value="${esc(saved.impact)}" autocomplete="off" spellcheck="false"></label><button class="btn" type="submit">查詢</button></form>
      <div id="impactResult" aria-live="polite"></div>
    </section>`;
  bindRepo(v);
  if (saved.reportOpen) toggleReport(true);
  if (saved.impact) runImpact(saved.impact);
  if (saved.scroll && refreshing) window.scrollTo({ top: saved.scroll });
}

let refreshing = false;
const titleOf = (ds, id) => ds.find((d) => d.id === id)?.title || id;

function reportForm(deliveries, fixed = null) {
  const options = deliveries.map((d) => `<option value="${esc(d.id)}"${fixed === d.id ? ' selected' : ''}>${esc(d.title)}（${esc(KIND[d.kind])}）</option>`).join('');
  return `<form id="reportForm" class="report-form" hidden>
    <div class="report-grid">
      <label class="field"><span>標題</span><input name="title" maxlength="200" required placeholder="例如：匯出的 CSV 少了表頭"></label>
      <label class="field"><span>類型</span><select name="kind">${['corrective', 'adaptive', 'perfective', 'preventive'].map((k) => `<option value="${k}">${KIND[k]}</option>`).join('')}</select></label>
      ${fixed ? `<input type="hidden" name="delivery_id" value="${esc(fixed)}">` : `<label class="field"><span>相關的交付（選填）</span><select name="delivery_id"><option value="">（不指定）</option>${options}</select></label>`}
    </div>
    <p class="kind-hint" id="kindHint">${esc(KIND_HINT.corrective)}</p>
    <label class="field"><span>說明：症狀、重現步驟、預期結果</span><textarea name="detail" maxlength="8000" rows="4" placeholder="1. 打開…\n2. 按下…\n預期：…　實際：…"></textarea></label>
    <div class="report-grid">
      <label class="field"><span>相關條件（選填）</span><input name="criteria" placeholder="AC1, AC3"></label>
      <label class="field"><span>相關檔案（選填）</span><input name="files" placeholder="src/export.rs, tests/export.rs" spellcheck="false"></label>
    </div>
    <div class="composer-foot"><button class="btn primary" type="submit">加入待辦</button><button class="btn quiet" type="button" data-cancel-report>取消</button><span class="hint">加入後可以按「交給 Agora」，會自動帶入交付的需求、條件與檔案。</span></div>
  </form>`;
}

function itemRow(it) {
  const active = it.status === 'open' || it.status === 'in_progress';
  const actions = [];
  if (it.status === 'open') actions.push(`<button class="btn small primary" type="button" data-start-item="${esc(it.id)}" title="${esc(KIND_HINT[it.kind] || '')}">交給 Agora ↗</button>`);
  if (it.session_id) actions.push(`<a class="btn small quiet" href="#/s/${esc(it.session_id)}">${it.status === 'in_progress' ? '查看進度' : '專案'} ↗</a>`);
  if (it.status === 'open') actions.push(`<button class="btn small quiet" type="button" data-item-status="dismissed" data-item="${esc(it.id)}">不處理</button>`);
  if (!active) actions.push(`<button class="btn small quiet" type="button" data-item-status="open" data-item="${esc(it.id)}">重新打開</button>`);
  return `<article class="m-item m-item-${esc(it.status)}">
    <div class="item-main">
      <div class="item-tags">${kindTag(it.kind)}<span class="src">${esc(SOURCE[it.source] || it.source)}</span>${it.status === 'in_progress' ? '<span class="src live"><i class="dot live"></i>處理中</span>' : ''}${!active ? `<span class="src">${esc(ITEM_STATUS[it.status])}</span>` : ''}</div>
      <h3>${esc(it.title)}</h3>
      ${it.detail && it.detail !== it.title ? `<p class="item-detail">${esc(it.detail)}</p>` : ''}
      <p class="item-meta">${it.criteria.map((c) => `<span class="ac">${esc(c)}</span>`).join('')}${it.files.map((f) => `<code>${esc(f)}</code>`).join('')}${it.delivery_id ? `<a href="#/d/${esc(it.delivery_id)}">交付紀錄 ↗</a>` : ''}${it.note ? `<span class="muted">${esc(it.note)}</span>` : ''}<span class="muted">${esc(rel(it.updated_at))}</span></p>
    </div>
    <div class="item-actions">${actions.join('')}</div>
  </article>`;
}

function lineCard(line) {
  const root = line[0];
  const owner = ownerOf(line);
  const last = line.flatMap((d) => d.checks).sort((a, b) => b.at - a.at)[0];
  const n = owner ? owner.criteria.length : 0;
  const pass = owner ? passCount(owner) : 0;
  const fail = owner ? owner.criteria.filter((c) => c.last?.verdict === 'fail').length : 0;
  return `<article class="line-card${fail ? ' has-fail' : ''}">
    <header><div><a class="line-title" href="#/d/${esc(root.id)}">${esc(root.title)}</a><p class="muted">${line.length > 1 ? `${line.length} 次交付 · ` : ''}最近 ${esc(rel(line[line.length - 1].created_at))}</p></div>
      <div class="line-stat">${n ? `<b>${pass}/${n}</b><span>條件通過</span>` : '<span class="muted">沒有驗收條件</span>'}</div>
      <button class="btn small" type="button" data-recheck="${esc((owner || line[line.length - 1]).id)}" title="對照目前的程式碼重驗這條功能線的條件（唯讀）">回歸驗收</button></header>
    <ol class="line-steps">${line.map((d) => `<li><a href="#/d/${esc(d.id)}">${kindTag(d.kind)}<span class="t">${esc(d.title)}</span></a><span class="muted">${esc(stamp(d.created_at).slice(0, 10))} · <code>${esc(short(d.base_commit))}</code> · ${esc(GRADE[d.grade] || d.grade)}${d.open_issues.length ? ` · ${d.open_issues.length} 個未解決問題` : ''}</span></li>`).join('')}</ol>
    ${last ? `<p class="line-check">最近回歸 ${esc(rel(last.at))}：${last.unusable ? '審查回覆無法採用' : `${last.pass} 通過${last.fail ? ` · <b class="bad-text">${last.fail} 未通過</b>` : ''}${last.unverified ? ` · ${last.unverified} 無法確認` : ''}`}${last.verify_ok === false ? ' · 驗證指令失敗' : ''} · <a href="#/s/${esc(last.session_id)}">紀錄 ↗</a></p>` : ''}
  </article>`;
}

async function runImpact(path) {
  const box = $('#impactResult');
  if (!box) return;
  store.set('impactPath', path);
  if (!path.trim()) { box.innerHTML = ''; return; }
  try {
    const r = await api(`/api/projects/${encodeURIComponent(S.projectId)}/impact?path=${encodeURIComponent(path.trim())}`);
    box.innerHTML = r.hits.length
      ? `<ul class="impact-list">${r.hits.map((h) => `<li><a href="#/d/${esc(h.delivery_id)}">${esc(h.title)}</a><span>${h.criteria.length ? `要重驗 ${h.criteria.map((c) => `<span class="ac">${esc(c)}</span>`).join('')}` : '<span class="muted">沒有對應的條件</span>'}${h.tasks.length ? `<span class="muted">任務 ${esc(h.tasks.join('、'))}</span>` : ''}${h.changed ? '<span class="muted">這次交付改過它</span>' : ''}</span></li>`).join('')}</ul>`
      : `<p class="muted">沒有交付紀錄涉及 <code>${esc(path)}</code>。</p>`;
  } catch (e) { box.innerHTML = `<p class="muted">查詢失敗：${esc(e.message)}</p>`; }
}

function toggleReport(open) {
  const f = $('#reportForm');
  const b = $('#reportBtn');
  if (!f) return;
  f.hidden = !open;
  b?.setAttribute('aria-expanded', String(open));
  if (open) f.querySelector('input[name="title"]')?.focus();
}

function bindReport(onDone) {
  const f = $('#reportForm');
  if (!f) return;
  const el = f.elements;
  el.kind.addEventListener('change', () => { $('#kindHint').textContent = KIND_HINT[el.kind.value] || ''; });
  f.querySelector('[data-cancel-report]').addEventListener('click', () => toggleReport(false));
  f.addEventListener('submit', async (e) => {
    e.preventDefault();
    const list = (s) => s.split(/[,，、\s]+/).map((x) => x.trim()).filter(Boolean);
    const body = { title: el.title.value.trim(), detail: el.detail.value.trim(), kind: el.kind.value, criteria: list(el.criteria.value).map((x) => (/^\d+$/.test(x) ? `AC${x}` : x.toUpperCase())), files: list(el.files.value) };
    if (el.delivery_id.value) body.delivery_id = el.delivery_id.value;
    const button = f.querySelector('button[type="submit"]');
    button.disabled = true;
    try { await api(`/api/projects/${encodeURIComponent(S.projectId)}/items`, { method: 'POST', body }); toast('已加入維護待辦'); f.reset(); toggleReport(false); onDone(); }
    catch (err) { toast(err.message, true); }
    finally { button.disabled = false; }
  });
}

function bindActions(onChange) {
  $$('[data-start-item]').forEach((b) => b.addEventListener('click', async () => {
    b.disabled = true;
    try {
      const r = await api(`/api/items/${encodeURIComponent(b.dataset.startItem)}/start`, { method: 'POST', body: {} });
      (r.notes || []).forEach((n) => toast(n));
      location.hash = `#/s/${r.session.id}`;
    } catch (e) { toast(e.message, true); b.disabled = false; }
  }));
  $$('[data-item-status]').forEach((b) => b.addEventListener('click', async () => {
    b.disabled = true;
    try { await api(`/api/items/${encodeURIComponent(b.dataset.item)}`, { method: 'POST', body: { status: b.dataset.itemStatus } }); onChange(); }
    catch (e) { toast(e.message, true); b.disabled = false; }
  }));
  $$('[data-recheck]').forEach((b) => b.addEventListener('click', async () => {
    b.disabled = true;
    try { const s = await api(`/api/deliveries/${encodeURIComponent(b.dataset.recheck)}/recheck`, { method: 'POST', body: {} }); location.hash = `#/s/${s.id}`; }
    catch (e) { toast(e.message, true); b.disabled = false; }
  }));
}

function bindRepo() {
  $('#repoProject').addEventListener('change', (e) => { S.projectId = e.target.value; store.set('project', S.projectId); renderRepo(); });
  $('#reportBtn').addEventListener('click', () => toggleReport($('#reportForm').hidden));
  bindReport(() => renderRepo());
  bindActions(() => renderRepo());
  $('#impactForm').addEventListener('submit', (e) => { e.preventDefault(); runImpact($('#impactPath').value); });
}

// ------------------------------------------------------------------ 交付詳情

export async function renderDelivery(id) {
  current = { kind: 'delivery', id };
  let v;
  try { v = await api(`/api/deliveries/${encodeURIComponent(id)}`); }
  catch (e) { view().innerHTML = `<section class="hero"><h1 class="display zh">找不到交付紀錄</h1><p class="lede">${esc(e.message)}</p><a class="btn" href="#/repo">返回程式庫維護</a></section>`; return; }
  if (current?.id !== id) return;
  const d = v.delivery;
  S.projectId = d.project_id;
  const owner = v.lineage.find((x) => x.id === v.contract_owner) || null;
  const contract = owner || d;
  const drifted = new Map(v.drift.map((f) => [f.path, f]));
  const open = v.items.filter((i) => i.status === 'open' || i.status === 'in_progress');
  const lineChecks = v.lineage.flatMap((x) => x.checks.map((c) => ({ ...c, title: x.title }))).sort((a, b) => b.at - a.at);
  view().innerHTML = `<header class="delivery-head"><a class="back" href="#/repo">← 程式庫維護</a>
      <p class="eyebrow">${esc(KIND[d.kind])} · ${esc(v.project.name)} · ${esc(stamp(d.created_at))}${d.base_commit ? ` · 基準 ${esc(short(d.base_commit))}` : ''}</p>
      <h1 class="display zh">${esc(d.title)}</h1>
      ${d.headline ? `<p class="lede">${esc(d.headline)}<span class="d-grade"> · 證據等級：${esc(GRADE[d.grade] || d.grade)}</span></p>` : ''}
      <div class="toolbar">
        <button class="btn primary" type="button" data-recheck="${esc(contract.id)}">回歸驗收 ↗</button>
        <button class="btn" type="button" data-change="perfective">延伸功能</button>
        <button class="btn" type="button" data-change="preventive">重構／還債</button>
        <button class="btn" type="button" data-change="corrective">修正問題</button>
        <span class="spacer"></span>
        <a class="btn quiet small" href="#/s/${esc(d.session_id)}">原始專案 ↗</a>
      </div>
      <form id="changeForm" class="change-form" hidden><input type="hidden" name="kind" value="perfective">
        <p class="kind-hint" id="changeHint"></p>
        <label class="field"><span id="changeLabel">要做的事</span><textarea name="prompt" rows="4" maxlength="8000" required></textarea></label>
        <div class="composer-foot"><button class="btn primary" type="submit">開始 ↗</button><button class="btn quiet" type="button" data-cancel-change>取消</button><span class="hint">會自動帶入這筆交付的需求文件、驗收條件與改過的檔案。</span></div>
      </form>
      <dl class="delivery-facts">
        ${contract.doc ? `<div><dt>需求與設計</dt><dd><code>${esc(contract.doc)}</code></dd></div>` : ''}
        <div><dt>交付紀錄</dt><dd><code>docs/agora/${esc(d.session_id)}/delivery.json</code></dd></div>
        <div><dt>驗證指令</dt><dd>${d.verify_command ? `<code>${esc(d.verify_command)}</code>` : '<span class="muted">沒有</span>'}</dd></div>
      </dl>
    </header>

    <section class="block" aria-labelledby="matrixTitle"><div class="block-head"><span class="index">Traceability</span><h2 id="matrixTitle">追溯矩陣</h2><span class="aside">${owner && owner.id !== d.id ? `這條功能線目前的條件來自「${esc(owner.title)}」` : '需求 → 條件 → 任務 → 檔案 → 證據'}</span></div>
      ${contract.criteria.length ? `<div class="table-wrap"><table class="matrix"><thead><tr><th>條件</th><th>內容</th><th>驗證方式</th><th>任務</th><th>檔案</th><th>最近結果</th></tr></thead><tbody>${contract.criteria.map((c) => `<tr class="${c.last?.verdict === 'fail' ? 'row-fail' : ''}">
          <th scope="row">${esc(c.id)}</th><td>${esc(c.text)}</td><td>${c.verification ? esc(c.verification) : '<span class="muted">—</span>'}</td>
          <td>${c.tasks.length ? esc(c.tasks.join('、')) : '<span class="muted">—</span>'}</td>
          <td>${c.files.length ? c.files.map((f) => `<code${drifted.has(f) ? ' class="drifted" title="交付後被改過"' : ''}>${esc(f)}</code>`).join(' ') : '<span class="muted">—</span>'}</td>
          <td>${verdictBadge(c.last)}${c.last ? `<small>${esc(c.last.source === 'recheck' ? '回歸' : '驗收')} · ${esc(rel(c.last.at))}</small>${c.last.evidence ? `<small class="evidence">${esc(c.last.evidence)}</small>` : ''}` : ''}</td></tr>`).join('')}</tbody></table></div>`
        : '<p class="muted">這筆交付沒有驗收條件（例如「小修改」）。回歸驗收只會跑驗證指令；要建立條件，請用「延伸功能」或「重構」交給 Agent 團隊。</p>'}
    </section>

    ${open.length ? `<section class="block"><div class="block-head"><span class="index">Backlog</span><h2>這條功能線的待辦</h2></div><div class="item-list">${open.map(itemRow).join('')}</div></section>` : ''}

    <section class="block delivery-cols">
      <div><div class="block-head"><span class="index">Files</span><h2>改過的檔案</h2><span class="aside">${d.files.length} 個</span></div>
        ${d.files.length ? `<ul class="file-list">${d.files.map((f) => `<li><code>${esc(f.path)}</code>${drifted.has(f.path) ? `<span class="drift-tag">${esc(DRIFT[drifted.get(f.path).state])}</span>` : ''}${f.hash ? '' : '<span class="muted">（這次刪除）</span>'}</li>`).join('')}</ul>` : '<p class="muted">沒有程式檔案變更。</p>'}
        ${d.tasks.length ? `<h3 class="sub">任務</h3><ul class="task-list">${d.tasks.map((t) => `<li><b>${esc(t.id)}</b> ${esc(t.title)}<span class="muted">${esc(t.owner)}${t.files.length ? ` · ${esc(t.files.join('、'))}` : ''}</span></li>`).join('')}</ul>` : ''}
        ${d.open_issues.length ? `<h3 class="sub">交付時留下的問題</h3><ul class="issue-list">${d.open_issues.map((x) => `<li>${esc(x)}</li>`).join('')}</ul>` : ''}
      </div>
      <div><div class="block-head"><span class="index">History</span><h2>功能線歷史</h2></div>
        <ol class="history">${v.lineage.map((x) => `<li class="${x.id === d.id ? 'here' : ''}"><a href="#/d/${esc(x.id)}">${kindTag(x.kind)} ${esc(x.title)}</a><span class="muted">${esc(stamp(x.created_at).slice(0, 16))} · ${x.criteria.length ? `${passCount(x)}/${x.criteria.length} 條件` : '沒有條件'} · ${esc(GRADE[x.grade] || x.grade)}</span></li>`).join('')}</ol>
        <h3 class="sub">回歸驗收紀錄</h3>
        ${lineChecks.length ? `<ul class="check-list">${lineChecks.slice(0, 12).map((c) => `<li><a href="#/s/${esc(c.session_id)}">${esc(stamp(c.at).slice(0, 16))}</a><span>${c.unusable ? '審查回覆無法採用' : `${c.pass} 通過${c.fail ? ` · <b class="bad-text">${c.fail} 未通過</b>` : ''}${c.unverified ? ` · ${c.unverified} 無法確認` : ''}`}${c.verify_ok === false ? ' · 驗證失敗' : c.verify_ok ? ' · 驗證通過' : ''}</span></li>`).join('')}</ul>` : '<p class="muted">還沒有回歸驗收。</p>'}
      </div>
    </section>`;
  bindActions(() => renderDelivery(id));
  const form = $('#changeForm');
  const labels = { perfective: '要延伸的功能', preventive: '要重構或補強的範圍', corrective: '問題：症狀、重現步驟、預期結果', adaptive: '環境的改變' };
  $$('[data-change]').forEach((b) => b.addEventListener('click', () => {
    form.hidden = false;
    form.elements.kind.value = b.dataset.change;
    $('#changeHint').textContent = `${KIND[b.dataset.change]}：${KIND_HINT[b.dataset.change]}`;
    $('#changeLabel').textContent = labels[b.dataset.change];
    form.elements.prompt.focus();
  }));
  form.querySelector('[data-cancel-change]').addEventListener('click', () => { form.hidden = true; });
  form.addEventListener('submit', async (e) => {
    e.preventDefault();
    const button = form.querySelector('button[type="submit"]');
    button.disabled = true;
    try {
      const r = await api(`/api/deliveries/${encodeURIComponent(id)}/change`, { method: 'POST', body: { kind: form.elements.kind.value, prompt: form.elements.prompt.value } });
      (r.notes || []).forEach((n) => toast(n));
      location.hash = `#/s/${r.session.id}`;
    } catch (err) { toast(err.message, true); button.disabled = false; }
  });
}

/** Live refresh: a project's deliveries or backlog changed (`maintenance` on the global stream). */
export function onMaintenanceEvent(ev) {
  if (!current || refreshQueued) return;
  const hash = location.hash || '';
  if (current.kind === 'repo' && !hash.startsWith('#/repo')) return;
  if (current.kind === 'delivery' && !hash.startsWith(`#/d/${current.id}`)) return;
  if (current.kind === 'repo' && ev.project_id !== S.projectId) return;
  refreshQueued = true;
  setTimeout(async () => {
    refreshQueued = false;
    refreshing = true;
    try {
      if (current?.kind === 'repo') await renderRepo();
      else if (current?.kind === 'delivery') {
        const y = window.scrollY;
        await renderDelivery(current.id);
        window.scrollTo({ top: y });
      }
    } finally { refreshing = false; }
  }, 250);
}

export function leaveMaintenance() { current = null; }

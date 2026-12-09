// Session view (v0.3): outcome first, discussion folded by round with one-line summaries,
// phase index in the rail, approval gate as "plan document + sticky decision column",
// secondary actions under 更多. Live over SSE. See docs/design/2026-11-16-ui-v0.3.
import { $, $$, api, copyText, dur, esc, nextFrame, num, pad2, stamp, toast } from './util.js';
import { GRADE, md, inline } from './md.js';
import { S, MODES, ROLE_ZH, STATUS_ZH, FAMILY, WORKSHOP_STEPS, saveComposer, chip } from './state.js';
import { voiceButton, bindVoice } from './voice.js';
import { announce } from './attention.js';
import { loadTeamInfo } from './team.js';
import { reviewHtml, skillTagsHtml } from './review.js';

const view = () => $('#view');
const live = (r) => r && (r.status === 'running' || r.status === 'awaiting_approval');
const PARALLEL_ROLES = ['planner', 'critic', 'panelist', 'proponent', 'opponent', 'judge'];
let headObserver = null;

document.addEventListener('click', (e) => {
  $$('.more-menu[open]').forEach((m) => { if (!m.contains(e.target) || e.target.closest('.menu')) m.open = false; });
});
document.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape') return;
  const m = document.querySelector('.more-menu[open]');
  if (m) { m.open = false; m.querySelector('summary')?.focus(); }
});

export function closeStream() {
  if (S.es) { S.es.close(); S.es = null; }
  if (headObserver) { headObserver.disconnect(); headObserver = null; watchedTitle = null; }
}

export async function renderSession(id) {
  S.rec = null;
  S.issueNextAt = null; // the 議題 may have changed since (turned into a 專案): read it again
  S.expanded = new Set();
  S.diff = null;
  S.planEdit = null;
  S.phaseOpen = new Map(); // round → open, only where the user overrode the default
  S.gateUi = { reviseOpen: false, reviseText: '', verify: null, comments: [] };
  S.planTab = 'preview';
  S.memLine = null;
  S.discoveryAnswers = {};
  S.followup = {};
  S.followupOther = '';
  S.stageWorkflowTitle = null;
  view().innerHTML = `<div id="sHead" class="session-head"><a class="back" href="#/sessions">← 專案</a><h1 id="sTitle" tabindex="-1">載入中…</h1></div>
    <div id="sSticky" class="session-sticky" hidden aria-hidden="true"></div>
    <div id="sStepper"></div>
    <div id="sGate"></div>
    <div id="sVerdict"></div>
    <div id="sWorkspace"></div>
    <div id="sReview"></div>
    <div id="sPlanBox"></div>
    <div class="session-body">
      <aside class="rail" id="sRail" aria-label="專案概況"></aside>
      <div class="timeline-wrap">
        <div class="timeline-tools" id="sTools"></div>
        <div class="timeline" id="sTimeline"></div>
      </div>
    </div>
    <form class="interject" id="sInterject" hidden>
      <label class="field" style="flex:1"><span>插話（下一則發言起生效）</span><textarea name="text" id="interjectText" placeholder="補充條件、指出方向、要求聚焦……"></textarea></label>
      <div class="toolbar">${voiceButton('interjectText')}<button class="btn" type="submit">送出</button></div>
    </form>`;
  bindVoice(view());
  $('#sInterject').addEventListener('submit', async (e) => {
    e.preventDefault();
    const ta = e.target.text;
    if (!ta.value.trim()) return;
    try { await api(`/api/sessions/${encodeURIComponent(id)}/interject`, { method: 'POST', body: { text: ta.value } }); ta.value = ''; toast('已送出，下一則發言會看到'); }
    catch (err) { toast(err.message, true); }
  });
  try {
    const rec = await api(`/api/sessions/${encodeURIComponent(id)}`);
    if (rec.spec.stage) {
      const [info, workflow] = await Promise.all([loadTeamInfo(), api(`/api/workflows/${encodeURIComponent(rec.spec.stage.workflow_id)}`)]);
      S.teamInfo = info;
      S.stageWorkflowTitle = workflow.title || rec.spec.stage.workflow_id;
    }
    S.rec = rec;
    paintSession();
  } catch { /* the session stream reports the authoritative loading error */ }
  openStream(id);
}

function openStream(id) {
  closeStream();
  const es = new EventSource(`/api/sessions/${encodeURIComponent(id)}/events`);
  S.es = es;
  es.onmessage = (m) => { let ev; try { ev = JSON.parse(m.data); } catch { return; } applyEvent(ev, id); };
  es.onerror = async () => {
    if (S.es !== es) return;
    if (S.rec && !live(S.rec)) { closeStream(); return; }
    try { const r = await api(`/api/sessions/${encodeURIComponent(id)}`); if (S.route.includes(id)) { S.rec = r; paintSession(); } }
    catch (e) { if (!S.rec) $('#sHead').innerHTML = `<a class="back" href="#/sessions">← 專案</a><p class="lede">${esc(e.message)}</p>`; closeStream(); }
  };
}

// ------------------------------------------------------------------ scheduling

// One queued frame serves both kinds of request. A full repaint asked for while a turn-only
// repaint is already queued *upgrades* that frame — it is never dropped. (Before v0.4 both
// shared one boolean, so the last delta's turn-only frame swallowed the `plan`/`phase`/`status`
// repaint that followed in the same frame: the approval gate stayed empty — lessons/0012.)
let frameQueued = false;
let fullPending = false;
const dirtyTurns = new Set();
// nextFrame (util.js): rAF with a timer fallback, because rAF does not fire while the page is
// hidden (background tab, minimized desktop window; lessons/0005).
function flushFrame() {
  frameQueued = false;
  if (fullPending) {
    fullPending = false;
    dirtyTurns.clear();
    paintSession();
    return;
  }
  const stick = nearBottom();
  for (const i of dirtyTurns) {
    const el = document.getElementById(`turn-${i}`);
    const t = S.rec?.turns[i];
    if (el && t) {
      el.outerHTML = turnHtml(t);
      const mini = document.getElementById(`mini-${i}`);
      if (mini) mini.outerHTML = miniHtml(t);
    } else { dirtyTurns.clear(); paintSession(); return; }
  }
  dirtyTurns.clear();
  if (stick) window.scrollTo({ top: document.body.scrollHeight });
}
function schedulePaint() {
  fullPending = true;
  if (frameQueued) return;
  frameQueued = true;
  nextFrame(flushFrame);
}
function scheduleTurn(idx) {
  dirtyTurns.add(idx);
  if (frameQueued) return;
  frameQueued = true;
  nextFrame(flushFrame);
}
const nearBottom = () => window.innerHeight + window.scrollY >= document.body.scrollHeight - 160;

export function applyEvent(ev, id) {
  // Ring buffer of recent event types — `window.__agora.evlog` when debugging the live view.
  (S.evlog ||= []).push(`${ev.type}${ev.status ? ':' + ev.status : ''}${ev.phase ? ':' + ev.phase : ''}`);
  if (S.evlog.length > 300) S.evlog.splice(0, 100);
  if (ev.type === 'quota') return; // handled by the global stream
  if (ev.type === 'snapshot') { S.rec = ev.session; paintSession(); return; }
  const r = S.rec;
  if (!r || (ev.session_id && ev.session_id !== r.id)) return;
  switch (ev.type) {
    case 'turn_started':
    case 'turn_ended':
      r.turns[ev.turn.index] = ev.turn;
      schedulePaint();
      break;
    case 'delta': {
      const t = r.turns[ev.index];
      if (!t || ev.seq <= t.delta_seq) return;
      t.text += ev.text;
      t.delta_seq = ev.seq;
      scheduleTurn(ev.index);
      break;
    }
    case 'tool': {
      const t = r.turns[ev.index];
      if (t) { t.tools.push(ev.note); scheduleTurn(ev.index); }
      break;
    }
    case 'note': r.notes.push(ev.note); schedulePaint(); break;
    case 'interjection': r.interjections.push(ev.interjection); schedulePaint(); break;
    case 'verify': r.verify_runs.push(ev.run); schedulePaint(); break;
    case 'verdict': r.verdict = ev.verdict; schedulePaint(); break;
    case 'phase':
      r.phase = ev.phase;
      if (r.status === 'running' && ev.phase) announce(`進入「${ev.phase}」階段`, `${r.id}:phase:${ev.phase}:${r.turns.length}`);
      schedulePaint();
      break;
    case 'plan': r.plan = ev.plan; if (!r.plan.approved) { S.planEdit = null; S.planTab = 'preview'; } schedulePaint(); break;
    case 'workspace': r.workspace = ev.workspace; S.diff = null; schedulePaint(); break;
    case 'status':
      r.status = ev.status; r.error = ev.error; r.updated_at = Date.now();
      if (!live(r)) r.phase = null;
      announce(ev.status === 'awaiting_approval' ? `方案已整理好，等你核准：${r.title}` : `專案${STATUS_ZH[ev.status] || ev.status}：${r.title}`, `${r.id}:${ev.status}`);
      schedulePaint();
      if (!live(r)) setTimeout(closeStream, 300);
      break;
    case 'lagged':
      api(`/api/sessions/${encodeURIComponent(id)}`).then((x) => { S.rec = x; paintSession(); }).catch(() => {});
      break;
    default: break;
  }
}

// ------------------------------------------------------------------ pieces

/** First real sentence of a turn: skips headings, code fences, tables and the mock prefix. */
function headline(text, max = 90) {
  const lines = String(text || '').split(/\r?\n/).map((l) => l.trim());
  const clean = (l) => l.replace(/^#+\s*/, '').replace(/^(\d+[.)]|[-*+>])\s+/, '')
    .replace(/^[（(]模擬[^)）]*[)）]\s*/, '').replace(/\*\*|`/g, '').trim();
  const usable = (l) => l && !l.startsWith('```') && !l.startsWith('|') && clean(l);
  const line = clean(lines.find((l) => usable(l) && !l.startsWith('#')) || lines.find(usable) || '');
  return line.length > max ? line.slice(0, max - 1) + '…' : line;
}

function turnHtml(t) {
  const running = !t.ended_at;
  const long = !running && t.text.length > 2400;
  const collapsed = long && !S.expanded.has(t.index);
  const tools = t.tools.length
    ? `<div class="tools">${t.tools.slice(-6).map((n) => `<span title="${esc(n.name)} ${esc(n.detail)}">${esc(n.name)}${n.detail ? ' · ' + esc(n.detail) : ''}</span>`).join('')}${t.tools.length > 6 ? `<span>＋${t.tools.length - 6}</span>` : ''}</div>`
    : '';
  const state = running ? '<span class="dot live"></span>撰寫中' : t.ok ? esc(dur((t.ended_at || 0) - t.started_at)) : '<span class="dot bad"></span>失敗';
  const u = t.usage;
  const foot = [
    u ? `輸入 ${num(u.input_tokens)}${u.cached_input_tokens ? `（快取 ${num(u.cached_input_tokens)}）` : ''} · 輸出 ${num(u.output_tokens)} tokens` : '',
    t.context_compacted ? '上下文已記憶壓縮' : '',
    t.rerouted_from ? `額度保護：由 ${t.rerouted_from} 改派` : '',
    t.seeded ? '承接自上一個專案' : '',
  ].filter(Boolean);
  const wide = ['synthesizer', 'builder', 'reviewer', 'solo'].includes(t.role) || (t.role === 'judge' && S.rec.turns.filter((x) => x.role === 'judge').length === 1);
  const canFork = !running && t.ok && !live(S.rec);
  return `<article class="turn fam-${t.family}${collapsed ? ' collapsed' : ''}${wide ? ' wide' : ''}${t.seeded ? ' seeded' : ''}" id="turn-${t.index}">
    <header><span class="who">${esc(FAMILY[t.family] || t.family)}</span><span class="role">${esc(ROLE_ZH[t.role] || t.role)}</span>${t.team_roles?.length ? `<span class="team-turn-roles">${t.team_roles.map((id) => S.teamInfo?.roles.find((r) => r.id === id)?.name || id).map(esc).join(' · ')}</span>` : ''}${t.model ? `<span class="model">${esc(t.model)}</span>` : ''}${t.effort ? `<span class="model" title="推理強度">推理 ${esc(t.effort)}</span>` : ''}${skillTagsHtml(t.skills)}<span class="state">${state}</span>
      ${canFork ? `<button class="fork" type="button" data-fork="${t.index}" title="從這則之後分岔出新專案">分岔 ↗</button>` : ''}</header>
    ${tools}
    <div class="body md${running ? ' cursor' : ''}">${t.text ? md(t.text) : running ? '<p class="muted">等待模型回應…</p>' : ''}</div>
    ${t.error ? `<div class="err">${esc(t.error)}</div>` : ''}
    ${long ? `<button class="expand" type="button" data-expand="${t.index}">${collapsed ? '展開全文 ↓' : '收合 ↑'}</button>` : ''}
    ${foot.length ? `<footer>${foot.map(esc).join('<span aria-hidden="true">·</span>')}</footer>` : ''}
  </article>`;
}

/** One line per turn in a folded round: who, role, first sentence, time, tokens. */
/** First sentence of the first real line (。！？, or . ! ? followed by a space). */
function firstSentence(text, max = 80) {
  const line = headline(text, 400);
  const m = line.match(/^(.+?(?:[。！？]|[.!?](?=\s)))/);
  const out = (m ? m[1] : line).trim();
  return out.length > max ? out.slice(0, max - 1) + '…' : out;
}

/** One line per turn in a folded round: who · role, first sentence, model · time · tokens. */
function miniHtml(t) {
  const running = !t.ended_at;
  const u = t.usage;
  const text = running ? (t.text ? firstSentence(t.text) : '等待模型回應…') : !t.ok ? `失敗：${t.error || '沒有回應'}` : firstSentence(t.text) || '（沒有文字內容）';
  const meta = [t.model, running ? '撰寫中' : dur((t.ended_at || 0) - t.started_at), !running && u ? `${num(u.input_tokens + u.output_tokens)} tokens` : ''].filter(Boolean).join(' · ');
  return `<li class="mini fam-${t.family}${!running && !t.ok ? ' failed' : ''}" id="mini-${t.index}" data-turn="${t.index}"><b>${esc(FAMILY[t.family] || t.family)} · ${esc(ROLE_ZH[t.role] || t.role)}</b><span class="mini-text">${esc(text)}</span><span class="mini-meta">${esc(meta)}</span></li>`;
}

function verifyHtml(v) {
  return `<div class="verify ${v.ok ? 'ok' : 'fail'} wide"><header><span class="dot ${v.ok ? 'ok' : 'bad'}"></span><b>${v.ok ? '驗證通過' : v.timed_out ? '驗證逾時' : '驗證失敗'}</b><code>$ ${esc(v.command)}</code><span class="muted" style="margin-left:auto">exit ${v.exit_code ?? '—'} · ${esc(dur(v.duration_ms))}</span></header>${v.output_tail ? `<details><summary class="muted" style="padding:0 .9rem .6rem;cursor:pointer;font-size:.8rem">輸出尾段</summary><pre>${esc(v.output_tail)}</pre></details>` : ''}</div>`;
}

function roundTitle(r, round, items) {
  const roles = items.filter((x) => x.kind === 'turn').map((x) => x.t.role);
  const seeded = items.every((x) => x.kind === 'turn' && x.t.seeded);
  const pre = seeded ? '承接 · ' : '';
  if (roles.includes('analyst') && !roles.includes('builder')) return `${pre}需求分析`;
  if (roles.includes('architect')) return `${pre}設計與任務分派`;
  if (roles.includes('planner')) return `${pre}獨立提案`;
  if (roles.includes('critic')) return roles.length === 1 ? `${pre}紅隊審視` : `${pre}互評`;
  if (roles.includes('synthesizer')) return r.spec.mode === 'workshop' ? `${pre}整合方案` : `${pre}總結`;
  if (roles.includes('judge')) return `${pre}裁決`;
  if (roles.includes('builder') || roles.includes('reviewer')) return `${pre}實作與審查`;
  if (r.spec.mode === 'solo') return `${pre}回答`;
  if (r.spec.mode === 'debate') return `${pre}${round === 1 ? '開場陳述' : '反駁'}`;
  return `${pre}${round === 1 ? '獨立發言' : '回應'}`;
}

const DELIVER_STEPS = ['需求分析', '設計與分派', '等待核准', '分工實作', '驗證', '驗收'];

function stepperHtml(r) {
  if (r.spec.mode !== 'workshop') return '';
  const stage = r.spec.stage;
  let steps = r.spec.deliver ? DELIVER_STEPS.slice() : WORKSHOP_STEPS.slice();
  if (r.spec.plan_only && !r.spec.deliver) steps = steps.slice(0, 4);
  // A team stage (v0.5) has its own phases: producers → (integrator) → the gate.
  if (stage) steps = stage.integrator ? ['團隊產出', '審查與整合', '等待核准'] : ['團隊產出', '等待核准'];
  const phase = r.phase || '';
  const map = stage
    ? { 修訂方案: stage.integrator ? '審查與整合' : '團隊產出', 已收到決定: '等待核准' }
    : r.spec.deliver
      ? { 設計與任務分派: '設計與分派', 修訂方案: '需求分析', 已收到決定: '等待核准', 修訂實作: '分工實作', 規格審查: '驗收', 品質審查: '驗收', 審查: '驗收' }
      : { 紅隊審視: '整合', 修訂方案: '整合', 已收到決定: '等待核准', 修訂實作: '實作' };
  const key = r.spec.deliver && /^實作/.test(phase) ? '分工實作' : map[phase] || phase;
  const cur = steps.indexOf(key);
  const finished = !live(r);
  const built = r.turns.some((t) => t.role === 'builder');
  const reached = finished ? (stage ? steps.length : built ? steps.length : r.spec.deliver ? 3 : 4) : cur;
  return `<ol class="stepper" aria-label="${stage ? '團隊階段進度' : r.spec.deliver ? '專案進度' : '方案工作坊進度'}">${steps.map((s, i) => {
    const cls = finished ? (i < reached ? 'done' : 'skip') : i < cur ? 'done' : i === cur ? 'now' : '';
    return `<li class="${cls}"${cls === 'now' ? ' aria-current="step"' : ''}><span>${pad2(i + 1)}</span>${esc(s)}</li>`;
  }).join('')}</ol>`;
}

function suggestedVerify(planText) {
  const m = String(planText || '').match(/建議的驗證指令[^\n]*\n+([\s\S]*?)(\n#|$)/);
  if (!m) return '';
  const code = m[1].match(/`([^`\n]+)`/);
  return code ? code[1].trim() : '';
}

// ------------------------------------------------------------------ section comments (F)

const MAX_COMMENTS = 20;
const normHead = (s) => String(s || '').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');

/** Comments written against an older revision are sent as plain feedback, never re-anchored. */
const isStale = (c, p) => c.revision !== p.revision;

function commentsHtml(p) {
  const list = S.gateUi.comments;
  if (!list.length) return '';
  return `<div class="comment-list"><p class="field-label">段落留言（${list.length}）</p><ul>${list.map((c, k) => `<li${isStale(c, p) ? ' class="stale"' : ''}>
      <b>${esc(c.heading)}</b>${isStale(c, p) ? '<span class="stale-note">原段落已變更，會當成一般意見送出</span>' : ''}
      <span class="comment-text">${esc(c.text)}</span>
      <button class="link" type="button" data-del-comment="${k}" aria-label="刪除對「${esc(c.heading)}」的留言">刪除</button></li>`).join('')}</ul></div>`;
}

/**
 * Put one 「對這段留言」 button after each rendered h2/h3 that matches the server's section
 * list (same level, same normalized text, in order). A heading that does not match gets no
 * button — never a comment anchored to the wrong section.
 */
function decorateComments(r) {
  const prev = $('#sGate .plan-preview');
  const p = r.plan;
  if (!prev || !p || prev.dataset.decorated || S.planEdit != null) return;
  prev.dataset.decorated = '1';
  const blocks = p.blocks || [];
  let j = 0;
  for (const h of $$('h2, h3', prev)) {
    const level = Number(h.tagName[1]);
    const k = blocks.findIndex((b, idx) => idx >= j && b.level === level && normHead(b.heading) === normHead(h.textContent));
    if (k < 0) continue;
    j = k + 1;
    const b = blocks[k];
    const full = S.gateUi.comments.length >= MAX_COMMENTS;
    h.insertAdjacentHTML('beforeend', ` <button class="comment-btn" type="button" data-comment="${esc(b.id)}"${full ? ' disabled' : ''} aria-label="對「${esc(b.heading)}」這段留言">留言</button>`);
  }
}

/** First ~200 characters after a heading, as context for the synthesizer. */
function sectionQuote(h) {
  let text = '';
  for (let el = h.nextElementSibling; el && !/^H[1-4]$/.test(el.tagName) && text.length < 200; el = el.nextElementSibling) {
    if (!el.classList.contains('comment-editor')) text += ` ${el.textContent}`;
  }
  return text.replace(/\s+/g, ' ').trim().slice(0, 200);
}

function openCommentEditor(btn) {
  const h = btn.closest('h2, h3');
  if (!h || h.nextElementSibling?.classList.contains('comment-editor')) return;
  const id = btn.dataset.comment;
  h.insertAdjacentHTML('afterend', `<div class="comment-editor" data-for="${esc(id)}">
      <label class="field"><span>對這段的意見</span><textarea maxlength="1000" placeholder="例如：這一步太大，拆成兩步"></textarea></label>
      <div class="toolbar"><button class="btn small primary" type="button" data-add-comment="${esc(id)}">加入留言</button><button class="btn small quiet" type="button" data-cancel-comment="1">取消</button></div>
    </div>`);
  h.nextElementSibling.querySelector('textarea').focus();
}

/** Approval gate: one document scroll, sticky decision column (desktop), ARIA tabs. */
function gateHtml(r) {
  const p = r.plan;
  if (!p || r.status !== 'awaiting_approval') return '';
  const editing = S.planTab === 'edit'; // which tab is shown; S.planEdit holds the user's text
  const verify = p.verify_command || r.spec.verify_command || '';
  const suggested = suggestedVerify(p.text);
  return `<section class="plan-gate" aria-labelledby="gateTitle">
    <div class="top"><span class="eyebrow">Approval · 等你核准</span><span class="status-pill"><span class="dot live"></span>第 ${p.revision + 1} 版方案${p.feedback.length ? ` · 已修訂 ${p.feedback.length} 次` : ''}</span></div>
    <h2 id="gateTitle">${r.spec.stage ? '團隊整理好這個階段的文件了。看過、需要的話改一改，再決定要不要核准。' : r.spec.deliver ? '需求分析與設計文件整理好了：看驗收標準與任務分派，需要的話切到「編輯」直接改，再按核准開始實作。' : '兩個模型討論出來的方案在這裡。看過、需要的話改一改，再決定要不要實作。'}</h2>
    <a class="jump-decide" href="#planActions" data-jump-decide="1">跳到核准決定 ↓</a>
    <div class="plan-layout">
      <div class="plan-document">
        <div class="seg" role="tablist" aria-label="方案檢視方式">
          <button type="button" role="tab" id="tab-preview" aria-controls="panel-plan" aria-selected="${!editing}" tabindex="${editing ? -1 : 0}" data-plan-tab="preview" class="${editing ? '' : 'on'}">預覽</button>
          <button type="button" role="tab" id="tab-edit" aria-controls="panel-plan" aria-selected="${editing}" tabindex="${editing ? 0 : -1}" data-plan-tab="edit" class="${editing ? 'on' : ''}">編輯</button>
        </div>
        <div role="tabpanel" id="panel-plan" aria-labelledby="${editing ? 'tab-edit' : 'tab-preview'}">
          ${editing ? `<label class="sr" for="planText">編輯方案</label><textarea id="planText" class="plan-text">${esc(S.planEdit)}</textarea>` : `<div class="md plan-preview">${md(S.planEdit ?? p.text)}</div>`}
        </div>
      </div>
      <aside class="plan-actions" id="planActions" aria-label="核准決定">
        ${gateQuestionsHtml(r)}
        ${r.spec.plan_only ? '<p class="hint">這個專案只產出方案；核准後就結束，不會實作。</p>' : `<label class="field"><span>驗證指令</span><input type="text" id="planVerify" value="${esc(S.gateUi.verify ?? verify)}" placeholder="${esc(suggested ? `方案建議：${suggested}` : '例如 cargo test')}"><small>強烈建議：有它才可能得到「已確認」</small></label>`}
        <button class="btn primary block" type="button" id="approveBtn" data-magnetic>${approveLabel(r)}</button>
        ${commentsHtml(p)}
        <button class="btn block" type="button" id="reviseToggle" aria-expanded="${S.gateUi.reviseOpen}" aria-controls="reviseBox"${p.revision >= 2 ? ' disabled title="已達修訂上限（2 次）"' : ''}>要求修訂${p.revision >= 2 ? '（已達上限）' : S.gateUi.comments.length ? `（含 ${S.gateUi.comments.length} 則留言）` : ''}</button>
        <div id="reviseBox" class="revise-box"${S.gateUi.reviseOpen ? '' : ' hidden'}>
          <label class="field"><span>要怎麼改？</span><textarea id="reviseText" placeholder="例如：步驟 3 太大，拆成兩步；不要動到 API 介面">${esc(S.gateUi.reviseText)}</textarea></label>
          <div class="toolbar">${voiceButton('reviseText')}<button class="btn small" type="button" id="reviseBtn">送出修訂要求</button></div>
        </div>
        <button class="btn quiet block" type="button" id="rejectBtn">${r.spec.deliver ? '只保留文件，不實作' : '只保留方案，不實作'}</button>
        <p class="hint">${S.planEdit != null && S.planEdit !== p.text ? '你改過方案：核准時會用你改過的版本。' : '可以切到「編輯」直接改方案文字，或在預覽裡「對這段留言」。'}</p>
      </aside>
    </div>
  </section>`;
}

// Questions the document puts to you, as answer boxes (2026-12-02: the analyst's 「需確認」
// rows sat in a table inside the document and were easy to miss). Discovery stages list them
// under 「待你回答的問題」; 交付 documents in the 「假設與待確認問題」 table, where most rows are
// decisions already made (shown folded, still changeable) and a few are marked 「需確認」.
function gateQuestions(r) {
  const lines = String(r.plan?.text || '').split(/\r?\n/);
  const clean = (x) => x.replace(/\*\*|`/g, '').replace(/[【（(]?\s*需確認\s*[】）)]?[:：]?/g, '').trim();
  const items = [];
  lines.forEach((head, start) => {
    // Any 「待…確認」 heading counts: a real analyst put three open questions under its own
    // 「待使用者或環境確認問題」 and none of them got a box (2026-12-07).
    const hm = head.match(/^(#{2,3})\s*(需要你確認|待你回答的問題|假設與待確認問題|待確認問題|待.{1,12}確認)/);
    if (!hm) return;
    const level = hm[1].length;
    const askAll = hm[2] !== '假設與待確認問題' && hm[2] !== '待確認問題';
    const end = lines.findIndex((line, i) => i > start && new RegExp(`^#{1,${level}}\\s`).test(line));
    for (const line of lines.slice(start + 1, end < 0 ? undefined : end)) {
      if (/^\s*\|/.test(line)) {
        const cells = line.trim().replace(/^\||\|$/g, '').split('|').map((c) => c.trim());
        if (cells.every((c) => /^:?-{2,}:?$/.test(c) || !c) || /^問題$/.test(clean(cells[0]))) continue;
        const def = clean(cells[1] || '');
        const needs = askAll || /需確認/.test(line) || !def || /^[?？]$/.test(def);
        items.push({ q: clean(cells[0]), def: /^[?？]$/.test(def) ? '' : def, impact: clean(cells[2] || ''), needs });
        continue;
      }
      const m = line.match(/^\s*(?:\d+[.)、]|[-*])\s*(.+?)\s*$/);
      if (!m || /^無[。.]?$/.test(m[1])) continue;
      // `問題？（預設：答案；選錯的影響：…）`
      let text = m[1];
      let def = '';
      let impact = '';
      const paren = text.match(/[（(]([^（）()]*(?:預設|我的決定|建議)[:：][^（）()]*)[）)]\s*$/);
      if (paren) {
        text = text.slice(0, paren.index);
        for (const part of paren[1].split(/[；;]/)) {
          const kv = part.match(/^\s*(預設|我的決定|建議|選錯的影響|影響)[:：]\s*(.+)$/);
          if (!kv) continue;
          if (/影響/.test(kv[1])) impact = kv[2].trim(); else def = kv[2].trim();
        }
      }
      items.push({ q: clean(text), def, impact, needs: askAll || /需確認|[?？]\s*$/.test(text) });
    }
  });
  return items.filter((x) => x.q).slice(0, 25);
}

function answerInput(x, i) {
  return `<input type="text" data-gate-answer="${i}" value="${esc(S.discoveryAnswers[i] || '')}" placeholder="${esc(x.def ? `留空就照預設：${x.def}` : '請回答')}">`;
}

function gateQuestionsHtml(r) {
  const items = gateQuestions(r);
  if (!items.length) return '';
  const ask = items.map((x, i) => [x, i]).filter(([x]) => x.needs);
  const made = items.map((x, i) => [x, i]).filter(([x]) => !x.needs);
  const askHtml = ask.length ? `<fieldset class="discovery-answers"><legend>需要你回答（${ask.length}）</legend><p>沒回答的照預設做。</p>${ask.map(([x, i]) => `<label class="field"><span>${esc(x.q)}${x.impact ? `<small>選錯的影響：${esc(x.impact)}</small>` : ''}</span>${answerInput(x, i)}</label>`).join('')}</fieldset>` : '';
  const madeHtml = made.length ? `<details class="decided"${ask.length ? '' : ' open'}><summary>我替你決定的（${made.length}）· 不同意就改</summary>${made.map(([x, i]) => `<label class="field"><span>${esc(x.q)} → <b>${esc(x.def)}</b></span>${answerInput(x, i)}</label>`).join('')}</details>` : '';
  return askHtml + madeHtml;
}

function gateAnswers(r) {
  return gateQuestions(r).map((x, i) => ({ ...x, a: (S.discoveryAnswers[i] || '').trim() })).filter((x) => x.a);
}

function approveLabel(r) {
  if (gateAnswers(r).length && r.spec.deliver && r.plan.revision < 2) return '送出回答，更新文件';
  return r.spec.plan_only ? '核准方案' : '核准並開始實作 ↗';
}

function planBoxHtml(r) {
  const p = r.plan;
  if (!p || r.status === 'awaiting_approval') return '';
  return `<details class="plan-box"${!r.verdict && live(r) ? ' open' : ''}><summary><span class="eyebrow">Plan · 方案</span> ${p.approved ? '已核准' : '未核准'}（第 ${p.revision + 1} 版${p.edited ? '，經你修改' : ''}）</summary><div class="md">${md(p.text)}</div>
    ${p.feedback.length ? `<p class="muted">你提出的修訂要求：${p.feedback.map(esc).join('；')}</p>` : ''}</details>`;
}

function workspaceHtml(r) {
  const ws = r.workspace;
  if (!ws) return '';
  const wt = ws.kind === 'worktree';
  const stateZh = { active: wt ? '隔離中' : '已直接修改', applied: '已套用到程式庫', discarded: '已丟棄', handed_off: '已交給接續的專案' }[ws.state];
  const canAct = wt && ws.state === 'active' && !live(r);
  const d = S.diff;
  return `<section class="workspace" aria-label="工作區">
    <div class="top"><span class="eyebrow">Workspace · ${wt ? '隔離工作區' : '程式庫資料夾'}</span><span class="chip">${esc(stateZh)}</span>${ws.branch ? `<code class="muted">${esc(ws.branch)}</code>` : ''}</div>
    <p class="muted" style="margin:0">${wt ? `模型在 <code>${esc(ws.path)}</code> 工作，你的程式庫資料夾在套用前不會被改動。` : '這個專案直接修改程式庫資料夾（不是 git repo 或已關閉隔離）。'}${ws.message ? ' ' + esc(ws.message) : ''}</p>
    <div class="toolbar">
      ${ws.state === 'active' ? `<button class="btn small" type="button" id="diffBtn"${S.diffLoading ? ' disabled aria-busy="true"' : ''}>${S.diffLoading ? '載入 diff 中…' : d ? '重新整理 diff' : '查看 diff'}</button>` : ''}
      ${canAct ? '<button class="btn small primary" type="button" id="applyBtn">套用到程式庫（不 commit）</button><button class="btn small danger" type="button" id="discardBtn">丟棄</button>' : ''}
      ${wt && ws.state === 'active' && live(r) ? '<span class="muted">專案結束後才能套用或丟棄</span>' : ''}
      ${wt && ws.state === 'applied' && r.notes.some((n) => n.text.includes('已建立交付紀錄')) ? `<a class="btn small" href="#/d/d-${esc(r.id.replace(/^s-/, ''))}">交付紀錄與維護 ↗</a>` : ''}
    </div>
    ${d ? diffHtml(d) : ''}
  </section>`;
}

function diffHtml(d) {
  if (d.error) return `<div class="err">${esc(d.error)}</div>`;
  if (!d.files.length) return '<p class="muted">沒有任何變更。</p>';
  const files = d.files.map((f) => `<li><code>${esc(f.path)}</code><span class="add">+${f.added ?? '?'}</span><span class="del">−${f.removed ?? '?'}</span></li>`).join('');
  const lines = d.patch.split('\n').slice(0, 4000).map((l) => {
    const cls = l.startsWith('diff --git') ? 'file' : l.startsWith('@@') ? 'hunk' : l.startsWith('+') && !l.startsWith('+++') ? 'add' : l.startsWith('-') && !l.startsWith('---') ? 'del' : '';
    return `<span class="${cls}">${esc(l)}</span>`;
  }).join('\n');
  return `<div class="diff"><p><b>${d.files.length}</b> 個檔案 · <span class="add">+${d.added}</span> <span class="del">−${d.removed}</span>${d.truncated ? '（內容過長，只顯示前段）' : ''}</p>
    <ul class="diff-files">${files}</ul><details open><summary class="muted">逐行差異</summary><pre class="patch">${lines}</pre></details></div>`;
}

function memoryDefault(r) {
  const v = r.verdict;
  return v.memory_hint || `${r.title}（${MODES[r.spec.mode].zh}）：${v.headline}`;
}

function memoryHtml(r) {
  const v = r.verdict;
  if (!v || live(r)) return '';
  const line = S.memLine ?? memoryDefault(r);
  return `<div class="memory-suggest">
      <label class="field"><span>存入程式庫記憶${v.memory_hint ? (v.memory_hint.startsWith('教訓：') ? '（程式依審查退回又修好的條件擬的，可修改；存了之後相似的任務會帶入）' : '（模型建議，可修改）') : ''}</span><input type="text" id="memLine" maxlength="300" value="${esc(line)}"></label>
      <button class="btn small" type="button" id="rememberBtn">存入程式庫記憶</button>
      <p class="muted mem-preview" id="memPreview">會寫入：- [${esc(stamp(r.created_at).slice(0, 10))}] ${esc(line)}【${esc(GRADE[v.grade].zh)}】</p>
    </div>`;
}

// 接續 (2026-12-02): every condition the team could not settle gets an answer box right under
// the verdict — 要修 (with what to change) or 算通過 — and one button hands the answers back to
// the team, in the same worktree and against the same contract. Before this the page listed
// 「需要你判斷」 and left you to work out where to reply.
function followupItems(r) {
  const contract = r.plan?.contract;
  if (!contract) return [];
  const spec = (r.reviews || []).filter((x) => x.stage === 'spec' && x.contract_sha256 === contract.sha256);
  const accepted = [...spec].reverse().find((x) => x.outcome === 'accepted');
  const ref = accepted || [...spec].reverse().find((x) => (x.verdicts || []).length);
  const byId = new Map((ref?.verdicts || []).map((v) => [v.id, v]));
  return (contract.criteria || []).map((c) => {
    const v = byId.get(c.id);
    return { id: c.id, text: c.text, verdict: v?.verdict || 'none', why: v ? (v.reason || v.evidence || '') : '', fix: v?.fix || '', adopted: !!accepted };
  }).filter((x) => x.verdict !== 'pass' || !x.adopted);
}

function canFollowUp(r) {
  return r.spec.deliver && !live(r) && r.verdict && r.verdict.outcome !== 'approved' && r.workspace?.state === 'active' && r.plan?.contract;
}

function followupHtml(r) {
  if (!canFollowUp(r)) return '';
  const items = followupItems(r);
  const open = items.filter((x) => x.verdict !== 'pass');
  const unadopted = items.filter((x) => x.verdict === 'pass');
  const said = { fail: '審查者：未通過', cannot_verify: '審查者：無法確認', none: '還沒有判定' };
  const row = (x) => {
    const st = S.followup[x.id] || { choice: defaultChoice(x), text: '' };
    return `<fieldset class="followup-row" data-fu="${esc(x.id)}"><legend><code>${esc(x.id)}</code> ${esc(x.text)}</legend>
      <p class="muted">${esc(said[x.verdict] || '')}${x.why ? `：${esc(x.why)}` : ''}${x.adopted ? '' : '（回覆未被採用）'}</p>
      ${x.verdict !== 'pass' ? `<p class="fix-suggest"><b>建議修法</b>${esc(x.fix || (x.why ? '審查者沒有另外寫修法：照上面的理由修正，並補上對應的測試。' : '請執行者依驗收條件補上實作與測試。'))}</p>` : ''}
      <div class="followup-choice"><label class="check"><input type="radio" name="fu-${esc(x.id)}" value="fix"${st.choice === 'fix' ? ' checked' : ''}> 要修</label><label class="check"><input type="radio" name="fu-${esc(x.id)}" value="ok"${st.choice === 'ok' ? ' checked' : ''}> 算通過</label></div>
      <input type="text" data-fu-text="${esc(x.id)}" value="${esc(st.text)}" placeholder="留空就照建議修法；要改做法寫這裡"></fieldset>`;
  };
  return `<section class="followup" aria-labelledby="fuTitle">
    <div class="top"><span class="eyebrow">Your call · 需要你回答</span></div>
    <h2 id="fuTitle">${open.length ? `${open.length} 條驗收條件等你決定` : '審查者的判定沒有被採用，等你確認'}</h2>
    <p class="hint">每條都附了建議修法，預設選「要修」。不同意就改成「算通過」或寫你的做法，再按下面的按鈕：團隊會在同一個工作區、依同一份驗收合約接著修，再重新逐條驗收。</p>
    ${open.map(row).join('')}
    ${unadopted.length ? `<details class="followup-more"><summary>審查者判通過、但回覆沒被採用的（${unadopted.length}）· 有疑問再展開</summary>${unadopted.map(row).join('')}</details>` : ''}
    <label class="field"><span>其他要修的（選填）</span><textarea id="fuOther" rows="2" placeholder="例如：首頁的表格太擠，加上分頁">${esc(S.followupOther)}</textarea></label>
    <div class="toolbar"><button class="btn primary" type="button" id="fuSend">交給團隊繼續修 ↗</button><span class="hint" id="fuHint" aria-live="polite">${followupHint(r)}</span></div>
  </section>`;
}

function followupFeedback(r) {
  const items = followupItems(r);
  const lines = [];
  for (const x of items) {
    const st = S.followup[x.id] || { choice: defaultChoice(x), text: '' };
    const note = (st.text || '').trim();
    if (st.choice === 'fix') lines.push(`${x.id}（${x.text}）：要修。${note ? `使用者的做法：${note}。` : `照建議修法：${x.fix || '依審查理由修正'}。`}${x.why ? `審查者：${x.why}` : ''}`);
    else if (st.choice === 'ok') lines.push(`${x.id}：使用者確認算通過，不用改。${note ? `（${note}）` : ''}`);
    else if (note) lines.push(`${x.id}（${x.text}）：${note}`);
  }
  const other = (S.followupOther || '').trim();
  if (other) lines.push(`其他：${other}`);
  const waived = items.filter((x) => (S.followup[x.id] || { choice: defaultChoice(x) }).choice === 'ok').map((x) => x.id);
  return { text: lines.join('\n'), waived, fixes: lines.some((l) => /要修|其他：/.test(l) || !/算通過/.test(l)) };
}

function defaultChoice(x) {
  return x.verdict === 'fail' || (x.verdict === 'cannot_verify' && x.fix) ? 'fix' : '';
}

function followupHint(r) {
  const f = followupFeedback(r);
  if (!f.text) return '還沒有任何回答。';
  return f.fixes ? '' : '全部算通過：不需要再修，可以直接在下方「套用到程式庫」。';
}

function verdictHtml(v, r) {
  if (!v) return '';
  return `<section class="verdict" aria-label="結論">
      <div class="top"><span class="eyebrow">Verdict · 結論</span><span class="grade ${GRADE[v.grade].cls}" title="${esc(GRADE[v.grade].tip)}">證據等級 · ${GRADE[v.grade].zh}</span></div>
      <h2>${esc(v.headline)}</h2>
      ${v.summary ? `<div class="md">${md(v.summary)}</div>` : ''}
      ${v.open_issues.length ? `<div><p class="eyebrow" style="margin-bottom:.4rem">${{ synthesized: '待驗證事項', judged: '待驗證事項', split: '待驗證事項', planned: '驗收標準' }[v.outcome] || '未解決的問題'}</p><ul>${v.open_issues.map((x) => `<li>${inline(x)}</li>`).join('')}</ul></div>` : ''}
      ${v.outcome === 'acceptance_unverified' ? '<p class="review-next"><b>驗收尚未確認。</b>請查看驗收合約中標示「無法確認」的條件，自行判斷，或補充可執行的驗證方式。</p>' : ''}
      ${v.outcome === 'review_unusable' ? '<p class="review-next"><b>審查結果無法採用。</b>請查看審查紀錄的失敗原因；修正審查環境或確認版本後再重試。</p>' : ''}
      <p class="explain">「${GRADE[v.grade].zh}」：${esc(GRADE[v.grade].tip)}。${v.grade === 'confirmed' ? '' : '要升到「已確認」，需要實際執行驗證指令並通過。'}</p>
      ${r ? memoryHtml(r) : ''}
    </section>`;
}

/** Rounds of the transcript, each a <details> with one-line summaries per turn. */
function groupedRounds(r) {
  const items = [
    ...r.turns.map((t) => ({ kind: 'turn', round: t.round, at: t.started_at, idx: t.index, t })),
    ...r.verify_runs.map((vr, k) => ({ kind: 'verify', round: vr.round, at: vr.started_at, idx: 1000 + k, v: vr })),
  ];
  const rounds = [...new Set(items.map((x) => x.round))].sort((a, b) => a - b);
  return rounds.map((rd) => ({ round: rd, items: items.filter((x) => x.round === rd).sort((a, b) => a.at - b.at || a.idx - b.idx) }));
}

const latestRound = (r) => r.turns.reduce((m, t) => Math.max(m, t.round), 0);
/** Running: only the newest round is open. Awaiting approval / finished: all folded. */
const autoOpen = (r, round) => r.status === 'running' && round === latestRound(r);
function defaultOpen(r, round) {
  return S.phaseOpen.has(round) ? S.phaseOpen.get(round) : autoOpen(r, round);
}

function timelineHtml(r) {
  const groups = groupedRounds(r);
  if (!groups.length) return '<p class="lede">等待第一則發言…</p>';
  return groups.map(({ round, items }) => {
    const open = defaultOpen(r, round);
    const turns = items.filter((x) => x.kind === 'turn');
    const parallel = turns.filter((x) => PARALLEL_ROLES.includes(x.t.role)).length > 1;
    const running = turns.some((x) => !x.t.ended_at);
    const verifies = items.filter((x) => x.kind === 'verify');
    const count = `${turns.length} 則${verifies.length ? ` · 驗證 ${verifies.filter((x) => x.v.ok).length}/${verifies.length}` : ''}`;
    return `<section class="phase${open ? ' open' : ''}" id="phase-${round}" data-round="${round}">
      <h3 class="phase-head"><button type="button" class="phase-toggle" id="phase-${round}-t" aria-expanded="${open}" aria-controls="phase-${round}-body" data-phase="${round}"><span class="phase-title">${pad2(round)} · ${esc(roundTitle(r, round, items))}</span>${running ? '<span class="dot live" aria-hidden="true"></span><span class="sr">進行中</span>' : ''}<span class="sr">，</span><span class="phase-count">${count}</span></button></h3>
      <ul class="minis" aria-label="本輪摘要"${open ? ' hidden' : ''}>${turns.map((x) => miniHtml(x.t)).join('')}</ul>
      <div class="round-items${parallel ? ' pair' : ''}" id="phase-${round}-body"${open ? '' : ' hidden'}>${items.map((x) => (x.kind === 'turn' ? turnHtml(x.t) : verifyHtml(x.v))).join('')}</div>
    </section>`;
  }).join('');
}

function railHtml(r, isLive) {
  const own = r.turns.filter((t) => !t.seeded);
  const usage = own.reduce((a, t) => { if (t.usage) { a.i += t.usage.input_tokens; a.o += t.usage.output_tokens; } return a; }, { i: 0, o: 0 });
  const budgetNote = r.notes.find((n) => /最多 \d+ 次/.test(n.text));
  const budget = budgetNote ? budgetNote.text.match(/最多 (\d+) 次/)[1] : '—';
  const log = [
    ...r.notes.map((n) => ({ at: n.at, cls: n.level, text: n.text })),
    ...r.interjections.map((ij) => ({ at: ij.at, cls: 'user', text: `你插話：${ij.text}${ij.delivered ? '' : '（等待送達）'}` })),
  ].sort((a, b) => a.at - b.at);
  const groups = groupedRounds(r);
  const guards = log.filter((l) => l.cls === 'guard').length;
  const logOpen = S.logOpen ?? window.innerWidth > 980;
  return `<nav class="phase-index" aria-label="階段"><h3>階段</h3><ol>${groups.map(({ round, items }) => `<li><a href="#phase-${round}" data-jump="${round}">${pad2(round)} · ${esc(roundTitle(r, round, items))}</a></li>`).join('') || '<li class="muted">—</li>'}</ol></nav>
    <div><h3>概況</h3>
      <div class="stat"><span>發言</span><b>${own.length} / ${esc(budget)}</b></div>
      <div class="stat"><span>Tokens（輸入／輸出）</span><b>${num(usage.i)} / ${num(usage.o)}</b></div>
      <div class="stat"><span>經過時間</span><b>${esc(dur((isLive ? Date.now() : r.updated_at) - r.created_at))}</b></div>
      ${r.verify_runs.length ? `<div class="stat"><span>驗證</span><b>${r.verify_runs.filter((x) => x.ok).length} / ${r.verify_runs.length} 通過</b></div>` : ''}
    </div>
    <details class="log-box"${logOpen ? ' open' : ''}><summary><h3>過程紀錄 <span class="muted">${log.length}${guards ? ` · 防護 ${guards}` : ''}</span></h3></summary><div class="log">${log.map((l) => `<div class="item ${esc(l.cls)}"><time>${esc(stamp(l.at).slice(11))}</time>${esc(l.text)}</div>`).join('') || '<div class="item">—</div>'}</div></details>`;
}

/** 維護 (v0.8): a fix, extension or regression check links back to the delivery it is about. */
function maintCrumb(r) {
  const KIND = { corrective: '修正', adaptive: '調適', perfective: '改善', preventive: '預防' };
  const target = r.spec.recheck || r.spec.maintenance?.delivery_id;
  if (!target && !r.spec.maintenance) return '';
  const what = r.spec.recheck ? '回歸驗收' : `維護・${KIND[r.spec.maintenance.kind] || ''}`;
  return `<nav class="team-breadcrumb" aria-label="麵包屑"><a href="#/repo">維護</a><span>›</span>${target ? `<a href="#/d/${esc(target)}">交付紀錄</a><span>›</span>` : ''}<span aria-current="page">${esc(what)}</span></nav>`;
}

/** 專案團隊: after a stage is decided, say where the workflow stands and start the next stage. */
function stageNextHtml(r) {
  const stage = r.spec.stage;
  if (!stage || live(r)) return '';
  // The workflow changes when the stage is decided: read it again once per status.
  if (S.stageWorkflowAt !== `${r.id}:${r.status}`) {
    S.stageWorkflowAt = `${r.id}:${r.status}`;
    api(`/api/workflows/${encodeURIComponent(stage.workflow_id)}`).then((w) => { S.stageWorkflow = w; if (S.rec && S.rec.id === r.id) paintSession(); }).catch(() => {});
  }
  const w = S.stageWorkflow;
  if (!w || w.id !== stage.workflow_id) return '';
  const labelOf = (k) => S.teamInfo?.stages.find((s) => s.kind === k)?.label || k;
  const kinds = w.stages.map((s) => s.kind);
  const total = kinds.length;
  const idx = kinds.indexOf(stage.kind);
  const st = w.stages[idx] || {};
  const back = `<a class="btn" href="#/w/${esc(w.id)}">回到工作流</a>`;
  if (w.status === 'done') {
    return `<section class="next-card done"><p class="eyebrow">Next · 下一步</p><h2>五個階段都已核准</h2><p>到工作流的「任務清單」，把每個任務「交給工作坊」才會開始寫程式。</p><div class="toolbar"><a class="btn primary" href="#/w/${esc(w.id)}">查看任務並交給工作坊 ↗</a></div></section>`;
  }
  if (st.status === 'approved' && w.next) {
    const n = kinds.indexOf(w.next) + 1;
    return `<section class="next-card"><p class="eyebrow">Next · 下一步</p><h2>第 ${idx + 1}／${total} 階段「${esc(labelOf(stage.kind))}」已核准</h2><p>專案團隊每個階段只產出文件，五個階段都核准後才交給工作坊寫程式。下一步是第 ${n}／${total} 階段「${esc(labelOf(w.next))}」。要直接寫程式，請改用「專案」頁的「交給 Agent 團隊」。</p><div class="toolbar"><button class="btn primary" type="button" data-start-next="${esc(w.next)}" data-workflow="${esc(w.id)}">開始「${esc(labelOf(w.next))}」↗</button>${back}</div></section>`;
  }
  if (['failed', 'rejected', 'stale'].includes(st.status)) {
    return `<section class="next-card stale"><p class="eyebrow">Next · 下一步</p><h2>「${esc(labelOf(stage.kind))}」沒有完成</h2><p>回到工作流重跑這一階段。</p><div class="toolbar">${back}</div></section>`;
  }
  return '';
}

/** A 議題's discussion (v0.9): once it ends, the next step is turning the idea into a 專案. */
function issueNextHtml(r) {
  if (r.spec.mode !== 'roundtable' || r.spec.stage || live(r)) return '';
  if (S.issueNextAt !== `${r.id}:${r.status}`) {
    S.issueNextAt = `${r.id}:${r.status}`;
    S.issueNext = null;
    api(`/api/issues?project=${encodeURIComponent(r.spec.project_id)}`).then((list) => {
      S.issueNext = list.find((i) => i.discussions.includes(r.id)) || null;
      if (S.issueNext && S.rec && S.rec.id === r.id) paintSession();
    }).catch(() => {});
  }
  const i = S.issueNext;
  if (!i || !i.discussions.includes(r.id)) return '';
  if (i.status === 'promoted') {
    return `<section class="next-card done"><p class="eyebrow">Next · 下一步</p><h2>這個議題已經轉成專案</h2><div class="toolbar">${i.project_session ? `<a class="btn primary" href="#/s/${esc(i.project_session)}">查看專案 ↗</a>` : ''}<a class="btn" href="#/issues">回到議題</a></div></section>`;
  }
  return `<section class="next-card"><p class="eyebrow">Next · 下一步</p><h2>討論結束：要把「${esc(i.title)}」轉成專案嗎？</h2><p>轉成專案會帶著這次討論的結論交給 Agent 團隊：需求分析 → 切片設計 → 你核准 → 實作與測試 → 逐條驗收。還不夠清楚可以再討論一次，或回議題頁先擱置。</p><div class="toolbar"><button class="btn primary" type="button" data-promote-issue="${esc(i.id)}">轉成專案 ↗</button><label class="check"><input type="checkbox" id="promoteAuto"> 全自動（不停下來等核准）</label><a class="btn" href="#/issues">回到議題</a></div></section>`;
}

async function promoteFromSession(b) {
  b.disabled = true;
  try {
    const auto = Boolean($('#promoteAuto')?.checked);
    const res = await api(`/api/issues/${encodeURIComponent(b.dataset.promoteIssue)}/promote`, { method: 'POST', body: { auto_approve: auto } });
    (res.notes || []).forEach((n) => toast(n));
    location.hash = `#/s/${res.session.id}`;
  } catch (e) { toast(e.message, true); b.disabled = false; }
}

async function startNextStage(b) {
  b.disabled = true;
  try {
    const s = await api(`/api/workflows/${encodeURIComponent(b.dataset.workflow)}/stages/${encodeURIComponent(b.dataset.startNext)}/start`, { method: 'POST', body: {} });
    location.hash = `#/s/${s.id}`;
  } catch (e) {
    toast(e.message, true);
    b.disabled = false;
  }
}

function headHtml(r, isLive) {
  const proj = S.projects.find((p) => p.id === r.spec.project_id);
  const m = MODES[r.spec.mode];
  const done = !isLive;
  const status = r.status === 'running' && r.phase ? r.phase : STATUS_ZH[r.status];
  const stage = r.spec.stage;
  const stageName = stage ? S.teamInfo?.stages.find((s) => s.kind === stage.kind)?.label || stage.kind : '';
  return `<a class="back" href="#/sessions">← 專案</a>
    ${stage ? `<nav class="team-breadcrumb" aria-label="麵包屑"><a href="#/team">專案團隊</a><span>›</span><a href="#/w/${esc(stage.workflow_id)}">${esc(S.stageWorkflowTitle || stage.workflow_id)}</a><span>›</span><span aria-current="page">${esc(stageName)}</span></nav>` : ''}
    ${maintCrumb(r)}
    <p class="eyebrow">${r.spec.recheck ? 'Recheck · 回歸驗收' : r.spec.deliver ? 'Project · Agent 團隊' : `${m.en} · ${m.zh}`}${proj ? ' · ' + esc(proj.name) : ''} · ${esc(stamp(r.created_at))}${r.spec.blind ? ' · 盲審' : ''}${r.spec.group_id ? ` · <a href="#/x/${esc(r.spec.group_id)}">同題比較 ↗</a>` : ''}</p>
    <h1 id="sTitle" tabindex="-1">${esc(r.title)}</h1>
    <div class="toolbar">
      <span class="status-pill" id="sStatus" tabindex="-1"><span class="dot ${isLive ? 'live' : r.status === 'done' ? 'ok' : 'bad'}"></span>${esc(status)}</span>
      <div class="chips">${r.spec.participants.map(chip).join('')}</div><span class="spacer"></span>
      ${isLive ? '<button class="btn danger small" type="button" id="cancelBtn">停止</button>' : ''}
      <details class="more-menu"><summary class="btn small quiet" id="moreBtn">更多 ▾</summary><div class="menu">
        ${done && r.verdict ? '<button type="button" id="copyBtn">複製結論</button>' : ''}
        <a href="/api/sessions/${esc(r.id)}/export.md" download>下載 Markdown</a>
        ${done && S.whoami?.local ? `<button type="button" data-export="adr">寫成 ADR</button>${r.status !== 'done' || (r.verdict && r.verdict.grade !== 'confirmed') ? '<button type="button" data-export="lesson">產生 lesson 草稿</button>' : ''}` : ''}
        <button type="button" id="reuseBtn">以此為範本</button>
        ${!isLive && !r.spec.stage ? '<button type="button" id="deleteBtn" class="menu-danger">刪除這個專案紀錄…</button>' : ''}
        ${r.spec.stage ? `<a href="#/w/${esc(r.spec.stage.workflow_id)}">到工作流（刪除整個工作流）</a>` : ''}
      </div></details>
    </div>
    ${r.error ? `<div class="banner bad"><b>專案中止</b><span>${esc(r.error)}</span></div>` : ''}
    <details class="brief"><summary>專案內容${r.spec.verify_command ? ' · 驗證指令 ' + esc(r.spec.verify_command) : ''}${r.spec.access === 'write' ? ' · 可修改檔案' : ''}</summary><pre>${esc(r.spec.prompt)}</pre></details>`;
}

function stickyHtml(r, isLive) {
  const status = r.status === 'running' && r.phase ? r.phase : STATUS_ZH[r.status];
  return `<span class="dot ${isLive ? 'live' : r.status === 'done' ? 'ok' : 'bad'}"></span><b>${esc(r.title)}</b><span class="muted">${esc(status)}</span>
    ${r.status === 'awaiting_approval' ? '<a class="btn small primary" href="#sGate" data-jump-gate="1">前往核准 ↑</a>' : ''}`;
}

// ------------------------------------------------------------------ paint

function focusKey(a) {
  if (!a || a === document.body) return null;
  if (a.id) return `#${CSS.escape(a.id)}`;
  if (a.tagName === 'SUMMARY' && a.parentElement?.id) return `#${CSS.escape(a.parentElement.id)} > summary`;
  const d = Object.entries(a.dataset)[0];
  return d ? `[data-${d[0].replace(/[A-Z]/g, (c) => '-' + c.toLowerCase())}="${CSS.escape(d[1])}"]` : null;
}

/** Replace a region only when its markup changed, keeping focus and an open 更多 menu. */
function swap(el, html) {
  if (!el || el._html === html) return;
  const a = document.activeElement;
  const key = el.contains(a) ? focusKey(a) : null;
  const menuOpen = el.querySelector('.more-menu[open]') != null;
  el.innerHTML = html;
  el._html = html;
  if (menuOpen) { const m = el.querySelector('.more-menu'); if (m) m.open = true; }
  if (key) el.querySelector(key)?.focus({ preventScroll: true });
}

export function paintSession() {
  const r = S.rec;
  if (!r) return;
  const stick = nearBottom() && r.status === 'running';
  const isLive = live(r);
  if (r.status !== 'awaiting_approval') { S.planEdit = null; S.planTab = 'preview'; S.gateUi = { reviseOpen: false, reviseText: '', verify: null, comments: [] }; }

  swap($('#sHead'), headHtml(r, isLive));
  swap($('#sSticky'), stickyHtml(r, isLive));
  swap($('#sStepper'), stepperHtml(r));
  // Never rewrite the gate under the user's cursor while it is still waiting for them.
  const gate = $('#sGate');
  if (!(r.status === 'awaiting_approval' && gate._html && gate.contains(document.activeElement))) swap(gate, gateHtml(r));
  decorateComments(r);
  const vEl = $('#sVerdict');
  if (!(vEl?.querySelector('.followup')?.contains(document.activeElement))) swap(vEl, verdictHtml(r.verdict, r) + followupHtml(r) + stageNextHtml(r) + issueNextHtml(r));
  swap($('#sReview'), reviewHtml(r));
  swap($('#sWorkspace'), workspaceHtml(r));
  swap($('#sPlanBox'), planBoxHtml(r));
  swap($('#sTools'), r.turns.length > 1 ? `<span class="eyebrow">Discussion · 討論過程</span><span class="spacer"></span><button class="btn small quiet" type="button" data-fold="open">展開所有輪次</button><button class="btn small quiet" type="button" data-fold="close">收合所有輪次</button>` : '');
  swap($('#sTimeline'), timelineHtml(r));
  swap($('#sRail'), railHtml(r, isLive));

  const ij = $('#sInterject');
  if (ij) ij.hidden = r.status !== 'running';
  bindSession();
  watchHead();
  // After approve/revise: move focus once the server's new status is on screen, not before.
  if (S.pendingFocus && r.status !== 'awaiting_approval') { S.pendingFocus = false; $('#sStatus')?.focus(); }
  if (stick) window.scrollTo({ top: document.body.scrollHeight });
}

/** Show the slim sticky bar once the title scrolls out of view. */
let watchedTitle = null;
/**
 * Show the slim fixed bar once the title scrolls under the top bar. The head is re-rendered on
 * updates, so re-observe whenever the <h1> element itself changes (a detached node reports
 * "not intersecting" forever).
 */
function watchHead() {
  if (!('IntersectionObserver' in window)) return;
  const h1 = $('#sHead h1');
  const bar = $('#sSticky');
  if (!h1 || !bar || h1 === watchedTitle) return;
  if (headObserver) headObserver.disconnect();
  watchedTitle = h1;
  const top = $('.topbar')?.offsetHeight || 0;
  headObserver = new IntersectionObserver(([e]) => {
    const show = !e.isIntersecting && e.boundingClientRect.top < top;
    bar.hidden = !show;
    bar.setAttribute('aria-hidden', String(!show));
  }, { rootMargin: `-${top}px 0px 0px 0px` });
  headObserver.observe(h1);
}

async function loadDiff() {
  S.diffLoading = true;
  swap($('#sWorkspace'), workspaceHtml(S.rec));
  try { S.diff = await api(`/api/sessions/${encodeURIComponent(S.rec.id)}/diff`); }
  catch (e) { S.diff = { error: e.message, files: [] }; }
  S.diffLoading = false;
  swap($('#sWorkspace'), workspaceHtml(S.rec));
  bindSession();
}

const motion = () => (matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth');

/** Open/close one round in place; remember it only when it differs from the automatic rule. */
function setPhaseOpen(round, open) {
  round = Number(round);
  const sec = document.getElementById(`phase-${round}`);
  if (!sec) return;
  sec.classList.toggle('open', open);
  sec.querySelector('.phase-toggle')?.setAttribute('aria-expanded', String(open));
  const minis = sec.querySelector('.minis');
  if (minis) minis.hidden = open;
  const body = sec.querySelector('.round-items');
  if (body) body.hidden = !open;
  if (open === autoOpen(S.rec, round)) S.phaseOpen.delete(round); else S.phaseOpen.set(round, open);
  $('#sTimeline')._html = null; // the DOM no longer matches the cached markup
}

function openPhase(round) {
  const el = document.getElementById(`phase-${round}`);
  if (!el) return;
  setPhaseOpen(round, true);
  el.scrollIntoView({ behavior: motion(), block: 'start' });
  el.querySelector('.phase-toggle')?.focus({ preventScroll: true });
}

// Voice buttons are delegated once on the view root (renderSession); never rebind here.
function repaintGate(r) {
  const gate = $('#sGate');
  gate.innerHTML = gate._html = gateHtml(r);
  decorateComments(r);
  bindSession();
}

function bindSession() {
  const r = S.rec;
  const id = r.id;
  const on = (sel, fn) => { const el = $(sel); if (el) el.onclick = fn; };
  on('#deleteBtn', async () => {
    const r = S.rec;
    const ws = r.workspace;
    const pending = ws && ws.kind === 'worktree' && ws.state === 'active';
    if (!confirm(`刪除專案「${r.title}」？\n\n會刪除 Agora 裡這個專案的紀錄（發言、方案、結論）。${pending ? '\n隔離工作區還沒套用，裡面的變更會一起丟棄。' : ''}\n已套用到資料夾的檔案、交付紀錄都不受影響。\n這個動作無法復原。`)) return;
    try { await api(`/api/sessions/${encodeURIComponent(r.id)}`, { method: 'DELETE' }); toast('已刪除專案紀錄'); location.hash = '#/sessions'; }
    catch (e) { toast(e.message, true); }
  });
  $$('[data-start-next]', view()).forEach((b) => { b.onclick = () => startNextStage(b); });
  $$('[data-promote-issue]', view()).forEach((b) => { b.onclick = () => promoteFromSession(b); });
  on('#cancelBtn', async () => { if (!confirm('停止這個專案？進行中的 CLI 會被終止。')) return; try { await api(`/api/sessions/${encodeURIComponent(id)}/cancel`, { method: 'POST', body: {} }); } catch (e) { toast(e.message, true); } });
  const mem = $('#memLine');
  if (mem) mem.oninput = () => {
    S.memLine = mem.value;
    const pv = $('#memPreview');
    if (pv) pv.textContent = `會寫入：- [${stamp(r.created_at).slice(0, 10)}] ${mem.value.replace(/\s+/g, ' ').trim()}【${GRADE[r.verdict.grade].zh}】`;
  };
  on('#rememberBtn', async () => {
    const line = ($('#memLine')?.value || '').replace(/\s+/g, ' ').trim();
    if (!line) { toast('要存入的句子是空的', true); $('#memLine')?.focus(); return; }
    try {
      const p = await api(`/api/sessions/${encodeURIComponent(id)}/remember`, { method: 'POST', body: { line } });
      S.projects = S.projects.map((x) => (x.id === p.id ? p : x));
      toast('已加入程式庫記憶，之後的專案都會帶入');
    } catch (e) { toast(e.message, true); }
  });
  on('#copyBtn', async () => {
    const v = r.verdict;
    const text = `# ${r.title}\n\n**${v.headline}**（證據等級：${GRADE[v.grade].zh}）\n\n${v.summary}\n${v.open_issues.length ? '\n' + v.open_issues.map((x) => `- ${x}`).join('\n') + '\n' : ''}`;
    toast((await copyText(text)) ? '已複製' : '無法複製');
  });
  on('#reuseBtn', () => {
    const s = r.spec;
    S.c.mode = s.mode;
    S.c.cast[s.mode] = s.participants.map((p) => ({ provider: p.provider, model: p.model || '', effort: p.effort || '' }));
    if (['roundtable', 'debate', 'workshop'].includes(s.mode)) S.c.judge[s.mode] = s.judge ? s.judge.provider : '';
    if (s.rounds != null && s.mode !== 'solo') S.c.rounds[s.mode] = s.rounds;
    Object.assign(S.c, { access: s.access, verify: s.verify_command || '', prompt: s.prompt, blind: s.blind, redTeam: s.red_team, planOnly: s.plan_only, autoApprove: false, seed: null });
    S.projectId = s.project_id;
    saveComposer();
    location.hash = '#/sessions';
  });
  $$('[data-export]', view()).forEach((b) => {
    b.onclick = async () => {
      const kind = b.dataset.export;
      if (!confirm(kind === 'adr' ? '在程式庫的 docs/adr/ 新增一份 ADR？' : '在程式庫的 docs/lessons/ 新增一份 lesson 草稿？')) return;
      try { const x = await api(`/api/sessions/${encodeURIComponent(id)}/export`, { method: 'POST', body: { kind } }); toast(`已寫入 ${x.path}`); }
      catch (e) { toast(e.message, true); }
    };
  });

  // Approval gate — tabs (click + arrow keys), approve, revise, reject.
  const tabs = $$('[data-plan-tab]', view());
  const switchTab = (which) => {
    const ta = $('#planText');
    if (which === 'edit') S.planEdit = S.planEdit ?? r.plan.text;
    else if (ta) S.planEdit = ta.value === r.plan.text ? null : ta.value;
    S.planTab = which;
    repaintGate(r);
    $(`#tab-${which}`)?.focus();
  };
  tabs.forEach((b) => {
    b.onclick = () => switchTab(b.dataset.planTab);
    b.onkeydown = (e) => {
      const to = { ArrowRight: 'other', ArrowLeft: 'other', Home: 'preview', End: 'edit' }[e.key];
      if (!to) return;
      e.preventDefault();
      switchTab(to === 'other' ? (b.dataset.planTab === 'edit' ? 'preview' : 'edit') : to);
    };
  });
  const planText = $('#planText');
  if (planText) {
    const grow = () => { planText.style.height = 'auto'; planText.style.height = `${planText.scrollHeight + 2}px`; };
    grow();
    planText.oninput = () => { S.planEdit = planText.value; grow(); };
  }
  const pv = $('#planVerify');
  if (pv) pv.oninput = () => { S.gateUi.verify = pv.value; };
  const rt = $('#reviseText');
  if (rt) rt.oninput = () => { S.gateUi.reviseText = rt.value; };
  $$('[data-gate-answer]').forEach((input) => {
    input.oninput = () => {
      S.discoveryAnswers[input.dataset.gateAnswer] = input.value;
      const btn = $('#approveBtn');
      if (btn) btn.textContent = approveLabel(r);
    };
  });
  const fuEl = $('#sVerdict');
  if (fuEl) {
    const fuState = (id) => S.followup[id] || (S.followup[id] = { choice: defaultChoice(followupItems(r).find((x) => x.id === id) || {}), text: '' });
    fuEl.oninput = (e) => {
      const t = e.target;
      if (t.dataset.fuText) fuState(t.dataset.fuText).text = t.value;
      else if (t.id === 'fuOther') S.followupOther = t.value;
      else if (t.type === 'radio' && t.closest('[data-fu]')) fuState(t.closest('[data-fu]').dataset.fu).choice = t.value;
      else return;
      const h = $('#fuHint');
      if (h) h.textContent = followupHint(r);
    };
    fuEl.onchange = fuEl.oninput;
  }
  on('#fuSend', async (e) => {
    const f = followupFeedback(r);
    if (!f.text) { toast('請先在要修的條件選「要修」或寫下說明', true); return; }
    if (!f.fixes) { toast('全部算通過：不需要再修，可以直接套用到程式庫'); return; }
    const btn = e.currentTarget;
    btn.disabled = true;
    try {
      const next = await api(`/api/sessions/${encodeURIComponent(id)}/continue`, { method: 'POST', body: { text: f.text, waived: f.waived } });
      S.followup = {}; S.followupOther = '';
      toast('已交給團隊：在同一個工作區繼續修');
      location.hash = `#/s/${next.id}`;
    } catch (err) { toast(err.message, true); btn.disabled = false; }
  });
  on('#approveBtn', async () => {
    const n = S.gateUi.comments.length;
    if (n && !confirm(`你有 ${n} 則段落留言還沒送出。核准會忽略這些留言，確定要核准嗎？`)) return;
    const ta = $('#planText');
    let plan = ta ? ta.value : S.planEdit;
    const answers = gateAnswers(r);
    const lines = answers.map((x) => `- ${x.q}${x.def ? `（原本的決定：${x.def}）` : ''} → ${x.a}`).join('\n');
    // 交付: answers can change what is built and the acceptance criteria, so the analyst
    // revises the document first; you approve the updated version.
    if (answers.length && r.spec.deliver && r.plan.revision < 2) {
      try {
        await api(`/api/sessions/${encodeURIComponent(id)}/decide`, { method: 'POST', body: { action: 'revise', feedback: `使用者對「假設與待確認問題」的回答（以這些為準更新需求、驗收標準與任務；其他沿用）：\n${lines}`, comments: [], plan_revision: r.plan.revision } });
        S.discoveryAnswers = {};
        S.pendingFocus = true;
        toast('已送出回答：分析師會依你的回答更新文件，好了再核准');
      } catch (e) { toast(e.message, true); }
      return;
    }
    if (answers.length) plan = `${plan ?? r.plan.text}\n\n## 你的回答\n${lines}`;
    const verify = $('#planVerify')?.value ?? null;
    try {
      await api(`/api/sessions/${encodeURIComponent(id)}/decide`, { method: 'POST', body: { action: 'approve', plan: plan ?? null, verify_command: verify } });
      S.planEdit = null;
      S.pendingFocus = true;
      toast(r.spec.plan_only ? '方案已核准' : '已核准，開始在隔離工作區實作');
    } catch (e) { toast(e.message, true); }
  });
  const gateEl = $('#sGate');
  if (gateEl) gateEl.onclick = (e) => {
    const c = e.target.closest('[data-comment]');
    if (c) { openCommentEditor(c); return; }
    const cancel = e.target.closest('[data-cancel-comment]');
    if (cancel) {
      const ed = cancel.closest('.comment-editor');
      const btn = ed?.previousElementSibling?.querySelector('[data-comment]');
      ed?.remove();
      btn?.focus();
      return;
    }
    const add = e.target.closest('[data-add-comment]');
    if (add) {
      const ed = add.closest('.comment-editor');
      const text = ed.querySelector('textarea').value.trim();
      if (!text) { ed.querySelector('textarea').focus(); return; }
      const b = (r.plan.blocks || []).find((x) => x.id === add.dataset.addComment);
      if (!b || S.gateUi.comments.length >= MAX_COMMENTS) return;
      const h = ed.previousElementSibling;
      S.gateUi.comments.push({ block_id: b.id, heading: b.heading, quote: sectionQuote(h), text, revision: r.plan.revision });
      S.gateUi.reviseOpen = true;
      repaintGate(r);
      announce(`已加入對「${b.heading}」的留言，共 ${S.gateUi.comments.length} 則`, `comment-${S.gateUi.comments.length}`);
      $(`#sGate [data-comment="${CSS.escape(b.id)}"]`)?.focus();
      return;
    }
    const del = e.target.closest('[data-del-comment]');
    if (del) {
      S.gateUi.comments.splice(Number(del.dataset.delComment), 1);
      repaintGate(r);
      $('#reviseToggle')?.focus();
    }
  };
  on('#reviseToggle', (e) => {
    const b = $('#reviseBox');
    b.hidden = !b.hidden;
    S.gateUi.reviseOpen = !b.hidden;
    e.currentTarget.setAttribute('aria-expanded', String(!b.hidden));
    if (!b.hidden) $('#reviseText').focus();
  });
  on('#reviseBtn', async () => {
    const p = r.plan;
    const stale = S.gateUi.comments.filter((c) => isStale(c, p));
    const fresh = S.gateUi.comments.filter((c) => !isStale(c, p));
    const feedback = [$('#reviseText').value.trim(), ...stale.map((c) => `「${c.heading}」（原段落已變更）：${c.text}`)].filter(Boolean).join('\n');
    if (!feedback && !fresh.length) { toast('請寫下要怎麼改，或在方案裡對段落留言', true); $('#reviseText').focus(); return; }
    const comments = fresh.map(({ block_id, heading, quote, text }) => ({ block_id, heading, quote, text }));
    try {
      await api(`/api/sessions/${encodeURIComponent(id)}/decide`, { method: 'POST', body: { action: 'revise', feedback, comments, plan_revision: p.revision } });
      S.gateUi.comments = [];
      S.pendingFocus = true;
      toast('已送出，總結者正在修訂');
    } catch (e) { toast(e.message, true); }
  });
  on('#rejectBtn', async () => {
    if (!confirm('保留方案但不實作？')) return;
    try { await api(`/api/sessions/${encodeURIComponent(id)}/decide`, { method: 'POST', body: { action: 'reject' } }); }
    catch (e) { toast(e.message, true); }
  });

  on('[data-jump-decide]', (e) => {
    e.preventDefault(); // hash links would hit the router
    $('#planActions')?.scrollIntoView({ behavior: motion(), block: 'start' });
    $('#approveBtn')?.focus({ preventScroll: true });
  });

  // Workspace
  on('#diffBtn', loadDiff);
  on('#applyBtn', async () => {
    if (!confirm('把隔離工作區的變更套用到你的程式庫資料夾？（不會 commit，你可以先檢查再自己 commit）')) return;
    const applyOnce = (allow) => api(`/api/sessions/${encodeURIComponent(id)}/workspace/apply`, { method: 'POST', body: { allow_secrets: allow } });
    try { S.rec = await applyOnce(false); S.diff = null; paintSession(); toast('已套用到程式庫'); }
    catch (e) {
      // The pre-apply scan stopped on a likely secret: show what and where (never the value).
      if (!String(e.message).startsWith('偵測到疑似金鑰')) { toast(e.message, true); return; }
      if (!confirm(`${e.message}

仍要套用嗎？`)) { toast('沒有套用，程式庫沒有任何改動'); return; }
      try { S.rec = await applyOnce(true); S.diff = null; paintSession(); toast('已套用（含你確認過的疑似金鑰）'); }
      catch (e2) { toast(e2.message, true); }
    }
  });
  on('#discardBtn', async () => {
    if (!confirm('丟棄隔離工作區的所有變更？這個動作無法復原。')) return;
    try { S.rec = await api(`/api/sessions/${encodeURIComponent(id)}/workspace/discard`, { method: 'POST', body: {} }); S.diff = null; paintSession(); toast('已丟棄'); }
    catch (e) { toast(e.message, true); }
  });

  // Fold controls, phase index, user toggles
  const tools = $('#sTools');
  if (tools) tools.onclick = (e) => {
    const b = e.target.closest('[data-fold]');
    if (!b) return;
    const open = b.dataset.fold === 'open';
    $$('.phase', view()).forEach((sec) => setPhaseOpen(sec.dataset.round, open));
  };
  const rail = $('#sRail');
  if (rail) {
    rail.onclick = (e) => {
      const a = e.target.closest('[data-jump]');
      if (!a) return;
      e.preventDefault();
      openPhase(a.dataset.jump);
    };
    const lb = rail.querySelector('.log-box');
    if (lb) lb.ontoggle = () => { S.logOpen = lb.open; };
  }
  const sticky = $('#sSticky');
  if (sticky) sticky.onclick = (e) => {
    if (!e.target.closest('[data-jump-gate]')) return;
    e.preventDefault();
    // Narrow screens stack the decision column under the whole plan: land on the buttons.
    const narrow = matchMedia('(max-width: 980px)').matches;
    (narrow ? $('#planActions') : $('#sGate'))?.scrollIntoView({ behavior: motion(), block: 'start' });
    $('#approveBtn')?.focus({ preventScroll: true });
  };

  // Timeline: expand long turns, fork
  $('#sTimeline').onclick = (e) => {
    const tg = e.target.closest('[data-phase]');
    if (tg) { setPhaseOpen(tg.dataset.phase, tg.getAttribute('aria-expanded') !== 'true'); return; }
    const mi = e.target.closest('.mini');
    if (mi) {
      setPhaseOpen(mi.closest('.phase').dataset.round, true);
      document.getElementById(`turn-${mi.dataset.turn}`)?.scrollIntoView({ behavior: motion(), block: 'start' });
      return;
    }
    const ex = e.target.closest('[data-expand]');
    if (ex) {
      const i = Number(ex.dataset.expand);
      if (S.expanded.has(i)) S.expanded.delete(i); else S.expanded.add(i);
      const el = document.getElementById(`turn-${i}`);
      if (el) el.outerHTML = turnHtml(S.rec.turns[i]);
      return;
    }
    const fk = e.target.closest('[data-fork]');
    if (fk) {
      const upto = Number(fk.dataset.fork);
      S.c.seed = { session_id: r.id, upto, title: r.title };
      S.c.mode = r.spec.mode === 'solo' ? 'roundtable' : r.spec.mode;
      S.c.prompt = r.spec.prompt;
      S.projectId = r.spec.project_id;
      saveComposer();
      location.hash = '#/sessions';
      toast(`分岔：會延續前 ${upto + 1} 則發言，請調整專案或模式後開始`);
    }
  };
}

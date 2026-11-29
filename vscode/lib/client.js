// Agora HTTP client for the VS Code extension. Plain Node (global fetch, Node 18+), no
// dependency on the `vscode` module, so `test/e2e.mjs` can drive it against a real server.
//
// The server trusts loopback callers (docs/tech/08-security-model.md): a request without an
// Origin header from 127.0.0.1 is a local, non-browser client — exactly what this is.
'use strict';

const path = require('path');

class ApiError extends Error {
  constructor(message, status) {
    super(message);
    this.status = status;
  }
}

class AgoraClient {
  constructor(baseUrl) {
    this.base = String(baseUrl || 'http://127.0.0.1:4717').replace(/\/+$/, '');
  }

  async request(p, { method = 'GET', body, timeoutMs = 30000 } = {}) {
    const ctl = new AbortController();
    const timer = setTimeout(() => ctl.abort(), timeoutMs);
    let res;
    try {
      res = await fetch(this.base + p, {
        method,
        headers: body !== undefined ? { 'Content-Type': 'application/json' } : {},
        body: body !== undefined ? JSON.stringify(body) : undefined,
        signal: ctl.signal,
      });
    } catch (e) {
      throw new ApiError(e.name === 'AbortError' ? '連線逾時' : `無法連到 Agora（${this.base}）`, 0);
    } finally {
      clearTimeout(timer);
    }
    let data = null;
    try { data = await res.json(); } catch { /* empty body */ }
    if (!res.ok) throw new ApiError((data && data.error) || `${res.status} ${res.statusText}`, res.status);
    return data;
  }

  whoami(timeoutMs = 1500) { return this.request('/api/whoami', { timeoutMs }); }
  providers() { return this.request('/api/providers'); }
  preview(folder) { return this.request(`/api/quick/preview?path=${encodeURIComponent(folder)}`); }
  start(body) { return this.request('/api/quick', { method: 'POST', body, timeoutMs: 60000 }); }
  sessions(projectId) { return this.request(`/api/sessions?project=${encodeURIComponent(projectId)}`); }
  session(id) { return this.request(`/api/sessions/${encodeURIComponent(id)}`); }
  decide(id, body) { return this.request(`/api/sessions/${encodeURIComponent(id)}/decide`, { method: 'POST', body }); }
  cancel(id) { return this.request(`/api/sessions/${encodeURIComponent(id)}/cancel`, { method: 'POST', body: {} }); }
  interject(id, text) { return this.request(`/api/sessions/${encodeURIComponent(id)}/interject`, { method: 'POST', body: { text } }); }
  diff(id) { return this.request(`/api/sessions/${encodeURIComponent(id)}/diff`, { timeoutMs: 60000 }); }
  apply(id) { return this.request(`/api/sessions/${encodeURIComponent(id)}/workspace/apply`, { method: 'POST', body: {}, timeoutMs: 60000 }); }
  discard(id) { return this.request(`/api/sessions/${encodeURIComponent(id)}/workspace/discard`, { method: 'POST', body: {}, timeoutMs: 60000 }); }
  // 維護 (server 0.8.0+): which deliveries and conditions a file is tied to, and acting on them.
  impact(projectId, rel) { return this.request(`/api/projects/${encodeURIComponent(projectId)}/impact?path=${encodeURIComponent(rel)}`); }
  reportItem(projectId, body) { return this.request(`/api/projects/${encodeURIComponent(projectId)}/items`, { method: 'POST', body }); }
  startItem(id) { return this.request(`/api/items/${encodeURIComponent(id)}/start`, { method: 'POST', body: {}, timeoutMs: 60000 }); }
  recheck(deliveryId) { return this.request(`/api/deliveries/${encodeURIComponent(deliveryId)}/recheck`, { method: 'POST', body: {}, timeoutMs: 60000 }); }

  /**
   * Follow a session's SSE stream. `onEvent` gets every event (the first is `snapshot`).
   * Reconnects while the session is live — a reconnect starts with a fresh snapshot, so
   * nothing is lost. Returns a function that stops following.
   */
  follow(id, onEvent, onError) {
    let stopped = false;
    let ctl = null;
    let live = true;
    const run = async () => {
      while (!stopped && live) {
        ctl = new AbortController();
        try {
          const res = await fetch(`${this.base}/api/sessions/${encodeURIComponent(id)}/events`, { signal: ctl.signal, headers: { Accept: 'text/event-stream' } });
          if (!res.ok) throw new ApiError(`事件串流失敗（${res.status}）`, res.status);
          const reader = res.body.getReader();
          const dec = new TextDecoder();
          let buf = '';
          for (;;) {
            const { value, done } = await reader.read();
            if (done) break;
            buf += dec.decode(value, { stream: true }).replace(/\r\n/g, '\n');
            let cut;
            while ((cut = buf.indexOf('\n\n')) >= 0) {
              const chunk = buf.slice(0, cut);
              buf = buf.slice(cut + 2);
              const data = chunk.split('\n').filter((l) => l.startsWith('data:')).map((l) => l.slice(5).replace(/^ /, '')).join('\n');
              if (!data) continue;
              let ev;
              try { ev = JSON.parse(data); } catch { continue; }
              const st = ev.type === 'snapshot' ? ev.session.status : ev.type === 'status' ? ev.status : null;
              if (st) live = st === 'running' || st === 'awaiting_approval';
              onEvent(ev);
            }
          }
        } catch (e) {
          if (stopped) return;
          if (e.status === 404) { onError && onError(e); return; }
          if (e.name !== 'AbortError') onError && onError(e);
        }
        if (!stopped && live) await new Promise((r) => setTimeout(r, 1000));
      }
    };
    run();
    return () => { stopped = true; if (ctl) ctl.abort(); };
  }
}

/** Apply one SSE event to a session record (the same rules as web/js/session.js). */
function reduce(rec, ev) {
  if (ev.type === 'snapshot') return ev.session;
  if (!rec || (ev.session_id && ev.session_id !== rec.id)) return rec;
  const turnAt = (i) => rec.turns.find((t) => t.index === i);
  switch (ev.type) {
    case 'status': rec.status = ev.status; rec.title = ev.title || rec.title; rec.error = ev.error || null; break;
    case 'phase': rec.phase = ev.phase; break;
    case 'turn_started': if (!turnAt(ev.turn.index)) rec.turns.push(ev.turn); break;
    case 'turn_ended': {
      const i = rec.turns.findIndex((t) => t.index === ev.turn.index);
      if (i >= 0) rec.turns[i] = ev.turn; else rec.turns.push(ev.turn);
      break;
    }
    case 'delta': {
      const t = turnAt(ev.index);
      if (t && ev.seq > (t.delta_seq || 0)) { t.text = (t.text || '') + ev.text; t.delta_seq = ev.seq; }
      break;
    }
    case 'tool': { const t = turnAt(ev.index); if (t) (t.tools = t.tools || []).push(ev.note); break; }
    case 'note': rec.notes.push(ev.note); break;
    case 'interjection': rec.interjections.push(ev.interjection); break;
    case 'verify': rec.verify_runs.push(ev.run); break;
    case 'verdict': rec.verdict = ev.verdict; break;
    case 'plan': rec.plan = ev.plan; break;
    case 'workspace': rec.workspace = ev.workspace; break;
    case 'pipeline': rec.pipeline = ev.pipeline; break;
    default: break;
  }
  return rec;
}

const ROLE = { builder: '執行者', reviewer: '審查者', planner: '提案者', critic: '評論者', synthesizer: '總結者', solo: '單人', panelist: '與談人', judge: '裁判', analyst: '需求分析師', architect: '架構師' };
const TASK = { pending: '等待', running: '進行中', done: '完成', failed: '失敗' };
const AC = { pass: '✅', fail: '❌', cannot_verify: '⚠️' };
const STATUS = { running: '進行中', awaiting_approval: '等你核准', done: '完成', failed: '失敗', cancelled: '已停止' };
const GRADE = { confirmed: '已確認', inferred: '推論', candidate: '候選', unknown: '未知', unverified: '未驗證' };

const tail = (s, n) => { s = String(s || ''); return s.length > n ? '…' + s.slice(s.length - n) : s; };

/** A compact, render-ready view of a session for the webview (never the whole transcript). */
function viewModel(rec, providerName = (id) => id) {
  if (!rec) return null;
  const turns = rec.turns.filter((t) => !t.seeded);
  const vr = rec.verify_runs[rec.verify_runs.length - 1];
  const ws = rec.workspace;
  return {
    id: rec.id,
    title: rec.title,
    status: rec.status,
    statusZh: STATUS[rec.status] || rec.status,
    live: rec.status === 'running' || rec.status === 'awaiting_approval',
    phase: rec.phase || '',
    preset: rec.spec.deliver ? 'deliver' : rec.spec.mode === 'workshop' ? 'full' : rec.spec.mode === 'relay' ? 'fast' : rec.spec.mode,
    turns: turns.map((t) => ({
      index: t.index,
      role: ROLE[t.role] || t.role,
      who: providerName(t.provider),
      running: !t.ended_at,
      ok: t.ok,
      error: t.error || '',
      text: tail(t.text, t.ended_at ? 600 : 1500),
      tools: (t.tools || []).slice(-3).map((n) => `${n.name} ${n.detail}`.trim()),
    })),
    notes: rec.notes.filter((n) => n.level !== 'info').slice(-6).map((n) => ({ level: n.level, text: n.text })),
    verify: vr ? { command: vr.command, ok: vr.ok, exit: vr.exit_code, timedOut: vr.timed_out, output: tail(vr.output_tail, 800) } : null,
    verdict: rec.verdict ? { headline: rec.verdict.headline, grade: GRADE[rec.verdict.grade] || rec.verdict.grade, outcome: rec.verdict.outcome, issues: rec.verdict.open_issues || [] } : null,
    plan: rec.plan ? { text: rec.plan.text, revision: rec.plan.revision, approved: rec.plan.approved, verify: rec.plan.verify_command || '' } : null,
    workspace: ws ? { kind: ws.kind, state: ws.state, message: ws.message || '', branch: ws.branch || '', path: ws.path || '' } : null,
    tasks: rec.pipeline ? rec.pipeline.tasks.map((t) => ({ id: t.id, title: t.title, who: providerName(t.provider), status: t.status, statusZh: TASK[t.status] || t.status, verifyOk: t.verify_ok == null ? null : t.verify_ok, files: t.files || '', acceptance: t.acceptance || '' })) : null,
    docs: rec.pipeline ? rec.pipeline.docs || [] : [],
    acceptance: acceptanceTable(rec),
    error: rec.error || '',
  };
}

/** The sealed criteria with the latest accepted spec review's verdicts (or none yet). */
function acceptanceTable(rec) {
  const contract = rec.plan && rec.plan.contract;
  if (!contract) return null;
  const reviews = (rec.reviews || []).filter((r) => r.stage === 'spec' && r.outcome === 'accepted');
  const last = reviews[reviews.length - 1];
  return contract.criteria.map((c) => {
    const v = last && last.verdicts.find((x) => x.id === c.id);
    return { id: c.id, text: c.text, mark: v ? AC[v.verdict] || v.verdict : '…', evidence: v ? v.evidence || v.reason || '' : '' };
  });
}

/**
 * Where a changed file lives on both sides of a worktree diff. Diff paths are relative to
 * the worktree root; the project may be a subfolder of the repository.
 */
function diffSides(projectPath, ws, rel) {
  const wtRoot = ws.root || ws.path;
  const sub = path.relative(wtRoot, ws.path); // '' when the project is the repo root
  const origRoot = sub ? path.resolve(projectPath, ...sub.split(path.sep).filter(Boolean).map(() => '..')) : projectPath;
  return { original: path.join(origRoot, rel), changed: path.join(wtRoot, rel) };
}

/** `0.7.0` ≥ `0.7.0`; unknown versions are treated as too old. */
function versionAtLeast(v, min) {
  const p = (s) => String(s || '0').split('.').map((x) => parseInt(x, 10) || 0);
  const a = p(v);
  const b = p(min);
  for (let i = 0; i < 3; i++) {
    if ((a[i] || 0) !== (b[i] || 0)) return (a[i] || 0) > (b[i] || 0);
  }
  return true;
}

module.exports = { AgoraClient, ApiError, reduce, viewModel, diffSides, versionAtLeast, STATUS };

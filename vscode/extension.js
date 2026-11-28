// Agora Agent for VS Code (v0.7). A sidebar panel that hands the open folder's coding work to
// Agora's one-click presets (POST /api/quick): 快速修改 runs without stopping, 完整交付 stops
// for your approval of the plan. Agents write in an isolated git worktree; you review the
// diff in VS Code's diff editor and apply it as uncommitted changes. Agora never commits.
'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const fs = require('fs');
const path = require('path');
const { AgoraClient, reduce, viewModel, diffSides, versionAtLeast } = require('./lib/client');

const MIN_SERVER = '0.7.0';
/** agora-server's FALLBACK_PORT (v0.6.1), where the desktop app moves when 4717 is unavailable. */
const FALLBACK_PORT = 47170;
const EMPTY_SCHEME = 'agora-empty';
const cfg = () => vscode.workspace.getConfiguration('agora');

function nonce() {
  let s = '';
  const abc = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
  for (let i = 0; i < 32; i++) s += abc.charAt(Math.floor(Math.random() * abc.length));
  return s;
}

function isLoopback(url) {
  try {
    const h = new URL(url).hostname;
    return h === '127.0.0.1' || h === 'localhost' || h === '[::1]' || h === '::1';
  } catch {
    return false;
  }
}

class Controller {
  constructor(ctx) {
    this.ctx = ctx;
    this.view = null;
    this.client = new AgoraClient(cfg().get('serverUrl'));
    this.server = { state: 'unknown', version: '', message: '' };
    this.folder = this.defaultFolder();
    this.preview = null;
    this.sessions = [];
    this.providers = [];
    this.projects = [];
    this.active = null; // { id, rec, stop, diff, diffKey }
    this.pushTimer = null;
    this.status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 50);
    this.status.command = 'agora.focus';
    ctx.subscriptions.push(this.status, { dispose: () => this.detach() });
  }

  // ------------------------------------------------------------------ folders & server

  folders() {
    return (vscode.workspace.workspaceFolders || []).map((f) => ({ path: f.uri.fsPath, name: f.name }));
  }

  defaultFolder() {
    const saved = this.ctx.workspaceState.get('agora.folder');
    const all = this.folders();
    if (saved && all.some((f) => f.path === saved)) return saved;
    const ed = vscode.window.activeTextEditor;
    const wf = ed && vscode.workspace.getWorkspaceFolder(ed.document.uri);
    return (wf && wf.uri.fsPath) || (all[0] && all[0].path) || '';
  }

  providerName(id) {
    const p = this.providers.find((x) => x.id === id);
    return p ? p.name : id;
  }

  /** The configured URL, then Agora's fallback port (v0.6.1: Windows may reserve 4717 at boot). */
  candidates() {
    const url = cfg().get('serverUrl');
    const out = [url];
    try {
      const u = new URL(url);
      if (u.port !== String(FALLBACK_PORT)) out.push(`${u.protocol}//${u.hostname}:${FALLBACK_PORT}`);
    } catch { /* invalid URL: only the configured one, which fails below */ }
    return out;
  }

  async checkServer() {
    const url = cfg().get('serverUrl');
    if (!isLoopback(url)) {
      this.server = { state: 'down', version: '', message: 'agora.serverUrl 只能是本機位址（127.0.0.1 或 localhost）。' };
      return false;
    }
    for (const base of this.candidates()) {
      const client = new AgoraClient(base);
      let who;
      try { who = await client.whoami(); } catch { continue; }
      this.client = client;
      if (!versionAtLeast(who.version, MIN_SERVER)) {
        this.server = { state: 'old', version: who.version, message: `執行中的 Agora 是 ${who.version}，一鍵交辦需要 ${MIN_SERVER} 以上。請關掉舊版再重新啟動。` };
        return false;
      }
      const moved = base !== url ? `使用備用連接埠 ${FALLBACK_PORT}` : '';
      this.server = { state: 'up', version: who.version, message: [who.demo ? '示範模式（模擬模型）' : '', moved].filter(Boolean).join('・') };
      return true;
    }
    this.client = new AgoraClient(url);
    this.server = { state: 'down', version: '', message: '' };
    return false;
  }

  /** agora.serverPath, a build inside an open folder, or the desktop install. */
  findServer() {
    const given = (cfg().get('serverPath') || '').trim();
    if (given) return fs.existsSync(given) ? given : null;
    const exe = process.platform === 'win32' ? '.exe' : '';
    const cands = [];
    for (const f of this.folders()) {
      cands.push(path.join(f.path, 'target', 'release', `agora-server${exe}`), path.join(f.path, 'target', 'debug', `agora-server${exe}`));
    }
    const local = process.env.LOCALAPPDATA;
    if (local) {
      for (const dir of [path.join(local, 'Agora'), path.join(local, 'Programs', 'Agora')]) {
        cands.push(path.join(dir, `agora-server${exe}`), path.join(dir, `agora-desktop${exe}`), path.join(dir, `Agora${exe}`));
      }
    }
    return cands.find((c) => fs.existsSync(c)) || null;
  }

  async startServer() {
    if (await this.checkServer()) return true;
    if (this.server.state === 'old') return false;
    let exe = this.findServer();
    if (!exe) {
      const pick = await vscode.window.showOpenDialog({
        title: '選擇 agora-server.exe 或 agora-desktop.exe',
        canSelectMany: false,
        filters: process.platform === 'win32' ? { 程式: ['exe'] } : undefined,
      });
      if (!pick || !pick[0]) return false;
      exe = pick[0].fsPath;
      await cfg().update('serverPath', exe, vscode.ConfigurationTarget.Global);
    }
    const headless = /agora-server/i.test(path.basename(exe));
    let port = '4717';
    try { port = new URL(cfg().get('serverUrl')).port || '4717'; } catch { /* default */ }
    // The headless server exits at once when its port cannot be bound (in use, or reserved by
    // Windows for Hyper-V / WSL): then try Agora's fallback port, which checkServer also probes.
    const launch = (p, retry) => {
      const child = cp.spawn(exe, headless ? ['--port', String(p)] : [], { detached: true, stdio: 'ignore', windowsHide: headless });
      child.on('error', (e) => vscode.window.showErrorMessage(`無法啟動 Agora：${e.message}`));
      if (headless && retry) {
        child.on('exit', (code) => {
          if (code !== 0) {
            this.server = { state: 'starting', version: '', message: `連接埠 ${p} 無法使用，改用 ${FALLBACK_PORT}…` };
            this.pushNow();
            try { launch(FALLBACK_PORT, false); } catch (e) { vscode.window.showErrorMessage(`無法啟動 Agora：${e.message}`); }
          }
        });
      }
      child.unref();
    };
    try {
      launch(port, String(port) !== String(FALLBACK_PORT));
    } catch (e) {
      vscode.window.showErrorMessage(`無法啟動 Agora：${e.message}`);
      return false;
    }
    this.server = { state: 'starting', version: '', message: `正在啟動 ${path.basename(exe)}…` };
    this.pushNow();
    for (let i = 0; i < 40; i++) {
      await new Promise((r) => setTimeout(r, 400));
      if (await this.checkServer()) return true;
      if (this.server.state === 'old') return false;
    }
    this.server = { state: 'down', version: '', message: '已嘗試啟動，但伺服器沒有回應。' };
    return false;
  }

  async refresh({ start = false } = {}) {
    const up = start ? await this.startServer() : await this.checkServer();
    if (up) {
      try { this.providers = await this.client.providers(); } catch { /* names fall back to ids */ }
      if (this.folder) {
        try {
          this.preview = await this.client.preview(this.folder);
          this.sessions = this.preview.project_id ? (await this.client.sessions(this.preview.project_id)).slice(0, 8) : [];
        } catch (e) {
          this.preview = null;
          this.sessions = [];
          this.flash(e.message, true);
        }
      }
      if (this.active && !this.active.stop) this.attach(this.active.id);
    }
    this.pushNow();
  }

  // ------------------------------------------------------------------ sessions

  detach() {
    if (this.active && this.active.stop) this.active.stop();
    if (this.active) this.active.stop = null;
  }

  attach(id) {
    this.detach();
    this.active = { id, rec: null, stop: null, diff: null, diffKey: '' };
    let last = null;
    const me = this.active;
    me.stop = this.client.follow(
      id,
      (ev) => {
        if (this.active !== me) return;
        if (ev.type === 'lagged') { this.client.session(id).then((r) => { me.rec = r; this.schedulePush(); }).catch(() => {}); return; }
        me.rec = reduce(me.rec, ev);
        const st = me.rec && me.rec.status;
        if (st && st !== last) {
          if (last) this.announce(me.rec, last);
          last = st;
          // Some state (each review attempt) is saved without an event: once the session
          // settles, read the full record so the acceptance table shows the verdicts.
          if (st !== 'running') {
            this.client.session(id).then((r) => { if (this.active === me) { me.rec = r; this.schedulePush(); } }).catch(() => {});
          }
        }
        this.schedulePush();
      },
      (e) => this.flash(`事件串流中斷：${e.message}`, true),
    );
  }

  announce(rec, prev) {
    const title = rec.title;
    if (rec.status === 'awaiting_approval') {
      if (rec.spec.deliver) this.openPlanDoc(rec);
      vscode.window.showInformationMessage(`Agora：「${title}」的方案整理好了，等你核准。`, '檢視').then((b) => b && this.focus());
    } else if (rec.status === 'done' && prev !== 'done') {
      const head = rec.verdict ? rec.verdict.headline : '完成';
      const hasDiff = rec.workspace && rec.workspace.state === 'active';
      vscode.window.showInformationMessage(`Agora：「${title}」${head}`, ...(hasDiff ? ['檢視 diff'] : []), '開啟面板').then((b) => {
        if (b) this.focus();
      });
      this.refreshSessions();
    } else if (rec.status === 'failed') {
      vscode.window.showErrorMessage(`Agora：「${title}」失敗：${rec.error || '請看面板'}`);
      this.refreshSessions();
    }
  }

  async refreshSessions() {
    if (!this.preview || !this.preview.project_id) return;
    try { this.sessions = (await this.client.sessions(this.preview.project_id)).slice(0, 8); } catch { /* keep */ }
    this.schedulePush();
  }

  async ensureDiff() {
    const a = this.active;
    const ws = a && a.rec && a.rec.workspace;
    if (!ws || a.rec.status === 'running') return;
    const key = `${a.id}:${ws.state}:${a.rec.status}`;
    if (a.diffKey === key) return;
    a.diffKey = key;
    if (ws.state !== 'active' && ws.kind === 'worktree') { a.diff = null; return; }
    try {
      a.diff = await this.client.diff(a.id);
    } catch (e) {
      a.diff = { files: [], error: e.message };
    }
    this.schedulePush();
  }

  async projectPath(rec) {
    if (this.preview && this.preview.project_id === rec.spec.project_id) return this.preview.path;
    try {
      const ps = await this.client.request('/api/projects');
      const p = ps.find((x) => x.id === rec.spec.project_id);
      if (p) return p.path;
    } catch { /* fall through */ }
    return this.folder;
  }

  async openDiff(rel) {
    const a = this.active;
    const ws = a && a.rec && a.rec.workspace;
    if (!ws) return;
    if (ws.kind === 'direct') {
      const file = path.join(await this.projectPath(a.rec), rel);
      if (fs.existsSync(file)) await vscode.window.showTextDocument(vscode.Uri.file(file));
      return;
    }
    if (ws.state !== 'active') {
      vscode.window.showWarningMessage('這個 worktree 已經套用或丟棄，無法再比較。');
      return;
    }
    const sides = diffSides(await this.projectPath(a.rec), ws, rel);
    const left = fs.existsSync(sides.original) ? vscode.Uri.file(sides.original) : vscode.Uri.parse(`${EMPTY_SCHEME}:/${rel}（新檔案）`);
    const right = fs.existsSync(sides.changed) ? vscode.Uri.file(sides.changed) : vscode.Uri.parse(`${EMPTY_SCHEME}:/${rel}（已刪除）`);
    await vscode.commands.executeCommand('vscode.diff', left, right, `${path.basename(rel)}：目前 ↔ Agent 的版本`, { preview: true });
  }

  async openPatch() {
    const a = this.active;
    if (!a || !a.diff) return;
    const doc = await vscode.workspace.openTextDocument({ content: a.diff.patch || '（沒有變更）', language: 'diff' });
    await vscode.window.showTextDocument(doc, { preview: true });
  }

  /** The document waiting for approval, as an editable Markdown tab beside the code. */
  async openPlanDoc(rec) {
    if (!rec.plan) return;
    const a = this.active;
    const key = `${rec.id}:${rec.plan.revision}`;
    if (a && a.planDoc && a.planKey === key && !a.planDoc.isClosed) {
      await vscode.window.showTextDocument(a.planDoc, { viewColumn: vscode.ViewColumn.Beside, preview: false });
      return;
    }
    const header = `<!-- Agora：${rec.title}（第 ${rec.plan.revision + 1} 版）。可以直接修改這份文件，再回到 Agora 面板按「核准並實作」，會用你改過的版本。 -->\n\n`;
    const doc = await vscode.workspace.openTextDocument({ content: header + rec.plan.text, language: 'markdown' });
    if (a && a.id === rec.id) { a.planDoc = doc; a.planKey = key; a.planOriginal = doc.getText(); }
    await vscode.window.showTextDocument(doc, { viewColumn: vscode.ViewColumn.Beside, preview: false });
  }

  /** The text you edited in the document tab, or null when unchanged. */
  editedPlan(a) {
    if (!a || !a.planDoc || a.planDoc.isClosed) return null;
    const now = a.planDoc.getText();
    if (now === a.planOriginal) return null;
    return now.replace(/^<!--[\s\S]*?-->\s*/, '').trim() || null;
  }

  /** A file Agora wrote into the workspace (e.g. the approved document). */
  async openWorkspaceDoc(rel) {
    const a = this.active;
    const ws = a && a.rec && a.rec.workspace;
    if (!ws) return;
    const base = ws.state === 'applied' ? await this.projectPath(a.rec) : ws.path;
    const file = path.join(base, rel);
    if (!fs.existsSync(file)) { vscode.window.showWarningMessage(`找不到 ${rel}（worktree 可能已經丟棄）`); return; }
    await vscode.commands.executeCommand('markdown.showPreview', vscode.Uri.file(file));
  }

  // ------------------------------------------------------------------ webview

  resolveWebviewView(view) {
    this.view = view;
    const media = vscode.Uri.joinPath(this.ctx.extensionUri, 'media');
    view.webview.options = { enableScripts: true, localResourceRoots: [media] };
    view.webview.html = this.html(view.webview, media);
    view.webview.onDidReceiveMessage((m) => this.onMessage(m).catch((e) => this.flash(e.message, true)));
    view.onDidChangeVisibility(() => { if (view.visible) this.refresh(); });
    view.onDidDispose(() => { this.view = null; });
  }

  html(webview, media) {
    const n = nonce();
    const css = webview.asWebviewUri(vscode.Uri.joinPath(media, 'panel.css'));
    const js = webview.asWebviewUri(vscode.Uri.joinPath(media, 'panel.js'));
    return `<!doctype html><html lang="zh-Hant"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${webview.cspSource}; script-src 'nonce-${n}'; img-src ${webview.cspSource} data:;">
<meta name="viewport" content="width=device-width, initial-scale=1"><link rel="stylesheet" href="${css}"><title>Agora</title></head>
<body><div id="app"><p class="muted">載入中…</p></div><script nonce="${n}" src="${js}"></script></body></html>`;
  }

  post(msg) {
    if (this.view) this.view.webview.postMessage(msg);
  }

  flash(text, bad = false) {
    this.post({ type: 'flash', text, bad });
  }

  schedulePush() {
    if (this.pushTimer) return;
    this.pushTimer = setTimeout(() => { this.pushTimer = null; this.pushNow(); }, 150);
  }

  pushNow() {
    const a = this.active;
    const vm = a && a.rec ? viewModel(a.rec, (id) => this.providerName(id)) : null;
    if (vm) {
      this.ensureDiff();
      vm.files = a.diff ? a.diff.files.map((f) => ({ path: f.path, added: f.added, removed: f.removed })) : null;
      vm.diffError = a.diff && a.diff.error ? a.diff.error : '';
      vm.diffTruncated = Boolean(a.diff && a.diff.truncated);
    }
    this.paintStatus(vm);
    this.post({
      type: 'state',
      server: this.server,
      folders: this.folders(),
      folder: this.folder,
      preview: this.preview && {
        verify: this.preview.verify,
        builder: this.providerName(cfg().get('builder') || this.preview.builder),
        reviewer: this.providerName(cfg().get('reviewer') || this.preview.reviewer),
        notes: this.preview.notes,
        presets: this.preview.presets,
      },
      isolate: cfg().get('isolate'),
      sessions: this.sessions.map((s) => ({ id: s.id, title: s.title, status: s.status, mode: s.mode })),
      active: vm,
    });
  }

  paintStatus(vm) {
    if (!vm) { this.status.hide(); return; }
    const icon = vm.status === 'running' ? '$(sync~spin)' : vm.status === 'awaiting_approval' ? '$(bell)' : vm.status === 'done' ? '$(check)' : '$(warning)';
    this.status.text = `${icon} Agora：${vm.status === 'running' && vm.phase ? vm.phase : vm.statusZh}`;
    this.status.tooltip = vm.title;
    this.status.show();
  }

  focus() {
    return vscode.commands.executeCommand('agora.panel.focus');
  }

  async onMessage(m) {
    const a = this.active;
    switch (m.type) {
      case 'ready':
      case 'refresh':
        return this.refresh();
      case 'startServer':
        return this.refresh({ start: true });
      case 'folder':
        this.folder = m.path;
        await this.ctx.workspaceState.update('agora.folder', m.path);
        return this.refresh();
      case 'start': {
        if (!this.folder) throw new Error('請先在 VS Code 開啟一個資料夾');
        if (!cfg().get('isolate')) {
          const ok = await vscode.window.showWarningMessage('隔離已關閉：Agent 會直接修改資料夾裡的檔案。確定要開始嗎？', { modal: true }, '開始');
          if (ok !== '開始') return;
        }
        const body = {
          path: this.folder,
          preset: m.preset,
          prompt: m.prompt,
          isolate: cfg().get('isolate'),
          builder: cfg().get('builder') || undefined,
          reviewer: cfg().get('reviewer') || undefined,
        };
        if (m.verify !== null && m.verify !== undefined) body.verify_command = m.verify;
        const r = await this.client.start(body);
        this.post({ type: 'started' });
        if (!this.preview || !this.preview.project_id) this.preview = { ...(this.preview || {}), project_id: r.project.id, path: r.project.path };
        for (const note of r.notes || []) this.flash(note);
        this.attach(r.session.id);
        this.refreshSessions();
        return;
      }
      case 'attach':
        this.attach(m.id);
        return this.pushNow();
      case 'clear':
        this.detach();
        this.active = null;
        return this.pushNow();
      case 'decide':
        if (!a) return;
        if (m.action === 'approve') {
          const edited = this.editedPlan(a);
          await this.client.decide(a.id, { action: 'approve', verify_command: m.verify, plan: edited || undefined });
          if (edited) this.flash('已用你在編輯器修改過的文件核准');
        }
        else if (m.action === 'revise') await this.client.decide(a.id, { action: 'revise', feedback: m.feedback });
        else await this.client.decide(a.id, { action: 'reject', reason: m.feedback || undefined });
        return;
      case 'cancel':
        if (a) await this.client.cancel(a.id);
        return;
      case 'interject':
        if (a) { await this.client.interject(a.id, m.text); this.flash('已送出，下一則發言會看到'); }
        return;
      case 'openDiff':
        return this.openDiff(m.path);
      case 'openPlan':
        return a && a.rec ? this.openPlanDoc(a.rec) : undefined;
      case 'openDoc':
        return this.openWorkspaceDoc(m.path);
      case 'openPatch':
        return this.openPatch();
      case 'apply': {
        if (!a) return;
        await this.client.apply(a.id);
        a.rec = await this.client.session(a.id);
        vscode.window.showInformationMessage('已套用：變更已加入你的資料夾（暫存區，尚未 commit）。');
        return this.pushNow();
      }
      case 'discard': {
        if (!a) return;
        const ok = await vscode.window.showWarningMessage('丟棄這次的所有變更？worktree 會被刪除，無法復原。', { modal: true }, '丟棄');
        if (ok !== '丟棄') return;
        await this.client.discard(a.id);
        a.rec = await this.client.session(a.id);
        return this.pushNow();
      }
      case 'openWeb':
        return vscode.env.openExternal(vscode.Uri.parse(`${this.client.base}/${a ? `#/s/${encodeURIComponent(a.id)}` : '#/sessions'}`));
      case 'settings':
        return vscode.commands.executeCommand('workbench.action.openSettings', 'agora.');
      default:
        return undefined;
    }
  }

  async delegateSelection() {
    const ed = vscode.window.activeTextEditor;
    await this.focus();
    if (!ed) return;
    const wf = vscode.workspace.getWorkspaceFolder(ed.document.uri);
    if (wf && wf.uri.fsPath !== this.folder) {
      this.folder = wf.uri.fsPath;
      await this.ctx.workspaceState.update('agora.folder', this.folder);
      await this.refresh();
    }
    const rel = wf ? path.relative(wf.uri.fsPath, ed.document.uri.fsPath).split(path.sep).join('/') : ed.document.fileName;
    const s = ed.selection;
    const where = s.isEmpty ? `${rel}` : `${rel} 第 ${s.start.line + 1}–${s.end.line + 1} 行`;
    this.post({ type: 'prefill', text: `請處理 ${where}：\n` });
  }
}

function activate(ctx) {
  const c = new Controller(ctx);
  ctx.subscriptions.push(
    vscode.window.registerWebviewViewProvider('agora.panel', c, { webviewOptions: { retainContextWhenHidden: true } }),
    vscode.workspace.registerTextDocumentContentProvider(EMPTY_SCHEME, { provideTextDocumentContent: () => '' }),
    vscode.commands.registerCommand('agora.focus', () => c.focus()),
    vscode.commands.registerCommand('agora.delegateSelection', () => c.delegateSelection()),
    vscode.commands.registerCommand('agora.startServer', async () => { await c.focus(); await c.refresh({ start: true }); }),
    vscode.commands.registerCommand('agora.openWeb', () => vscode.env.openExternal(vscode.Uri.parse(`${c.client.base}/#/sessions`))),
    vscode.workspace.onDidChangeConfiguration((e) => { if (e.affectsConfiguration('agora')) c.refresh(); }),
    vscode.workspace.onDidChangeWorkspaceFolders(() => { c.folder = c.defaultFolder(); c.refresh(); }),
  );
}

function deactivate() {}

module.exports = { activate, deactivate };

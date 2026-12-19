// A minimal stand-in for the `vscode` module, enough to load extension.js and drive its
// controller from Node (see controller.mjs, deliver.mjs). Records what the extension shows.
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

/** A text editor showing `file` (absolute path); `lines` = [first, last] selected (1-based). */
export function editorFor(file, lines = null) {
  return {
    document: { uri: { scheme: 'file', fsPath: file }, fileName: file },
    selection: lines ? { isEmpty: false, start: { line: lines[0] - 1 }, end: { line: lines[1] - 1 } } : { isEmpty: true, start: { line: 0 }, end: { line: 0 } },
  };
}

export function loadExtension({ base, folder, isolate = true, settings: extra = {}, editor = null, answers = { quickPick: [], input: [] } }) {
  const settings = { serverUrl: base, serverPath: '', builder: '', reviewer: '', isolate, ...extra };
  const posted = [];
  const shown = [];
  const opened = []; // documents opened in an editor tab: { text, isClosed, getText() }
  const commands = new Map();
  let provider = null;
  const disposable = { dispose() {} };
  const stub = {
    ProgressLocation: { Notification: 15 },
    StatusBarAlignment: { Left: 1 },
    ConfigurationTarget: { Global: 1 },
    ViewColumn: { Beside: -2 },
    Uri: { joinPath: (...p) => ({ p }), parse: (s) => ({ s }), file: (f) => ({ fsPath: f }) },
    workspace: {
      isTrusted: true,
      workspaceFolders: [{ uri: { fsPath: folder }, name: 'repo' }],
      getConfiguration: () => ({ get: (k) => settings[k], update: async () => {} }),
      getWorkspaceFolder: (uri) => (uri && uri.fsPath && uri.fsPath.startsWith(folder) ? { uri: { fsPath: folder }, name: 'repo' } : null),
      registerTextDocumentContentProvider: () => disposable,
      onDidChangeConfiguration: () => disposable,
      onDidChangeWorkspaceFolders: () => disposable,
      openTextDocument: async ({ content }) => {
        const doc = { text: content, isClosed: false, getText() { return this.text; } };
        opened.push(doc);
        return doc;
      },
    },
    window: {
      setStatusBarMessage: (s) => shown.push(s),
      withProgress: (_, task) => task(),
      activeTextEditor: editor,
      onDidChangeActiveTextEditor: () => disposable,
      // Scripted answers: quick picks by label, input boxes in order (undefined = cancelled).
      showQuickPick: async (items) => { const want = answers.quickPick.shift(); return items.find((i) => (i.label ?? i) === want); },
      showInputBox: async () => answers.input.shift(),
      createStatusBarItem: () => ({ show() {}, hide() {}, dispose() {} }),
      registerWebviewViewProvider: (_id, p) => { provider = p; return disposable; },
      showTextDocument: async () => ({}),
      showInformationMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
      showWarningMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
      showErrorMessage: (m) => { shown.push(m); return Promise.resolve(undefined); },
    },
    commands: { registerCommand: (id, fn) => { commands.set(id,fn); return disposable; }, executeCommand: async (id) => commands.get(id)?.() },
    env: { openExternal: async () => {} },
  };
  const Module = require('module');
  const load = Module._load;
  Module._load = function (req, ...rest) { return req === 'vscode' ? stub : load.call(this, req, ...rest); };
  delete require.cache[require.resolve('../lib/team-view.js')];
  delete require.cache[require.resolve('../extension.js')];
  const ext = require('../extension.js');
  const store = new Map();
  ext.activate({ subscriptions: [], extensionUri: {}, workspaceState: { get: (k) => store.get(k), update: async (k, v) => store.set(k, v) } });
  if (!provider) throw new Error('the panel provider was not registered');
  provider.view = { webview: { postMessage: (m) => posted.push(m) } };

  const lastState = () => [...posted].reverse().find((m) => m.type === 'state');
  const until = async (ok, what, ms = 60000) => {
    const t0 = Date.now();
    while (Date.now() - t0 < ms) {
      if (ok()) return;
      await new Promise((r) => setTimeout(r, 100));
    }
    const a = lastState() && lastState().active;
    throw new Error(`timeout waiting for ${what}; last: ${a && a.status} ${a && a.phase} ${a && a.error}`);
  };
  return { provider, posted, shown, opened, lastState, until, stub };
}

# Agora Agent (VS Code extension)

Agora Agent turns Claude Code and OpenAI Codex CLI into one reviewed software team inside VS Code. It runs on your own CLI subscriptions, never a paid API key.

**V1 entry point.** Press Ctrl+Shift+P and pick "Agora: GPT 團隊 · 開始或接續" (GPT team · start or continue). In this mode GPT leads and Claude reviews. It needs a server new enough to support `gpt_harness`.

Other commands are "唯讀旁問" (read-only side question), "停止本輪" (stop this round) and "PM 驗收摘要" (PM acceptance summary). Menu labels are still in Traditional Chinese. See the [full manual](../docs/vscode-v1.md). The buttons described below keep the earlier flow.

Hand coding work to Agora from inside VS Code:

- **Claude Code implements and Codex reviews.** The work happens in an isolated git worktree and runs your project's own tests.
- **You check the change in the VS Code diff editor**, then press "Apply".
- **Only your CLI subscription quota is used**, and Agora never commits for you.

## Two buttons (0.9)

| Button | Flow | Does it stop for you? |
|---|---|---|
| **Hand to the agent team** (project) | Requirements analysis → vertical-slice design → **your approval** → implement each slice and run tests → check every acceptance criterion | By default it stops when the documents are ready. Untick "approve before implementing" to run fully automatically (server 0.9.0+). |
| **Small change** | Builder implements → tests run → the other model family reviews, with at most one revision | No. You decide whether to apply the result. |

The verification command is detected per project:

| Project file | Command |
|---|---|
| `Cargo.toml` | `cargo test` |
| `scripts.test` in `package.json` | `npm test` / `pnpm test` / `yarn test` |
| Python project | `pytest` |
| `go.mod` | `go test ./...` |

You can edit the command in the panel. An empty command means no verification, and conclusions are then capped at "inferred".

## Usage

1. Click the **Agora** icon in the activity bar, or press `Ctrl+Alt+A`.
2. Describe what to build and what done looks like, then press "Hand to the agent team" or "Small change". `Ctrl+Enter` sends it as a small change.
3. The panel streams every turn, verification result and review verdict.
   - A project notifies you when the requirements analysis and the design documents are ready. The documents open in the editor and can be edited.
   - Approve, request a revision or keep the documents only, all from the panel.
4. When it finishes, click a changed file to compare "current ↔ agent version" in the VS Code diff editor.
   - "Apply to folder" turns the changes into uncommitted, staged edits.
   - "Discard" drops them.

You can also select code in the editor, right-click and choose "Agora：把選取的程式碼交辦給 Agent…" (hand the selected code to the agent). The file and line numbers go into the task.

## This file (0.8.1, server 0.8.0+)

The panel gains a "this file" block for whichever file is open in the editor:

- **Deliveries and criteria.** It shows which **deliveries** this file belongs to (click a title to open the delivery record in Agora) and which **acceptance criteria** it touches. Each criterion shows its latest result: ✓ passed, ✗ failed, ? no evidence. Before you change the file, these criteria need to be checked again.
- **Regression check.** This is read-only and judges each criterion against the current code. Results appear in the panel, and failed criteria are added to the maintenance backlog.
- **Report a problem with this file…** This is also in the editor's right-click menu. Pick a type (fix, improve, prevent or adapt) and write a title and reproduction steps; the selected lines are filled in for you. After adding it to the backlog, choose "hand to Agora" to start work with the delivery's requirement, criteria and files already filled in.

Delivery records come from Agora's "Apply" (see [ADR-0008](../docs/adr/0008-maintenance-after-delivery.md)). If this folder has no deliveries yet, the block says no delivery record touches this file. Servers older than 0.8.0 do not show the block.

![This file](../docs/images/vscode-file-context.jpg)

## Server

The extension calls the local Agora server. The default is `http://127.0.0.1:4717`, and only local addresses are accepted.

If nothing answers there, it also tries Agora's fallback port **47170**. On Windows, Hyper-V or WSL can reserve 4717 at boot, and the desktop app then moves to 47170 (see `docs/TROUBLESHOOTING.md`).

When no server is running, the panel offers "Start server". It looks for a server in this order:

1. The program set in `agora.serverPath`. `agora-server.exe` runs in the background; `agora-desktop.exe` opens a window.
2. If that setting is empty, `target/release` and `target/debug` in the open folder, then `%LOCALAPPDATA%\Agora`.
3. If none is found, it asks you to pick the file and saves it in your settings.

If `agora-server` cannot bind the configured port, it exits at once. The extension then starts it again on 47170.

One-click hand-off needs server **0.7.0 or newer**; the panel tells you when the server is too old.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `agora.serverUrl` | `http://127.0.0.1:4717` | Server URL (local only) |
| `agora.serverPath` | empty | Server or desktop app to start |
| `agora.builder` / `agora.reviewer` | empty | Provider id, such as `claude` or `codex`. Empty means Claude builds and the other family reviews. |
| `agora.isolate` | `true` | When off, edits go straight into your folder (you are asked to confirm first). |

## Development

```bash
uv run --locked scripts/package_vscode.py                  # → target/agora-vscode-<version>.vsix (standard library only)
code --install-extension target/agora-vscode-0.11.0.vsix
# End-to-end tests in demo mode (mock models, no quota used)
cargo run -p agora-server -- --demo --port 4799 --data <scratch folder>
node vscode/test/e2e.mjs http://127.0.0.1:4799 <a git repository folder>
node vscode/test/controller.mjs http://127.0.0.1:4799 <same folder>   # drives the extension controller with a stub vscode module
node vscode/test/maintenance.mjs http://127.0.0.1:4799 <scratch folder>   # "this file": deliver → impact → report → hand to Agora → regression check
```

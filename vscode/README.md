# Agora Agent (VS Code extension)

## Team Workbench 0.12.0

1. Install `agora-vscode-0.12.0.vsix` and start the matching desktop app. Open the target folder and press `Ctrl+Alt+A` or run **Agora: 團隊工作台 · 開始或接續**. With the repository skills installed you can also type `/start` in Claude Code or `$start` in Codex. Native chats keep their explicit approval rules.
2. Enter an idea or `@` followed by a full document path. Choose the lead. The other provider reviews each stage in a new panel run. Reuse the run name to resume, or choose a new name to change leads. Expand the timeline for model, time and token usage. Select a stage to see its handoff, rendered Mermaid diagram, original Markdown and prior revisions. Switch to PM for the summary.
3. Review options and tradeoffs. The 60-second default applies only when an ordinary question displays a countdown. Click the countdown or edit an answer to pause. Document sign-off, commands, apply and discard require explicit action. High-severity objections block approval. Adopt the proposed fix to start another review. Architect offers language, framework, storage, HTTP and test choices.
4. Ask about progress locally or start a read-only side question. Send feedback for a role’s next draft, or stop and revise to interrupt work immediately. Reopening a stage invalidates downstream revisions while preserving history. Name a new output and describe its purpose to add a deliverable. Reopen Architect to switch languages.
5. Commit the intended baseline and confirm the verification command. Real implementation and verification require a git worktree and Docker. Inspect the workspace, source files and diff before applying or discarding. Use the separate small-change tab for short edits. Subscription CLIs only.

[Full guide](../docs/vscode-v1.md) · [Screenshot](../docs/images/workbench-role.png)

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
code --install-extension target/agora-vscode-0.12.0.vsix
# End-to-end tests in demo mode (mock models, no quota used)
cargo run -p agora-server -- --demo --port 4799 --data <scratch folder>
node vscode/test/e2e.mjs http://127.0.0.1:4799 <a git repository folder>
node vscode/test/controller.mjs http://127.0.0.1:4799 <same folder>   # drives the extension controller with a stub vscode module
node vscode/test/maintenance.mjs http://127.0.0.1:4799 <scratch folder>   # "this file": deliver → impact → report → hand to Agora → regression check
```

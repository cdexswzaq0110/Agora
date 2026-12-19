# Agora Team Workbench

## Team Workbench 0.12.0

1. Install `agora-vscode-0.12.0.vsix` and start the matching desktop app. Open the target folder and press `Ctrl+Alt+A` or run **Agora: 團隊工作台 · 開始或接續**. With the repository skills installed you can also type `/start` in Claude Code or `$start` in Codex. Native chats keep their explicit approval rules.
2. Enter an idea or `@` followed by a full document path. Choose the lead. The other provider reviews each stage in a new panel run. Reuse the run name to resume, or choose a new name to change leads. Expand the timeline for model, time and token usage. Select a stage to see its handoff, rendered Mermaid diagram, original Markdown and prior revisions. Switch to PM for the summary.
3. Review options and tradeoffs. The 60-second default applies only when an ordinary question displays a countdown. Click the countdown or edit an answer to pause. Document sign-off, commands, apply and discard require explicit action. High-severity objections block approval. Adopt the proposed fix to start another review. Architect offers language, framework, storage, HTTP and test choices.
4. Ask about progress locally or start a read-only side question. Send feedback for a role’s next draft, or stop and revise to interrupt work immediately. Reopening a stage invalidates downstream revisions while preserving history. Name a new output and describe its purpose to add a deliverable. Reopen Architect to switch languages.
5. Commit the intended baseline and confirm the verification command. Real implementation and verification require a git worktree and Docker. Inspect the workspace, source files and diff before applying or discarding. Use the separate small-change tab for short edits. Subscription CLIs only.

## First use

In VS Code, type `$start` in the Codex chat or `/start` in Claude Code, optionally followed by your idea. To try the flow without spending quota, say "use --demo mode"; the outer chat is still billed by its host. A new project starts with an interview; an existing one resumes the open decision. Full steps: [Quick start](../README.md#quick-start). The standalone terminal flow below is optional.

Optional tools are described in [tools and personal site](v1-tools.md).

Windows needs Git, Node.js 20+ and VS Code. Real mode needs Codex CLI, Claude Code CLI and working personal subscriptions. If you have the Windows template, unzip it and copy a clean template for each project. Never copy an old project's `workspace`, `.agora-data`, `.git`, `.venv` or tool caches. Open the unzipped Agora folder in VS Code.

Rust and uv are only needed when starting from source. Run these in the repository root to build the Windows template and the extension:

```powershell
# Windows PowerShell
cargo build --locked -p agora-server --bin agora-server
uv run --locked scripts/package_vscode.py --portable
```

Start with the free demo in the VS Code terminal. Each run creates a new throwaway project.

```powershell
# Windows PowerShell
node agora.cjs --demo
```

The screen should show "mock GPT → mock Claude". For a Claude-led demo use `node agora.cjs --demo --lead=claude`. Enter "order cancellation timed out, avoid double refunds"; the demo always returns this case. Approve by option number, one document at a time. At the implementation gate, `/build git status --short` demonstrates isolation and command execution; it only proves Git can read the status, not that refunds work. Then open the `.diff` in the record folder; only `/apply` writes the mock file into the throwaway project.

### Real mode

Sign in with your subscriptions (skip if already signed in). Never provide an API key.

```powershell
# Windows PowerShell
codex login
claude auth login
node agora.cjs
```

`node agora.cjs` starts the PM interview directly. It uses a compatible server on local port 4717, or starts the bundled server with a local data folder. By default it creates a separate `workspace` Git project and calls Codex and Claude through the server, so you do not open two CLIs by hand. The demo uses port 4799. If the version or mode does not match, check the running server and retry.

Native chats also keep the `$agora-start` / `/agora-start` aliases and the `$agora-pm` / `/agora-pm` summaries. Native runs are recorded in `docs/agora/<run-name>/`, separate from the terminal flow below. The outer chat's model and login are controlled by its host.

```powershell
# Windows PowerShell; for an existing project use its root, the second argument is the run name
node agora.cjs "D:\Projects\shop" cancel-order
```

Enter a one-line idea or `@D:\Projects\shop\requirements.md`. Requirements are limited to 12,000 characters of local Markdown or plain text. Remove personal data, keys and unlicensed content. An existing Git project is read at HEAD, so save uncommitted work first. A folder without Git history gets an initial snapshot from the engine after the implementation is approved; check its ignore list first.

| Terminal input | Behavior |
|---|---|
| `/status` | Show the current job, draft or output folder |
| `/ask why not just resend?` | Open a read-only side question; approvals are unchanged, and it costs one call |
| `/pm` | Show the summary, decisions and open choices from the same document version |
| `/decisions` | Show decision keys, sources and answers. In a native chat, just ask "what has been decided?" |
| `/pause` | Stop the current model job; approved documents stay, the unfinished turn must be redone |
| `/revise arch switch to Rust, list the migration cost` | Reopen Architect; the old version is kept and everything downstream becomes stale |
| `/add sd failure matrix list whether each error can be retried` | Add a required deliverable to a role |
| `/next` | Regenerate the draft from the current version |
| `/memory query` | If the tool is installed, search this run's local decision memory; approved versions win over old records |
| `/build cargo test` | Start the implementation after Dev is approved, with your own local test command |
| `/apply` | After the final approval and with an unchanged diff, apply the change to the working folder (may stage in Git, never pushes) |

Reopen the same folder and run name to resume. Use one interface per run at a time. If work was still running when you closed it, check the session record on the server, then `/pause` the old turn and `/next` to retry. Start a new run name after a run has been applied. Numbered Markdown files are the basis of approval; change them through commands, because direct edits trigger the hash check.

## Who decides what

The [role spec](../vscode/lib/roles.json) is shared by the launcher, the extension and `gpt_v1` in `GET /api/team`. Every output lists its purpose, and `source` points to the original diagram file. Diagrams 1–14 guide roles and conflict handling. The numbers in the diagrams are examples, not product targets.

| Key | Decision and hand-off | Tier |
|---|---|---|
| pm | Whose problem, how to measure it, which scenarios first. PRD, Persona, User Flow, Backlog and Roadmap go to UX, SA and QA | 1 |
| plan | Split the work into acceptable slices, with owners, cross-role conflicts and options | 3 |
| ux | Journey, Wireframe, Prototype, Mockup and Design System find blockers and interface states | 1 |
| sa | Use Case, states, business rules, data dictionary, permission matrix and exception flow define system judgments | 2 |
| arch | C4 diagram, ADR, NFR, service boundaries and integration patterns define measurable reliability, cost and technology choices | 2 |
| sd | Scope, capacity and data invariants; module, API, sequence, component and class design; trade-offs and counter-examples. 10 outputs, 26 labels, two diagram formats and dependency time budgets are checked automatically | 2 |
| dba | ERD, tables and indexes, transactions, backup and recovery, governance; aligned with Architect on consistency, then handed to back-end and data engineers | 2 |
| dev | Front-end interaction, back-end contracts, mobile weak networks, data re-runs. Code, unit tests, docs, build artifacts and tech spikes as needed | 2 |
| qa | Test cases, plan, defects, regression automation and coverage. Counter-examples traced back to the PRD; AI tasks get their own scoring rubric | 2 |
| ops | CI/CD, environments, monitoring, runbook, incident review. SLOs, alerts, rollback, and local checks for SQL parameterization, XSS encoding and command-argument isolation | 2 |
| final | Trace every requirement, decision, file, test and reviewer objection; list unknowns | 3 |

Previously approved designs are kept. For an old SD draft, run `/revise sd redo with the new design spec`, then `/next`.

All 11 stages share the grill-me method: check documents and confirmed answers first, and ask one question only when there is a new trade-off. When the only option is "approve this version", check the sources and deliverables and still approve explicitly. If a different situation reuses the same decision key, reopen that stage and split the key. To change an interview answer, ask the agent to reopen PM and revise the interview.

Stages are approved in order, and any stage already reached can be reopened. Business conditions go back to SA, interface details to SD, cross-service trade-offs to Architect. Only the engineer accepts a trade-off. Dev's first document is an implementation plan; the real result is the isolated diff, verification records and the cross-review. A failed test or review gets one automatic revision. QA and SRE documents do not prove that deployment or security testing has happened.

Each run checks the lead's model list and known refusals first. A refused new model usually means an old CLI: on 2026-12-14 codex-cli 0.147.0 refused every 6.x model, and after upgrading to 0.177.4, 6.1, 6.2 and 6.3 all worked. Tier 1 falls back to tier 2 when unavailable or incomplete; a tier 2 redo uses high effort when available. Tier 3 runs once each for planning and final review; a redo uses tier 2. If a model is unavailable the run stops; only `--fallback` lets tier 3 use tier 2 at high effort, and older generations are never used. A required cross-review that failed or was skipped blocks approval; `rereview` re-runs it. After 3 blocked rounds on one role, Agora suggests revising upstream and narrowing scope, and revisions after a block carry the "remove mechanisms first" principle (lesson 0027). Review standard: a high objection must quote the source, otherwise it becomes medium; a revision is reviewed against the previous round's highs (lesson 0028). A blocked draft is revised on its previous version, changing only the objected sections (lesson 0029). An expired CLI login opens a login window; an exhausted quota suggests OmniRoute. A run reserves at most 36 calls, 4 of them for the implementation and its review. Hitting a quota limit stops the run instead of rerouting to the other family. Model output is checked for structure and missing parts only; correctness must be verified by people and tests.

`run.json`, versioned documents and diffs live in the folder shown at start. Real runs use `.agora-data/v1` under your home folder; demos use the system temp folder. Long documents are marked as excerpts, and the full content stays local. The PM summary never changes the engineering spec. V1 installs no global hooks, does not deploy to production and never publishes articles automatically.

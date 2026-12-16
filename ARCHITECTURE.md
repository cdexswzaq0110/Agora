# Architecture

Agora is a Rust engine with an embedded HTTP server, wrapped in a Tauri window.

- The engine drives Claude Code and Codex through their CLIs, so they are real agents working on your subscription inside your repository folder.
- The server exposes the same engine to the desktop window, the browser, the phone and MCP clients.

Subsystem details are in [docs/tech/](docs/tech/README.md) (Traditional Chinese); this document only explains **why** it is split this way. The VS Code V1 harness (`vscode/lib/harness.js`) sits on top of the same server and is described in [docs/vscode-v1.md](docs/vscode-v1.md).

```mermaid
flowchart TB
    subgraph Clients["One web/ interface"]
        D["Tauri window"]
        B["Browser"]
        P["Mobile PWA"]
    end
    MCPC["Claude Code / Codex<br/>(MCP clients)"] --> MCP["agora-mcp"]
    subgraph Server["agora-server（axum）"]
        G["guard: local trust / paired cookie / same-origin JSON / CSP"]
        API["REST + SSE"]
    end
    subgraph Core["agora-core"]
        EN["Engine"]
        M["modes: workshop / solo / collab / discuss / debate"]
        GT["git: worktree isolation"]
        CP["compact / memory / repo: context"]
        DG["digest: daily intel"]
        SC["scheduler: digest and scheduled projects"]
        PR["Provider trait"]
    end
    D & B & P --> G --> API --> EN
    MCP -->|HTTP| API
    EN --> M --> PR
    M --> GT
    M --> CP
    SC --> EN
    EN --> DG --> PR
    PR --> CC["claude -p stream-json"]
    PR --> CX["codex exec --json + app-server"]
    PR --> MK["MockProvider (tests, demo)"]
```

## Design principles

1. **Subscription CLIs only, with the billing guard in code** ([ADR 0001](docs/adr/0001-cli-only-never-paid-api.md)): environment variables are cleared before start, Claude's `apiKeySource` is checked, Codex's account type is confirmed, and anything unconfirmed does not run (fail closed).
2. **Discuss, get human approval, then implement** ([ADR 0003](docs/adr/0003-workshop-approval-gate.md)). The most expensive and riskiest step always comes after a human decision. The exception is v0.7's "quick fix", a gate-less mode the user chooses explicitly; its changes still stay in a worktree and are applied by a human ([ADR 0005](docs/adr/0005-one-click-presets-and-vscode.md)).
3. **Isolated writes, human apply** ([ADR 0004](docs/adr/0004-worktree-without-commits.md)). Models edit files in a git worktree; Agora never commits for you.
4. **Cost is always bounded**: turn limits (hard cap 24), revision limits, plan revision limits (2), and a quota guard with rerouting before each call. At a limit, the current result is delivered with the reason recorded.
5. **Never drop data silently**: memory compaction, retrieval, guard triggers, rerouting, refused models and failed digest sources are all recorded.
6. **Code caps the evidence level**: nothing is "confirmed" without a passing verification command; conclusions based only on model judgment are at most "inferred".
7. **One server for every interface** ([ADR 0002](docs/adr/0002-rust-core-embedded-http-tauri-shell.md)). The phone must use HTTP, so the desktop does too; there is one front end and no Tauri IPC in the pages.
8. **Agents never get your personal tools**: personal MCP servers, plugins and hooks are isolated by default ([lesson 0007](docs/lessons/0007-cli-personal-config-leaks-into-agent-runs.md)).
9. **Derived state is reconciled from the source, not from events** (v0.5): each project-team phase is a plan-only workshop project, and phase state is re-derived idempotently from project records on every read, start and change, so a missed event or a restart cannot leave them inconsistent.
10. **Review verdicts are decided by code** (v0.6, after review-bridge): acceptance criteria are split and sealed by code at approval; the reviewer answers each one with evidence; incomplete or unsupported replies are rejected; version fingerprints prove the reviewed version is the verified one; methods (skills) are injected deterministically per stage with a receipt.
11. **Testable offline**: `MockProvider` is deterministic. All modes, the approval gate, worktrees, digest, trust model and MCP are tested without calling a CLI or spending quota.
12. **Code is the manager, models are workers**: what happens next, which model is called and with what permissions are all in code; each sub-agent is one CLI call, agents hand off only through documents, and important claims must be verifiable by code.

## Module map

| Concern | Module |
|---|---|
| Scheduling, cost caps, quota guard and rerouting, interjections, forks, blind review | `engine/{mod,runner}.rs` |
| Modes and the approval gate | `engine/modes.rs`, `engine/ops.rs::decide` |
| CLI drivers and billing guard | `provider/{claude,codex,proc,stream,resolve}.rs` |
| Worktree isolation, diff, apply | `git.rs`, `engine/ops.rs` |
| Daily tech digest | `digest/{sources,rank,mod}.rs`, `scheduler.rs` |
| Quota, history, statistics | `quota.rs`, `history.rs` |
| Memory compaction, retrieval memory, repository snapshots | `compact.rs`, `memory.rs`, `repo.rs`, `prompts.rs` |
| Trust model | `agora-server/src/{auth,lib,v2}.rs` |
| Templates and export (ADR, lessons, Markdown) | `templates.rs`, `export.rs` |
| Project team | `team.rs`, `engine/team_ops.rs`, `engine/modes.rs::team_stage`, `agora-server/src/team_api.rs` |
| Acceptance contract, two-stage review, fingerprints, read-only proof | `review.rs`, `engine/modes.rs::plan_build_loop`, `git.rs::fingerprint`, `engine/ops.rs::prove_readonly` |
| Serendipity skill registry and injection | `skills.rs`, `harness/se/` |
| One-click presets, verification detection | `quick.rs`, `engine/quick_ops.rs`, `web/js/quick.js` |
| Delivery pipeline and system design SOP | `pipeline.rs`, `engine/modes.rs::deliver`, `harness/sd/` |
| Review salvage, suggested fixes, continuation, baseline for non-git folders | `review.rs::SpecParse::salvage`, `engine/ops.rs::continue_deliver`, `git.rs::ensure_baseline` |
| VS Code V1 harness (11 roles, routing, cross-review, rollback) | `vscode/lib/harness.js`, `vscode/lib/roles.json`, `vscode/lib/local-tools.js`, `vscode/lib/login.js` |
| Orchestrating sub-agents (work orders, parallel turns, loops) | `engine/runner.rs::{TurnPlan, turn, parallel}`, `engine/modes.rs::{deliver, worker_for, acceptance_reviewer}` |
| Interface | `web/js/*.js`, `web/app.css` |
| Desktop shell, MCP server | `src-tauri/src/main.rs`, `agora-server/src/bin/agora-mcp.rs` |

## Deliberately not done

- **Any API key path**, not even an optional one.
- **Committing for the user**: only uncommitted changes are produced; the decision stays with a human.
- **Automatically resuming interrupted projects**: they are marked interrupted on restart; only projects waiting for approval are kept for later approval.
- **Writing through MCP**: projects opened via MCP are read-only; workshops only produce plans.
- **A front-end framework or build step**: zero dependencies and `script-src 'self'` are deliberate.

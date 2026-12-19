<div align="center">

<img src="docs/images/agora-cover.png" alt="Agora cover: two card boxes connected by copper rails to a central gate and an inbox tray" width="100%">

# Agora

**An open-source harness that turns Claude Code and OpenAI Codex into one reviewed software team.**

Requirements → design → your approval → isolated implementation → cross-model review → acceptance → you apply.
Runs in VS Code, a Windows desktop app, the browser and your phone. **Subscription CLIs only: Agora never uses a paid API key.**

[Quick start](#quick-start) · [How it works](#how-it-works) · [Real-model results](#real-model-results) · [FAQ](#faq) · [繁體中文版 (zh-TW branch)](https://github.com/cdexswzaq0110/Agora/tree/zh-TW)

</div>

---

## What is Agora?

Agora is a **coding-agent harness**, not another agent. The workflow around the agents is fixed in code and tested; the actual coding is done by **Claude Code** and **Codex CLI** running on your own subscriptions. Agora decides who does what, what "done" means, and whether the evidence proves it.

- **11-stage software team**: PM → Planning → UX/UI → SA → Architect → SD → DBA → Dev → QA → DevOps/SRE → Final review. Each role has defined deliverables, the pain point it solves, and a Mermaid diagram.
- **Cross-model review**: when GPT writes, Claude reviews; when Claude writes, GPT reviews. Architect, SD, DBA and the final review must pass before you can approve them.
- **Rollback at every step**: every approved document is hashed (SHA-256). Reopening a stage invalidates everything downstream, and implementation happens in an isolated git worktree until you apply it.
- **Model tiers with escalation**: cheap models for interviews, mid-tier for engineering roles, the top tier only for planning and the final review.
- **No paid API path**: paid API environment variables are stripped, Claude runs are aborted if `apiKeySource` is not `none`, and Codex must report a ChatGPT account.

### At a glance

| | |
|---|---|
| Agents driven | Claude Code CLI, OpenAI Codex CLI |
| Interfaces | VS Code (native skills and extension), Windows desktop (Tauri 2), web, mobile PWA, MCP server |
| Core | Rust (`agora-core`, `agora-server` on axum), vanilla JS front end, Node harness for VS Code |
| Python tooling | managed by [uv](#why-uv) with a lock file |
| Tests | `cargo test --workspace` 264 passed; VS Code harness and native-entry suites pass offline with a mock provider |
| Platform verified | Windows 10/11 |
| License | MIT |

## Team Workbench 0.12.0

1. Install `agora-vscode-0.12.0.vsix` and start the matching desktop app. Open the target folder and press `Ctrl+Alt+A` or run **Agora: 團隊工作台 · 開始或接續**. With the repository skills installed you can also type `/start` in Claude Code or `$start` in Codex. Native chats keep their explicit approval rules.
2. Enter an idea or `@` followed by a full document path. Choose the lead. The other provider reviews each stage in a new panel run. Reuse the run name to resume, or choose a new name to change leads. Expand the timeline for model, time and token usage. Select a stage to see its handoff, rendered Mermaid diagram, original Markdown and prior revisions. Switch to PM for the summary.
3. Review options and tradeoffs. The 60-second default applies only when an ordinary question displays a countdown. Click the countdown or edit an answer to pause. Document sign-off, commands, apply and discard require explicit action. High-severity objections block approval. Adopt the proposed fix to start another review. Architect offers language, framework, storage, HTTP and test choices.
4. Ask about progress locally or start a read-only side question. Send feedback for a role’s next draft, or stop and revise to interrupt work immediately. Reopening a stage invalidates downstream revisions while preserving history. Name a new output and describe its purpose to add a deliverable. Reopen Architect to switch languages.
5. Commit the intended baseline and confirm the verification command. Real implementation and verification require a git worktree and Docker. Inspect the workspace, source files and diff before applying or discarding. Use the separate small-change tab for short edits. Subscription CLIs only.

| Role handoff and conversation | Stack choices |
|---|---|
| ![PM and Mermaid](docs/images/workbench-role.png) | ![Stack choices](docs/images/workbench-choices.png) |

Captured from the Webview component against the demo server with simulated metrics. [Verification record](docs/devlog/2026-12-19-workbench.md)

## Quick start

### VS Code (recommended)

1. Clone or unzip Agora and open the **root folder** (it contains `AGENTS.md`, `CLAUDE.md`, `.agents`, `.claude`, `.agora`) in VS Code. You need Git and Node.js 20+.
2. Sign in to both CLIs with your personal subscriptions:

```powershell
claude auth login
```

```powershell
codex login
```

3. In the Codex or Claude Code chat, type one line. The agent interviews you first, then drafts each stage for your approval.

| Host | Start with | Who leads |
|---|---|---|
| Codex | `$start I want an internal knowledge base, interview me first` | GPT leads, Claude reviews |
| Claude Code | `/start I want an internal knowledge base, interview me first` | Claude leads, GPT reviews |

Talk to it in plain language: "explain why you recommend option 2", "reopen SD and add a retry failure matrix", "approve option 2 of 1-pm.md". If a CLI login has expired, Agora opens the login command in a terminal window so you only click **Log in**.

### Desktop app

Download `Agora_<version>_x64-setup.exe` from [Releases](https://github.com/cdexswzaq0110/Agora/releases). Updates are signature-verified. The installer is not code-signed, so Windows SmartScreen asks once (More info → Run anyway).

### From source

```powershell
cargo build --locked -p agora-server --bin agora-server
node vscode/test/native.mjs
```

```powershell
cargo run -p agora-server -- --demo --port 4799 --data $env:TEMP\agora-dev
```

The demo server uses a mock model and a throwaway data folder; open <http://127.0.0.1:4799/>.

## How it works

### The team, stage by stage

| # | Role | Main deliverables | Pain point it solves |
|---|---|---|---|
| 01 | PM | PRD, Persona, User Flow, Backlog, Roadmap | A one-line idea has no testable acceptance criteria |
| 02 | Planning | Ownership, conflicts, smallest acceptable slice | Work waits on work nobody owns |
| 03 | UX/UI | Journey, Wireframe, Prototype, Mockup, Design System | Users do not know what happens after an error |
| 04 | SA | Use Case, State Diagram, Business Rules, Data Dictionary, Permission Matrix, Exception Flow | Business language is ambiguous |
| 05 | Architect | Architecture Diagram, ADR, NFR Spec, Service Boundary, Integration Pattern | No agreed behavior when a dependency fails |
| 06 | SD | 10 outputs: scope, capacity, data integrity, modules, API spec, sequence, components, classes, trade-offs, verification | Two engineers build incompatible behavior from one spec |
| 07 | DBA | ERD, Schema + Index, Transaction, Backup Plan, Data Governance | Data that is wrong, slow or unrecoverable |
| 08 | Dev | Code, Unit Tests, Docs, Build Artifacts, Tech Spike | Code without evidence |
| 09 | QA | Test Case, Test Plan, Bug Report, Automation, Coverage | "It passed" without counter-examples |
| 10 | DevOps/SRE | CI/CD, IaC, Monitoring, Runbook, Incident Report, **Security Test** | No rollback, no alert, no attack-surface check |
| 11 | Final review | Acceptance matrix, risks, traceability | Shipping without tracing tests back to requirements |

The DevOps/SRE **Security Test** must cover **SQL injection, XSS and command injection** separately (attack surface, test cases, expected blocking result, command). A draft missing any of the three is rejected. Tests run only locally or in an authorized environment.

Every draft lists options with **pros, cons and a recommendation**. You approve by number, ask a side question without blocking the flow, add deliverables to a role (`/add sd ...`), or reopen any stage (`/revise sd ...`).

### Two leads, three model tiers

| Tier | Used for | GPT leads | Claude leads |
|---|---|---|---|
| 1 | PM, UX, side questions | gpt-6.1-sol → 6.2-sol | Sonnet → Opus |
| 2 | SA, Architect, SD, DBA, Dev, QA, DevOps/SRE, and reviewing the other family | gpt-6.2-sol | Opus |
| 3 | Planning and final review, once each | gpt-6.3-astra | Opus (high effort) |

- **Escalation**: if tier 1 is unavailable or its output fails validation, it moves to tier 2; tier 2 retries once at high effort.
- **No silent downgrade**: if a model is refused, the run stops and explains why. Older-generation fallbacks are never used.
- **Call budget**: at most 36 model calls per run, with 4 reserved for the implementation and its review.
- **Quota guard**: a call is refused when a usage window reaches 97%.

### Cross-model review rules

- A **high** objection must quote the draft or an approved document. Without quoted evidence it is downgraded to medium.
- Details owned by a later role are at most medium.
- A revised draft is reviewed against the previous round's high objections, so each round cannot move the goalposts.
- A blocked draft is revised **on its previous version**: the lead edits only the objected sections instead of rewriting everything.
- After 3 blocked rounds on one role, Agora suggests narrowing the upstream document instead.
- A required review that failed or was skipped blocks approval; `rereview` re-runs only the review.

### Architecture

```mermaid
flowchart TB
    subgraph UI["Interfaces"]
        VSC["VS Code skills + extension"]
        DESK["Desktop (Tauri 2)"]
        WEB["Browser / mobile PWA"]
    end
    MCPC["Claude Code / Codex as MCP clients"] -->|stdio JSON-RPC| MCPS["agora-mcp"]
    subgraph SRV["agora-server (axum)"]
        API["REST API + SSE"]
    end
    subgraph CORE["agora-core"]
        ENG["Engine: scheduling, budget, quota guard"]
        REV["Review: contracts, parsing, verification"]
        GIT["git: worktree, diff, apply, fingerprints"]
    end
    subgraph CLI["Your subscription CLIs"]
        CL["claude -p --output-format stream-json"]
        CX["codex exec --json"]
    end
    VSC & DESK & WEB --> API --> ENG
    MCPS -->|HTTP| API
    ENG --> REV & GIT
    ENG --> CL & CX
```

| Layer | Path | Responsibility |
|---|---|---|
| Interfaces | `web/`, `vscode/`, `src-tauri/` | Screens, approvals, answer boxes, diffs, tray, notifications, auto-update |
| Server | `crates/agora-server` | HTTP API, SSE events, pairing and trust, embedded front end, MCP server |
| Engine | `crates/agora-core` | All workflow rules, independent of any UI |
| Providers | `crates/agora-core/src/provider` | Starting CLIs, parsing streams, paid-API guard, quota reading |
| Team Workbench harness | `vscode/lib/harness.js`, `vscode/lib/roles.json` | 11 roles, model routing, cross-review, rollback |

### Integrated tools

| Tool | What it does in Agora |
|---|---|
| [Agent Skills](https://github.com/addyosmani/agent-skills) | One pinned, SkillSpector-scanned skill per role |
| [andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | Coding guidelines for Dev, hash-pinned |
| [Graphify](https://github.com/Graphify-Labs/graphify) (`graphifyy` 0.9.130) | Local code map for SA, Architect, SD, DBA and Dev; forced to `GRAPHIFY_BACKEND=none` so it never calls a model |
| [Ponytail](https://github.com/DietrichGebert/ponytail) | Terse-output style: median output tokens −40.9% in an n=3 A/B |
| [Lemo Opuscar](https://github.com/lemomo-ai/lemo-opuscar) | Pinned Assembly-Line Diagram style and local renderer for the flow video; its setup script was flagged HIGH and is never run |
| [NVIDIA SkillSpector](https://github.com/NVIDIA/SkillSpector) | Every third-party skill is scanned before use |
| [agent-memory](https://github.com/tigerless-labs/agent-memory) | Optional decision memory in Markdown + SQLite |
| [Agent Reach](https://github.com/Panniantong/agent-reach) | Reads public web pages for research; no social logins or browser cookies |
| [FreeLLMAPI](https://github.com/tashfeenahmed/freellmapi) (0.8.7), [OmniRoute](https://github.com/cheaper-inference/OmniRoute) (3.8.55) | Free-model listing, and a routing dashboard when a quota runs out |

Details and measurements: [docs/v1-tools.md](docs/v1-tools.md).

## Real-model results

All runs used subscription CLIs on a throwaway project: a Python package `refund_guard` that must never refund one order twice, with timeouts, retries, idempotency keys and a pending-reconciliation state. Acceptance command: `uv run --no-project --with pytest python -m pytest -q`.

| Run | Result |
|---|---|
| GPT leads, Claude reviews | All 11 stages approved, 24 model calls, about 27 minutes. Implementation: 10 files, 540 lines, **23 tests passed**. |
| Claude leads, GPT reviews | Stuck at Architect for 14 rounds. After the review calibration and on-previous-version revisions, **Architect passed GPT review** (0 high, 5 medium). Stages SD onward not yet re-run. |
| Single agent baseline (Claude Opus, one session) | 4 min 16 s, **23 tests passed**, blind review 0 high / 7 medium. The 11-stage GPT run's code got 2 high / 6 medium, both about a requirement dropped at the planning stage. |

The baseline is n=1 and uses a different model family, so it does not prove either approach better. It did show one weakness: a recommended option can quietly drop a requirement, and Planning is not cross-reviewed. See [lesson 0030](docs/lessons/0030-single-agent-baseline.md).

## FAQ

**Does Agora use the Anthropic or OpenAI API?**
No. It starts the `claude` and `codex` CLIs you are already signed in to. Paid API variables are removed before every run, and a run that reports an API key source is stopped.

**Is a multi-agent pipeline better than one agent?**
Not automatically. Hand-offs lose context and cost more calls. Agora keeps the hand-offs as hashed documents and spends its extra calls on cross-model review, which caught real bugs in our runs. For small, well-specified tasks a single agent was about 6× faster in our baseline.

**Can I undo a step?**
Yes. `/revise <role>` reopens any stage; every later approval becomes stale and stays in history. Code changes stay in an isolated worktree until you run `/apply`, and Agora never commits for you.

**Which models does it use?**
GPT: gpt-6.1-sol, gpt-6.2-sol and gpt-6.3-astra. Claude: Sonnet and Opus. Tiers are listed in [How it works](#two-leads-three-model-tiers).

**What happens when my quota runs out?**
The quota guard refuses calls at 97% of a window. The run stops cleanly and can resume later; failed reviews can be re-run alone with `rereview`.

**How is this different from Orca, Conductor or other agent IDEs?**
Those focus on running many agents in parallel. Agora focuses on one piece of work going through defined roles, approval gates and cross-model review. They can be combined.

**Does it work on macOS or Linux?**
The Rust core and the VS Code harness are cross-platform in principle, but only Windows has been verified.

## Why uv

uv is a single Rust binary that replaces pip, venv, pip-tools and pyenv.

1. The resolver reads `pyproject.toml` and writes one cross-platform `uv.lock`.
2. Packages live in a global cache and are hard-linked into each `.venv`, so each version downloads once.
3. `uv run` syncs `.venv` against the lock file before running, so every run uses the locked versions.
4. uv also installs and manages the Python interpreter itself.

Agora uses it so tool versions are reproducible on your machine, in CI and in a fresh clone, without touching the system Python. `uv run --locked` stops if the lock file is out of date. Third-party tools (SkillSpector, Agent Reach, Graphify) are installed with `uv tool install` into their own environments and pinned in `scripts/tools.lock.json`.

## Project structure

```text
crates/agora-core/     engine (no UI dependencies)
crates/agora-server/   axum server, trust model, embedded web/, agora-mcp
src-tauri/             desktop shell: window, tray, usage widget, notifications, auto-update
web/                   front end (vanilla ES modules, no build step)
vscode/                VS Code harness (lib/harness.js, lib/roles.json) and extension
harness/               methods injected into prompts (Serendipity skills, system design SOP, grill-me)
scripts/               tools.py, release.py, package_vscode.py, check-web.mjs
eval/                  evaluation set and real-model drivers
docs/                  adr, tech, devlog, lessons, design, CHANGELOG
```

### Development commands

```powershell
cargo test --workspace
```

```powershell
node vscode/test/harness.mjs
```

```powershell
node scripts/check-web.mjs
```

```powershell
uv run --locked scripts/tools.py install
```

All tests run offline with a deterministic mock provider and spend no quota.

## MCP server

`agora-mcp.exe` is a stdio MCP server (JSON-RPC 2.0) that talks to the local Agora API.

| Tool | Purpose |
|---|---|
| `agora_discuss` | Ask Claude and GPT to answer, discuss, debate or propose (read-only) |
| `agora_session` | Read a project's Markdown record |
| `agora_digest` | Read the daily tech digest |
| `agora_usage` | Read remaining quota |

```powershell
claude mcp add agora -- "C:\path\to\agora-mcp.exe"
```

## Limitations

- Only a few full real-model runs so far; the Claude-led flow has not finished all 11 stages yet.
- Slower than a single agent on small tasks.
- LLM review is not deterministic; that is why high objections need quoted evidence and verification is done by code.
- Only Claude Code and Codex are supported, and only Windows is verified. No CI on GitHub yet.

## Documentation

| Topic | Where |
|---|---|
| Team Workbench manual | [docs/vscode-v1.md](docs/vscode-v1.md) |
| Tools and measurements | [docs/v1-tools.md](docs/v1-tools.md) |
| Version history | [docs/CHANGELOG.md](docs/CHANGELOG.md) |
| Architecture | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Decisions (ADR) | [docs/adr/](docs/adr/) |
| Lessons learned | [docs/lessons/INDEX.md](docs/lessons/INDEX.md) |
| Dev logs | [docs/devlog/](docs/devlog/README.md) |
| Machine-readable summary | [llms.txt](llms.txt) |

Design notes, dev logs and lessons were written in Traditional Chinese and are being translated. The complete Chinese documentation is on the [`zh-TW` branch](https://github.com/cdexswzaq0110/Agora/tree/zh-TW).

## Related projects

- [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany): evidence levels, lesson and ADR format, and the skills injected into prompts.
- [Agent Kernel](https://github.com/cdexswzaq0110/Agent-System-Design): cost-bounded review and context compression principles.
- [Portfolio](https://cdexswzaq0110.github.io/): case studies by the author.

## Citation

If you use Agora in research or writing, cite it with [CITATION.cff](CITATION.cff).

## License

MIT. See [LICENSE](LICENSE).

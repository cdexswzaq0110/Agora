# Changelog

What each version did and why. How to use Agora and how it works is in the [README](../README.md); the process and evidence for each round are in the [dev logs](devlog/README.md) (Traditional Chinese).

| Version | Date | Summary | Dev log |
|---|---|---|---|
| 0.11.0 (cont.) | 2026-12-16 | Single-agent baseline against the 11-stage run: same task, single agent 6× faster, blind review 0 high vs 2 high; a recommended option had dropped a requirement at Planning | [lesson 0030](lessons/0030-single-agent-baseline.md) |
| 0.11.0 (cont.) | 2026-12-15 | A blocked draft is revised on its previous version, changing only the objected sections; the Claude-led Architect then passed GPT review | [28](devlog/2026-12-14-28-tools-and-real-runs.md) |
| 0.11.0 (cont.) | 2026-12-15 | Review calibration: high objections must quote the source or become medium; revisions are reviewed against the previous round's highs; reviewed drafts limited to 12,000 characters; the top-level diagram is sent for review | [28](devlog/2026-12-14-28-tools-and-real-runs.md) |
| 0.11.0 (cont.) | 2026-12-14 | Tools wired in (Karpathy guidelines, Agent Skills, Graphify, OmniRoute); expired CLI logins open a login window; DevOps must deliver SQL injection / XSS / command injection tests; non-converging revisions suggest revising upstream; real-model run with GPT leading passed all 11 stages | [28](devlog/2026-12-14-28-tools-and-real-runs.md) |
| 0.11.0 (cont.) | 2026-12-14 | V1 can be led by Claude with GPT reviewing, sharing one flow with GPT-led runs; core design documents are cross-reviewed; an unavailable model stops the run and downgrades only with explicit consent. After a second design review with gpt-6.3-astra: failed reviews block approval, `rereview`, exact VERDICT parsing, conditional QA review, no 5.x fallback | [27](devlog/2026-12-14-27-claude-lead.md) |
| 0.11.0 | 2026-12-13 | Native VS Code agents share interview and approval decisions; 11-stage questions, revisions and acceptance, with a before/after comparison | [26](devlog/2026-12-13-26-decisions.md) |
| 0.10.0 | 2026-12-02 | Read-later: paste a URL, image or video → key-point notes, filed by category into Obsidian; share from the phone | [16](devlog/2026-12-02-16-v0.10-inbox.md) |
| 0.9.2 | 2026-12-02 | Fixes after a live interview: review is no longer all-or-nothing, every question gets an answer box, failed acceptance comes with a fix, non-git folders can be isolated; lessons distilled from three agent projects (reference injection, required verification, verified finding locations, secret scan before apply); network security and Docker drafts | [15](devlog/2026-12-02-15-v0.9.2.md) |
| 0.9.1 | 2026-12-01 | Codex review worked end to end for the first time (Windows sandbox, worktree path, app-server stderr) | [14](devlog/2026-12-01-14-v0.9.1.md) |
| 0.9 | 2026-11-30 | Down to four nouns: repository, topic, project, delivery; evaluation set | [12](devlog/2026-11-30-12-v0.9.md), [13](devlog/2026-11-30-13-eval.md) |
| 0.8.x | 2026-11-29–30 | Maintenance after delivery, VS Code "this file", full flow with real models | [09](devlog/2026-11-29-09-v0.8.md), [10](devlog/2026-11-29-10-v0.8.1.md), [11](devlog/2026-11-30-11-v0.8.2.md) |
| 0.7 | 2026-11-28–29 | One-click hand-off, delivery pipeline, VS Code extension, auto-update | [07](devlog/2026-11-28-07-v0.7.md), [08](devlog/2026-11-29-08-auto-update.md) |
| 0.6 | 2026-11-17–28 | Review verdicts decided by code, Serendipity skills | [06](devlog/2026-11-17-06-v0.6.md), [06.1](devlog/2026-11-28-06-v0.6.1.md) |
| 0.5 | 2026-11-16 | Project team (18 roles, five phases) | [05](devlog/2026-11-16-05-v0.5.md) |
| 0.4 | 2026-11-16 | Reasoning effort, digest comparison, comments on plan sections, phone QR | [04](devlog/2026-11-16-04-v0.4.md) |
| 0.3 | 2026-11-16 | Interface redesign | [03](devlog/2026-11-16-03-v0.3-ui.md) |
| 0.2 | 2026-11-16 | Plan workshop, daily tech digest | [02](devlog/2026-11-16-02-v0.2-workshop-and-digest.md) |
| 0.1 | 2026-11-16 | Foundation: two CLIs, four collaboration modes, usage, billing guard | [01](devlog/2026-11-16-01-v0.1-foundation.md) |

## 0.10.0: Read-later (URLs, images, videos → Obsidian notes)

Starting point, in the user's words: "I often have an image, a video or a URL, but I forget to look at it", and "I want an Obsidian vault where I can quickly summarize and categorize them".

- A **Read later** tab: paste a URL or text, paste or drop images and videos. On the phone, pick from the gallery or use Share → Agora.
- Code reads the content first (full web page text, `yt-dlp` subtitles, `ffmpeg` frames), then one CLI model summarizes it. Each note states what was seen while summarizing.
- Notes are written by category into the vault's read-later folder with YAML properties; a home note lists unread items and categories; marking an item as read updates the note. Removing an item from the list keeps the note.
- The first real-model run found two bugs, both fixed: "(cannot tell, to confirm)" was treated as a category, and an old yt-dlp was blocked by YouTube (now falls back to the video page and explains the fix).
- [Tech note 20](tech/20-inbox-obsidian.md).

**Same version: a planted-defect review benchmark**

- `bench/review-defects`: 11 tasks, 8 planted defects, measuring missed and false blocks in spec review with real models. Claude and Codex both caught 8/8 with 0 false positives.
- Hard set `bench/review-defects/hard`: 13 tasks, 9 defects where the tests named in the criteria exist and pass but cannot detect the defect. Three runs each: Codex missed 3/27, Claude 2/27, all on the same task (a shared default list); code verification added no extra blocks and no false blocks.
- Root cause of the misses: the spec-review prompt said "do not judge quality", so Claude filed real bugs as quality issues and Codex only checked whether tests passed. Adding "the condition must hold for all inputs" got both to 6/6. This sentence is now in the spec-review and regression prompts (`prompts::ALL_INPUTS`).
- The spec-review parser accepts Codex's formats (round written in `path`, unfenced `review.result`); rejected Codex replies dropped from 6 to 1, false blocks from 2 to 0.

**Same version: four improvements learned from three agent projects**

- An expired login or exhausted quota marks a model unavailable; read-later and the digest retry once on the other family. Recovery within a minute after logging in again.
- When a criterion names a test, code checks it: a failure becomes "not passed", a missing test becomes "cannot confirm".
- Weakened tests (removed assertions, new skips, deleted test files) are flagged to the spec reviewer.
- When a failed criterion is later fixed, the suggested repository-memory text is a lesson drafted by code. [Dev log 20](devlog/2026-12-09-20-agent-patterns.md).

**Same version: videos without subtitles**

- Read-later supports Facebook and Instagram video URLs. Without subtitles, only the audio is downloaded and transcribed locally with faster-whisper, then deleted. [Dev log 19](devlog/2026-12-07-19-video-speech.md).

**Same version: memos**

- A sticky-note wall of categories and items, shared between the PC and paired phones. Plain text, no model, no quota. An unreadable memo file raises an error and is kept instead of being overwritten. [Dev log 18](devlog/2026-12-07-18-memos.md).

**Same version: isolated execution (Docker)**

- The implementer's CLI and the verification command can run in a Docker container that mounts only this project's worktree plus copies of the two CLI logins, carries no host environment variables, runs as non-root with memory and process limits. Analysis, design, review, diff and apply stay local.
- The container uses its own logins (a volume), `node_modules` / `.venv` live in volumes, `.git` is read-only, one container at a time, leftovers removed at start, and paths with spaces, CJK characters or commas mount correctly. All tested with real Docker. [Tech note 19](tech/19-docker-and-security.md).

**Same version: requirement interviews use grill-me**

- The analyst follows [grill-me](https://github.com/mattpocock/skills) (MIT): look up what can be looked up, and after each answer ask only what that answer opened. Every question still has a default answer; at most 3 rounds. Compared on only 2 tasks with real models, with mixed results: [dev log](devlog/2026-12-07-17-grill-me.md).

## 0.9.2: fixes after a live interview

Starting point: Agora was used live in an interview to build a brand-visibility monitor. Analysis, design, three slices and four test runs passed, but the run stopped at "review reply rejected twice" and all 12 acceptance criteria showed "?". Root causes and fixes ([lesson 0021](lessons/0021-review-parser-rejected-two-real-answers.md)):

- **Review is no longer all-or-nothing**: the parser accepts real reviewer formats; after a retry, only the criteria whose evidence cannot be found become "cannot confirm"; a failure always goes back for revision; changing a failure to a pass requires a reason.
- **Revision and review are done by different families.**
- **The analyst decides details and asks only about unclear points, always with a default answer.** Acceptance criteria come only from the user's requirements.
- **Every question has an answer box**, at the approval gate and on the result page; "hand back to the team" opens a follow-up project with the same documents, contract and worktree.
- **Failed acceptance always comes with a fix**, shown on the acceptance and result pages.
- **Non-git folders can be isolated** (initial `git init` snapshot; `node_modules/` and `.env` excluded), and new projects can be created at a path that does not exist yet.

**Second round of the same version: lessons distilled from three agent projects** (Claude and Codex discussed them in Agora's plan workshop; full text in [design/2026-12-02-distill](design/2026-12-02-distill/README.md), Traditional Chinese):

- References named by a skill are injected with it ([lesson 0022](lessons/0022-skill-named-a-reference-the-model-could-not-read.md)).
- Every acceptance criterion must state how it is verified; an incomplete contract is sent back to the analyst once.
- Code verifies the location of quality findings; a "high" without a findable location becomes "medium".
- New lines are scanned before apply: private keys and known token formats block until confirmed; hard-coded passwords are logged.

**Security, mobile and deployment**: only local, private-network and Tailscale connections; paired devices expire after 30 idle days; API responses are `no-store`; the QR code updates when the network changes; Docker drafts with an admin token (not yet built or verified).

## 0.9.1: Codex review works end to end

Before this, the Codex weekly quota was above 97% in every real run, so all reviews were rerouted to Claude. The first real Codex review exposed three problems that only show up in real runs: read-only runs also need the Windows sandbox ([0018](lessons/0018-read-only-codex-reviewer-had-no-windows-sandbox.md)), the prompt must name the worktree as the working folder ([0019](lessons/0019-prompt-named-the-project-folder-not-the-worktree.md)), and the app-server probe must read stderr ([0020](lessons/0020-app-server-probe-never-read-stderr.md)).

## 0.9: four nouns

| Noun | In one sentence |
|---|---|
| **Repository** | A folder (git repo). Agora works here and never commits for you. |
| **Topic** | An idea you cannot yet describe as "done". Write it down, let Claude and Codex discuss it, then **turn it into a project**. |
| **Project** | Work whose "done" you can describe, **handed to the Agent team**: requirements → vertical-slice design → your approval → implement and test each slice → per-criterion acceptance → you apply. |
| **Delivery** | The record left after a project is applied; regression checks and maintenance start here. |

Shortcut: **small change** (tiny and clear: implement → test → review, no documents, no stops). Before starting, ask one question: "Can I describe what done looks like?" Small and yes → small change; yes → project; no → topic.

- The architect splits work into **vertical slices** (at most 3, each with its own tests). Discussion, debate, roundtable, workshop and templates moved to "Advanced".
- **Evaluation set** ([eval/](../eval/README.md)): 12 tasks with hidden tests, pass@k / pass^k, compared with plain Claude Code.

## 0.8: maintenance after delivery

- **Delivery records** in `docs/agora/<project>/delivery.json` and `docs/agora/INDEX.md`: base commit, changed files with fingerprints, and for every criterion its task, files, latest verdict and evidence.
- **Maintenance page**: health, to-dos, deliveries grouped by feature, impact analysis (which criteria to re-check when a file changes).
- **Regression check**: read-only, criterion by criterion against current code; failures become to-dos automatically.
- **VS Code "this file"** (0.8.1): the panel shows which deliveries and criteria the open file belongs to. Decisions: [ADR-0008](adr/0008-maintenance-after-delivery.md).

## 0.7: one-click hand-off, VS Code extension

- **Delivery pipeline**: Claude writes the requirement analysis, Codex designs and assigns tasks, you approve before any code is written, tests run after each task, and acceptance is decided by code against sealed criteria. [ADR 0006](adr/0006-delivery-pipeline.md).
- **Quick fix** (Claude implements → project tests → Codex reviews, one revision) and **full delivery** (plan with acceptance criteria, approved by you first).
- Verification commands are auto-detected (`cargo test`, `npm test`, `pytest`, `go test ./...`).
- **VS Code extension** ([`vscode/`](../vscode/README.md)): hand off work from the sidebar, watch each turn live, approve plans, compare files in the diff editor, then apply. Everything is written in an isolated worktree; Agora never commits.

## 0.6: auditable review, Serendipity skills

- **Review verdicts decided by code** (after [review-bridge](https://github.com/fortes1219/review-bridge)): criteria are sealed as AC1…ACn on approval; spec review must give evidence for each pass; quality review runs only after all pass. Replies with missing criteria, missing evidence or a mismatched version do not count.
- **Version fingerprints** before verification, before review and after review; a workspace change during review voids it.
- **Read-only proof**: the settings page can prove the reviewer cannot write; unproven reviews are capped at "inferred".
- **Serendipity skills**: [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) v2.0.0 with 9 core skills, injected by Agora per stage and recorded per turn.

## 0.5: project team

- 18 roles across five phases (idea → feasibility → requirements and experience → technical design → task breakdown), each phase waiting for approval; feasibility can decide "do not build". Visible cost: 5, 9 or 11 model calls.
- Downstream documents based on an outdated upstream version are marked stale. Motion effects and a command palette (Ctrl/⌘+K). Tailscale integration that never overwrites existing services.

## 0.4

- Adjustable reasoning effort (low…max, validated against each model's real options), digest comparison with yesterday, comments on plan sections, mobile bottom navigation and keyboard shortcuts.
- Fix: after isolating personal CLI config, the Codex implementer could not write files ([lesson 0011](lessons/0011-isolating-cli-config-dropped-codex-write-sandbox.md)).

## 0.3: interface

- Proposals by Claude and GPT, cross-critique, merge and red-team before implementation. Home workbench, results-first project page, keyboard and ARIA support, 44px touch targets, dark theme.

## 0.2

- **Plan workshop**: independent proposals → cross-critique → merged plan with acceptance criteria → (red team) → **your approval** → implementation in a git worktree → verification → review → you check the diff and apply.
- **Daily tech digest** from Hacker News, GitHub Trending, Lobsters, Reddit, dev.to and Hugging Face Papers, with numbered sources.
- Also: templates, ADR and lesson export, rerouting when a quota is low, blind review, retrieval memory, scheduled projects, QR pairing, voice input, usage charts, MCP server.

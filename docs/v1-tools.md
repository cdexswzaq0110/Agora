# V1 local tools and public notes

Requires Git, uv, Node.js 20+ and npm. Everything installs into the local `target` folder; global CLI settings are never changed. Only pinned sources are downloaded, and installation needs network access. The launcher never downloads plugins on its own.

```powershell
# Windows PowerShell
uv run --locked scripts/tools.py install
uv run --locked scripts/tools.py check
uv run --locked scripts/tools.py scan .agents/skills/agora-start
uv run --locked scripts/tools.py router   # open the OmniRoute dashboard when a quota runs out
```

| Tool | Use and boundaries |
|---|---|
| [SkillSpector](https://github.com/NVIDIA/SkillSpector) | Scans a staged skill with a pinned version; `--no-llm` turns off model analysis. Package names and versions may still be sent to OSV. Installation stops on any risk or incomplete scan. A scan does not guarantee runtime safety. |
| [Ponytail](https://github.com/DietrichGebert/ponytail) | After installation, the Dev stage checks its SHA-256 and loads the terse-code rules that keep verification. Measured on 2026-12-14 with Sonnet 5.5, the same task 3 times per arm, every reply containing a function and tests: median output tokens 2,023 → 1,196, **40.9% fewer**. The cost is about 2,356 extra prompt characters per call. n=3 on one task; it does not generalize to every task. |
| [agent-memory](https://github.com/tigerless-labs/agent-memory) | On approval the launcher writes to this run's `memory` folder. Decisions are stored as Markdown and the index can be rebuilt. `/memory keyword` searches history. After a rollback the approval list in run.json wins. Auto-cleanup, background summarizing and global hooks are not enabled. |
| [Agent Reach](https://github.com/Panniantong/agent-reach) | `doctor` checks capabilities. Public sources are given by hand; it does not log in to social sites or read browser cookies. The example below sends a public URL to Jina, so never pass a private link. |
| [FreeLLMAPI](https://github.com/tashfeenahmed/freellmapi) | Only `freellmapi@0.8.7 list` runs, to check supported CLIs. No provider keys, no proxy, no prompt forwarding. Free quotas and automatic switching are not verified. |
| [andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | A pinned CLAUDE.md (think before coding, keep it simple, change only what is needed, define success). It is injected into Dev drafts and implementation prompts only if its SHA-256 matches. Upstream has no license, so it is downloaded into `target` at install time and not vendored. |
| [Agent Skills](https://github.com/addyosmani/agent-skills) | Each role gets the Overview, Red Flags and Verification sections (2,400 characters max each) of one skill: PM interview-me, Planning planning-and-task-breakdown, UX accessibility-engineering, SA constraint-driven-development, Architect documentation-and-adrs, SD api-and-interface-design, DBA deprecation-and-migration, Dev incremental-implementation, QA debugging-and-error-recovery, DevOps observability-and-instrumentation, Final code-review-and-quality. All pass SkillSpector first. security-and-hardening and ci-cd-and-automation were rated HIGH; spec-driven-development and test-driven-development had MEDIUM findings. None of those are used; DevOps security is enforced by the Security Test deliverable instead. |
| [Graphify](https://github.com/Graphify-Labs/graphify) | `graphifyy==0.9.130`. Before SA, Architect, SD, DBA and Dev drafts, it builds a local tree-sitter code map of an existing project and puts the summary, key nodes and subsystems into the prompt; an unchanged commit reuses the map. Output goes to the run record, not the project. `GRAPHIFY_BACKEND=none` is forced and API keys are removed: without that it silently calls `claude -p` to name subsystems, which sends code summaries out and spends quota. Measured on Agora itself: 3,902 nodes, 10,288 edges, 13.8 s, 0 tokens. |
| [OmniRoute](https://github.com/cheaper-inference/OmniRoute) | `omniroute@3.8.55`, installed into `target` with `--ignore-scripts`. When a quota runs out, the error suggests `uv run --locked scripts/tools.py router` to open its local dashboard, where you connect your own provider accounts. Agora never enters keys and never reroutes a role to a third-party provider, because that would take prompts outside the subscription CLIs and break the cross-family review guarantee. |
| [Lemo Opuscar](https://github.com/lemomo-ai/lemo-opuscar) | Only the pinned Assembly-Line Diagram style and the local rendering module are used. Upstream setup.sh deletes `.venv` when rebuilding, which the scan rated HIGH, so that skill is never run or installed. Static analysis could fully parse 4 of 8 renderer files; the commands, versions and output folder were checked by hand. Render only trusted local examples. |

```powershell
# Windows PowerShell, public URLs only
.\target\bin\agent-reach.exe web read https://cdexswzaq0110.github.io/ --backend jina

# Windows PowerShell, needs local Chrome and ffmpeg
$env:PLAYWRIGHT_CHROME = "C:\Program Files\Google\Chrome\Application\chrome.exe"
uv run --locked scripts/tools.py render
```

The video is written to `target/agora-flow.mp4` and is regenerated on each run. Edit `docs/film/film.js` to change the scenario. The VSIX itself never runs external memory tools or downloads skills.

## Daily intel on the personal site

Agora's daily digest writes a JSON file per day under the local data folder (`digests/YYYY-MM-DD.json`, with numbered sources). Run the exporter once without a site folder to preview titles, URLs and publishing rights. Only the second run, with a folder, adds the selected items to the site's `notes/daily.json`; it never pushes. The exporter stops if a source URL has query parameters or the day already has content.

```powershell
# Windows PowerShell, replace the date and item numbers
node scripts/export-digest.mjs .agora-data/digests/2026-12-12.json 1,3
node scripts/export-digest.mjs .agora-data/digests/2026-12-12.json 1,3 ../github.io
node ../github.io/notes/build.mjs
node ../github.io/tests/portfolio.mjs
```

To publish an article, add `YYYY-MM-DD-slug.md` under the site's `notes` folder. Start with `# Title`, use `## Heading` for sections, and leave a blank line between paragraphs. Public pages are plain HTML and CSS and never connect to a local Agora from the reader's browser.

## Scan rule

A regular skill must be rated SAFE by SkillSpector with a complete analysis. Text-only Markdown skills that are injected but never executed have a narrower rule: 0 findings, maximum severity NONE, the only incomplete items are unparseable code examples, references to missing paths or decorative symbols, and a local check finds no format-control characters, private-use characters or encoded strings of 60+ characters. Any finding means the skill is not used.

## Expired logins

Agora checks CLI logins before a run and after every failed call. When a login has expired it opens a window running `claude auth login` or `codex login`; you only click **Log in** in the browser. Agora never touches accounts or keys.

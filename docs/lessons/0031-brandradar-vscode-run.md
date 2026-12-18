# 0031 · BrandRadar run: Agora first in blind review at about 5× the cost; design read the host, the work ran in the container

2026-12-18 · Confirmed (n=1; with 0030, n=2 and the two point opposite ways)

We compared three implementations of the same task, BrandRadar:
- Agora's delivery flow, driven from the VS Code extension.
- A Claude Code single agent.
- A Codex single agent.

All three started from the same commit in the same runner image. They were then anonymized and reviewed read-only by gpt-6.3-astra. Numbers and raw data are in `eval/results/brandradar-1218/`.

| | Agora | Claude single | Codex single |
|---|---|---|---|
| Time | 19 min 38 s | 4 min 55 s | 2 min 20 s |
| Input / output tokens | 3.13M / 70.7k | 0.56M / 31.0k | 0.17M / 5.5k |
| Blind high / score | 0 / 8.88 | 3 / 8.00 | 1 / 7.25 (does not run on Windows) |

Agora won on its design and review stages:
- The architect corrected the analysis's wrong assumptions, for example that "a unique key does not prevent duplicate calls". It added weekly snapshots, a batch lock and cross-week protection.
- Spec review caught AC6 and AC9 failing.

The Claude single agent's three highs are all historical-data consistency bugs, the class Agora's snapshot design avoids.

The same run found three problems in the flow:

1. **The approval box had no verify command.** The architect wrote the command in a fenced block, and the extractor read the empty span between the first two backticks. Fixed: the extractor now reads the first command line of a fenced block, and the flow fills the approval box when the document is produced.
2. **Design read the host; the work ran in the container.** The analyst saw Windows Python 3.12 with httpx installed. Builders and verify ran in Linux: Python 3.11, no `python` command, no httpx. Verify failed 4 times. Fixed: each session has its own venv first on PATH, and with isolated execution on, analysis and design are told the runtime.
3. **The fixer installed packages into the shared login home** (`pip install --user`). After fix 2, installs go into the session's venv.

Rules:

- Any function that extracts a command from a document is tested with a fenced block.
- When the environment that is read differs from the one that runs, tell the roles that decide.
- Don't conclude a comparison below n≥3. 0030 and 0031 point opposite ways. The current reading: tasks with state, time or consistency edges suit the flow; small, clear tasks suit a single agent.

Limits:
- The reviewer is from the same family as Agora's four Codex turns and the Codex baseline.
- A person supplied the verify command at approval.
- The prompt was sent through the API, because computer use is click-only in VS Code.

Not fixed: git does not work inside the container, because the worktree's `.git` points to a host path. The task board keeps each slice's "tests failed" from its own verify run.

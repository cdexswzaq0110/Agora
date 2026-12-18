# 0032 · BrandRadar again with GPT as lead: a login shell hid the venv, and leftover packages in the shared home hid a compatibility bug

2026-12-18 · Confirmed (n=1)

The same BrandRadar task, this time with GPT as lead: Codex analyst, Claude architect, Claude reviewer.
- It started from the same commit `11b8dbb`.
- Everything was clicked through in the VS Code extension. The only human step was one press of "Approve and implement".
- Numbers and raw data are in `eval/results/brandradar-1218/gpt-lead.md`.

| | GPT lead | Claude lead (0031) |
|---|---|---|
| Wall time | 12 min 25 s (docs 4:05 + approval 1:02 + build to review 7:18) | 19 min 38 s |
| Model calls | 5 (Codex 2, Claude 3) | 9 |
| Input / output tokens | 1.71M (88.5% cached) / 52.9k | 3.13M / 70.7k |
| Acceptance | 23/25 pass, 2 unconfirmed → grade "candidate" | 16/16 → "inferred" |
| Windows host tests | 70 passed | 37 passed |
| Clean container (pytest 7.2.1) | **22 passed, 48 errors** | 37 passed (`requirements.txt` pins pytest 8.3.4) |

## Finding 1: the verify command never found `python` in the container

All three verify runs failed with `sh: 1: python: not found` (exit 127). That left two ACs unconfirmed.

Cause:
- The 0031 fix put the session venv on the container's `PATH` (`docker run -e PATH=…`).
- But verify ran the command with `sh -lc`. Debian's `/etc/profile` resets `PATH` at the start of a login shell, so the venv disappeared.
- Builder turns don't use a login shell, so their `python -m pytest` runs passed (48 and 70). Only Agora's own verify failed.

The real-Docker test written for 0031 missed it because it built its own `sh -c` arguments instead of going through `run_verify_in`.

Fix:
- Verify now uses `sh -c`.
- The real-Docker test calls `run_verify_in`. It fails before the fix (`verify sees the venv's python: [stderr] …`) and passes after.

## Finding 2: packages left in `~/.local` by 0031 hid a compatibility bug

The GPT-lead tests have a helper function named `setup` (`tests/test_run.py:23`). pytest 7 treats a module-level `setup` as a nose-style setup, so 48 tests error at collection.

Two environments don't have this problem:
- the host's pytest 9;
- pytest 8.3.4, which the 0031 fixer had installed into the container home with `pip --user`.

The session venv is created with `--system-site-packages`, so it sees `~/.local`. The builders' "70 passed" in the container relied on the previous run's pollution. A clean image only has pytest 7.2.1.

The architect wrote "no `requirements.txt`; pytest is already in the container". That was true, but the version was not pinned. The Claude-lead version pins pytest 8.3.4, so it passes on both sides.

## Finding 3: blind reviewers favour code their own family wrote

The four implementations were anonymized and reviewed by Claude Opus 5.5 and by gpt-6.3-astra. Both used the same folder and the same prompt, read-only.

| /40 | Agora GPT lead | Claude single | Agora Claude lead | Codex single |
|---|---|---|---|---|
| Claude review | 33 | **34** | 30 | 19 |
| GPT review | 33 | 32 | **36** | 29.5 |
| Combined /80 | 66 | 66 | 66 | 48.5 |

- The top three tie on the combined score.
- Claude picks the one Claude wrote alone. GPT picks the one Codex did most of (architecture, 2 of 3 slices, the fix).
- The same class of bug ("history report is wrong after a settings change") is high for GPT and low or unmentioned for Claude.

0031's "Agora first" came from a GPT-only review. It is downgraded to "on par with the strongest single agent".

## Rules

- A real-environment test of verify must go through the production code path, never a copy of its arguments.
- Don't run container commands in a login shell unless the image's profile keeps `PATH`.
- The shared runner home must not hold user-installed packages, or container results differ from a clean environment. Clearing `~/.local` in `agora-runner-home` needs the user's consent (still pending since 0031).
- When tests depend on a test-framework version, pin it in the dependency file. "The environment already has it" doesn't count.
- When comparing code quality across approaches, use blind reviewers from at least two families and report both or the sum. A single-family review cannot decide a winner.

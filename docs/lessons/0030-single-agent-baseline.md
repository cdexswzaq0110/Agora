# 0030 · Single-agent baseline: same task, 6× faster, no high objections in blind review

2026-12-16 · Confirmed (n=1, different model families, see limits)

Same task (the `refund_guard` package) and the same acceptance command (`uv run --no-project --with pytest python -m pytest -q`): the implementation produced by Agora's GPT-led 11-stage flow versus a single agent doing everything in one session. Both code bases were anonymized as "implementation A / B" and blind-reviewed by a fresh Claude Opus session with the same prompt (a high objection must quote the code).

| | Agora, GPT leads, 11 stages | Single agent (Claude Opus) |
|---|---|---|
| Time | about 27 min (1,581 + 64 s) | 4 min 16 s |
| Model calls | 24 | 1 session, 23 tool turns |
| Code + docs lines | 549 | 1,255 |
| pytest | 23 passed | 23 passed |
| Blind review high / medium / low | 2 / 6 / 1 | 0 / 7 / 2 |

Both of Agora's high objections were "no automatic retry", while the requirement says "timeout retry". The source is the Planning stage: the model listed "conservative pending reconciliation, no automatic retry" as the recommended option and the acceptance driver approved the recommendation. Planning is not cross-reviewed, so every later stage followed that decision and nobody checked it against the original requirement again.

Limits:

- A fair baseline would use gpt-6.2-sol, but the GPT quota ran out (until 12/19), so Opus was used. The models differ, so the gap cannot all be attributed to the workflow.
- The blind reviewer is Opus, the same family as the single agent, and may prefer its own style.
- Agora's decision points were answered automatically with the recommended option; a real engineer might not have picked zero retries.

Rules (to implement):

- A recommended option that drops or weakens any line of the original requirement must say so in `why` and be presented as a trade-off for the engineer, never as the default.
- Planning's recommendation is checked against the original requirement once (code comparison of requirement items, not necessarily another model call).
- When the GPT quota returns, re-run the single agent with gpt-6.2-sol to remove the model difference.

Raw data: `eval/results/single-agent/` (not committed).

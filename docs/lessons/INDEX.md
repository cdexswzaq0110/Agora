# Lessons Index

The format follows [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany)'s `docs/lessons/`. Every lesson needs **failure evidence**: reproduction steps, or a test that fails before the fix and passes after it. A rule of thumb that merely "sounds right" does not count. The lesson bodies are in Traditional Chinese; titles and rules are translated here.

| # | Title | Evidence level | Rule it changed |
|---|---|---|---|
| 0001 | [Claude CLI errors are wrapped in a `subtype: "success"` result](0001-claude-is-error-hides-in-success-subtype.md) | Confirmed | `ClaudeStreamParser` always checks `is_error` |
| 0002 | [The default model in a CLI config may not be on your plan](0002-codex-configured-model-not-on-plan.md) | Confirmed (corrected 12-14) | Record and flag refused models, parsing the name from the error; upgrade the CLI first when a new model is refused |
| 0003 | [Whether JSON-RPC `params` is required differs per method](0003-app-server-params-are-per-method.md) | Confirmed | `app_server_call` sends `params` per method |
| 0004 | [An author `display` rule overrides the `hidden` attribute](0004-hidden-attribute-vs-author-display.md) | Confirmed | Global `[hidden] { display: none !important }` |
| 0005 | [`requestAnimationFrame` does not fire in background pages](0005-raf-does-not-fire-in-hidden-pages.md) | Confirmed in v0.5 | Repaints use `nextFrame()` (rAF with a timer fallback) in `util.js` |
| 0006 | [Anonymous Reddit access is best effort](0006-reddit-anonymous-access-is-best-effort.md) | Symptom confirmed / cause candidate | Each source fails independently; Reddit retries with curl |
| 0007 | [CLIs carry your personal config into agent runs](0007-cli-personal-config-leaks-into-agent-runs.md) | Confirmed | `isolate_cli_config` on by default |
| 0008 | [`node --check x.js` misses syntax errors in ES modules](0008-node-check-misses-esm-syntax-errors.md) | Confirmed | Front-end checks use `scripts/check-web.mjs` plus a browser module load |
| 0009 | [Demo mode defaulted to real CLIs](0009-demo-mode-defaulted-to-real-cli.md) | Confirmed | Demo mode selects mock models; read the flow summary before testing |
| 0010 | [Long-lived bindings outlive re-rendered nodes](0010-long-lived-bindings-outlive-rerendered-nodes.md) | Confirmed | Delegate once for cross-page nodes; observers re-observe with their node |
| 0011 | [Isolating personal CLI config also dropped Codex's Windows write sandbox](0011-isolating-cli-config-dropped-codex-write-sandbox.md) | Confirmed | Keep only `[windows] sandbox` when isolating; verify the flag with a real write |
| 0012 | [Coalesced repaint: "repaint one item" swallowed "repaint the page"](0012-coalesced-repaint-dropped-the-full-paint.md) | Confirmed | A stronger request upgrades the scheduled frame; test entering a state mid-way |
| 0013 | [Explicit "motion on" was clamped by three reduced-motion layers](0013-explicit-motion-on-was-clamped-at-three-layers.md) | Confirmed | Settings that override system preferences are checked at every layer (`motion-forced`) |
| 0014 | [Python text mode on Windows turns LF into CRLF](0014-python-text-mode-writes-crlf-on-windows.md) | Confirmed | Scripts write with `newline=''`; never ignore the `CRLF will be replaced` warning |
| 0015 | [Bash heredocs halve backslashes in this environment](0015-bash-heredoc-halves-backslashes.md) | Confirmed | Write scripts with backslashes to a file first; `PYTHONUTF8=1` |
| 0016 | [A refused port does not mean another Agora is running](0016-a-refused-port-is-not-another-instance.md) | Confirmed | Ask `/api/whoami` first; fall back to another port and notify; single instance |
| 0017 | [The quota probe's `codex app-server` upgraded the plugin marketplace and we killed git mid-start](0017-codex-probe-killed-git-mid-startup.md) | Confirmed | Probe with `-c features.plugins=false`; read-only child processes disable startup background work |
| 0018 | [The read-only Codex reviewer had no Windows sandbox and saw no changes](0018-read-only-codex-reviewer-had-no-windows-sandbox.md) | Confirmed | Read-only runs keep `[windows] sandbox`; run every role × model combination with real models |
| 0019 | [The prompt named the repository folder, not the worktree](0019-prompt-named-the-project-folder-not-the-worktree.md) | Confirmed | The prompt's working folder is always the actual run folder; verify isolation with the other family reviewing |
| 0020 | [The app-server probe never read stderr, so the desktop Codex health check always failed](0020-app-server-probe-never-read-stderr.md) | Symptom confirmed / mechanism inferred | Read every connected pipe; attach the last stderr lines to child-process failures |
| 0021 | [Review replies were rejected twice by a too-strict parser; the analyst put its own requirements into acceptance](0021-review-parser-rejected-two-real-answers.md) | Confirmed | Review is not all-or-nothing; reviser and reviewer are different families; acceptance criteria come only from the user |
| 0022 | [A skill told the model to read `references/…`, but that file only existed inside Agora's binary](0022-skill-named-a-reference-the-model-could-not-read.md) | Confirmed | References named by a skill are injected (with a cap) and recorded in the receipt |
| 0023 | [The revision prompt listed some headings, and the model deleted the other sections](0023-revision-prompt-listed-some-headings-and-lost-the-rest.md) | Symptom confirmed / cause inferred | Say "keep every section" and let code compare which sections disappeared |
| 0024 | [Recommended options and mock quota](0024-team-pick.md) | Confirmed | One numbering for menu and recommendation; verify quota and features separately |
| 0025 | [Graphify calls the claude CLI on its own when no key is set](0025-graphify-called-claude-silently.md) | Confirmed | Clear the environment for external tools, turn model backends off explicitly, and check the reported token count |
| 0026 | [Windows cmd cut a multi-line prompt at the first line, producing a fake 95% saving](0026-cmd-cut-multiline-prompt.md) | Confirmed | Send multi-line prompts on stdin; confirm samples completed the task before measuring savings |
| 0027 | [Each revision drew a new set of high objections; Architect did not converge after 6 revisions](0027-revisions-did-not-converge.md) | Confirmed | After 3 blocked rounds, revise upstream and narrow scope; revisions remove mechanisms first |
| 0028 | [Review calibration: high needs a quote, re-review against the previous round](0028-review-standard-calibration.md) | Confirmed | High needs quoted evidence; revisions reviewed against previous highs; diagrams sent for review |
| 0029 | [Revise on the previous version, never rewrite the whole draft](0029-revise-on-the-previous-draft.md) | Confirmed | A blocked brief carries the previous draft; only objected sections change |
| 0030 | [Single-agent baseline: same task, 6× faster, no high objections in blind review](0030-single-agent-baseline.md) | Confirmed (n=1) | A recommended option must not quietly drop a requirement; re-run with the same model when GPT quota returns |

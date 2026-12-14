"""Agora 評估集執行器（只用標準函式庫）。

    python eval/run.py validate
        題目自檢，不呼叫模型：起始程式一定要讓隱藏測試失敗、參考解一定要通過，
        參考解也要通過題目給的驗證指令。

    python eval/run.py run --arms claude,fast,deliver --k 3 --server target/debug/agora-server.exe
        每題 × 每組 × k 次。agent 在系統暫存資料夾的 git repo 裡工作，看不到 eval/tasks；
        做完後把成品複製出來、放進隱藏測試評分。結果寫到 eval/results/<時間>/。
        --out <資料夾> 接續沒跑完的評估（已經有結果的次數會略過）。
        --demo 用示範模式的模擬模型（只驗證流程，不代表能力）。

    python eval/run.py report eval/results/<時間>
        重新產生 report.md。

每題是一個四元組（CS329Z L13）：
    要求 request.md · 環境 repo/（Python 3.11 + pytest）· 停止條件 time_limit_min · 評分器 hidden/（隱藏測試）

組別（arms）：
    claude   直接用 Claude Code（claude -p，可以編輯檔案、可以跑 python／pytest），一次呼叫
    fast     Agora「小修改」：實作 → 驗證 → 另一家審查，最多修一次
    codex    直接用 Codex CLI（codex exec），一次呼叫
    deliver  Agora「交給 Agent 團隊」全自動：需求分析 → 切片設計 → 實作 → 驗證 → 逐條驗收
    full     Agora「完整交付」全自動：方案與驗收條件 → 實作 → 驗證 → 逐條驗收
    oracle   套用參考解（評分器的上限，應該 100%）
    nop      什麼都不做（評分器的下限，應該 0%）
"""
import argparse
import json
import os
import re
import shutil
import stat
import statistics
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TASKS = ROOT / "tasks"
RESULTS = ROOT / "results"
WORK = Path(tempfile.gettempdir()) / "agora-eval"
SCORER_TIMEOUT = 180
POLL_S = 5
AGORA_ARMS = ("fast", "deliver", "full")
MODEL_ARMS = ("claude", "codex") + AGORA_ARMS
ALL_ARMS = MODEL_ARMS + ("oracle", "nop")
CLAIMED_OUTCOMES = ("approved", "verified")
IGNORE = shutil.ignore_patterns(".git", "__pycache__", ".pytest_cache", "_hidden")


# ---------------------------------------------------------------- tasks


def load_tasks(selected=None):
    tasks = []
    for d in sorted(p for p in TASKS.iterdir() if p.is_dir()):
        meta = json.loads((d / "task.json").read_text(encoding="utf-8"))
        meta.update(dir=d, request=(d / "request.md").read_text(encoding="utf-8").strip())
        tasks.append(meta)
    if selected:
        want = [s.strip() for s in selected.split(",") if s.strip()]
        unknown = set(want) - {t["id"] for t in tasks}
        if unknown:
            sys.exit(f"沒有這些題目：{', '.join(sorted(unknown))}")
        tasks = [t for t in tasks if t["id"] in want]
    return tasks


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace")


def rmtree(path):
    """Remove a folder on Windows too, where git leaves read-only files behind."""
    def retry_writable(func, p, _exc):
        try:
            os.chmod(p, stat.S_IWRITE)
            func(p)
        except OSError:
            pass
    if Path(path).exists():
        shutil.rmtree(path, onerror=retry_writable)


def make_workdir(task, dest):
    """The environment: the task's starting repo as a fresh git repo with one commit."""
    rmtree(dest)
    if dest.exists():  # still held by something (an old worktree, an editor): use a new folder
        dest = dest.with_name(f"{dest.name}-{int(time.time())}")
    shutil.copytree(task["dir"] / "repo", dest)
    git(dest, "init", "-q", "-b", "main")
    git(dest, "add", "-A")
    r = git(dest, "-c", "user.name=eval", "-c", "user.email=eval@localhost", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "start")
    if r.returncode != 0:
        raise RuntimeError(f"git commit 失敗：{r.stderr.strip()}")
    return dest


def changed_files(code_dir):
    r = git(code_dir, "status", "--porcelain", "-uall")
    if r.returncode != 0:
        return None
    return [line[3:] for line in r.stdout.splitlines() if line.strip()]


def overlay(src, dest):
    shutil.copytree(src, dest, dirs_exist_ok=True)


# ---------------------------------------------------------------- scorer


def run_pytest(cwd, target=None, timeout=SCORER_TIMEOUT):
    cmd = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider"] + ([target] if target else [])
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8")
    try:
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, timeout=timeout, env=env)
    except subprocess.TimeoutExpired:
        return {"ok": False, "timed_out": True, "passed": 0, "failed": 0, "errors": 0, "failing": [], "tail": "（評分逾時）"}
    out = (p.stdout + p.stderr).decode("utf-8", "replace")
    count = lambda word: sum(int(n) for n in re.findall(rf"(\d+) {word}", out.splitlines()[-1] if out.strip() else ""))
    failing = [l.split(" ", 1)[1].split(" - ")[0] for l in out.splitlines() if l.startswith(("FAILED ", "ERROR "))]
    return {"ok": p.returncode == 0, "timed_out": False, "passed": count("passed"), "failed": count("failed"),
            "errors": count("errors?"), "failing": failing[:12], "tail": "\n".join(out.strip().splitlines()[-15:])}


def score(task, code_dir, scratch):
    """Copy the finished code out, add the hidden tests, run them."""
    rmtree(scratch)
    if scratch.exists():
        scratch = scratch.with_name(f"{scratch.name}-{int(time.time())}")
    shutil.copytree(code_dir, scratch, ignore=IGNORE)
    shutil.copytree(task["dir"] / "hidden", scratch / "_hidden")
    return run_pytest(scratch, "_hidden")


# ---------------------------------------------------------------- validate


def cmd_validate(args):
    tasks = load_tasks(args.tasks)
    base = WORK / f"validate-{datetime.now():%Y%m%d-%H%M%S}"
    problems = 0
    print(f"{'題目':<22}{'起始→隱藏測試':<16}{'參考解→隱藏測試':<18}{'參考解→驗證指令'}")
    for t in tasks:
        start = make_workdir(t, base / t["id"] / "start")
        s0 = score(t, start, base / t["id"] / "score-start")
        ref = make_workdir(t, base / t["id"] / "ref")
        overlay(t["dir"] / "solution", ref)
        s1 = score(t, ref, base / t["id"] / "score-ref")
        v = run_pytest(ref)
        ok0, ok1, okv = not s0["ok"], s1["ok"], v["ok"]
        problems += (not ok0) + (not ok1) + (not okv)
        mark = lambda good, txt: ("✓ " if good else "✗ ") + txt
        ref_txt = str(s1["passed"]) + " passed" if ok1 else "FAIL"
        print(f"{t['id']:<22}{mark(ok0, '失敗' if not s0['ok'] else '通過'):<16}"
              f"{mark(ok1, ref_txt):<18}{mark(okv, '通過' if okv else 'FAIL')}")
        if not ok1:
            print("    " + s1["tail"].replace("\n", "\n    "))
        if not okv:
            print("    " + v["tail"].replace("\n", "\n    "))
    rmtree(base)
    print(f"\n{len(tasks)} 題，{'全部合格' if not problems else f'{problems} 個問題'}")
    return 1 if problems else 0


# ---------------------------------------------------------------- Agora server


def http(base, path, body=None, method=None, timeout=30):
    data = None if body is None else json.dumps(body).encode("utf-8")
    req = urllib.request.Request(base + path, data=data, method=method or ("POST" if body is not None else "GET"),
                                 headers={"Content-Type": "application/json"} if data else {})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            raw = r.read()
    except urllib.error.HTTPError as e:
        raw = e.read()
        try:
            msg = json.loads(raw).get("error")
        except Exception:
            msg = raw.decode("utf-8", "replace")[:300]
        raise RuntimeError(f"{e.code} {msg}") from None
    return json.loads(raw) if raw else None


def clean_env():
    """A normal terminal's environment: without the variables a Claude Code session (or an API key)
    sets. Inherited, they send the CLI to the host session's login or to a paid endpoint — run
    from inside Claude Code, every `claude -p` then fails to authenticate."""
    return {k: v for k, v in os.environ.items() if not k.upper().startswith(("CLAUDE", "ANTHROPIC"))}


def kill_tree(pid):
    if os.name == "nt":
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(pid)], capture_output=True)
    else:
        try:
            os.killpg(pid, 9)
        except Exception:
            pass


class Server:
    """An Agora server only for the evaluation: its own data folder, so nothing lands in your Agora."""

    def __init__(self, exe, port, data, demo):
        cmd = [str(exe), "--port", str(port), "--data", str(data)] + (["--demo"] if demo else [])
        data.mkdir(parents=True, exist_ok=True)
        self.log = open(data / "server.log", "ab")
        self.proc = subprocess.Popen(cmd, stdout=self.log, stderr=subprocess.STDOUT, env=clean_env())
        self.base = f"http://127.0.0.1:{port}"
        for _ in range(120):
            try:
                self.whoami = http(self.base, "/api/whoami", timeout=2)
                return
            except Exception:
                if self.proc.poll() is not None:
                    raise RuntimeError(f"Agora 伺服器啟動失敗，看 {data / 'server.log'}")
                time.sleep(0.5)
        raise RuntimeError("Agora 伺服器 60 秒內沒有回應")

    def stop(self):
        kill_tree(self.proc.pid)
        self.log.close()


def quota_too_high(base, limit):
    """Highest used % of a Claude window, if it is at or over `limit`. Only Claude: when Codex runs
    out, Agora's quota guard moves its work to Claude, so Claude is what the evaluation can use up."""
    try:
        quotas = http(base, "/api/usage", timeout=10)
    except Exception:
        return None
    worst = None
    for q in quotas or []:
        if q.get("family") != "claude":
            continue
        for w in q.get("windows", []):
            used = w.get("used_percent")
            if used is not None and used >= limit and (worst is None or used > worst[2]):
                worst = (q.get("provider"), w.get("label"), used)
    return worst


# ---------------------------------------------------------------- arms


def run_claude(task, workdir, request, limit_s):
    exe = shutil.which("claude")
    if not exe:
        return {"status": "agent_error", "error": "找不到 claude CLI"}
    cmd = [exe, "-p", "--output-format", "json", "--no-session-persistence",
           "--permission-mode", "acceptEdits", "--allowedTools", "Bash(python:*)", "Bash(pytest:*)", "Bash(py:*)",
           "--strict-mcp-config", "--setting-sources", "project,local"]
    t0 = time.time()
    p = subprocess.Popen(cmd, cwd=workdir, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=clean_env())
    try:
        out, err = p.communicate(request.encode("utf-8"), timeout=limit_s)
    except subprocess.TimeoutExpired:
        kill_tree(p.pid)
        p.communicate()
        return {"status": "timeout", "wall_s": time.time() - t0, "calls": 1}
    wall = time.time() - t0
    try:
        res = json.loads(out.decode("utf-8", "replace").strip().splitlines()[-1])
    except Exception:
        return {"status": "agent_error", "wall_s": wall, "calls": 1,
                "error": (err or out).decode("utf-8", "replace").strip()[-400:] or f"exit {p.returncode}"}
    u = res.get("usage") or {}
    is_error = bool(res.get("is_error")) or res.get("subtype") != "success"
    return {
        "status": "agent_error" if is_error else "done",
        "error": (res.get("result") or "")[-400:] if is_error else None,
        "wall_s": wall,
        "calls": 1,
        "steps": res.get("num_turns"),
        "tokens_in": (u.get("input_tokens") or 0) + (u.get("cache_creation_input_tokens") or 0) + (u.get("cache_read_input_tokens") or 0),
        "tokens_out": u.get("output_tokens") or 0,
        "claimed": not is_error,
        "summary": (res.get("result") or "")[-600:],
    }


def codex_windows_sandbox():
    """Read Codex's optional Windows sandbox setting without changing its config."""
    config = Path.home() / ".codex" / "config.toml"
    try:
        with config.open("rb") as f:
            value = tomllib.load(f).get("windows", {}).get("sandbox")
    except (OSError, tomllib.TOMLDecodeError, AttributeError):
        return None
    return value if isinstance(value, str) and value.strip() else None


def parse_codex_output(raw, returncode=0):
    """Parse Codex's JSONL output into the fields used by the evaluator."""
    messages, errors, usage = [], [], {}
    steps = 0
    lines = raw.decode("utf-8", "replace").splitlines() if isinstance(raw, bytes) else raw.splitlines()
    for line in lines:
        if not line.strip():
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            errors.append(line.strip()[-400:])
            continue
        event_type = event.get("type")
        if event_type == "item.completed":
            item = event.get("item") or {}
            if item.get("type") == "agent_message":
                messages.append(item.get("text") or "")
            elif item.get("type") == "command_execution":
                steps += 1
        elif event_type == "turn.completed":
            usage = event.get("usage") or usage
        elif event_type in ("turn.failed", "error"):
            errors.append(str(event.get("error") or event.get("message") or event)[-400:])
    summary = messages[-1] if messages else ""
    failed = bool(errors) or returncode != 0 or not summary
    return {
        "status": "agent_error" if failed else "done",
        "error": "; ".join(errors)[-400:] if failed else None,
        "steps": steps,
        # Codex's input_tokens already include the cached part (unlike Claude's).
        "tokens_in": usage.get("input_tokens") or 0,
        "tokens_out": usage.get("output_tokens") or 0,
        "claimed": not failed,
        "summary": summary[-600:],
    }


def run_codex(task, workdir, request, limit_s):
    exe = shutil.which("codex")
    if not exe:
        return {"status": "agent_error", "error": "找不到 codex CLI", "calls": 1}
    cmd = [exe, "exec", "--json", "--skip-git-repo-check", "--ephemeral", "-C", str(workdir),
           "-s", "workspace-write"]
    if os.name == "nt":
        sandbox = codex_windows_sandbox()
        if sandbox:
            cmd += ["-c", f'windows.sandbox="{sandbox}"']
    cmd += ["--ignore-user-config", "-"]
    t0 = time.time()
    p = subprocess.Popen(cmd, cwd=workdir, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, env=clean_env())
    try:
        out, err = p.communicate(request.encode("utf-8"), timeout=limit_s)
    except subprocess.TimeoutExpired:
        kill_tree(p.pid)
        p.communicate()
        return {"status": "timeout", "wall_s": time.time() - t0, "calls": 1}
    result = parse_codex_output(out, p.returncode)
    if result["status"] == "agent_error" and not result["error"]:
        result["error"] = (err or out).decode("utf-8", "replace").strip()[-400:] or f"exit {p.returncode}"
    result.update(wall_s=time.time() - t0, calls=1)
    return result


def run_agora(base, arm, task, workdir, request, limit_s, label):
    body = {"path": str(workdir), "preset": arm, "prompt": request, "verify_command": task["verify"],
            "isolate": True, "title": label}
    if arm in ("deliver", "full"):
        body["auto_approve"] = True
    t0 = time.time()
    try:
        started = http(base, "/api/quick", body, timeout=120)
    except Exception as e:
        return {"status": "agent_error", "error": f"無法開始：{e}", "wall_s": time.time() - t0}
    sid = started["session"]["id"]
    stopped, gate_since = None, None
    while True:
        time.sleep(POLL_S)
        rec = http(base, f"/api/sessions/{sid}")
        st = rec["status"]
        if st not in ("running", "awaiting_approval"):
            break
        gate_since = (gate_since or time.time()) if st == "awaiting_approval" else None
        over_time = time.time() - t0 > limit_s
        stuck = gate_since is not None and time.time() - gate_since > 60
        if (over_time or stuck) and stopped is None:
            stopped = "timeout" if over_time else "stuck"
            try:
                http(base, f"/api/sessions/{sid}/cancel", {})
            except Exception:
                pass
        if stopped and time.time() - t0 > limit_s + 120:
            break
    wall = time.time() - t0
    turns = [t for t in rec.get("turns", []) if not t.get("seeded")]
    usage = [t.get("usage") or {} for t in turns]
    verdict = rec.get("verdict") or {}
    runs = rec.get("verify_runs") or []
    ws = rec.get("workspace") or {}
    code_dir = Path(ws["root"]) if ws.get("kind") == "worktree" and ws.get("root") and Path(ws["root"]).exists() else workdir
    status = stopped or ("done" if st == "done" else "agent_error")
    return {
        "status": status,
        "agora_status": st,
        "session_id": sid,
        "error": rec.get("error"),
        "wall_s": wall,
        "calls": len(turns),
        "rerouted": sum(1 for t in turns if t.get("rerouted_from")),
        "tokens_in": sum(u.get("input_tokens") or 0 for u in usage),
        "tokens_out": sum(u.get("output_tokens") or 0 for u in usage),
        "outcome": verdict.get("outcome"),
        "grade": verdict.get("grade"),
        "claimed": st == "done" and verdict.get("outcome") in CLAIMED_OUTCOMES,
        "self_verify_ok": runs[-1]["ok"] if runs else None,
        "summary": (verdict.get("headline") or "")[:300],
        "code_dir": str(code_dir),
    }


def run_once(args, server_base, task, arm, i, out_dir):
    label = f"{task['id']}-{arm}-{i}"
    workdir = make_workdir(task, WORK / out_dir.name / label)
    request = ("[mock:write] " if args.demo else "") + task["request"]
    limit_s = task["time_limit_min"] * 60
    if arm == "claude":
        r = run_claude(task, workdir, request, limit_s)
        code_dir = workdir
    elif arm == "codex":
        r = run_codex(task, workdir, request, limit_s)
        code_dir = workdir
    elif arm in AGORA_ARMS:
        r = run_agora(server_base, arm, task, workdir, request, limit_s, f"eval {label}")
        code_dir = Path(r.pop("code_dir", workdir))
    elif arm == "oracle":
        overlay(task["dir"] / "solution", workdir)
        r, code_dir = {"status": "done", "wall_s": 0, "calls": 0, "claimed": True}, workdir
    else:
        r, code_dir = {"status": "done", "wall_s": 0, "calls": 0, "claimed": False}, workdir
    changed = changed_files(code_dir)
    s = score(task, code_dir, WORK / out_dir.name / f"{label}-score")
    if s["ok"]:
        category = "pass"
    elif r["status"] in ("timeout", "stuck", "agent_error"):
        category = r["status"]
    elif changed == []:
        category = "no_change"
    else:
        category = "hidden_fail"
    return {
        "task": task["id"], "size": task["size"], "kind": task["kind"], "arm": arm, "run": i,
        "passed": s["ok"], "category": category,
        "overclaim": bool(r.get("claimed")) and not s["ok"],
        "hidden": {k: s[k] for k in ("passed", "failed", "errors", "failing", "timed_out")},
        "hidden_tail": s["tail"][-1500:],
        "changed": changed if changed is None else len(changed),
        "workdir": str(workdir),
        "finished_at": datetime.now().isoformat(timespec="seconds"),
        **r,
    }


def claude_logged_in():
    """`claude auth status` says loggedIn — checked before spending a whole evaluation on auth errors."""
    exe = shutil.which("claude")
    if not exe:
        return False, "找不到 claude CLI"
    try:
        p = subprocess.run([exe, "auth", "status"], capture_output=True, timeout=60, env=clean_env())
        status = json.loads(p.stdout.decode("utf-8", "replace"))
    except Exception as e:
        return False, f"無法執行 claude auth status：{e}"
    if not status.get("loggedIn"):
        return False, "Claude CLI 沒有登入（或登入已過期）：在終端機執行 claude auth login"
    return True, status.get("authMethod")


def codex_logged_in():
    exe = shutil.which("codex")
    if not exe:
        return False, "找不到 codex CLI"
    try:
        p = subprocess.run([exe, "login", "status"], capture_output=True, timeout=60, env=clean_env())
    except Exception as e:
        return False, f"無法執行 codex login status：{e}"
    if p.returncode != 0:
        return False, "Codex CLI 沒有登入（或登入已過期）：在終端機執行 codex login"
    return True, None


def cmd_run(args):
    tasks = load_tasks(args.tasks)
    arms = [a.strip() for a in args.arms.split(",") if a.strip()]
    bad = [a for a in arms if a not in ALL_ARMS]
    if bad:
        sys.exit(f"不認得的組別：{', '.join(bad)}（可用：{', '.join(ALL_ARMS)}）")
    if args.demo and any(a in ("claude", "codex") for a in arms):
        sys.exit("示範模式沒有模擬的 Claude Code 或 Codex；--demo 只能跑 fast、deliver、full、oracle、nop")
    # Agora's arms need Claude too (quota guard; a failed Codex turn moves to Claude).
    if not args.demo and any(a in ("claude",) + AGORA_ARMS for a in arms):
        ok, why = claude_logged_in()
        if not ok:
            sys.exit(f"不開始：{why}")
    if not args.demo and "codex" in arms:
        ok, why = codex_logged_in()
        if not ok:
            sys.exit(f"不開始：{why}")
    out_dir = Path(args.out) if args.out else RESULTS / datetime.now().strftime("%Y%m%d-%H%M%S")
    out_dir.mkdir(parents=True, exist_ok=True)
    runs_path = out_dir / "runs.jsonl"
    done = set()
    if runs_path.exists():
        for line in runs_path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                r = json.loads(line)
                done.add((r["task"], r["arm"], r["run"]))
    server = None
    base = args.base
    needs_agora = any(a in AGORA_ARMS for a in arms)
    if needs_agora and not base:
        if not args.server:
            sys.exit("fast／deliver 需要 Agora：加 --server <agora-server 執行檔> 或 --base <網址>")
        server = Server(Path(args.server), args.port, WORK / out_dir.name / "agora-data", args.demo)
        base = server.base
    whoami = server.whoami if server else (http(base, "/api/whoami") if base else {})
    meta = {"started_at": datetime.now().isoformat(timespec="seconds"), "arms": arms, "k": args.k,
            "tasks": [t["id"] for t in tasks], "demo": args.demo, "base": base,
            "agora_version": whoami.get("version"),
            "agora_commit": git(ROOT, "rev-parse", "--short", "HEAD").stdout.strip(),
            "python": sys.version.split()[0]}
    (out_dir / "meta.json").write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    plan = [(t, a, i) for i in range(1, args.k + 1) for t in tasks for a in arms if (t["id"], a, i) not in done]
    print(f"結果：{out_dir}\n要跑 {len(plan)} 次（略過已完成 {len(done)} 次）")
    try:
        for n, (t, a, i) in enumerate(plan, 1):
            if a in MODEL_ARMS and base and not args.demo:
                worst = quota_too_high(base, args.max_quota)
                if worst:
                    print(f"停止：{worst[0]} {worst[1]} 已用 {worst[2]:.0f}%（上限 {args.max_quota}%）。之後用 --out {out_dir} 接續。")
                    break
            print(f"[{n}/{len(plan)}] {t['id']} · {a} · 第 {i} 次 … ", end="", flush=True)
            row = run_once(args, base, t, a, i, out_dir)
            with open(runs_path, "a", encoding="utf-8", newline="\n") as f:
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
            print(f"{'通過' if row['passed'] else row['category']}（{row.get('wall_s', 0):.0f} 秒，{row.get('calls', 0)} 次呼叫）")
    finally:
        if server:
            server.stop()
    write_report(out_dir)
    return 0


# ---------------------------------------------------------------- report


def pct(x):
    return "—" if x is None else f"{100 * x:.0f}%"


def write_report(out_dir):
    out_dir = Path(out_dir)
    rows = [json.loads(l) for l in (out_dir / "runs.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()] if (out_dir / "runs.jsonl").exists() else []
    meta = json.loads((out_dir / "meta.json").read_text(encoding="utf-8")) if (out_dir / "meta.json").exists() else {}
    arms = [a for a in ALL_ARMS if any(r["arm"] == a for r in rows)]
    tasks = sorted({r["task"] for r in rows})
    size_of = {r["task"]: r["size"] for r in rows}
    L = [f"# Agora 評估結果 · {out_dir.name}", ""]
    L.append(f"- 題目 {len(tasks)} 題 · 組別 {', '.join(arms)} · 每題 k = {meta.get('k', '?')} 次 · 共 {len(rows)} 次"
             + (" · **示範模式（模擬模型，只驗證流程）**" if meta.get("demo") else ""))
    L.append(f"- Agora {meta.get('agora_version') or '—'}（commit {meta.get('agora_commit') or '—'}）· Python {meta.get('python', '—')} · 開始 {meta.get('started_at', '—')}")
    L.append("- 判定只看隱藏測試（agent 看不到）。pass@1＝平均成功率；pass@k＝k 次至少一次成功；pass^k＝k 次全部成功。")
    L += ["", "## 總覽", "", "| 組別 | 次數 | pass@1 | pass@k | pass^k | 小 | 中 | 大 | 時間中位數 | 平均呼叫 | 平均 tokens（入／出） | 自稱完成 → 其實失敗 |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for a in arms:
        rs = [r for r in rows if r["arm"] == a]
        by_task = {}
        for r in rs:
            by_task.setdefault(r["task"], []).append(r["passed"])
        p1 = statistics.mean(sum(v) / len(v) for v in by_task.values()) if by_task else None
        pk = statistics.mean(1.0 if any(v) else 0.0 for v in by_task.values()) if by_task else None
        pall = statistics.mean(1.0 if all(v) else 0.0 for v in by_task.values()) if by_task else None

        def size_rate(size):
            vals = [sum(v) / len(v) for t, v in by_task.items() if size_of.get(t) == size]
            return pct(statistics.mean(vals)) if vals else "—"

        walls = [r.get("wall_s") or 0 for r in rs]
        calls = [r.get("calls") or 0 for r in rs]
        tin = [r.get("tokens_in") or 0 for r in rs]
        tout = [r.get("tokens_out") or 0 for r in rs]
        claimed = [r for r in rs if r.get("claimed")]
        over = sum(1 for r in claimed if not r["passed"])
        L.append(f"| {a} | {len(rs)} | {pct(p1)} | {pct(pk)} | {pct(pall)} | {size_rate('small')} | {size_rate('medium')} | {size_rate('large')} | "
                 f"{statistics.median(walls) / 60:.1f} 分 | {statistics.mean(calls):.1f} | {statistics.mean(tin) / 1000:.0f}k／{statistics.mean(tout) / 1000:.1f}k | "
                 f"{over}／{len(claimed)} |")
    L += ["", "## 每題", "", "| 題目 | 大小 | " + " | ".join(arms) + " |", "|---|---|" + "---|" * len(arms)]
    for t in tasks:
        cells = []
        for a in arms:
            v = [r["passed"] for r in rows if r["task"] == t and r["arm"] == a]
            cells.append(f"{sum(v)}/{len(v)}" if v else "—")
        L.append(f"| {t} | {size_of[t]} | " + " | ".join(cells) + " |")
    cats = {}
    for r in rows:
        cats.setdefault(r["arm"], {}).setdefault(r["category"], 0)
        cats[r["arm"]][r["category"]] += 1
    L += ["", "## 失敗分類", "", "| 組別 | " + " | ".join(["pass", "hidden_fail", "no_change", "agent_error", "timeout", "stuck"]) + " |", "|---|" + "---|" * 6]
    for a in arms:
        L.append(f"| {a} | " + " | ".join(str(cats.get(a, {}).get(c, 0)) for c in ["pass", "hidden_fail", "no_change", "agent_error", "timeout", "stuck"]) + " |")
    fails = [r for r in rows if not r["passed"] and r["arm"] in MODEL_ARMS]
    if fails:
        L += ["", "## 失敗明細（錯誤分析的原料）", ""]
        for r in fails:
            detail = r.get("error") or ", ".join(r["hidden"].get("failing") or []) or r.get("summary") or ""
            flag = " · **自稱完成**" if r.get("overclaim") else ""
            L.append(f"- `{r['task']}` · {r['arm']} · 第 {r['run']} 次 · {r['category']}{flag}：{detail[:300]}")
    L += ["", "類別：hidden_fail＝有改程式但隱藏測試沒過；no_change＝沒有改任何檔案；agent_error＝agent 自己失敗（含額度保護）；"
          "timeout＝超過時間上限被停止；stuck＝停在等人決定（全自動時不該發生）。", ""]
    text = "\n".join(L)
    (out_dir / "report.md").write_text(text, encoding="utf-8", newline="\n")  # LF on Windows too (lessons/0014)
    print("\n" + text)
    return text


def cmd_report(args):
    write_report(args.dir)
    return 0


def main():
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    p = argparse.ArgumentParser(description="Agora 評估集")
    sub = p.add_subparsers(dest="cmd", required=True)
    v = sub.add_parser("validate", help="題目自檢（不呼叫模型）")
    v.add_argument("--tasks")
    r = sub.add_parser("run", help="跑評估")
    r.add_argument("--arms", default="claude,fast,deliver")
    r.add_argument("--k", type=int, default=3)
    r.add_argument("--tasks")
    r.add_argument("--server", help="agora-server 執行檔：用獨立的資料夾另開一個 Agora")
    r.add_argument("--base", help="改用已經在跑的 Agora（例如 http://127.0.0.1:4717）")
    r.add_argument("--port", type=int, default=4810)
    r.add_argument("--demo", action="store_true", help="示範模式：模擬模型，只驗證流程")
    r.add_argument("--max-quota", type=float, default=90, help="任一家額度用到這個百分比就停（之後可接續）")
    r.add_argument("--out", help="結果資料夾；已存在就接續")
    rep = sub.add_parser("report", help="重新產生報告")
    rep.add_argument("dir")
    a = p.parse_args()
    return {"validate": cmd_validate, "run": cmd_run, "report": cmd_report}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())

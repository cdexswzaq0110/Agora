"""Explicit, local-only tool setup. Run with uv run scripts/tools.py ACTION."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target"
BIN = OUT / "bin"
VENDOR = OUT / "vendor"
LOCK = json.loads((ROOT / "scripts/tools.lock.json").read_text())
SCANNER = "87229b3e73177bf1970d27915b3716ecb3d78eb9"
GRAPHIFY = "graphifyy==0.9.130"
OMNIROUTE = "omniroute@3.8.55"
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""
ENV = {k: v for k, v in os.environ.items() if k.upper() in {
    "PATH", "PATHEXT", "HOME", "USERPROFILE", "SYSTEMROOT", "WINDIR", "COMSPEC",
    "APPDATA", "LOCALAPPDATA", "TMP", "TEMP", "LANG", "PLAYWRIGHT_CHROME"
}}
ENV.update(UV_TOOL_DIR=str(OUT / "tools"), UV_TOOL_BIN_DIR=str(BIN), PYTHONUTF8="1",
           # Graphify would otherwise name communities through the claude CLI; keep it local.
           GRAPHIFY_BACKEND="none")


def run(*args, capture=False):
    result = subprocess.run(args, check=True, env=ENV, cwd=ROOT, encoding="utf-8",
                            stdout=subprocess.PIPE if capture else None,
                            creationflags=subprocess.CREATE_NO_WINDOW if WINDOWS else 0)
    return result.stdout


def fetch(name):
    pin = LOCK[name]
    root = VENDOR / name
    for file, digest in pin["files"].items():
        dest = root / file
        if not dest.exists():
            url = f"https://raw.githubusercontent.com/{pin['repo']}/{pin['ref']}/{file}"
            with urllib.request.urlopen(url, timeout=30) as response:
                data = response.read()
            if hashlib.sha256(data).hexdigest() != digest:
                raise ValueError(file)
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        if hashlib.sha256(dest.read_bytes()).hexdigest() != digest:
            raise ValueError(f"本機檔案與鎖定版本不同 {file}")
    return root


# Gaps the scanner reports for plain documents: code samples beyond its parser, paths the skill only
# mentions, and decorative symbols it cannot classify. Any of these alongside a finding still fails.
TEXT_GAPS = {"static_parse_limit", "reference_missing", "obfuscated_instruction_text"}


def hidden(text):
    """Format/private-use characters or long encoded runs that could hide instructions."""
    import re
    import unicodedata
    return (any(unicodedata.category(c) in ("Cf", "Co", "Cs") for c in text)
            or re.search(r"[A-Za-z0-9+/]{60,}={0,2}", text) is not None)


def scan(folder, text_only=False):
    result = subprocess.run([BIN / ("skillspector" + EXE), "scan", "--no-llm", "--format", "json",
                             "--fail-on-incomplete", "--", str(folder)], env=ENV, cwd=ROOT, encoding="utf-8",
                            stdout=subprocess.PIPE, creationflags=subprocess.CREATE_NO_WINDOW if WINDOWS else 0)
    report = json.loads(result.stdout)
    risk = report["risk_assessment"]
    done = report["analysis_completeness"]
    print(folder, risk["recommendation"], risk["max_issue_severity"])
    if done["is_complete"] and risk["recommendation"] == "SAFE":
        return
    # A Markdown-only skill is injected as text and never executed. Its code samples can exceed the
    # bounded parser; accept that one gap only when nothing at all was found.
    gaps = done.get("ledger_exceptions", [])
    files = [f for f in Path(folder).rglob("*") if f.is_file()]
    if (text_only and files and all(f.suffix == ".md" for f in files)
            and done.get("findings_after_filtering") == 0 and risk["max_issue_severity"] == "NONE"
            and all(g.get("reason_code") in TEXT_GAPS and not g.get("fatal") for g in gaps)
            and not any(hidden(f.read_text(encoding="utf-8")) for f in files)):
        reasons = sorted({g["reason_code"] for g in gaps})
        print(f"  文件型技能：0 項發現，無隱藏字元或編碼字串，未完整項目 {reasons}，僅以文字注入")
        return
    raise SystemExit("未通過靜態掃描，請人工檢查。")


def install():
    run("uv", "tool", "install", "--python", "3.13",
        f"skillspector @ git+https://github.com/NVIDIA/SkillSpector.git@{SCANNER}")
    for name in ("ponytail", "agent-memory", "agent-reach"):
        scan(next(fetch(name).rglob("SKILL.md")).parent)
    # Role guidance injected into briefs: every vendored skill passes the scanner first.
    scan(fetch("karpathy"), text_only=True)
    for skill in sorted(fetch("agent-skills").glob("skills/*")):
        scan(skill, text_only=True)
    run("uv", "tool", "install", "--python", "3.13", GRAPHIFY)
    npm("omniroute", OMNIROUTE)
    pin = LOCK["agent-reach"]
    run("uv", "tool", "install", "--python", "3.13",
        f"agent-reach @ git+https://github.com/{pin['repo']}.git@{pin['ref']}")
    mem = OUT / "memory-src"
    pin = LOCK["agent-memory"]
    if not mem.exists():
        run("git", "init", "-q", mem)
        run("git", "-C", mem, "fetch", "--depth=1", f"https://github.com/{pin['repo']}.git", pin["ref"])
        run("git", "-C", mem, "checkout", "--detach", pin["ref"])
    if run("git", "-C", mem, "rev-parse", "HEAD", capture=True).strip() != pin["ref"] or run(
            "git", "-C", mem, "status", "--porcelain", capture=True).strip():
        raise SystemExit("agent-memory 版本或工作目錄不符")
    run("uv", "sync", "--directory", mem, "--frozen", "--no-dev", "--extra", "mcp", "--python", "3.13")
    npm("free-check", "freellmapi@0.8.7")


def npm(folder, package):
    run(shutil.which("npm.cmd" if WINDOWS else "npm"), "install", "--prefix", OUT / folder,
        "--no-save", "--no-fund", "--no-audit", "--ignore-scripts", package)


def check():
    scan(fetch("ponytail") / "skills/ponytail")
    roster = run("node", OUT / "free-check/node_modules/freellmapi/dist/index.js", "list", capture=True)
    if "codex" not in roster or "claude" not in roster:
        raise SystemExit("FreeLLMAPI CLI 清單缺少預期主機")
    print("FreeLLMAPI list OK")
    print(run(BIN / ("agent-reach" + EXE), "doctor", "--text", capture=True).splitlines()[0])
    mem = OUT / "memory-src/.venv" / ("Scripts" if WINDOWS else "bin") / ("mem" + EXE)
    ENV["AGENT_MEMORY_STORE"] = str(OUT / "mem-demo")
    if not (OUT / "mem-demo/decision/demo/order-cancellation.md").is_file():
        run(mem, "record", "--type", "decision", "--field", "project=demo",
            "--abstract", "Order cancellation", "--body", "Check order status before retry.")
    hits = run(mem, "recall", "cancellation", "--limit", "2", capture=True)
    if "order-cancellation" not in hits:
        raise SystemExit("記憶查詢失敗")
    print("agent-memory OK")
    for name in ("karpathy", "agent-skills"):
        fetch(name)
        print(name, "pinned files OK")
    out = OUT / "graph-check"
    shutil.rmtree(out, ignore_errors=True)
    run(BIN / ("graphify" + EXE), "extract", ROOT / "vscode/lib", "--code-only", "--out", out, "--no-viz", capture=True)
    run(BIN / ("graphify" + EXE), "cluster-only", out, "--no-viz", capture=True)
    report = (out / "graphify-out/GRAPH_REPORT.md").read_text(encoding="utf-8")
    if "God Nodes" not in report:
        raise SystemExit("Graphify 報告缺少主要節點")
    print("Graphify", report.splitlines()[6].strip())
    print("OmniRoute", run("node", omniroute(), "--version", capture=True).strip())


def omniroute():
    return OUT / "omniroute/node_modules/omniroute/bin/omniroute.mjs"


def router():
    # Opens the local dashboard. Connecting providers and keys is the engineer's own step there.
    run("node", omniroute())


def render():
    # Reviewed fixed local renderer only. Never run the upstream installer or demo scripts.
    root = fetch("lemo-opuscar")
    npm("vendor/lemo-opuscar", "playwright-core@1.63.0")
    run("node", root / "core/render/video.mjs", ROOT / "docs/film", "--fps", "18",
        "--size", "960x540", "--workers", "1", "--out", OUT / "agora-flow.mp4")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("install", "check", "scan", "render", "router"))
    parser.add_argument("folder", nargs="?", type=Path)
    args = parser.parse_args()
    if args.action == "scan":
        if not args.folder or not args.folder.is_dir():
            parser.error("scan 需要本機資料夾")
        scan(args.folder.resolve())
    else:
        {"install": install, "check": check, "render": render, "router": router}[args.action]()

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
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""
ENV = {k: v for k, v in os.environ.items() if k.upper() in {
    "PATH", "PATHEXT", "HOME", "USERPROFILE", "SYSTEMROOT", "WINDIR", "COMSPEC",
    "APPDATA", "LOCALAPPDATA", "TMP", "TEMP", "LANG", "PLAYWRIGHT_CHROME"
}}
ENV.update(UV_TOOL_DIR=str(OUT / "tools"), UV_TOOL_BIN_DIR=str(BIN), PYTHONUTF8="1")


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


def scan(folder):
    raw = run(BIN / ("skillspector" + EXE), "scan", "--no-llm", "--format", "json",
              "--fail-on-incomplete", "--", str(folder), capture=True)
    report = json.loads(raw)
    risk = report["risk_assessment"]
    print(folder, risk["recommendation"], risk["max_issue_severity"])
    if not report["analysis_completeness"]["is_complete"] or risk["recommendation"] != "SAFE":
        raise SystemExit("未通過靜態掃描，請人工檢查。")


def install():
    run("uv", "tool", "install", "--python", "3.13",
        f"skillspector @ git+https://github.com/NVIDIA/SkillSpector.git@{SCANNER}")
    for name in ("ponytail", "agent-memory", "agent-reach"):
        scan(next(fetch(name).rglob("SKILL.md")).parent)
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


def render():
    # Reviewed fixed local renderer only. Never run the upstream installer or demo scripts.
    root = fetch("lemo-opuscar")
    npm("vendor/lemo-opuscar", "playwright-core@1.63.0")
    run("node", root / "core/render/video.mjs", ROOT / "docs/film", "--fps", "18",
        "--size", "960x540", "--workers", "1", "--out", OUT / "agora-flow.mp4")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("install", "check", "scan", "render"))
    parser.add_argument("folder", nargs="?", type=Path)
    args = parser.parse_args()
    if args.action == "scan":
        if not args.folder or not args.folder.is_dir():
            parser.error("scan 需要本機資料夾")
        scan(args.folder.resolve())
    else:
        {"install": install, "check": check, "render": render}[args.action]()

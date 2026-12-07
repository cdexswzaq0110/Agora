"""需求釐清的前後對照（只用標準函式庫）。`eval/run.py` 的題目規格都寫死、又是自動核准，量不到這件事。

    python eval/clarify/run.py <agora-server.exe> <輸出資料夾> --analyst codex [--case unpaid]

每題：含糊的需求 → 真模型當分析師 → 停在核准關卡（第 1 輪）→ 送出 case.json 裡固定的回答
（格式和介面的回答框相同）→ 分析師更新文件（第 2 輪）→ 不實作，結束。每題 2 次真模型呼叫；
架構師固定用模擬模型，不花額度。輸出每一輪的文件，加上用介面同一支解析器算出的問題清單。
決策點有沒有被問到，由人對照 case.json 判讀（判準見 README.md）。
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from run import Server, http, git, rmtree  # noqa: E402  (eval/run.py)


def wait(base, sid, done, limit=1200):
    t0 = time.time()
    while time.time() - t0 < limit:
        rec = http(base, f"/api/sessions/{sid}")
        if done(rec):
            return rec
        if rec["status"] not in ("running", "awaiting_approval"):
            raise RuntimeError(f"{rec['status']}: {rec.get('error')}")
        time.sleep(3)
    raise RuntimeError("逾時")


def used_percent(base, provider, limit=60):
    """Waits for the server's start-up probe too: two `codex app-server` at once can lock each
    other out of Codex's own database, and the billing guard then refuses the call."""
    for _ in range(limit):
        for q in http(base, "/api/usage", timeout=10) or []:
            if q.get("provider") == provider and q.get("windows"):
                return max(w.get("used_percent") or 0 for w in q["windows"])
        time.sleep(1)
    return None


def questions(doc_path):
    p = subprocess.run(["node", str(HERE / "questions.mjs"), str(doc_path)], capture_output=True, encoding="utf-8")
    if p.returncode:
        raise RuntimeError(p.stderr)
    return json.loads(p.stdout)


def run_case(base, case, out, analyst):
    src = HERE / "cases" / case
    meta = json.loads((src / "case.json").read_text(encoding="utf-8"))
    repo = Path(tempfile.mkdtemp(prefix=f"clarify-{case}-"))
    shutil.copytree(src / "repo", repo, dirs_exist_ok=True)
    git(repo, "init", "-q", "-b", "main")
    git(repo, "add", "-A")
    git(repo, "-c", "user.name=eval", "-c", "user.email=eval@localhost", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "start")
    body = {"path": str(repo), "preset": "deliver", "prompt": (src / "request.md").read_text(encoding="utf-8").strip(),
            "verify_command": "python -m pytest -q", "builder": analyst, "reviewer": "mock-claude", "title": f"clarify {case}"}
    sid = http(base, "/api/quick", body, timeout=120)["session"]["id"]
    rows = []
    try:
        for rnd in (1, 2):
            rec = wait(base, sid, lambda r: r["status"] == "awaiting_approval" and r["plan"]["revision"] == rnd - 1
                       and sum(t["role"] == "analyst" and bool(t.get("ended_at")) for t in r["turns"]) == rnd)
            turn = [t for t in rec["turns"] if t["role"] == "analyst"][-1]
            doc = out / f"{case}-round{rnd}.md"
            doc.write_text(rec["plan"]["text"] + "\n", encoding="utf-8", newline="\n")
            q = questions(doc)
            u = turn.get("usage") or {}
            rows.append({"case": case, "round": rnd, "provider": turn["provider"], "model": turn.get("model"),
                         "skills": [s["id"] for s in turn.get("skills") or []],
                         "asked": [x for x in q if x["needs"]], "decided": len([x for x in q if not x["needs"]]),
                         "asked_without_default": sum(1 for x in q if x["needs"] and not x["def"]),
                         "answer_chars": len(turn["text"]),
                         "tokens_in": u.get("input_tokens"), "tokens_out": u.get("output_tokens"),
                         "seconds": round((turn["ended_at"] - turn["started_at"]) / 1000), "ok": turn["ok"], "error": turn.get("error")})
            print(json.dumps({k: v for k, v in rows[-1].items() if k != "asked"}, ensure_ascii=False), flush=True)
            if rnd == 1:
                feedback = f"使用者對「假設與待確認問題」的回答（以這些為準更新需求、驗收標準與任務；其他沿用）：\n{meta['answer']}"
                http(base, f"/api/sessions/{sid}/decide", {"action": "revise", "feedback": feedback, "comments": [], "plan_revision": 0})
        http(base, f"/api/sessions/{sid}/decide", {"action": "reject", "reason": "只比較需求釐清"})
    finally:
        (out / f"{case}.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
        rmtree(repo)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("server")
    ap.add_argument("out", type=Path)
    ap.add_argument("--analyst", default="codex", help="codex、claude，或 mock-gpt（只驗證流程）")
    ap.add_argument("--case", choices=[p.name for p in (HERE / "cases").iterdir()])
    ap.add_argument("--port", type=int, default=4796)
    a = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    a.out.mkdir(parents=True, exist_ok=True)
    srv = Server(Path(a.server).resolve(), a.port, Path(tempfile.mkdtemp(prefix="clarify-data-")), demo=True)
    try:
        print("額度已用 %：", used_percent(srv.base, a.analyst), flush=True)
        for case in [a.case] if a.case else sorted(p.name for p in (HERE / "cases").iterdir()):
            run_case(srv.base, case, a.out, a.analyst)
            http(srv.base, "/api/usage/refresh", {}, timeout=60)
            print("額度已用 %：", used_percent(srv.base, a.analyst), flush=True)
    finally:
        srv.stop()


if __name__ == "__main__":
    main()

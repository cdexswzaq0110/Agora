"""發布桌面版：簽章安裝檔 + latest.json，讓已安裝的 Agora 自動更新（v0.7 起）。

    python -I scripts/release.py                    # 只建置，產物在 target/release/bundle/nsis/
    python -I scripts/release.py --publish          # 再用 gh 建 GitHub Release v<版本>（標成 Latest）
    python -I scripts/release.py --publish --notes-file docs/devlog/<日誌>.md --title "Agora v0.7.0：…"

已安裝的 Agora 會讀 https://github.com/cdexswzaq0110/Agora/releases/latest/download/latest.json，
所以「發布」＝讓所有人下次開啟就更新。版本號只改根目錄 Cargo.toml 與 src-tauri/tauri.conf.json。

簽章私鑰：TAURI_SIGNING_PRIVATE_KEY（內容或路徑），沒設就用 ~/.tauri/agora-updater.key；
密碼：TAURI_SIGNING_PRIVATE_KEY_PASSWORD（沒設＝空白）。私鑰遺失就無法再推送更新給已安裝的人，
請另外備份；公鑰寫在 src-tauri/tauri.conf.json 的 plugins.updater.pubkey。
只用標準函式庫。
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO = "cdexswzaq0110/Agora"


def fail(msg):
    print(f"release: {msg}", file=sys.stderr)
    sys.exit(1)


def run(cmd, **kw):
    print("+", " ".join(cmd))
    return subprocess.run(cmd, check=True, **kw)


def out(cmd):
    return subprocess.run(cmd, check=True, capture_output=True, text=True, encoding="utf-8", cwd=ROOT).stdout.strip()


def version():
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^\[workspace\.package\][^\[]*?^version\s*=\s*"([^"]+)"', text, re.M | re.S)
    if not m:
        fail("找不到 Cargo.toml 的 [workspace.package] version")
    v = m.group(1)
    conf = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))
    if conf.get("version") != v:
        fail(f"版本不一致：Cargo.toml {v}，src-tauri/tauri.conf.json {conf.get('version')}")
    if not conf.get("plugins", {}).get("updater", {}).get("pubkey"):
        fail("src-tauri/tauri.conf.json 沒有 plugins.updater.pubkey")
    return v


def signing_env():
    env = dict(os.environ)
    if not env.get("TAURI_SIGNING_PRIVATE_KEY"):
        key = pathlib.Path.home() / ".tauri" / "agora-updater.key"
        if not key.is_file():
            fail(f"找不到簽章私鑰：設定 TAURI_SIGNING_PRIVATE_KEY，或放在 {key}")
        env["TAURI_SIGNING_PRIVATE_KEY"] = key.read_text(encoding="utf-8").strip()
    env.setdefault("TAURI_SIGNING_PRIVATE_KEY_PASSWORD", "")
    return env


def build(v):
    # createUpdaterArtifacts only here, so a plain `cargo tauri build` still works without the key.
    cfg = json.dumps({"bundle": {"createUpdaterArtifacts": True}})
    run(["cargo", "tauri", "build", "--config", cfg], cwd=ROOT / "src-tauri", env=signing_env())
    nsis = ROOT / "target" / "release" / "bundle" / "nsis"
    setup = nsis / f"Agora_{v}_x64-setup.exe"
    sig = nsis / f"Agora_{v}_x64-setup.exe.sig"
    for f in (setup, sig):
        if not f.is_file():
            fail(f"建置後找不到 {f}")
    return setup, sig


def manifest(v, setup, sig, notes):
    data = {
        "version": v,
        "notes": notes,
        "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": {
            "windows-x86_64": {
                "signature": sig.read_text(encoding="utf-8").strip(),
                "url": f"https://github.com/{REPO}/releases/download/v{v}/{setup.name}",
            }
        },
    }
    path = setup.parent / "latest.json"
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return path


def publish(v, files, title, notes_file, notes):
    if out(["git", "status", "--porcelain"]):
        fail("工作目錄有未 commit 的變更；發布的版本必須對得上一個 commit")
    sha = out(["git", "rev-parse", "HEAD"])
    if not out(["git", "branch", "-r", "--contains", sha]):
        fail("HEAD 還沒 push；先 push 再發布")
    tag = f"v{v}"
    if subprocess.run(["gh", "release", "view", tag, "-R", REPO], capture_output=True, cwd=ROOT).returncode == 0:
        fail(f"{tag} 已經發布過；要推送更新請先調高版本號")
    cmd = ["gh", "release", "create", tag, *map(str, files), "-R", REPO, "--target", sha, "--title", title or f"Agora {tag}", "--latest"]
    cmd += ["--notes-file", notes_file] if notes_file else ["--notes", notes]
    run(cmd, cwd=ROOT)
    print(f"已發布 {tag}；已安裝的 Agora 下次開啟（或 6 小時內）會自動更新。")


def main():
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--publish", action="store_true", help="建置後建立 GitHub Release（需要 gh 已登入）")
    ap.add_argument("--title", help="Release 標題，預設「Agora v<版本>」")
    ap.add_argument("--notes-file", help="Release 說明的檔案（例如這版的 devlog）")
    ap.add_argument("--skip-build", action="store_true", help="沿用 target/ 裡已建好的簽章安裝檔")
    a = ap.parse_args()

    v = version()
    nsis = ROOT / "target" / "release" / "bundle" / "nsis"
    setup, sig = (nsis / f"Agora_{v}_x64-setup.exe", nsis / f"Agora_{v}_x64-setup.exe.sig") if a.skip_build else build(v)
    if not (setup.is_file() and sig.is_file()):
        fail(f"找不到 {setup.name} 或它的 .sig；拿掉 --skip-build 重新建置")
    notes = f"Agora v{v}"
    if a.notes_file:
        notes = pathlib.Path(a.notes_file).read_text(encoding="utf-8").split("\n", 1)[0].lstrip("# ").strip() or notes
    latest = manifest(v, setup, sig, notes)
    print(f"安裝檔：{setup}\n簽章：{sig}\n更新清單：{latest}")
    if a.publish:
        publish(v, [setup, latest], a.title, a.notes_file, notes)
    else:
        print("沒有加 --publish：只建置，沒有上傳。")


if __name__ == "__main__":
    main()

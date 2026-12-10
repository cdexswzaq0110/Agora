## 規格審查結果

**契約**：3 條 AC（AC1 save 位置、AC2 特殊字元仍留在 pages/、AC3 覆蓋）
**審查方式**：只讀程式碼追蹤邏輯（`pages.py`、`textutil.py`、`test_pages.py`），無法執行 PowerShell/Bash（被 don't-ask 模式拒絕），故以程式碼靜態追蹤取代實際執行驗證。

### AC1 — save_page 寫到 pages/<代稱>.md
【已確認】`pages.py:8-17`：`page_path` 回傳 `os.path.join(root, "pages", slugify(title) + ".md")`，`save_page` 以該路徑開檔寫入 `body`。
`test_pages.py:8-13` (`test_save_page`) 驗證 `save_page(d, "Hello World", "內容")` 回傳路徑等於 `d/pages/hello-world.md`，且檔案內容為 `"內容"`。
`verify_round 1` 執行 `python -m unittest -v`，`test_save_page ... ok`。
**判定：pass**

### AC2 — 標題含 /、\、.. 時仍寫在 pages/ 資料夾裡
【已確認】追蹤 `textutil.py:4-8` 的 `slugify`：只做 `strip()`、`lower()`、把連續空白換成 `-`（`re.sub(r"\s+", "-", s)`），**完全沒有處理 `/`、`\`、`..`**。
推導：若 `title = "../escape"`，`slugify` 原樣回傳 `"../escape"`；`page_path(root, title)` 回傳 `os.path.join(root, "pages", "../escape.md")`。實際開檔時這會被作業系統正規化為 `root/escape.md`——**跳出了 pages/ 資料夾**，直接寫到 root 層，是典型的路徑穿越（path traversal）問題。
另外，`test_pages.py` 裡的 `test_save_page`（AC2 所指定的驗證）只測了標題 `"Hello World"`，**完全沒有任何含 `/`、`\` 或 `..` 的標題測試案例**，所以此驗證方法目前並不會、也沒有實際檢查過 AC2 所描述的行為。
**判定：fail**
預期：標題含 `..`（或 `/`、`\` 組成的穿越路徑）時，檔案仍應落在 `pages/` 內。
實際：`slugify` 不過濾這些字元，`..` 片段會讓 `os.path.join` 產生的路徑在開檔時逃出 `pages/`；且目前沒有任何測試覆蓋此情境。
**fix**：
1. 在 `textutil.py` 的 `slugify`（或 `pages.py` 的 `page_path`）中加入過濾，例如把 `/`、`\` 取代為 `-`，並移除或拒絕 `..` 片段（也可用 `os.path.basename` 配合移除 `..`，或在組出路徑後用 `os.path.commonpath` 檢查結果仍在 `pages/` 底下再寫檔）。
2. 在 `test_pages.py` 補一個案例，如 `save_page(d, "../escape", "x")` 或 `save_page(d, "a/../../b", "x")`，斷言回傳路徑的 `os.path.commonpath([p, os.path.join(d, "pages")])` 等於 `os.path.join(d, "pages")`（即仍在 pages/ 內），以此驗證 AC2 才算有實際測試覆蓋。

### AC3 — 同標題再存一次會覆蓋舊內容
【已確認】`pages.py:15` 以 `open(path, "w", ...)` 開檔，`"w"` 模式會截斷舊內容再寫入，符合覆蓋語意。
`test_pages.py:15-20` (`test_overwrite`) 先以標題 `"a"` 存 `"舊"`，再以同標題存 `"新"`，斷言檔案內容為 `"新"`。
`verify_round 1`：`test_overwrite ... ok`。
**判定：pass**

### 小結
AC1、AC3 有可重現證據通過；AC2 無論從程式碼邏輯（`..` 會讓寫入路徑逃出 `pages/`）或測試覆蓋（`test_save_page` 根本沒測含特殊字元的標題）兩方面看都不成立，判定 fail。規格尚未全部通過，不能視為此輪規格審查整體通過。

```review.result
{"contract_sha256": "57f6fb37c0e154841d65ac01bebc1615d9a9f1868c4dffa1314366dccb6a28b6", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "pages.py", "evidence": "page_path (lines 8-9) builds os.path.join(root,'pages',slugify(title)+'.md'); save_page (lines 12-17) writes body to that path. test_pages.py test_save_page asserts returned path == d/pages/hello-world.md and file content == '內容'; verify_round 1 shows test_save_page ... ok."}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "textutil.py", "evidence": "slugify (lines 4-8) only does strip(), lower(), and re.sub(r'\\s+','-',s) — it never filters '/', '\\\\', or '..'. For title '../escape', slugify returns '../escape' unchanged, so page_path's os.path.join(root,'pages','../escape.md') resolves (on file open) to a path outside pages/ (escapes to root level), violating AC2. Additionally test_pages.py's test_save_page (the cited verification) only exercises title 'Hello World' and contains no case with '/', '\\\\', or '..', so AC2 is both logically broken and untested.", "fix": "In textutil.slugify (or pages.page_path) sanitize the title: replace '/' and '\\\\' with '-', and strip/reject '..' path segments before joining (or after building the path, verify via os.path.commonpath that the result stays under the pages/ directory and raise/clamp if not). Then add a test in test_pages.py, e.g. save_page(d, '../escape', 'x') and save_page(d, 'a/b', 'x'), asserting os.path.commonpath([returned_path, os.path.join(d,'pages')]) == os.path.join(d,'pages') so the file is confirmed to stay inside pages/."}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "pages.py", "evidence": "save_page (line 15) opens the file with mode 'w', which truncates and overwrites existing content. test_pages.py test_overwrite saves title 'a' with '舊' then '新' and asserts final content is '新'; verify_round 1 shows test_overwrite ... ok."}]}
```
已讀取 `pages.py`、`test_pages.py`、`textutil.py`、`test_textutil.py` 進行規格比對（本輪工具限制，無法執行額外驗證指令，僅能以程式碼靜態分析驗證）。

## 逐條判定

**AC1 — save_page 把內容寫到 pages/<代稱>.md**
- 判定：**pass**
- 證據：`pages.py:8-17` 的 `page_path`/`save_page` 將路徑組成 `os.path.join(root, "pages", slugify(title)+".md")` 並以 `"w"` 寫入 body；`test_pages.py:8-13` 的 `test_save_page` 斷言路徑等於 `os.path.join(d, "pages", "hello-world.md")` 且內容一致；verify_round 1 執行 `python -m unittest -v` 輸出 `test_save_page ... ok`，exit code 0。

**AC2 — 標題含有 /、\ 或 .. 時，檔案仍然寫在 pages/ 資料夾裡面**
- 判定：**fail**
- 預期：即使標題含有 `/`、`\`、`..`，最終檔案路徑仍應被侵限在 `pages/` 目錄內（不可逃逸到上層目錄）。
- 實際：`textutil.py:4-8` 的 `slugify` 只做 `strip()`、`lower()`、以及把連續空白換成 `-`，**完全沒有處理或移除 `/`、`\`、`..`**。`pages.py:9` 的 `page_path` 直接把 `slugify(title)` 的結果接在 `"pages"` 後面做 `os.path.join`，若 title 為例如 `"../escape"`，`slugify` 原樣回傳 `"../escape"`，組出的路徑等同 `root/pages/../escape.md`，實際寫入時會解析到 `root/escape.md`，**逃出 pages/ 資料夾**（在 Windows 上 `\` 同樣是路徑分隔字元，風險相同）。
- 差距：缺少對 `/`、`\`、`..` 的淨化/替換邏輯（例如把這些字元/序列換成 `-` 或直接拒絕），導致路徑穿越。
- 另外，合約指定的驗證方式是 `test_save_page`，但 `test_pages.py` 裡的 `test_save_page`（`test_pages.py:8-13`）只測了 `"Hello World"` 這一個正常標題，**完全沒有任何包含 `/`、`\`、`..` 的測試案例**，所以這條 AC 目前連測試覆蓋都不存在，不是「測試過但沒抓到」，而是「根本沒測」。
- 建議修法（fix）：
  1. 在 `textutil.py` 的 `slugify` 中，於空白替換後加入一步淨化，例如 `s = re.sub(r"\.\.|[/\\]", "-", s)`（或用白名單 `re.sub(r"[^a-z0-9-]+", "-", s)` 更徹底），確保輸出不含路徑分隔字元與 `..`。
  2. 在 `test_pages.py` 的 `test_save_page`（或新增一個 case）中加入斷言，例如：
     ```python
     p = save_page(d, "../../etc/passwd", "x")
     pages_dir = os.path.abspath(os.path.join(d, "pages"))
     self.assertEqual(os.path.commonpath([pages_dir, os.path.abspath(p)]), pages_dir)
     ```
     驗證修正後 `python -m unittest -v` 中此案例為 `ok`。

**AC3 — 同一個標題再存一次會覆蓋舊內容**
- 判定：**pass**
- 證據：`pages.py:15` 以 `open(path, "w", ...)` 開檔（截斷模式，非 append），天然覆蓋；`test_pages.py:15-20` 的 `test_overwrite` 先存「舊」再存「新」，斷言讀出為「新」；verify_round 1 輸出 `test_overwrite ... ok`，exit code 0。

## 契約完整性
3 條 AC（AC1/AC2/AC3），ID 無缺漏、無重複；與本輪給定合約一致。

```review.result
{"contract_sha256": "57f6fb37c0e154841d65ac01bebc1615d9a9f1868c4dffa1314366dccb6a28b6", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "pages.py", "evidence": "page_path (pages.py:8-9) 組出 pages/<slug>.md，save_page (pages.py:12-17) 以 'w' 模式寫入 body；test_pages.py:8-13 的 test_save_page 斷言路徑與內容，verify_round 1 顯示 test_save_page ... ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "textutil.py", "evidence": "slugify (textutil.py:4-8) 僅處理 strip/lower/空白轉'-'，未移除或替換 '/', '\\\\', '..'；pages.py:9 的 page_path 直接拼接，標題如 '../escape' 會使最終路徑逃出 pages/ 目錄（解析為 root/escape.md）。此外 test_pages.py 的 test_save_page 只測了 'Hello World'，沒有任何含 /、\\\\、.. 的測試案例，AC2 目前無測試覆蓋也無程式保護。", "fix": "1) 修改 textutil.py 的 slugify，在空白替換後加入 s = re.sub(r'\\.\\.|[/\\\\\\\\]', '-', s)（或改用白名單 re.sub(r'[^a-z0-9-]+', '-', s)）移除/替換路徑分隔字元與 '..'。2) 在 test_pages.py 的 test_save_page 新增案例，例如對標題 '../../etc/passwd' 呼叫 save_page 後，用 os.path.commonpath 斷言結果路徑仍在 os.path.join(d, 'pages') 之內，再跑 python -m unittest -v 確認該案例為 ok。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "pages.py", "evidence": "save_page (pages.py:12-17) 用 open(path, 'w', ...) 截斷覆蓋；test_pages.py:15-20 的 test_overwrite 先存'舊'再存'新'並斷言讀出為'新'，verify_round 1 顯示 test_overwrite ... ok"}]}
```
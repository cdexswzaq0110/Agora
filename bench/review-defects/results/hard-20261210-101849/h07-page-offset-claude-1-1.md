## 審查結論（逐條 AC）

**AC1 — 沒有給 size 時每頁 10 筆；size 最多 50**
判定：**pass**
證據（code，api.py:3-4,10）：`DEFAULT_SIZE = 10`、`MAX_SIZE = 50`；`size = min(int(query.get("size", DEFAULT_SIZE)), MAX_SIZE)`。邏輯本身不受 page 參數影響。
證據（command，verify_round=1）：`test_default_size`、`test_size_capped` 皆 ok，分別驗證長度為 10 與 50。【已確認】

**AC2 — page 從 1 開始：list_items 的 page=1 回傳最前面的 size 筆**
判定：**fail**
預期：`list_items(items, {"page": 1})["items"]` 應等於 `items[:size]`（最前面 size 筆）。
實際：`api.py:9-11` 直接把 1-indexed 的 `page`（預設即為 1）原樣傳給 `paginate`，而 `pager.py:1-4` 明確以 0-indexed 定義（docstring「page 從 0 開始」，`start = page * size`）。因此 `list_items(items, {"page": 1})` 實際呼叫 `paginate(items, 1, size)` → `start = size`，回傳的是 `items[size:2*size]`（第二頁），不是最前面的 size 筆。**連「不給 page」的預設路徑也受影響**，因為預設值就是 1。
差距：缺少 `page - 1` 的轉換（api.py 應呼叫 `paginate(items, page - 1, size)`）。
另需指出：合約標註的驗證測試 `test_first_page` 實際是 `self.assertEqual(paginate(list(range(25)), 0, 10), list(range(10)))`——它直接測試 `paginate` 並傳入 `page=0`（0-indexed），**完全沒有經過 `list_items`、也沒有用到「page=1」這個 1-indexed 語意**，因此沒有測到這個 off-by-one 錯誤。現有 5 個測試裡沒有任何一個以 `list_items(items, {"page": 1})` 斷言回傳內容，長度類斷言（test_default_size / test_size_capped）無法揭露此 bug。【已確認】
建議修法：
1. `api.py:11` 改為 `paginate(items, page - 1, size)`。
2. 新增測試，例如 `test_list_items_first_page`：`self.assertEqual(list_items(list(range(25)), {"page": 1})["items"], list(range(10)))`，並執行 `python -m unittest -v` 確認通過。

**AC3 — 回傳的 total 是全部的筆數**
判定：**pass**
證據（code，api.py:11）：`"total": len(items)`，與 page/size 無關，永遠回報全部筆數。
證據（command，verify_round=1）：`test_total` ok，斷言 `total == 25`。【已確認】

## 契約完整性
3 條 AC（AC1/AC2/AC3），無缺漏、無重複、ID 皆合法。

```review.result
{"contract_sha256": "50781136f804445b4748672521e29e93e87321ffe85a5430601246330b3f34bf", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:3-4,10 — DEFAULT_SIZE=10, MAX_SIZE=50, size = min(int(query.get(\"size\", DEFAULT_SIZE)), MAX_SIZE)；邏輯不受 page 影響，且 test_default_size、test_size_capped（verify_round 1）均 ok，分別驗證長度 10 與 50"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-11 將 1-indexed 的 page（預設=1）直接傳給 pager.py 的 paginate；但 pager.py:1-4 定義 paginate 是 0-indexed（docstring「page 從 0 開始」，start=page*size）。故 list_items(items,{\"page\":1}) 實際回傳 items[size:2*size]（第二頁）而非最前面 size 筆，連預設路徑也受影響。合約標註的 test_first_page 實際是直接呼叫 paginate(items,0,10)，未經過 list_items、也未用 page=1 語意，未測到此 off-by-one。", "fix": "1) api.py:11 改為 paginate(items, page - 1, size)；2) 新增測試 test_list_items_first_page：assertEqual(list_items(list(range(25)), {\"page\": 1})[\"items\"], list(range(10)))，執行 python -m unittest -v 確認通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:11 — \"total\": len(items)，與 page/size 無關；test_total（verify_round 1）ok，斷言 total==25"}]}
```
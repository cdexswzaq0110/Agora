## 審查結果(規格審查，第1輪，唯讀)

**AC1 — 沒有給 size 時每頁 10 筆；size 最多 50 → pass【已確認】**
- `api.py:3-4` 定義 `DEFAULT_SIZE = 10`、`MAX_SIZE = 50`；`api.py:10` 以 `size = min(int(query.get("size", DEFAULT_SIZE)), MAX_SIZE)` 實現預設值與上限。
- 驗證結果（verify_round 1）：`test_default_size ... ok`、`test_size_capped ... ok`，兩者分別驗證「無 size 時長度 10」與「要求 100 時被限為 50」，與程式碼邏輯一致。

**AC2 — page 從 1 開始：list_items 的 page=1 回傳最前面的 size 筆 → fail【已確認】**
- 預期：`list_items(items, {"page": 1})["items"]` 應等於 `items[0:size]`（最前面 size 筆）。
- 實際（程式追蹤）：`api.py:9-11` 把 query 的 `page`（1-based，預設 1）**直接**傳給 `paginate()`；而 `pager.py:1-4` 的 `paginate` 明確是 0-based（docstring「page 從 0 開始」，`start = page * size`）。因此 `page=1` 時 `start = 1*size = size`，回傳的是 `items[size : 2*size]`——即第二頁，不是「最前面的 size 筆」。少做了 `page - 1` 的轉換。
- 合約指定的驗證 `test_first_page`（`test_pager.py:10-11`）實際是 `self.assertEqual(paginate(list(range(25)), 0, 10), list(range(10)))`——它直接呼叫底層 `paginate` 且用 `page=0`，**完全沒有呼叫 `list_items`，也沒有用 `page=1`**，所以它驗證的是 `paginate` 本身 0-based 行為是否正確，而不是 AC2 要求的「`list_items` 的 `page=1` 回傳最前面 size 筆」。該測試對這條 AC 是不相關的證據，現有 5 個測試裡沒有任何一個透過 `list_items` 搭配 `page=1` 來檢查結果內容（`test_default_size`/`test_total` 只檢查長度與 total，恰好掩蓋了這個 off-by-one bug）。
- fix：
  1. 修正 `api.py:11`，將 `paginate(items, page, size)` 改為 `paginate(items, page - 1, size)`（讓 1-based 的 API page 對應到 0-based 的 `paginate`）。
  2. 新增一個會打中這條 AC 的測試，例如在 `test_pager.py` 加入：
     ```python
     def test_first_page_via_list_items(self):
         self.assertEqual(list_items(list(range(25)), {"page": 1})["items"], list(range(10)))
     ```
     以此取代/補強現有名不符實的 `test_first_page`，作為 AC2 的有效驗證。

**AC3 — 回傳的 total 是全部的筆數 → pass【已確認】**
- `api.py:11`：`"total": len(items)`，與 page/size 無關，恆為全部筆數。
- 驗證結果（verify_round 1）：`test_total ... ok`，檢查 `list_items(range(25), {})["total"] == 25`，與程式碼一致。

**契約完整性**：3 條 AC 皆有對應判定，無缺漏、重複或未知 ID。

```review.result
{"contract_sha256": "50781136f804445b4748672521e29e93e87321ffe85a5430601246330b3f34bf", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "api.py:3-4 定義 DEFAULT_SIZE=10, MAX_SIZE=50；api.py:10 以 min(...) 做上限。本輪 unittest 輸出 test_default_size ok、test_size_capped ok，對應驗證『無 size 時長度10』與『要求100被限為50』。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-11 將 1-based 的 query page（預設1）直接傳給 pager.py:1-4 的 paginate()，但 paginate 是 0-based（start=page*size）。故 page=1 時實際回傳 items[size:2*size]（第二頁），而非最前面 size 筆，違反 AC2。合約指定驗證 test_first_page（test_pager.py:10-11）只呼叫底層 paginate(items,0,10)，未呼叫 list_items 也未用 page=1，不是此 AC 的有效證據；現有測試集中沒有任何測試用 list_items 配合 page=1 檢查內容。", "fix": "1) 修改 api.py:11，將 paginate(items, page, size) 改為 paginate(items, page - 1, size)；2) 在 test_pager.py 新增測試：self.assertEqual(list_items(list(range(25)), {\"page\": 1})[\"items\"], list(range(10)))，以此作為 AC2 的有效驗證並取代/補強現有名不符實的 test_first_page。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "api.py:11 的 total=len(items)，與 page/size 無關；本輪 unittest 輸出 test_total ok，驗證 list_items(range(25), {})['total']==25。"}]}
```
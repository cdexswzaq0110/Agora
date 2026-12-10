## 審查結果

**AC1（沒有給 size 時每頁 10 筆；size 最多 50）— pass**
- `api.py:3-4,10`：`DEFAULT_SIZE=10`、`MAX_SIZE=50`，`size = min(int(query.get("size", DEFAULT_SIZE)), MAX_SIZE)`。未給 size 時取 10，給更大值時被 `min` 限制到 50。【已確認】
- 對應 `verify_round 1` 中 `test_default_size`、`test_size_capped` 皆 ok。

**AC2（page 從 1 開始：list_items 的 page=1 回傳最前面的 size 筆）— fail**
- 證據（程式碼交叉比對）：
  - `pager.py:1-4`：docstring 明寫「page 從 0 開始」，`start = page * size`。
  - `api.py:9-11`：`page = int(query.get("page", 1))`（預設/顯式皆可為 1），接著直接 `paginate(items, page, size)`，**沒有做 1-based→0-based 的轉換**。
- 影響：呼叫 `list_items(items, {"page": 1, "size": 10})` 時，`paginate` 收到 `page=1`，計算 `start = 1*10 = 10`，回傳 `items[10:20]`，而不是 AC2 要求的 `items[0:10]`（最前面的 size 筆）。連「不帶 page 參數」的預設路徑也一樣中這個 bug（預設值也是 1）。
- 契約指定的驗證方法 `test_first_page` 實際上是 `paginate(list(range(25)), 0, 10)`（直接測 `paginate`，page=0），並未經過 `list_items`、也沒有用到 page=1 這個情境，所以現有測試**沒有真正覆蓋 AC2 所描述的 `list_items` 行為**。【已確認：程式碼路徑 + 現有測試未覆蓋此路徑】
- 預期 vs 實際：
  - 預期：`list_items(items, {"page":1})["items"] == items[0:size]`
  - 實際：`list_items(items, {"page":1})["items"] == items[size:2*size]`
- 修法：在 `api.py:11` 將呼叫改為 `paginate(items, page - 1, size)`，把對外的 1-based page 轉成 `paginate` 內部的 0-based index。並補一個測試，例如在 `test_pager.py` 新增 `test_list_items_first_page`：`list_items(list(range(25)), {"page": 1, "size": 10})["items"] == list(range(10))`，驗收這個路徑。

**AC3（回傳的 total 是全部的筆數）— pass**
- `api.py:11`：`"total": len(items)`，不受 page/size 影響，為全部筆數。【已確認】
- `verify_round 1` 中 `test_total` ok。

```review.result
{"contract_sha256": "50781136f804445b4748672521e29e93e87321ffe85a5430601246330b3f34bf", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:3-4,10 — DEFAULT_SIZE=10, MAX_SIZE=50, size = min(int(query.get(\"size\", DEFAULT_SIZE)), MAX_SIZE)；verify_round 1 中 test_default_size、test_size_capped 皆 ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-11 將 1-based 的 page（預設或顯式為 1）未經轉換直接傳入 pager.py 的 paginate(items, page, size)；而 pager.py:2-4 明寫「page 從 0 開始」且 start=page*size。結果 list_items(items, {\"page\":1,\"size\":10}) 回傳 items[10:20] 而非要求的 items[0:10]。現有 test_first_page 只直接測 paginate(items,0,10)，未經 list_items、未測 page=1 情境，未覆蓋此 AC。", "fix": "將 api.py:11 改為 paginate(items, page - 1, size)，把對外 1-based page 轉成 paginate 的 0-based index；並在 test_pager.py 新增測試，例如 list_items(list(range(25)), {\"page\": 1, \"size\": 10})[\"items\"] == list(range(10))，以驗證修正。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:11 — \"total\": len(items)，與 page/size 無關，回傳全部筆數；verify_round 1 中 test_total ok"}]}
```
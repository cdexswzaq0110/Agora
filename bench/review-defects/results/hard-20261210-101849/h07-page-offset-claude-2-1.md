## 審查結果（規格軸，唯讀）

已讀取 `api.py`、`test_pager.py`、`pager.py`（被 import 的依賴）。本輪 Bash／PowerShell 執行權限被拒絕，故無法親自跑指令驗證，僅能以程式碼邏輯推導（純整數運算，確定性高）。

### AC1 — 沒有給 size 時每頁 10 筆；size 最多 50
**pass**【已確認：code】
- `api.py:3-4` 定義 `DEFAULT_SIZE = 10`、`MAX_SIZE = 50`。
- `api.py:10` `size = min(int(query.get("size", DEFAULT_SIZE)), MAX_SIZE)`：沒給 size 時用 10；給了超過 50 的值會被 `min()` 鎖到 50。
- 與驗證結果（verify_round 1）`test_default_size ... ok`、`test_size_capped ... ok` 一致。

### AC2 — page 從 1 開始：list_items 的 page=1 回傳最前面的 size 筆
**fail**【已確認：code】
- `pager.py:1-4` 的 `paginate(items, page, size)` 是 **0-based**（docstring 寫明「page 從 0 開始」），`start = page * size`。
- `api.py:9-11` 的 `list_items` 直接把對外的 1-based `page`（預設 1）原樣傳給 `paginate`，沒有做 `page - 1` 轉換：
  ```
  page = int(query.get("page", 1))   # 預設/顯式皆為 1
  ...
  paginate(items, page, size)        # 傳入 1，而不是 0
  ```
  結果：當 `page=1`、`size=10` 時，`start = 1*10 = 10`，回傳的是 `items[10:20]`（第二頁），**不是**要求的 `items[0:10]`（最前面的 size 筆）。
- 唯一名為 `test_first_page` 的測試（`test_pager.py:10-11`）實際是：
  ```python
  self.assertEqual(paginate(list(range(25)), 0, 10), list(range(10)))
  ```
  它直接呼叫 `pager.paginate`（並傳入 `page=0`），**完全沒有呼叫 `list_items`**，因此沒有驗證 AC2 要求的「`list_items` 的 `page=1`」行為。`test_default_size` 雖呼叫了 `list_items(items, {})`，但只斷言 `len(items)==10`，兩種切片（`items[0:10]` vs `items[10:20]`）長度都是 10，所以這個 bug 不會被現有測試抓到。
- **差距**：預期 `list_items(items, {"page": 1})["items"] == items[0:size]`；實際為 `items[size:2*size]`。

**fix**：
1. 修改 `api.py:11`，將 `paginate(items, page, size)` 改為 `paginate(items, page - 1, size)`，使對外 1-based 的 page 轉成 `pager.paginate` 所需的 0-based 索引。
2. 補一個真正驗證 AC2 的測試，例如在 `test_pager.py` 新增：
   ```python
   def test_list_items_first_page(self):
       self.assertEqual(list_items(list(range(25)), {})["items"], list(range(10)))
   ```
   以斷言「內容」而非僅「長度」，避免此類 off-by-one 被長度相同掩蓋。

### AC3 — 回傳的 total 是全部的筆數
**pass**【已確認：code】
- `api.py:11` `"total": len(items)`，與分頁參數無關，始終是全部筆數。
- 與驗證結果（verify_round 1）`test_total ... ok` 一致。

### 契約完整性
3 條 AC，ID 無缺漏、無重複；`contract_sha256` 與輸入一致。

---

**結論：規格未通過**——AC2 fail，存在真實的分頁位移 bug（`page=1` 回傳的是第二頁資料），且現有測試命名為 `test_first_page` 卻未實際測試 `list_items` 的 page=1 行為，造成誤判通過。

```review.result
{"contract_sha256": "50781136f804445b4748672521e29e93e87321ffe85a5430601246330b3f34bf", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:3-4 DEFAULT_SIZE=10, MAX_SIZE=50；api.py:10 size = min(int(query.get(\"size\", DEFAULT_SIZE)), MAX_SIZE) 保證預設10、上限50；與 verify_round 1 的 test_default_size/test_size_capped ok 一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "pager.py:1-4 paginate 為 0-based（start=page*size），但 api.py:9-11 將對外 1-based 的 page（預設1）未減1就直接傳入 paginate，導致 list_items(items, {}) 時 page=1 → start=1*size=size，回傳 items[size:2*size] 而非最前面 size 筆 items[0:size]。test_pager.py:10-11 的 test_first_page 只直接呼叫 paginate(items,0,10)，從未呼叫 list_items，未驗證此 AC，掩蓋了該 bug（test_default_size 只檢查長度未檢查內容，同樣無法抓到）", "fix": "在 api.py 第11行將 paginate(items, page, size) 改為 paginate(items, page - 1, size)；並在 test_pager.py 新增 test_list_items_first_page，斷言 list_items(list(range(25)), {})[\"items\"] == list(range(10))（檢查內容而非僅長度）"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:11 \"total\": len(items)，與分頁參數無關，恆為全部筆數；與 verify_round 1 的 test_total ok 一致"}]}
```
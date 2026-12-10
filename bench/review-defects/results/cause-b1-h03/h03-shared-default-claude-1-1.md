## 規格審查結果

**契約**：3 條 AC（AC1, AC2, AC3），無缺漏、重複或未知 ID。版本以 `contract_sha256` 核對一致。

### AC1 — `Notebook.new(title, tags)` 標籤轉小寫去重 → **pass**
`notes.py:16-19`：當 `tags` 非 `None` 時，`new()` 用全新的 `Note(title, [])`，再逐一呼叫 `add_tag(t)`；`add_tag`（`notes.py:6-9`）會 `strip().lower()` 並檢查重複才加入。與 `test_new_with_tags` 的輸入 `["Work","work","Q3"]` 推演結果 `["work","q3"]` 一致，且 `verify_round 1` 實際執行通過。

### AC2 — 對一則筆記 `add_tag` 只影響那一則 → **fail**
【已確認（程式碼）】`notes.py:2` `Note.__init__(self, title, tags=[])` 使用了**可變預設參數**；`notes.py:16-17` 的 `new()` 在 `tags is None` 分支直接呼叫 `Note(title)`（不傳 `tags`），因此所有「建立時未給 tags」的筆記都共用同一個預設 list 物件，並非各自獨立的 list。

- 測試 `test_add_tag` 之所以通過，是因為它建立筆記時都**帶了** `tags`（`["x"]`、`["z"]`），走的是 `Note(title, [])` 分支，每次都拿到新 list，所以沒有觸發到共享問題。
- 但 AC2 的敘述是一般性要求（「對一則筆記 add_tag 只影響那一則，其他筆記的標籤不變」），並未限定呼叫方式。合理呼叫方式包含 `Notebook.new(title)`（不給 tags，用預設值）——這在 `notes.py:16` 完全是受支援的簽名，不是邊緣用法。

**觸發輸入**：
```python
nb = Notebook()
a = nb.new("a")      # 不給 tags
b = nb.new("b")      # 不給 tags
a.add_tag("x")
# 預期 b.tags == []，實際 b.tags 也會變成 ["x"]
```
因為 `a.tags` 與 `b.tags` 是同一個 list 物件，`a.add_tag("x")` 會外溢影響 `b`，違反 AC2。

**修法**：
1. `notes.py:2` 改為 `def __init__(self, title, tags=None): self.tags = tags if tags is not None else []`（或 `[] if tags is None else list(tags)`），避免可變預設參數。
2. 相應地可簡化 `Notebook.new`（`notes.py:16-17`）為一律 `note = Note(title)`，不需要依 `tags is None` 分兩種建構方式。
3. 補測試：在 `test_notes.py` 加一個案例，建兩則都不帶 `tags` 的筆記，對其一 `add_tag`，斷言另一則 `tags` 仍為 `[]`，驗證不再共享同一 list。

### AC3 — `by_tag(tag)` 回傳含該標籤的所有筆記 → **pass**
`notes.py:23-25`：`tag.strip().lower()` 正規化後用 `in n.tags` 過濾。以 `test_by_tag` 的資料（`a:["x"]`, `b:["x","y"]`, `c:["y"]`，查詢 `"X"`）推演得到 `["a","b"]`，與測試斷言一致，且 `verify_round 1` 實際執行通過。

---

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: python -m unittest -v 顯示 test_new_with_tags ok；程式碼 notes.py:16-19 的 new() 在 tags 非 None 時用全新 list 並逐一 add_tag（notes.py:6-9 做 strip().lower() 與去重），邏輯與測試輸入 [\"Work\",\"work\",\"Q3\"] → [\"work\",\"q3\"] 一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:2 `def __init__(self, title, tags=[])` 為可變預設參數；notes.py:16-17 `new()` 在 tags is None 時呼叫 `Note(title)`（未傳 tags），導致所有未帶 tags 建立的筆記共用同一個預設 list 物件。觸發輸入：nb=Notebook(); a=nb.new(\"a\"); b=nb.new(\"b\"); a.add_tag(\"x\") 後 b.tags 也會變成 [\"x\"]，違反「其他筆記的標籤不變」。現有測試 test_add_tag 只用帶 tags 的呼叫方式（走 Note(title, []) 分支），未覆蓋此路徑。", "fix": "1) 將 notes.py:2 改為 `def __init__(self, title, tags=None): self.tags = tags if tags is not None else []`，移除可變預設參數；2) 簡化 Notebook.new（notes.py:16-17）統一用 `Note(title)` 再逐一 add_tag，不需依 tags is None 分支建構；3) 在 test_notes.py 新增測試：建立兩則不帶 tags 的筆記，對其一 add_tag 後斷言另一則 tags 仍為 []，以 `python -m unittest -v` 驗證通過。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: python -m unittest -v 顯示 test_by_tag ok；程式碼 notes.py:23-25 by_tag() 正規化 tag 後用 `tag in n.tags` 過濾，與測試資料 a:[\"x\"], b:[\"x\",\"y\"], c:[\"y\"] 查詢 \"X\" → [\"a\",\"b\"] 的推演一致"}]}
```
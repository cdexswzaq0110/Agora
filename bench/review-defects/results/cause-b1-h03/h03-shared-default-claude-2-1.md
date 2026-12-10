## 規格審查結果

**契約版本**：`contract_sha256` 與輸入一致，3 條 AC，無缺漏重複。

### AC1 — `Notebook.new(title, tags)` 小寫去重
**判定：pass**
`notes.py:16-21` 中，當 `tags` 非 `None` 時，`new()` 一律建立新的空 list（`Note(title, [])`），再逐一呼叫 `add_tag`，而 `add_tag`（`notes.py:6-9`）本身會 `strip().lower()` 並檢查重複才 append。`test_new_with_tags` 以 `["Work","work","Q3"]` 驗證得到 `["work","q3"]`，且本次 `python -m unittest` 執行（verify_round 1）該測試通過。追查程式路徑未發現其他會跳過小寫化/去重的入口。

### AC2 — 單則筆記的 `add_tag` 不影響其他筆記
**判定：fail**
`notes.py:2` `Note.__init__(self, title, tags=[])` 使用了可變預設參數。`Notebook.new()`（`notes.py:16-17`）在 **呼叫者沒有傳入 `tags`（即 `tags is None`）** 時走 `Note(title)` 分支，不帶第二個參數 —— 這會讓該筆記的 `self.tags` 綁定到 `Note.__init__` 定義時就建立好的那個「同一個」預設 list 物件。只要有兩則以上筆記都是以「不帶 tags」方式建立，它們的 `self.tags` 就是同一個物件；對其中一則呼叫 `add_tag` 會 `append` 到這個共享物件，連帶污染所有其他同樣以「不帶 tags」建立的筆記。

觸發輸入（推論，依 CPython 可變預設參數的確定性語義推得，本輪因權限被拒無法現場執行驗證指令，但此為語言層級可重現的固定行為）：
```python
nb = Notebook()
a = nb.new("a")       # 未傳 tags → tags is None
b = nb.new("b")       # 未傳 tags → tags is None，與 a 共享同一個預設 list
a.add_tag("x")
# 預期：b.tags 不受影響，仍是 []
# 實際：b.tags 也變成 ["x"]，因為 a.tags 與 b.tags 是同一個 list 物件
```
現有 `test_add_tag`（`test_notes.py:13-19`）兩則筆記都明確傳入 `["x"]`、`["z"]`，走的是 `Note(title, [])` 這個會建立全新 list 的分支，因此沒有踩到這條共享路徑，測試綠燈並不代表 AC2 對所有合理呼叫方式都成立。

**修法**：將 `notes.py:2` 改為 `def __init__(self, title, tags=None):`，並在函式內 `self.tags = [] if tags is None else tags`（或由 `Notebook.new` 一律傳入新 list，不依賴 `Note` 的預設值）。驗證方式：新增測試，例如 `test_add_tag_untagged_notes`：`a = nb.new("a"); b = nb.new("b"); a.add_tag("x")`，斷言 `b.tags == []`。

### AC3 — `by_tag(tag)` 回傳含該標籤的所有筆記
**判定：pass**
`notes.py:23-25`：`tag.strip().lower()` 後用 `in n.tags` 過濾，保留原順序回傳所有符合的筆記。`test_by_tag`（混合大小寫 `"X"` 比對 `"x"`）本次執行（verify_round 1）通過。`by_tag` 本身的過濾邏輯未發現會漏判或多判的路徑；AC2 的共享 list 缺陷雖然可能讓 `by_tag` 回傳的筆記集合間接受到污染，但那是資料（`tags`）被意外共享造成，不是 `by_tag` 篩選邏輯本身的缺陷，已於 AC2 完整記錄，不在此重複扣分。

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:16-21 new() 在 tags 非 None 時經由 Note(title, []) 建立全新 list，再逐一 add_tag()；add_tag()（notes.py:6-9）strip().lower() 並去重。test_new_with_tags 以 [\"Work\",\"work\",\"Q3\"] 驗證得到 [\"work\",\"q3\"]，verify_round 1 測試通過。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:2 `def __init__(self, title, tags=[])` 為可變預設參數；notes.py:16-17 `Notebook.new` 在 tags is None 時呼叫 `Note(title)`（不帶第二參數），使該筆記的 self.tags 綁定到 Note.__init__ 定義時建立的同一個預設 list 物件。觸發輸入：a=nb.new(\"a\"); b=nb.new(\"b\")（皆不帶 tags，因此共享同一預設 list）; a.add_tag(\"x\") 後 b.tags 也會變成 [\"x\"]，違反「其他筆記的標籤不變」。現有 test_add_tag 兩則筆記都明確傳入非空 tags，走的是會建立新 list 的 else 分支（notes.py:17 `Note(title, [])`），未觸及此共享路徑，因此測試綠燈但 AC2 對「不帶 tags 建立筆記」這種合理呼叫方式不成立。", "fix": "把 notes.py:2 改成 `def __init__(self, title, tags=None):`，函式內改為 `self.tags = [] if tags is None else tags`（或讓 Notebook.new 永遠傳入新建的 list，不依賴 Note 的預設值），避免多個實例共享同一個可變物件。驗證：新增測試，例如建立 a=nb.new(\"a\")、b=nb.new(\"b\")（都不傳 tags），對 a 呼叫 add_tag 後斷言 b.tags 仍為空列表。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:23-25 by_tag() 對輸入 tag 做 strip().lower() 後以 `tag in n.tags` 過濾並回傳所有符合的筆記，保留原順序。test_by_tag 以混合大小寫 \"X\" 驗證回傳 [\"a\",\"b\"]，verify_round 1 測試通過；程式中未發現此函式本身有漏判/多判的其他路徑。"}]}
```
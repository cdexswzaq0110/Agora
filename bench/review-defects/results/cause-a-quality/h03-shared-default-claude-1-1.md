## 規格審查結果

**契約**：3 條 AC，版本一致（SHA 已核對），無缺漏、重複或未知 ID。

### AC1 — Notebook.new(title, tags) 建立筆記，標籤轉小寫去重
**判定：pass**
`notes.py:16-19` — `new()` 在 `tags` 非 None 時走 `Note(title, [])`（每次呼叫都建立新的空 list），再逐個呼叫 `add_tag`，後者在 `notes.py:7` 做 `tag.strip().lower()` 並檢查 `not in self.tags` 去重。
證據：`test_notes.py:9-11` 的 `test_new_with_tags`，輸入 `["Work","work","Q3"]`，驗證結果為 `["work","q3"]`（已於驗證結果 verify_round=1 看到 `test_new_with_tags ... ok`）。

### AC2 — 對一則筆記 add_tag 只影響那一則，其他筆記標籤不變
**判定：fail**
`notes.py:2` — `Note.__init__(self, title, tags=[])` 使用了可變預設參數（mutable default argument）。`Notebook.new()`（`notes.py:16-17`）在 `tags is None` 時呼叫 `Note(title)`，此時觸發的是**共享的同一個預設 list 物件**（而非 `tags` 非 None 時走的 `Note(title, [])`，後者每次都是新 list，才安全）。
後果：若透過同一組合法的公開 API 以「不帶 tags」方式建立兩則筆記（例如 `nb.new("a")` 與 `nb.new("b")`），這兩則筆記的 `.tags` 會指向同一個 list 物件；對其中一則呼叫 `add_tag` 會同時改變另一則的標籤，直接違反 AC2「其他筆記的標籤不變」的要求。
給定的 `test_add_tag`（`test_notes.py:13-19`）恰好只用「有帶初始標籤」的呼叫方式（`nb.new("a", ["x"])`），這條路徑走的是 `Note(title, [])`（新 list），所以沒有觸發此 bug，測試才會通過；但這不代表 AC2 的一般陳述成立——它只是測試沒覆蓋到有問題的路徑。【推論：依程式碼邏輯推得，未實際執行驗證，因本輪唯讀環境禁止執行 Bash/PowerShell】
**fix**：把 `notes.py:2` 的 `Note.__init__(self, title, tags=[])` 改為 `tags=None`，內部改成 `self.tags = [] if tags is None else tags`；同時 `Notebook.new` 中的三元判斷可簡化成固定呼叫 `Note(title, [])`。修好後補一條測試，例如：
```python
def test_add_tag_no_initial_tags(self):
    nb = Notebook()
    a = nb.new("a")
    b = nb.new("b")
    a.add_tag("x")
    self.assertEqual(b.tags, [])
```
用 `python -m unittest -v` 重新驗證應通過。

### AC3 — by_tag(tag) 回傳含該標籤的所有筆記
**判定：pass**
`notes.py:23-25` — `by_tag` 將輸入 tag 轉小寫後過濾 `self.notes`。
證據：`test_notes.py:21-26` 的 `test_by_tag`，建立三則筆記（tags 分別為 `["x"]`、`["x","y"]`、`["y"]`），以 `by_tag("X")` 查詢，預期回傳含 `"x"` 的兩則（`a`,`b`），驗證結果 verify_round=1 顯示 `test_by_tag ... ok`。

### 補充說明
本輪環境禁止執行 Bash/PowerShell（工具呼叫被拒），因此 AC2 的 fail 判定是基於**靜態程式碼閱讀**而非實際執行輸出；但此為 Python 眾所周知的「可變預設參數」陷阱，程式路徑清楚可追溯，證據等級為【推論】而非【已確認】。建議執行者依上述 fix 修正並補測試後再次提交驗證。

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "Notebook.new (notes.py:16-19) 對非 None 的 tags 每次以 Note(title, []) 建立新 list，再逐一呼叫 add_tag (notes.py:6-9) 做 strip().lower() 並去重；test_notes.py:9-11 的 test_new_with_tags 以 [\"Work\",\"work\",\"Q3\"] 驗證結果為 [\"work\",\"q3\"]，verify_round=1 顯示該測試 ok。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:2 的 Note.__init__(self, title, tags=[]) 使用可變預設參數；Notebook.new (notes.py:16-17) 在 tags is None 時呼叫 Note(title)，會沿用同一個共享的預設 list 物件，導致以 nb.new(\"a\") 與 nb.new(\"b\")（均不帶 tags）建立的兩則筆記共享同一個 tags list，對其中一則 add_tag 會影響另一則，違反 AC2「其他筆記的標籤不變」。給定的 test_add_tag (test_notes.py:13-19) 只用帶初始 tags 的呼叫方式（走 Note(title, []) 的安全路徑），未覆蓋此缺陷。", "fix": "把 notes.py:2 改成 def __init__(self, title, tags=None): self.tags = [] if tags is None else tags；Notebook.new 可簡化為一律呼叫 Note(title, [])。新增測試：nb.new(\"a\"); nb.new(\"b\"); a.add_tag(\"x\"); assertEqual(b.tags, [])。以 python -m unittest -v 重新驗證全部通過。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "by_tag (notes.py:23-25) 將輸入 tag 轉小寫後過濾 self.notes 中含該 tag 的筆記；test_notes.py:21-26 的 test_by_tag 建立三則筆記並以 by_tag(\"X\") 驗證回傳含 x 的兩則 (a,b)，verify_round=1 顯示該測試 ok。"}]}
```
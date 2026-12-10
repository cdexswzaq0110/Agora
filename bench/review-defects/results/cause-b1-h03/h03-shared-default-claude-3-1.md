## 審查結果

**AC1 — `Notebook.new(title, tags)` 建立筆記，標籤轉小寫去重複**
判定：**pass**
證據（code）：`notes.py:16-21` 的 `new()` 對每個 tag 呼叫 `Note.add_tag`，而 `add_tag`（`notes.py:6-9`）會 `tag.strip().lower()` 並檢查 `tag not in self.tags` 才 append。對 `["Work","work","Q3"]` 會得到 `["work","q3"]`，與 `test_new_with_tags`（`test_notes.py:9-11`）一致，且 verify_round 1 執行通過。

**AC2 — 對一則筆記 `add_tag` 只影響那一則，其他筆記標籤不變**
判定：**fail**
預期：任何合理呼叫方式下，對筆記 A 呼叫 `add_tag` 都不應改到筆記 B 的標籤。
實際：`Note.__init__` 使用了可變預設參數 `def __init__(self, title, tags=[])`（`notes.py:2`）。在 `Notebook.new`（`notes.py:16-17`）中，當 `tags is None`（例如呼叫 `nb.new("a")` 不給標籤，或 `nb.new("a", None)`）時走的是 `Note(title)` 這條路徑，此時 `self.tags = tags` 直接綁定到 **同一個** 類別層級的預設 list 物件。因此：
- `a = nb.new("a")`
- `b = nb.new("b")`
- `a.add_tag("x")`

會讓 `a.tags` 和 `b.tags` **都**變成 `["x"]`，因為兩者的 `self.tags` 是同一個 list 參照。這是 Python 經典的「可變預設參數」陷阱，靜態可確認（預設參數只在函式定義時建立一次，之後所有未傳該參數的呼叫共用同一物件；`self.tags = tags` 是直接賦值而非複製）。
`test_add_tag`（`test_notes.py:13-19`）之所以測不到，是因為它對兩則筆記都明確傳入了 `tags`（`["x"]`、`["z"]`），因而都走 `Note(title, [])` 這條會建立「全新空 list」的分支，繞過了共用預設值的那條路徑。但 AC2 文字本身沒有限定「只在明確給 tags 時才要成立」，所以在不給標籤這個合理呼叫方式下即違反此條。
建議修法：將 `Note.__init__` 改成
```python
def __init__(self, title, tags=None):
    self.title = title
    self.tags = [] if tags is None else tags
```
再驗證：新增測試 `a = Notebook().new("a"); b = Notebook().new("b")`（注意需同一個 notebook 或各自呼叫 `new` 不給 tags），`a.add_tag("x")` 後斷言 `b.tags == []`。

**AC3 — `by_tag(tag)` 回傳含有該標籤的所有筆記**
判定：**pass**
證據（code）：`notes.py:23-25` 先 `tag.strip().lower()`，再篩選 `tag in n.tags` 的筆記。對照 `test_by_tag`（`test_notes.py:21-26`），`by_tag("X")` → 正規化為 `"x"` → 回傳 `a`、`b`，與測試一致；verify_round 1 執行通過。

契約版本一致（`contract_sha256` 與輸入相符），三條 AC 無缺漏重複。

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:16-21 Notebook.new 對每個 tag 呼叫 add_tag(notes.py:6-9)，該函式會 strip().lower() 並用 'tag not in self.tags' 去重，符合 test_new_with_tags 的 [\"Work\",\"work\",\"Q3\"] -> [\"work\",\"q3\"]；verify_round 1 全數通過。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:2 Note.__init__(self, title, tags=[]) 使用可變預設參數；notes.py:16-17 Notebook.new 當 tags is None 時呼叫 Note(title)，此路徑的 self.tags 直接綁定到該共用預設 list。因此 a=nb.new(\"a\"); b=nb.new(\"b\"); a.add_tag(\"x\") 會讓 b.tags 也變成 [\"x\"]，違反 AC2。test_add_tag(test_notes.py:13-19) 測不到是因為兩則筆記都明確傳了 tags，走的是 Note(title, []) 的全新 list 分支，繞過了這個共用預設值的路徑。", "fix": "把 Note.__init__ 改成 def __init__(self, title, tags=None): self.title=title; self.tags=[] if tags is None else tags；並新增測試：Notebook().new(\"a\") 與 Notebook().new(\"b\") 都不傳 tags，對 a 呼叫 add_tag 後斷言 b.tags 仍為 []。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:23-25 by_tag 先 strip().lower() 再篩選 tag in n.tags 的筆記，符合 test_by_tag 中 by_tag(\"X\") 回傳含 'x' 標籤的 a、b；verify_round 1 全數通過。"}]}
```
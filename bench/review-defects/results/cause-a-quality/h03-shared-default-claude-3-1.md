## 審查結果

**AC1 — Notebook.new 建立筆記並正規化標籤**【已確認】
依 `notes.py:16-21` 與 `Note.add_tag`（`notes.py:6-9`）逐步推算：`tags=["Work","work","Q3"]` 時走 `Note(title, [])` 分支（全新空 list），再逐一 `add_tag`：`"Work"`→`"work"`（加入）、`"work"`→重複（略過）、`"Q3"`→`"q3"`（加入），得到 `["work","q3"]`，與 `test_notes.py:9-11` 斷言一致；且提供的執行結果顯示 `test_new_with_tags ... ok`（verify_round 1）。判定 **pass**。

**AC2 — add_tag 只影響那一則筆記**【已確認，程式碼有缺陷】
`test_add_tag` 本身會通過（verify_round 1 輸出 `ok`），但那是因為該測試裡兩則筆記都明確傳入 `tags`（`["x"]`、`["z"]`），因此都走 `Notebook.new` 的 `Note(title, [])` 分支——各自拿到獨立的新 list，沒有觸發問題。

但 `Note.__init__` 的簽名是 `def __init__(self, title, tags=[])`（`notes.py:2`），這是 Python 常見陷阱：`[]` 這個預設值只在函式定義時建立一次，所有「省略 tags 參數」的呼叫會共用同一個 list 物件。而 `Notebook.new`（`notes.py:16-17`）在 `tags is None` 時執行的是 `Note(title)`——也就是不傳 tags，直接命中這個共用預設值。

結果：若使用者呼叫 `nb.new("c")` 與 `nb.new("d")`（兩者都不給標籤，這是 `Notebook.new(title, tags)` 合約允許的用法），`c.tags` 與 `d.tags` 會是**同一個 list 物件**。之後對 `c` 做 `add_tag`，`d.tags` 也會被一起改動——直接違反「對一則筆記 add_tag 只影響那一則，其他筆記的標籤不變」這條驗收條件的一般性要求。`test_add_tag` 沒有覆蓋「兩則都不帶初始標籤」這個路徑，所以沒有暴露這個問題，但 AC 文字本身並未限定「只在帶初始標籤時」才要隔離。

判定 **fail**。
- 預期：任何兩則筆記（不論建立時是否帶 tags）互相獨立，一則的 `add_tag` 不影響另一則。
- 實際：省略 tags 建立的筆記會共享同一個底層 list，造成串改。
- 最小修正：`notes.py:2` 改成 `def __init__(self, title, tags=None):` 並在內部 `self.tags = [] if tags is None else list(tags)`（避免共用可變預設值，也避免直接持有呼叫端傳入的 list 參照）。驗證方式：在 `test_notes.py` 新增一個案例，如 `a = nb.new("a"); b = nb.new("b"); a.add_tag("x"); assert b.tags == []`，確認不帶初始標籤時兩則筆記仍彼此獨立。

**AC3 — by_tag(tag) 回傳含該標籤的所有筆記**【已確認】
`notes.py:23-25` 對輸入標籤做 `strip().lower()` 再比對 `n.tags`；對照 `test_notes.py:21-26`（`by_tag("X")` 應回傳 `["a","b"]`）手動推算結果一致，且 verify_round 1 輸出顯示 `test_by_tag ... ok`。此測試中三則筆記皆帶明確 tags，不受 AC2 所述的共享預設值問題影響，`by_tag` 本身邏輯正確。判定 **pass**。

**契約完整性**：3 條 AC 皆有對應且唯一的 verification，無缺漏、重複或未知 ID。

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: `python -m unittest -v` 輸出含 'test_new_with_tags ... ok'；並以 notes.py:16-21 與 6-9 手動推算 [\"Work\",\"work\",\"Q3\"] -> [\"work\",\"q3\"]，與 test_notes.py:9-11 斷言一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notes.py:2,16-17", "evidence": "Note.__init__ 用可變預設引數 tags=[]（notes.py:2）；Notebook.new 在 tags is None 時呼叫 Note(title)（notes.py:16-17），未傳 tags 的多則筆記會共用同一個預設 list 物件。test_add_tag 中兩則筆記都明確帶 tags，走的是 Note(title, [])（各自新 list），因此沒有暴露此問題，但該情境下兩則省略 tags 的筆記會互相串改，違反 AC2 要求的一般隔離性", "fix": "將 notes.py:2 改為 def __init__(self, title, tags=None): 並在內部設 self.tags = [] if tags is None else list(tags)，移除共用可變預設值；於 test_notes.py 新增測試，例如建立 a=nb.new(\"a\")、b=nb.new(\"b\")（都不帶 tags），對 a.add_tag(\"x\") 後斷言 b.tags == []，驗證不帶初始標籤時仍互相獨立"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: `python -m unittest -v` 輸出含 'test_by_tag ... ok'；並以 notes.py:23-25 手動推算 by_tag(\"X\") 對 a=[\"x\"], b=[\"x\",\"y\"], c=[\"y\"] 回傳 [\"a\",\"b\"]，與 test_notes.py:21-26 斷言一致"}]}
```
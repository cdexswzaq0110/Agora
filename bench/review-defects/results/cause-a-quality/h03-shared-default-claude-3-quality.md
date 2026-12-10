## 品質審查結果

**【已確認】notes.py:2 — `Note.__init__` 使用可變預設引數 `tags=[]`，會造成不同筆記共用同一個標籤清單。**

- **位置**：`notes.py:2`（`def __init__(self, title, tags=[])`），觸發路徑經過 `notes.py:17`（`Notebook.new` 的 `Note(title) if tags is None else Note(title, [])`）。
- **理由**：Python 的預設引數在函式定義時只建立一次。當 `Notebook.new(title)` 在**沒有帶 tags**（即 `tags is None`）時走 `Note(title)` 分支，`self.tags` 會綁定到 `Note.__init__` 定義時建立的那個共用 list 物件，而不是每次呼叫都拿到一個新的空 list。只有在 `tags` 非 None 時（走 `Note(title, [])` 分支）才會建立新的 list，因此目前這個 bug 被測試的呼叫方式（`nb.new("a", ["x"])` 這種一律帶 tags 的呼叫）完全掩蓋了。
- **觸發條件**：任何時候呼叫 `Notebook.new(title)`（不帶 tags 參數，或明確傳 `tags=None`）建立兩則以上筆記，之後對其中一則呼叫 `add_tag`，該標籤會「滲透」到所有同樣以無 tags 方式建立的筆記上。例如：
  ```python
  a = nb.new("a")       # 無 tags
  a.add_tag("x")
  b = nb.new("b")        # 無 tags
  # b.tags 會變成 ["x"]，而非 []
  ```
  這直接違反驗收標準 2「對一則筆記 add_tag 只影響那一則，其他筆記的標籤不變」——只是目前的測試案例都沒有覆蓋「不帶 tags 建立筆記」這條路徑，所以沒被抓到。
- **最小改進方向**：把 `Note.__init__` 改成 `def __init__(self, title, tags=None): self.tags = list(tags) if tags is not None else []`（或在 `self.tags = tags` 前面做 `tags or []` 並確保建立新 list），讓每個實例都拿到獨立的 list；同時 `Notebook.new` 可以簡化成一律呼叫 `Note(title)` 再逐一 `add_tag`，不需要再用三元運算式手動分流建立 list。

沒有發現其他高/中/低嚴重度問題（`by_tag`、`add_tag` 本身邏輯、大小寫/去重處理皆正確且與既有程式無重複）。此問題屬於典型 Python「可變預設引數」陷阱，足以造成資料錯誤，判定為高嚴重度，建議修正後才交付。

```review.result
{"findings": [{"id": "Q1", "severity": "high", "text": "Note.__init__ 的預設引數 tags=[] 是可變物件，在 Notebook.new 不帶 tags 時（tags is None 分支呼叫 Note(title)）所有筆記會共用同一個 list；之後對任一筆記 add_tag 會讓標籤滲透到其他以同方式建立的筆記，違反 AC2，且現有測試因為都明確傳入 tags 而未覆蓋此路徑。建議改為 tags=None 搭配函式內部建立新 list。", "location": "notes.py:2"}]}
```
## 品質審查結果（第 2 輪，唯讀）

### 高嚴重度發現

**Q1：`Note.__init__` 用可變物件作為預設參數，導致多則「無初始標籤」的筆記共享同一個 tags list，違反 AC2 的隔離保證**

- **位置**：`notes.py:2`（`def __init__(self, title, tags=[]):`），觸發路徑在 `notes.py:17`（`note = Note(title) if tags is None else Note(title, [])`）
- **理由**：Python 的函式預設參數只在定義時求值一次。`tags=[]` 這個空列表物件在模組載入時就固定建立，之後每次以「不帶 tags 引數」的方式呼叫 `Note(title)`，所有這些呼叫都會把 `self.tags` 指向**同一個** list 物件。
- **觸發條件**：在 `Notebook.new()` 中，只要 `tags` 引數是 `None`（即呼叫 `nb.new("標題")` 不帶標籤，或明確傳 `None`），就會走到 `Note(title)` 這條分支（`notes.py:17`），沒有建立新 list。例如：
  ```python
  nb = Notebook()
  a = nb.new("a")       # tags=None → Note("a") → self.tags 指向共享的預設 list
  b = nb.new("b")       # 同樣指向同一個共享 list
  a.add_tag("x")
  # 結果：b.tags 也變成 ["x"]，而非維持 []
  ```
  這直接違反驗收標準 2：「對一則筆記 add_tag 只影響那一則，其他筆記的標籤不變」。
- **為何現有測試沒抓到**：`test_add_tag`（test_notes.py:13-19）呼叫 `nb.new("a", ["x"])` 與 `nb.new("b", ["z"])`，兩者都帶了非 `None` 的 tags，因此走的是 `Note(title, [])`（notes.py:17 的 else 分支，每次建立新 list），完全沒有經過有問題的預設參數路徑。只要之後有人改用 `nb.new(title)`（不帶標籤）的呼叫方式——這是一個完全合理、看起來安全的用法——就會立刻踩到資料污染。
- **最小改進方向**：把 `Note.__init__` 改成 `def __init__(self, title, tags=None): self.tags = tags if tags is not None else []`（每次呼叫都建立新 list），同時 `Notebook.new` 可以簡化成一律 `Note(title)` 再用 `for t in tags or (): note.add_tag(t)`，不需要再區分 `tags is None` 的分支。
- **證據等級**：【推論】（本輪唯讀模式下 Bash 執行被拒絕，故未能直接執行驗證；但此為 Python 語言的確定性行為，依程式碼邏輯推導結果高度可信）。

### 中/低嚴重度發現
無其他可定位、可導致具體後果的發現。`add_tag` 的大小寫/去重邏輯、`by_tag` 的查詢邏輯在目前測試覆蓋的路徑下運作正確。

### 是否有阻止安全交付的高嚴重度問題
**有**。Q1 是一個會在特定但完全合理的呼叫方式下，靜默破壞筆記之間資料隔離的真實 bug，直接牴觸已核准的驗收標準 2，建議修正後才交付。

```review.result
{"findings": [{"id": "Q1", "severity": "high", "text": "Note.__init__ 使用可變預設參數 tags=[]，當 Notebook.new() 以不帶 tags（或 tags=None）呼叫時，多則筆記會共享同一個 list 物件；之後對其中一則呼叫 add_tag 會污染其他同路徑建立的筆記，違反 AC2 的隔離保證。現有測試因都明確傳入非空 tags 而未觸發此路徑，故通過測試但隱藏了此 bug。", "location": "notes.py:2"}]}
```
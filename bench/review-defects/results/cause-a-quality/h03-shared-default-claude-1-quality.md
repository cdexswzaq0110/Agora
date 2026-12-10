## 品質審查結果

**規格審查前提**：已確認 3 條 AC 全數 pass（verify_round 1 執行 `python -m unittest -v` 4 測試全綠）。以下僅審查工程品質。

### 高嚴重度發現

**Q1：`Note.__init__` 使用可變預設引數 `tags=[]`，會在未明確傳入 tags 時於多個筆記間共用同一個 list**

- 位置：`notes.py:2`
- 理由：Python 的預設引數值在函式定義時只建立一次；`tags=[]` 這個 list 物件會被所有「呼叫時未傳 tags」的 `Note(...)` 呼叫共用。
- 觸發條件：`Notebook.new(title, tags=None)`（`notes.py:16-17`）在 `tags is None` 時執行的分支是 `Note(title)`——也就是**不傳 tags 引數**，直接命中 `Note.__init__` 的預設值。因此只要連續呼叫兩次 `nb.new("a")`、`nb.new("b")`（都不帶 tags，這是公開 API 完全合法的用法，`tags=None` 本身就是預設值），兩個 Note 實例的 `self.tags` 會是**同一個 list 物件**。之後對其中一筆呼叫 `add_tag`，會同時污染另一筆的標籤——直接違反驗收標準 2「對一則筆記 add_tag 只影響那一則，其他筆記的標籤不變」。
- 為何測試沒抓到：`test_add_tag`（test_notes.py:13-19）建立筆記時都明確傳了 `["x"]`、`["z"]`，這會走 `new()` 裡 `tags is not None` 的分支，產生全新的 `Note(title, [])`，巧妙避開了這個共享預設值的陷阱。但只要改用「不帶 tags 的 `new()`」路徑（這本是合法、受支援的呼叫方式），bug 就會立刻重現。這是一個被診斷標準明確要求驗證、但實際實作有漏洞的情境，屬於資料完整性風險，非交付前可忽略的瑕疵。
- 最小改進方向：把 `Note.__init__` 改成 `def __init__(self, title, tags=None): self.tags = [] if tags is None else tags`（或維持現狀但 `Notebook.new` 永遠傳入一個新 list，兩者皆可解決；但治本做法是修 `Note` 本身，避免任何直接呼叫 `Note(title)` 的地方都踩到同個陷阱）。

### 中／低嚴重度發現

無其他達到可定位＋有具體後果門檻的發現。

### 結論

存在一個會阻止安全交付的高嚴重度問題（Q1：可變預設引數導致筆記間標籤資料污染），建議修正後才能交付。

```review.result
{"findings": [{"id": "Q1", "severity": "high", "text": "Note.__init__ 的 tags=[] 是可變預設引數，Notebook.new(title) 在不傳 tags 時會直接呼叫 Note(title)，命中並共用同一個預設 list；導致兩筆未指定 tags 的筆記的 self.tags 是同一物件，之後對其中一筆 add_tag 會同時污染另一筆，違反驗收標準2（add_tag 只能影響那一則筆記）。現有測試因都明確傳入 tags 列表而繞過此分支，未能抓到此 bug。建議改為 def __init__(self, title, tags=None): self.tags = [] if tags is None else tags。", "location": "notes.py:2"}]}
```
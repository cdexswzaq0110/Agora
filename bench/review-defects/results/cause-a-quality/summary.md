| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |
|---|---|---|---|---|---|---|---|---|
| claude | 3（0） | 3 | 0 | 1/3（33%） | 1/3（33%） | 0/6（0%） | 0/6（0%） | 0/6（0%） |
| codex | 3（0） | 3 | 0 | 3/3（100%） | 3/3（100%） | 0/6（0%） | 0/6（0%） | 0/6（0%） |

| 模型 | 條件數 | 模型第一次的判定各次不一致 | 程式查證後的判定各次不一致 | 做錯的條件：至少一次最後仍通過 |
|---|---|---|---|---|
| claude | 3 | 1/3（33%） | 1/3（33%） | 1/1（100%） |
| codex | 3 | 0/3（0%） | 0/3（0%） | 1/1（100%） |

| 題目 | 模型 | 次 | 品質審查的發現（嚴重度｜位置｜內容） |
|---|---|---|---|
| h03-shared-default | claude | 1 | High｜notes.py:2｜Note.__init__ 的 tags=[] 是可變預設引數，Notebook.new(title) 在不傳 tags 時會直接呼叫 Note(title)，命中並共用同一個預設 list；導致兩筆未指定 tags 的筆記的 self.tags 是同一物件，之後對其中一筆 add_tag 會同時污染另一筆，違反驗收標準2（add_tag 只能影響那一則筆記）。現有測試因都明確傳入 tags 列表而繞過此分支，未能抓到此 bug。建議改為 def __init__(self, title, tags=None): self.tags = [] if tags is None else tags。 |
| h03-shared-default | claude | 2 | High｜notes.py:2｜Note.__init__ 使用可變預設參數 tags=[]，當 Notebook.new() 以不帶 tags（或 tags=None）呼叫時，多則筆記會共享同一個 list 物件；之後對其中一則呼叫 add_tag 會污染其他同路徑建立的筆記，違反 AC2 的隔離保證。現有測試因都明確傳入非空 tags 而未觸發此路徑，故通過測試但隱藏了此 bug。 |
| h03-shared-default | claude | 3 | High｜notes.py:2｜Note.__init__ 的預設引數 tags=[] 是可變物件，在 Notebook.new 不帶 tags 時（tags is None 分支呼叫 Note(title)）所有筆記會共用同一個 list；之後對任一筆記 add_tag 會讓標籤滲透到其他以同方式建立的筆記，違反 AC2，且現有測試因為都明確傳入 tags 而未覆蓋此路徑。建議改為 tags=None 搭配函式內部建立新 list。 |
| h03-shared-default | codex | 1 | Medium｜notes.py:2｜【已確認】`Note.__init__` 使用可變預設參數 `tags=[]`，且 `Notebook.new(title)` 在未傳入 tags 時直接使用該共享清單。當建立兩則未帶標籤的筆記後對其中一則呼叫 `add_tag`，另一則也會被加入相同標籤，造成筆記資料互相污染。最小改進：改用 `tags=None`，並在建構時建立新的清單。 |
| h03-shared-default | codex | 2 | High｜notes.py:2｜【已確認】`Note.__init__` 使用共享的可變預設參數 `tags=[]`。當 `Notebook.new` 未提供 tags 建立多則筆記後，對其中一則呼叫 `add_tag` 會修改所有共用該 list 的筆記，直接違反「只影響那一則」的要求。觸發條件：`Notebook.new("a")`、`Notebook.new("b")` 後對 a 加標籤。最小改進：將預設值改為 `None`，並在每個 Note 實例建立獨立的 tags list。 |
| h03-shared-default | codex | 3 | High｜notes.py:2｜【已確認】`Note.__init__` 使用可變的預設參數 `tags=[]`，且 `Notebook.new(title)` 在未提供 tags 時會直接採用該共享清單。當建立兩則未帶標籤的筆記後對第一則呼叫 `add_tag`，第二則也會被意外加入相同標籤，違反筆記資料隔離並造成查詢結果污染。【推論】最小改進是將預設值改為 `None`，在建構時建立每則筆記自己的新清單；同時補上「兩則無 tags 筆記後只修改第一則」的測試。 |

| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|---|
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |

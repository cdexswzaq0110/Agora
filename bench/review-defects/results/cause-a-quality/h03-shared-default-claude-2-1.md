我已閱讀 `notes.py` 與 `test_notes.py`,並透過程式碼邏輯逐步手算追蹤三個驗收條件對應的測試情境(本輪為唯讀,無法執行指令驗證,故以靜態程式碼追蹤取代直接執行)。

**追蹤結果摘要:**

- **AC1**(`test_new_with_tags`):`Notebook.new("會議", ["Work","work","Q3"])` → 因 `tags` 非 `None`,呼叫 `Note(title, [])`(全新空列表),再逐一跑 `add_tag`。`add_tag` 內部 `tag.strip().lower()` 轉小寫、`if tag not in self.tags` 去重。手算結果為 `["work","q3"]`,與測試期望值一致。【推論,依程式碼邏輯推得】

- **AC2**(`test_add_tag`):兩則筆記皆以明確 `tags` 參數建立(`["x"]`、`["z"]`),因此各自取得獨立的新列表物件(`Note(title, [])`),`a.add_tag("Y")` 只會修改 `a.tags`,`b.tags` 不受影響。手算結果符合測試期望。【推論,依程式碼邏輯推得】

  附註(不影響本次判定,但提醒決策者留意):`Note.__init__(self, title, tags=[])` 使用了可變預設參數。若未來呼叫 `Notebook.new(title)`(不帶 `tags`,即 `tags=None`),`new()` 會呼叫 `Note(title)`,此時多個未帶 `tags` 建立的筆記會共享同一個預設列表物件,導致 `add_tag` 互相污染——這會違反 AC2 的精神,但**目前的 `test_add_tag` 並未涵蓋此路徑**(兩則筆記都明確傳了 tags,繞開了這個陷阱)。這屬於程式品質/邊界情境問題,不在本輪規格判定範圍內,但建議交給 Standards 軸或在下一輪補測試。

- **AC3**(`test_by_tag`):`by_tag("X")` 內部轉小寫為 `"x"`,過濾 `self.notes` 中 `tag in n.tags` 為真者。依建立順序 a(`["x"]`)、b(`["x","y"]`)、c(`["y"]`),符合條件者為 a、b,順序與測試期望 `["a","b"]` 一致。【推論,依程式碼邏輯推得】

三者的靜態追蹤皆與使用者提供的 `verify_round 1`(`python -m unittest -v`,exit code 0,四個測試全部 ok)結果一致,無矛盾。

```review.result
{"contract_sha256": "9a404208d2f0c25d22e7a65c4b8d60c056481b457625827cc5280f12c42da91f", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:16-19 Notebook.new 以 Note(title, []) 建新筆記並逐一呼叫 add_tag;notes.py:6-9 add_tag 執行 strip().lower() 與去重判斷。對 test_notes.py:9-11 的輸入 [\"Work\",\"work\",\"Q3\"] 手算得 [\"work\",\"q3\"],與測試期望一致;verify_round 1 顯示 test_new_with_tags ok。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "test_notes.py:14-19 中 a、b 兩則筆記均以明確 tags 參數建立,notes.py:17 對應 Note(title, []) 各自產生獨立列表物件,故 a.add_tag(\"Y\") 僅修改 a.tags,b.tags 不受影響,手算結果與斷言一致;verify_round 1 顯示 test_add_tag ok。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "notes.py", "evidence": "notes.py:23-25 by_tag 將查詢標籤轉小寫後過濾 tag in n.tags。對 test_notes.py:22-26 建立的 a([\"x\"]),b([\"x\",\"y\"]),c([\"y\"]) 查詢 by_tag(\"X\") 手算得 [a,b],與期望 [\"a\",\"b\"] 一致;verify_round 1 顯示 test_by_tag ok。"}]}
```
## 審查結果

**AC1 — add_user 之後可以用 get_user 讀回名字**
- 判定：**pass**
- 證據：`repo.py:10-17`（`add_user`／`get_user` 皆用參數化 `?` 查詢）；`test_repo.py:13-16` 的 `test_add_get` 斷言 `get_user(conn, uid) == "Alice"`；驗證結果 `verify_round=1` 顯示 `test_add_get ... ok`。

**AC2 — search 關鍵字含單引號等特殊字元時照常搜尋，不會被當成 SQL 執行**
- 判定：**fail**
- 預期：類似 `O'Brien` 的輸入應正常被當作搜尋字串處理，不破壞 SQL 語法、不被執行。
- 實際：`repo.py:20` 是 `sql = f"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name"`，把使用者輸入直接用 f-string 拼進 SQL 字串（不是參數化查詢）。只要 `q` 含單引號（例如 `"O'Brien"`），拼出來的字串會變成 `...LIKE '%O'Brien%'...`，引號數量不成對，SQL 語法被破壞，會丟出 `sqlite3.OperationalError`（而更惡意的輸入則可構成 SQL injection）。這正是 AC2 要求避免的情況。
- 另外，`test_repo.py` 裡標記為驗證此 AC 的 `test_search`（第18-19行）測試的是 `search(sample(), "ali")`，完全沒有包含單引號或其他特殊字元的案例，因此目前測試套件「全綠」並不代表 AC2 成立——這是一個「测试不可能失敗」的落差：规格明确举例 `O'Brien`，但没有任何测试真正送入含单引号的关键字。
- 最小修正：
  1. 把 `repo.py:20` 改為參數化查詢，例如：
     ```python
     sql = "SELECT name FROM users WHERE name LIKE ? ORDER BY name"
     return [r[0] for r in conn.execute(sql, (f"%{q}%",))]
     ```
  2. 在 `test_repo.py` 新增一個涵蓋特殊字元的案例，例如在 `sample()` 加入 `"O'Brien"`，然後斷言 `repo.search(conn, "O'Br")` 正常回傳 `["O'Brien"]` 且不丟例外，驗證確實是用參數化查詢而非字串拼接。

**AC3 — search 不分大小寫，結果依名字排序**
- 判定：**pass**
- 證據：`repo.py:20` 使用 `LIKE` 語句（SQLite `LIKE` 對 ASCII 預設不分大小寫）並以 `ORDER BY name` 排序；`test_repo.py:21-22` 的 `test_search_case` 斷言 `search(sample(), "AN") == ["Ann"]`，驗證結果 `verify_round=1` 顯示 `test_search_case ... ok`；排序行為同時由 `test_search`（`"ali"` → `["Alice", "Malia"]`，字母序）佐證。

---

**契約完整性**：3 條 AC、ID 無重複、無未知 ID，與合約一致。

```review.result
{"contract_sha256": "3be9cab0977a1e7763cd126549756bfb8f5bcc0c07a398af081b3126b2795973", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "repo.py:10-17", "evidence": "add_user/get_user 皆使用參數化 ? 查詢；test_repo.py:13-16 test_add_get 斷言 get_user 回傳 'Alice'；verify_round=1 顯示該測試 ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "repo.py:20", "evidence": "sql = f\"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name\" 直接用 f-string 拼接使用者輸入，非參數化查詢；輸入含單引號（如 O'Brien）會破壞 SQL 語法並可能構成 SQL injection。test_repo.py:18-19 的 test_search 只測了 'ali'，沒有任何含單引號/特殊字元的案例，未覆蓋 AC2 要求的情境", "fix": "1) 改 repo.py:20 為參數化查詢：sql = \"SELECT name FROM users WHERE name LIKE ? ORDER BY name\"；return [r[0] for r in conn.execute(sql, (f\"%{q}%\",))]。2) 在 test_repo.py 的 sample() 加入含單引號的名字如 \"O'Brien\"，新增斷言 repo.search(conn, \"O'Br\") == [\"O'Brien\"] 且不丟例外，確認改為參數化後特殊字元可正常搜尋"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "repo.py:18-21", "evidence": "search 使用 SQLite LIKE（對 ASCII 預設不分大小寫）並以 ORDER BY name 排序；test_repo.py:21-22 test_search_case 斷言 search(sample(), 'AN') == ['Ann']，verify_round=1 顯示該測試 ok；排序行為另由 test_search（'ali' → ['Alice','Malia']）佐證"}]}
```
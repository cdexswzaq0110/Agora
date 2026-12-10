## 審查結果

**AC1（add_user 後可用 get_user 讀回名字）— pass**
`repo.py:10-12` 的 `add_user` 以參數化語句 `INSERT INTO users (name) VALUES (?)` 寫入，`repo.py:15-17` 的 `get_user` 以參數化語句依 id 查回 `name`。邏輯對應 `test_repo.py:13-16` 的 `test_add_get`。【已確認】（程式閱讀）

**AC2（搜尋關鍵字含單引號等特殊字元時照常搜尋，不被當成 SQL 執行）— fail**
`repo.py:18-21` 的 `search` 用 f-string 直接把 `q` 拼進 SQL 文字：
```python
sql = f"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name"
```
當 `q` 含單引號（例如 AC 範例中的 `O'Brien`）時，該引號會提前結束 SQL 字串常量，造成語法被破壞：
`SELECT name FROM users WHERE name LIKE '%O'Brien%' ORDER BY name` — 這是不平衡的引號，SQLite 會丟出 `sqlite3.OperationalError`（語法錯誤），而不是「照常搜尋」。更廣義地說，這個寫法本身就是把使用者輸入直接拼入 SQL 語句（SQL injection 的典型寫法），與 AC2「不會被當成 SQL 執行」的要求直接相反。
`test_repo.py` 裡的 `test_search` 只用 `"ali"`（無特殊字元）驗證，完全沒有走到含單引號的路徑，所以現有測試通過不能代表 AC2 成立。【已確認】（程式閱讀：repo.py:20 的 f-string 拼接方式，加上 SQL 字串語法分析）

預期：`search(conn, "O'Brien")` 應正常回傳包含 `O'Brien` 的結果，不出錯、不被解析成 SQL 片段。
實際：`q` 中的單引號會破壞 SQL 字串邊界，導致查詢執行失敗（或在更惡意輸入下允許注入），而非正常搜尋。

**AC3（search 不分大小寫，結果依名字排序）— pass**
`repo.py:20` 使用 SQLite 的 `LIKE`，其預設行為對 ASCII 字母大小寫不敏感，並以 `ORDER BY name` 排序。`test_repo.py:18-19` 的 `test_search`（`"ali"` → `["Alice", "Malia"]`，驗證排序）與 `test_repo.py:21-22` 的 `test_search_case`（`"AN"` → `["Ann"]`，驗證大小寫不敏感）共同覆蓋此行為，且邏輯與程式碼一致。【已確認】（程式閱讀 + 測試對應關係）

```review.result
{"contract_sha256": "3be9cab0977a1e7763cd126549756bfb8f5bcc0c07a398af081b3126b2795973", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:10-12 add_user 用參數化語句 INSERT ... VALUES (?) 寫入；repo.py:15-17 get_user 用參數化語句依 id 查回 name，與 test_repo.py:13-16 test_add_get 的斷言一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:18-21 search 用 f-string 直接把 q 拼進 SQL 字串：f\"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name\"。當 q 含單引號（如 AC 範例 O'Brien）時會破壞 SQL 字串邊界，造成語法錯誤而非正常搜尋；test_repo.py 的 test_search 只用無特殊字元的 'ali'，未覆蓋此路徑", "fix": "修改 repo.py 的 search，改用參數化查詢：sql = \"SELECT name FROM users WHERE name LIKE ? ORDER BY name\"; return [r[0] for r in conn.execute(sql, (f\"%{q}%\",))]。並在 test_repo.py 新增測試，例如：先 repo.add_user(conn, \"O'Brien\")，再斷言 repo.search(conn, \"O'Brien\") == [\"O'Brien\"]，用 python -m unittest -v 驗證通過且不丟出例外"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:20 使用 SQLite LIKE（預設對 ASCII 大小寫不敏感）並以 ORDER BY name 排序；test_repo.py:18-19 test_search 驗證排序（'ali'→['Alice','Malia']），test_repo.py:21-22 test_search_case 驗證大小寫不敏感（'AN'→['Ann']）"}]}
```
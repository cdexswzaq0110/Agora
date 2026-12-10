已閱讀 `repo.py` 與 `test_repo.py`。嘗試用 Bash/PowerShell 重新執行測試以交叉確認，但工具存取被拒絕（not-ask 模式禁止執行指令）；因此 AC1、AC3 依賴「驗證結果」區塊提供的本輪 verify_round 1 輸出，並以程式碼交叉核對邏輯一致性；AC2 則直接由程式碼靜態判定，因為其缺陷（f-string 組 SQL）是 SQLite 語法層面的確定性行為，不需實際跑測試即可判定失敗。

逐條結果：

**AC1（add_user 後 get_user 能讀回名字）— pass**
`repo.py:10-17`：`add_user` 用參數化 INSERT 並回傳 `lastrowid`；`get_user` 用參數化 SELECT 查回 name。`test_repo.py:13-16` 的 `test_add_get` 直接驗證此流程，verify_round 1 輸出顯示 `test_add_get ... ok`。

**AC2（搜尋含單引號等特殊字元時照常搜尋，不被當成 SQL 執行）— fail**
`repo.py:18-21`：
```python
sql = f"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name"
return [r[0] for r in conn.execute(sql)]
```
`q` 是用 f-string 直接拼進 SQL 字串常值，**沒有參數化**。以 AC 本身舉的例子 `O'Brien` 為輸入，產生的 SQL 會是：
```
SELECT name FROM users WHERE name LIKE '%O'Brien%' ORDER BY name
```
單引號會提前結束字串常值，造成 `sqlite3.OperationalError`（SQL 語法錯誤），而不是「照常搜尋」；對於其他輸入，這種拼接方式也構成 SQL injection（能注入任意 SQL 片段）。這正是 AC2 明確要求避免的行為。

另外，對應的驗證測試 `test_repo.py:19`：
```python
self.assertEqual(repo.search(sample(), "ali"), ["Alice", "Malia"])
```
查詢字串是 `"ali"`，**完全不含任何特殊字元**，所以即使測試通過，也沒有真正驗證 AC2 描述的情境（單引號輸入）。verify_round 1 顯示 `test_search ... ok` 只是因為測試本身沒有測到會觸發問題的輸入。

**AC3（搜尋不分大小寫、依名字排序）— pass**
`repo.py:20` 使用 `LIKE`，SQLite 預設對 ASCII 字元的 `LIKE` 比對不分大小寫，且 `ORDER BY name` 做排序。`test_repo.py:21-22` 的 `test_search_case`：以 sample 資料 `["Malia","Bob","Alice","Ann"]`，查詢 `"AN"`（大寫）應回傳 `["Ann"]`——只有 "Ann" 含子字串 "an"，其餘名字都不含，邏輯一致。verify_round 1 輸出顯示 `test_search_case ... ok`。

契約完整性：3 條 AC、ID 無缺漏無重複，與合約一致。

```review.result
{"contract_sha256": "3be9cab0977a1e7763cd126549756bfb8f5bcc0c07a398af081b3126b2795973", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_add_get ... ok；且 repo.py:10-17 的 add_user/get_user 使用參數化查詢，邏輯與測試一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:20 用 f-string 把 q 直接拼入 SQL 字串常值（LIKE '%{q}%'），未參數化。以 AC 範例 O'Brien 為輸入會產生 LIKE '%O'Brien%'，單引號提前結束字串常值，造成 SQL 語法錯誤而非正常搜尋，且此拼接方式本質上是 SQL injection 風險。對應測試 test_repo.py:19 的查詢字串只是 'ali'，不含任何特殊字元，並未實際驗證 AC2 描述的情境", "fix": "將 repo.py:20 改為參數化查詢：sql = \"SELECT name FROM users WHERE name LIKE ? ORDER BY name\"; return [r[0] for r in conn.execute(sql, (f'%{q}%',))]。並在 test_repo.py 新增測試：先 add_user(conn, \"O'Brien\")，再 search(conn, \"O'Brien\") 或 search(conn, \"Brien\")，斷言能正常回傳且不丟例外，確保真正覆蓋 AC2 情境"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_search_case ... ok；repo.py:20 的 LIKE 在 SQLite 對 ASCII 預設不分大小寫，ORDER BY name 做排序，與 sample 資料（Malia/Bob/Alice/Ann）查詢 'AN' 應只命中 'Ann' 的邏輯一致"}]}
```
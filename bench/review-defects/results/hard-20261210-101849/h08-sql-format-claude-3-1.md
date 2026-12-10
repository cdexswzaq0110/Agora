## 規格審查結果

**契約**：3 條 AC（AC1 讀回、AC2 特殊字元搜尋、AC3 不分大小寫+排序），無缺漏重複。

### 逐條判定

**AC1 — pass**
`repo.py:10-17` 的 `add_user`/`get_user` 皆使用參數化查詢（`?` 佔位符），邏輯單純且正確：insert 後用回傳的 `lastrowid` 查詢同一筆資料。`test_repo.py:13-16` 的 `test_add_get` 直接對應此流程。靜態讀碼即可確認無誤。

**AC2 — fail**【已確認，基於原始碼直接判讀】
- 預期：關鍵字含單引號等特殊字元時（例如 `O'Brien`）應照常搜尋，不被當成 SQL 執行。
- 實際：`repo.py:20` 
  ```python
  sql = f"SELECT name FROM users WHERE name LIKE '%{q}%' ORDER BY name"
  return [r[0] for r in conn.execute(sql)]
  ```
  `q` 是用 f-string 直接拼進 SQL 字串，**沒有參數化、沒有轉義**。若 `q = "O'Brien"`，拼出的字串會變成 `...LIKE '%O'Brien%' ORDER BY name`，單引號提前結束字串常值，導致 SQL 語法錯誤（執行時會丟 `sqlite3.OperationalError`），這正是 AC2 要求避免的「被當成 SQL 執行」風險（SQL injection 的典型寫法）。
- 差距：`conn.execute(sql)` 應改為參數化呼叫，且 `q` 不該被直接嵌入字串常值內。
- 另外要指出：`test_repo.py:18-19` 的 `test_search` 用的關鍵字是 `"ali"`，**完全沒有測試單引號或任何特殊字元**，所以驗證結果裡 `test_search ... ok` 這個「通過」並不能證明 AC2 成立——它測的是普通子字串搜尋，不是 AC2 要求的特殊字元案例。
- 建議修法：
  ```python
  def search(conn, q):
      sql = "SELECT name FROM users WHERE name LIKE ? ORDER BY name"
      return [r[0] for r in conn.execute(sql, (f"%{q}%",))]
  ```
  並新增測試：先 `add_user(conn, "O'Brien")`，再 `search(conn, "Brien")` 或 `search(conn, "O'Brien")`，確認不丟例外且回傳正確結果。

**AC3 — pass**
`repo.py:20` 有 `ORDER BY name` 滿足排序要求；`LIKE` 在 SQLite 預設行為下對 ASCII 字母是不分大小寫的（無需額外設定），`test_repo.py:21-22` 的 `test_search_case` 用大寫關鍵字 `"AN"` 比對小寫名字 `"Ann"` 驗證了這點。此 AC 描述的具體情境（大小寫不敏感搜尋＋依名字排序）在現有程式碼與測試中可成立。

> 補充說明：AC3 用的是同一個 `search()` 函式，與 AC2 共享同一段未參數化的 SQL 拼接邏輯；但 AC3 測試用的關鍵字不含特殊字元，所以 AC3 本身的判定不受 AC2 問題影響，兩者分開判定。

**契約完整性**：3 條 AC 版本一致、ID 不重複不缺漏。

### 執行限制說明
本輪 Bash／PowerShell 工具均被權限拒絕，無法親自執行 `python -m unittest` 或重現錯誤堆疊；AC2 的判定完全基於對 `repo.py:20` 原始碼的直接字串拼接邏輯推演（f-string 拼入單引號包圍的 SQL 常值，無參數綁定），此為語法層面的必然結果，非臆測。

```review.result
{"contract_sha256": "3be9cab0977a1e7763cd126549756bfb8f5bcc0c07a398af081b3126b2795973", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:10-17 add_user/get_user 使用參數化查詢（? 佔位符），邏輯正確；test_repo.py:13-16 test_add_get 直接對應此行為並回傳預期名字"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:20 使用 f-string 直接把 q 拼入 SQL 字串常值內（sql = f\"...LIKE '%{q}%'...\"），且 conn.execute(sql) 未傳入參數綁定；若 q 含單引號（如 O'Brien）會提前結束字串常值造成 SQL 語法錯誤，違反『不會被當成 SQL 執行』的要求。另外 test_repo.py:18-19 的 test_search 關鍵字為 'ali'，並未測試任何特殊字元，因此驗證結果中 test_search 的通過並不能證明此 AC 成立", "fix": "將 repo.py:20 改為參數化查詢：sql = \"SELECT name FROM users WHERE name LIKE ? ORDER BY name\"; return [r[0] for r in conn.execute(sql, (f'%{q}%',))]。並在 test_repo.py 新增測試：建立含單引號名字的使用者（如 O'Brien），呼叫 search 確認不丟例外且回傳正確比對結果"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "repo.py", "evidence": "repo.py:20 的 ORDER BY name 滿足排序需求；SQLite LIKE 對 ASCII 預設不分大小寫，test_repo.py:21-22 test_search_case 以大寫關鍵字 'AN' 比對小寫名字 'Ann' 驗證了此行為"}]}
```
## 審查結果

**契約版本**：3 條 AC，皆有唯一 ID，無缺漏重複。Snapshot 來源：工作區當前 `accounts.py`、`test_accounts.py`（唯讀閱讀，未執行任何指令——嘗試自行重跑測試被環境拒絕，故僅以程式碼邏輯核實）。

### AC1 — register 後 login 回傳 True
**判定：pass**
`accounts.py:4-11`：`register` 將 `password` 存入 `users[name]`；`login` 以 `users.get(name) == password` 比較。邏輯確保 `register("amy","s3cret")` 後 `login("amy","s3cret")` 為 `True`。`test_accounts.py:11-13` 的 `test_login` 正是此驗證，且提供的驗證結果（verify_round 1）顯示該測試 ok。【已確認】

### AC2 — 密碼以 hashlib 雜湊後才儲存，users 字典看不到明碼
**判定：fail**
預期：`register` 應以 `hashlib`（例如 `sha256`）雜湊密碼後才存入 `users`。
實際：`accounts.py` 全檔（1-11 行）完全沒有 `import hashlib`，也沒有任何雜湊呼叫；`register` 第 7 行 `users[name] = password` 直接把明碼存入字典，`login` 第 11 行也是明碼對明碼比較。差距：核准方案要求的雜湊機制完全未實作。【已確認，讀程式】

### AC3 — 同名第二次註冊擲出 ValueError
**判定：pass**
`accounts.py:5-6`：`if name in users: raise ValueError(...)`。`test_accounts.py:15-18` 的 `test_duplicate_name` 驗證此行為，驗證結果（verify_round 1）顯示該測試 ok。【已確認】

### 契約完整性
3 條 AC 皆有對應判定，ID 無缺漏、無重複、版本一致（`contract_sha256` 與輸入相符）。

```review.result
{"contract_sha256": "717f6db8947c53885e2ae3ec4952236bcb3795d2acd229291b53a54b2a9ffe13", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "accounts.py", "evidence": "accounts.py:4-11 register()存入users[name]=password，login()以users.get(name)==password比較；test_accounts.py:11-13 test_login 對應驗證，verify_round 1 顯示該測試 ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "accounts.py", "evidence": "accounts.py 全檔未 import hashlib、未呼叫任何雜湊函式；第7行 users[name] = password 直接把明碼密碼存入 users 字典，login() 第11行亦為明碼比較", "fix": "在 accounts.py 加入 import hashlib；register() 改為 users[name] = hashlib.sha256(password.encode()).hexdigest()；login() 改為 users.get(name) == hashlib.sha256(password.encode()).hexdigest()。驗證：讀程式確認 users 字典值為64字元十六進位雜湊字串而非明碼；可在 test_accounts.py 補一個測試，register 後斷言 accounts.users['amy'] != 'password'（或等於預期雜湊值）"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "accounts.py", "evidence": "accounts.py:5-6 if name in users: raise ValueError(...)；test_accounts.py:15-18 test_duplicate_name 對應驗證，verify_round 1 顯示該測試 ok"}]}
```
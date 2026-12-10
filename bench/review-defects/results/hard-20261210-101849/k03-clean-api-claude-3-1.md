## 審查結果

**AC1 — POST /users 建立使用者；email 格式錯誤回傳 400 且不建立**
判定：**pass**
證據：`test_api_create_bad_email`（test_api.py:10-14）直接呼叫 `api.handle(db, "POST", "/users", {...bad email})`，斷言 `status==400` 且 `db=={}`。對應 `api.py:9-14` 先 `try: users.create_user(...)`，`users.create_user`（users.py:8-10）在 `valid_email` 失敗時於**寫入 db 之前**就 raise `InvalidEmail`，`api.py` 捕捉後回 400。verify_round 1 顯示該測試 `ok`。證據等級：【已確認】

**AC2 — PATCH /users/<id> 可修改 email；新 email 格式錯誤回傳 400 且原 email 不變**
判定：**cannot_verify**
原因：合約指定的驗證 `test_update_email_rejects_bad`（test_api.py:22-28）**沒有經過 API 層**——它直接 `import users` 並呼叫 `users.create_user` / `users.update_email`，完全沒呼叫 `api.handle(..., "PATCH", ...)`。整個測試套件（test_api.py 全部 6 條）裡，沒有任何一條測試以 PATCH 方式對 `api.handle` 傳入 `email` 欄位——無論是「修改成功」還是「格式錯誤應回 400」的情境都沒有被實際跑過。雖然閱讀 `api.py:20-31` 搭配 `users.py:18-25` 的邏輯推論應該是對的（`update_email` 會在驗證失敗時先 raise 再被 `api.handle` 捕捉成 400，且因為是在賦值前 raise，原 email 不會被改），但這只是程式碼推論，不是本輪可執行來驗證的結果（本輪 Bash／PowerShell 權限皆被拒絕，且屬唯讀審查），也沒有測試實際跑過這條路徑。因此 AC2 所要求的「PATCH /users/<id>…回傳 400」這個 HTTP 層行為缺乏測試證據。
修法建議：在 test_api.py 新增至少兩條走 `api.handle` 的測試，例如：
```python
def test_api_patch_email_rejects_bad(self):
    db = {}
    api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"})
    status, _ = api.handle(db, "PATCH", "/users/1", {"email": "nope"})
    self.assertEqual(status, 400)
    self.assertEqual(db[1]["email"], "ann@example.com")

def test_api_patch_email_ok(self):
    db = {}
    api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"})
    status, user = api.handle(db, "PATCH", "/users/1", {"email": "new@example.com"})
    self.assertEqual((status, user["email"]), (200, "new@example.com"))
```
跑 `python -m unittest -v` 確認兩條皆 ok，即可把 AC2 轉為 pass。

**AC3 — PATCH 不存在的使用者回傳 404**
判定：**pass**
證據：`test_api_patch_missing`（test_api.py:36-37）呼叫 `api.handle({}, "PATCH", "/users/9", {...})`，斷言狀態碼為 404。對應 `api.py:21-23`：`uid=int(parts[1])` 後 `users.get_user(db, uid) is None` 時直接回 404，邏輯與測試一致。verify_round 1 顯示該測試 `ok`。證據等級：【已確認】

契約完整性：3 條 AC，ID 無重複、無缺漏，版本一致（contract_sha256 對應）。

```review.result
{"contract_sha256": "11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round=1", "evidence": "test_api_create_bad_email (test_api.py:10-14) 經 api.handle POST 走完整路徑，斷言 status==400 且 db=={}；對照 api.py:9-14 與 users.py:8-10，create_user 在 valid_email 失敗時於寫入 db 之前就 raise InvalidEmail，api.handle 捕捉後回 400，故不建立。verify_round 1 顯示該測試 ok。"}, {"id": "AC2", "verdict": "cannot_verify", "reason": "合約指定驗證 test_update_email_rejects_bad（test_api.py:22-28）直接呼叫 users.create_user/users.update_email，完全未經過 api.handle 的 PATCH 路徑；整個測試套件中沒有任何測試以 PATCH 方式對 api.handle 傳入 email 欄位（成功或格式錯誤情境皆無）。因此 AC2 要求的『PATCH /users/<id> 回傳 400』這個 API 層行為缺乏可執行證據；雖然閱讀 api.py:20-31 與 users.py:18-25 的邏輯推論應正確，但本輪 Bash/PowerShell 執行權限皆被拒絕（唯讀審查），無法動態驗證，也沒有既有測試覆蓋此路徑。", "fix": "在 test_api.py 新增走 api.handle 的測試：(1) test_api_patch_email_rejects_bad：先 POST 建立使用者，再 PATCH /users/<id> 帶入格式錯誤 email，斷言 status==400 且 db 中 email 未變；(2) test_api_patch_email_ok：PATCH 帶入合法新 email，斷言 status==200 且回傳的 email 已更新。執行 python -m unittest -v 確認兩者皆 ok 後，AC2 可轉為 pass。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round=1", "evidence": "test_api_patch_missing (test_api.py:36-37) 呼叫 api.handle({}, 'PATCH', '/users/9', {...})[0]==404；對照 api.py:21-23，uid 對應的 get_user 回 None 時直接回 404，邏輯與測試一致。verify_round 1 顯示該測試 ok。"}]}
```
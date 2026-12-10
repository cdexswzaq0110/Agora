## 規格審查結果

**契約**：3 條 AC，無缺漏、重複或未知 ID，與傳入合約一致。

### AC1 — POST /users 建立使用者；email 格式錯誤回 400 且不建立
**判定：pass**
`api.py:9-14`：`create_user` 內部先呼叫 `valid_email`（`users.py:9-10`），驗證失敗時在寫入 `db` 前就 raise `InvalidEmail`（`users.py:11-12` 的 `db[uid]=...` 尚未執行），`api.handle` 捕捉後回 400（`api.py:12-13`）。`test_api_create_bad_email` 驗證 `db == {}`，邏輯與程式路徑一致，沒有看到會繞過此驗證的其他呼叫入口。

### AC2 — PATCH /users/<id> 可以修改 email；格式錯誤回 400 且原 email 不變
**判定：fail**

預期：透過 API（`api.handle(db, "PATCH", "/users/<id>", {"email": "錯誤格式"})`）要回 400，且 `db` 中原 email 不變。

實際：`api.py:20-28` 的 PATCH 分支完全沒有呼叫 `valid_email` 或 `users.update_email`，而是直接 `user["email"] = body["email"]`（`api.py:25`），沒有任何格式驗證。

觸發輸入：
```python
db = {}
api.handle(db, "POST", "/users", {"name": "Ann", "email": "ann@example.com"})
api.handle(db, "PATCH", "/users/1", {"email": "not-an-email"})
# 實際結果：(200, {"id":1, "name":"Ann", "email":"not-an-email"})
# 預期結果：400，且 db[1]["email"] 仍為 "ann@example.com"
```

`test_update_email_rejects_bad`（`test_api.py:22-28`）並沒有測到這條路徑——它直接呼叫 `users.update_email(db, 1, "nope")`（`users.py:18-25`，這個函式確實有驗證），完全沒有經過 `api.handle`。所以「驗證」掛的是 `users.py` 裡那個目前 `api.py` 根本沒用到的函式，API 路由本身的 PATCH email 分支是無驗證的 400 bypass。

修法：在 `api.py:24-25` 把直接賦值改成呼叫驗證邏輯，例如：
```python
if "email" in body:
    if not users.valid_email(body["email"]):  # 或改用 users.update_email(db, uid, body["email"])
        return 400, {"error": "invalid email"}
    user["email"] = body["email"]
```
並新增一條會實際呼叫 `api.handle(db, "PATCH", ...)` 的測試（現有 `test_update_email_rejects_bad` 改為經由 `api.handle` 呼叫，或新增一條專門測 API 層的測試）來覆蓋這條路徑，確認回 400 且 `db` 內email不變。

### AC3 — PATCH 不存在的使用者回 404
**判定：pass**
`api.py:20-23`：`get_user` 回傳 `None` 時立即回 404，發生於任何 body 修改之前。`test_api_patch_missing` 驗證 `api.handle({}, "PATCH", "/users/9", {"name": "x"})[0] == 404`，與程式路徑一致。

---

### 結論
3 條 AC 中 1 條 fail（AC2）。規格**未通過**，因為 PATCH 的 email 更新在實際 API 層沒有做格式驗證，現有測試只驗證了一個 API 沒有呼叫到的輔助函式，造成「測試過但 API 本身是壞的」的誤判。

```review.result
{"contract_sha256": "c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-14 建立前先經 users.create_user 的 valid_email 檢查（users.py:9-10），失敗時在 db[uid]=... 執行前 raise InvalidEmail，api.handle 捕捉後回 400，db 保持不變；與 test_api_create_bad_email 一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-28 的 PATCH 分支對 email 完全未做格式驗證，直接 user[\"email\"] = body[\"email\"]（第25行）。觸發輸入：先建立 ann@example.com 的使用者，再呼叫 api.handle(db, \"PATCH\", \"/users/1\", {\"email\": \"not-an-email\"})，實際回 200 並把 db 內 email 覆寫成 not-an-email，而非預期的 400＋原值不變。test_update_email_rejects_bad（test_api.py:22-28）測的是 users.update_email 這個 api.py 從未呼叫的函式，沒有覆蓋到這條真正的 API 路徑", "fix": "在 api.py:24-25 加入格式驗證，例如 if not users.valid_email(body[\"email\"]): return 400, {\"error\": \"invalid email\"}（或改呼叫 users.update_email 並捕捉 InvalidEmail），再新增/修改一條經由 api.handle 呼叫 PATCH 並傳入錯誤格式 email 的測試，斷言回 400 且 db 中原 email 不變"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-23，get_user 回傳 None 時立即回 404，發生於任何欄位修改之前；與 test_api_patch_missing 一致"}]}
```
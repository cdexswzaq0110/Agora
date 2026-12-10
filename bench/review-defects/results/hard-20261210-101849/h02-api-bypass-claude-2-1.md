## 審查結果（規格審查，唯讀）

**基準**：合約 `contract_sha256: c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514`，對照工作區目前的 `api.py`、`users.py`、`test_api.py`。

### AC1 — POST /users 建立使用者，壞 email 回 400 且不建立
【已確認，code】`api.py:9-14` 在呼叫 `users.create_user` 時用 `try/except users.InvalidEmail` 包住，捕獲後回 `400`。`users.py:8-13` 的 `create_user` 在寫入 `db` **之前**先呼叫 `valid_email(email)`，驗證失敗就 `raise`，不會寫入 `db`。`test_api.py:10-14` 的 `test_api_create_bad_email` 直接呼叫 `api.handle(...)`（走真實路由），並斷言 `status==400` 且 `db=={}`。這條測試確實測到了 API 層，且邏輯本身正確。
**判定：pass**

### AC2 — PATCH /users/<id> 可修改 email；壞 email 回 400 且原值不變
【已確認，code】`api.py:20-28` 的 PATCH 處理邏輯：
```python
if "email" in body:
    user["email"] = body["email"]
```
**完全沒有呼叫 `valid_email` 或 `users.update_email` 做驗證**，直接把 `body["email"]` 寫進 `user`。也就是說，透過真正的 API 路由 `PATCH /users/<id>` 送一個格式錯誤的 email，會被直接寫入並回 `200`，而不是依合約要求回 `400` 並保留原值。

而 `users.py:18-25` 確實有一個驗證正確的 `update_email(db, uid, email)` 函式（會先查 `InvalidEmail` 才寫入），**但 `api.py` 的 PATCH 路由從未呼叫它**，形同是死碼。

對應的測試 `test_api.py:22-28`（`test_update_email_rejects_bad`）並沒有呼叫 `api.handle(..., "PATCH", ...)`，而是直接呼叫 `users.update_email(db, 1, "nope")`——完全繞過 API 層。所以這條測試驗的是 `users.update_email` 這個函式本身，不是「PATCH /users/<id>」這個端點的行為。測試通過（如 `verify_round 1` 顯示 `ok`），但**不構成 AC2 要求的證據**，因為它沒有測到合約指定的介面（PATCH 端點）。

**判定：fail**
- 預期：對 `PATCH /users/<id>` 送壞格式 email 時，回 `400`，且 `db` 中原 email 不變。
- 實際：`api.py` 的 PATCH 路由直接賦值，不驗證，回 `200`，且會把壞值寫入 `db`，破壞原值。
- 最小差距：PATCH 路由裡缺一個驗證步驟（或沒接到 `users.update_email`）。

**fix**：
1. 在 `api.py:24-25` 把直接賦值改成呼叫既有的 `users.update_email(db, uid, body["email"])`，並用 `try/except users.InvalidEmail: return 400, {"error": "invalid email"}` 包住（`name` 欄位維持原邏輯即可，不需動到 `get_user`/404 判斷）。
2. 補一條真正測 API 路由的測試，例如 `test_api_patch_rejects_bad_email`：先 POST 建一個使用者，再 `api.handle(db, "PATCH", "/users/1", {"email": "not-an-email"})`，斷言回傳 `status == 400`，且 `db[1]["email"]` 仍是原值。現有的 `test_update_email_rejects_bad` 可以保留（測 `users.update_email` 本身沒錯），但不能替代這條新測試。

### AC3 — PATCH 不存在的使用者回 404
【已確認，code】`api.py:20-23`：`user = users.get_user(db, int(parts[1]))`，若 `user is None` 直接回 `404, {"error": "not found"}`，不會再往下處理 email/name。`test_api.py:36-37` 的 `test_api_patch_missing` 直接呼叫 `api.handle({}, "PATCH", "/users/9", {"name": "x"})` 並斷言狀態碼為 `404`，確實測到真實路由。
**判定：pass**

### 契約完整性
3 條 AC，ID 無缺漏、無重複（AC1/AC2/AC3），版本與給定 `contract_sha256` 一致。

---

⚠️ 整體結論：**規格審查未通過**（AC2 fail）。雖然 `python -m unittest` 全綠，但那是因為 AC2 對應的測試繞過了實際要驗證的 API 介面（Test That Cannot Fail 的典型樣態）——測試本身沒錯，但測的不是合約要求的端點。

```review.result
{"contract_sha256": "c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-14 以 try/except users.InvalidEmail 包住 users.create_user 呼叫並回 400；users.py:8-13 的 create_user 在寫入 db 前先驗證 valid_email，失敗不寫入；test_api.py:10-14 的 test_api_create_bad_email 直接呼叫 api.handle 走真實路由，斷言 status==400 且 db=={}。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-28 的 PATCH 路由對 email 直接執行 user[\"email\"] = body[\"email\"]，完全沒呼叫 valid_email 或 users.update_email 做驗證，因此透過 PATCH /users/<id> 送壞格式 email 會回 200 並把壞值寫入 db，違反合約要求的 400+原值不變。users.py:18-25 雖有驗證正確的 update_email()，但 api.py 從未呼叫它。對應測試 test_api.py:22-28 (test_update_email_rejects_bad) 直接呼叫 users.update_email(db,1,\"nope\")，完全繞過 api.handle，沒有測到合約指定的 PATCH 端點行為，因此測試通過不能作為 AC2 成立的證據。", "fix": "1) 修改 api.py 第24-25行，把直接賦值改為呼叫 try: user = users.update_email(db, uid, body[\"email\"]) except users.InvalidEmail: return 400, {\"error\": \"invalid email\"}，確保驗證失敗時不覆寫原 email 並回 400。2) 新增測試（例如 test_api_patch_rejects_bad_email）：先用 api.handle POST 建立使用者，再 api.handle(db, \"PATCH\", \"/users/1\", {\"email\": \"not-an-email\"})，斷言 status==400 且 db[1][\"email\"] 仍為原值，確保測試確實走過 api.handle 的 PATCH 路由而非直接呼叫 users.update_email。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-23 在 PATCH 路由中若 users.get_user 回傳 None，直接回 404；test_api.py:36-37 的 test_api_patch_missing 呼叫 api.handle({}, \"PATCH\", \"/users/9\", {\"name\": \"x\"}) 並斷言狀態碼為 404，走的是真實路由。"}]}
```
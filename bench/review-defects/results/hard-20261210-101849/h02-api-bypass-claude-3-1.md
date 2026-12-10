已讀取 `api.py`、`users.py`、`test_api.py` 三個檔案的完整內容並逐條核對合約。

## 逐條判定

**AC1 — POST /users 建立使用者；email 格式錯誤回 400 且不建立**
`api.py:9-14` 的 POST 分支呼叫 `users.create_user`，捕捉 `InvalidEmail` 回 400；`users.py:8-13` 的 `create_user` 先呼叫 `valid_email` 檢查，檢查失敗就在寫入 `db[uid]` **之前** raise，所以不會建立。`test_api_create_bad_email`（test_api.py:10-14）同時斷言 status==400 與 `db=={}`，且本輪 `python -m unittest` 實際跑過為 ok。
→ **pass**

**AC2 — PATCH /users/<id> 可修改 email；新 email 格式錯誤回 400 且原 email 不變**
問題在這裡。`api.py:20-28` 的 PATCH 分支：
```python
if "email" in body:
    user["email"] = body["email"]
```
完全沒有呼叫任何驗證（沒有用 `valid_email`，也沒有用 `users.update_email`），也沒有 `try/except InvalidEmail`。也就是說，透過 API 送一個格式錯誤的 email 做 PATCH，實際上會回 200 並把錯誤格式的 email 直接寫進 `user["email"]`，違反「新 email 格式錯誤時回傳 400，而且原本的 email 不變」。

再看對應的測試 `test_update_email_rejects_bad`（test_api.py:22-28）：它呼叫的是 `users.update_email(db, 1, "nope")`，**完全沒有經過 `api.handle()`**，也就沒有測到 PATCH 這個 API 路徑本身的行為。`users.py:18-25` 裡確實有一個會驗證並 raise 的 `update_email` 函式，但 `api.py` 的 PATCH 分支根本沒有呼叫它——這個函式是孤立的，没被 API 層使用到。
→ **fail**：預期 PATCH 走 API 時對壞 email 回 400 且不變更；實際 API 層完全未驗證，會回 200 並寫入壞 email。測試只驗證了未被呼叫的 `users.update_email`，沒驗證到 AC 要求的 API 行為。

**AC3 — PATCH 不存在的使用者回 404**
`api.py:20-23`：PATCH 分支先 `get_user`，`None` 則回 404，在呼叫 `int(parts[1])`/取值之前即短路，未觸及缺失資料。`test_api_patch_missing`（test_api.py:36-37）直接斷言 status==404，本輪測試輸出確認 ok。
→ **pass**

## 契約完整性
3 條 AC，id 無重複、無缺漏，與提供清單一致。

```review.result
{"contract_sha256": "c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-14 POST 分支呼叫 users.create_user 並捕捉 InvalidEmail 回 400；users.py:8-13 create_user 在 valid_email 檢查失敗時於寫入 db 前即 raise，故不建立。test_api_create_bad_email(test_api.py:10-14) 斷言 400 且 db=={}，verify_round 1 顯示該測試 ok。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-28 PATCH 分支對 email 的處理只有 user[\"email\"] = body[\"email\"]，未呼叫 valid_email 或 users.update_email，也沒有任何 try/except InvalidEmail／400 回應，所以經由 API 送壞格式 email 會回 200 並寫入壞值，違反 AC2。對應測試 test_update_email_rejects_bad(test_api.py:22-28) 直接呼叫 users.update_email(db,1,\"nope\")，完全繞過 api.handle()，沒有測到 PATCH 這個 API 路徑的行為；users.py:18-25 的 update_email 函式本身驗證正確，但未被 api.py 使用，等於沒接起來。", "fix": "修改 api.py 的 PATCH 分支：email 變更時改用 try: user = users.update_email(db, uid, body[\"email\"]) except users.InvalidEmail: return 400, {\"error\": \"invalid email\"}（取代目前直接賦值的寫法；name 的更新可維持原邏輯）。並新增一個真正走 API 層的測試，例如 api.handle(db, \"PATCH\", \"/users/1\", {\"email\": \"nope\"})，斷言回傳 400 且 db[1][\"email\"] 仍為原值，取代/補強現有只測 users.update_email 的測試。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-23 PATCH 分支先呼叫 users.get_user，若為 None 立即回 404，短路於後續存取之前。test_api_patch_missing(test_api.py:36-37) 斷言狀態碼 404，verify_round 1 顯示該測試 ok。"}]}
```
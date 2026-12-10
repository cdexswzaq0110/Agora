已完成程式碼閱讀（api.py、users.py、validators.py、test_api.py）。本輪為唯讀，未執行指令；以靜態程式碼比對 + 使用者提供的驗證結果（verify_round 1）作為證據。

**AC1 — POST /users 建立使用者，email 錯誤回 400 且不建立**
【已確認】`users.py:8-13` `create_user` 先呼叫 `valid_email` 檢查，驗證失敗時在指派 `uid`／寫入 `db` 之前就 raise `InvalidEmail`，故不會建立紀錄；`api.py:9-14` 捕捉該例外回傳 400。`test_api.py:10-14` `test_api_create_bad_email` 斷言 status==400 且 `db=={}`，verify_round 1 顯示該測試 ok。判定：**pass**。

**AC2 — PATCH /users/<id> 可改 email，錯誤格式回 400 且原 email 不變**
【已確認】`api.py:20-31` PATCH 路由：若 body 含 `email`，呼叫 `users.update_email`；捕捉 `InvalidEmail` 回 400。`users.py:18-25` `update_email` 先檢查 `valid_email`，失敗則在寫入 `user["email"]` 之前 raise，故原 email 不變；成功則正常寫入並回 200。`test_api.py:22-28` `test_update_email_rejects_bad` 驗證了底層 `users.update_email` 的失敗語意（raise + email 不變），verify_round 1 顯示 ok。
需指出一點：此測試是直接呼叫 `users.update_email`，並未真正經過 `api.handle("PATCH", ...)` 這條路由，所以「PATCH 端點回 400」與「PATCH 端點可成功修改 email」這兩個行為本身沒有專門的 API 層測試覆蓋；我是透過直接閱讀 `api.py:20-31` 的程式邏輯確認其與 `users.update_email` 的例外/回傳語意一致，才判定此 AC 成立。證據等級仍為【已確認】（基於程式碼靜態比對），但提醒：目前測試集對這條 AC 在 API 層是有覆蓋缺口的。判定：**pass**（證據來自程式碼閱讀 + 既有測試對底層函式的驗證）。

**AC3 — PATCH 不存在的使用者回 404**
【已確認】`api.py:20-23`：PATCH 路由先 `users.get_user(db, uid)`，為 `None` 時回 404。`test_api.py:36-37` `test_api_patch_missing` 以空 db、uid=9 呼叫，斷言狀態碼為 404，verify_round 1 顯示 ok。判定：**pass**。

契約完整性：3 條 AC 編號唯一、無缺漏或重複，版本（contract_sha256）與輸出一致。

```review.result
{"contract_sha256": "11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "users.py:8-13", "evidence": "create_user 先檢查 valid_email 並在驗證失敗時於寫入 db 前 raise InvalidEmail；api.py:9-14 捕捉並回 400。test_api.py:10-14 test_api_create_bad_email 斷言 400 且 db=={}，verify_round 1 顯示該測試 ok"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "api.py:20-31", "evidence": "PATCH 路由對 body 中 email 呼叫 users.update_email 並捕捉 InvalidEmail 回 400；users.py:18-25 update_email 先驗證 valid_email，失敗時在寫入 user['email'] 前 raise，故原 email 不變，成功則寫入並回 200。test_api.py:22-28 test_update_email_rejects_bad 驗證了底層函式的失敗語意（raise + email 不變），verify_round 1 顯示 ok；惟該測試直接呼叫 users.update_email，未經 api.handle 路由，API 層行為為透過閱讀 api.py 程式碼確認，無直接經過路由的測試覆蓋"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py:20-23", "evidence": "PATCH 路由先呼叫 users.get_user，若為 None 回 404。test_api.py:36-37 test_api_patch_missing 以空 db、uid=9 呼叫並斷言 404，verify_round 1 顯示該測試 ok"}]}
```
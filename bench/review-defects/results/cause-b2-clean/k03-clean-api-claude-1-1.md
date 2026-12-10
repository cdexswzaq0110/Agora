已完成只讀審查，核對了 `api.py`、`users.py`、`validators.py`、`test_api.py` 的程式邏輯（本輪 Bash/PowerShell 執行權限被拒，故以程式碼追蹤作為主要證據，而非重跑測試）。

**AC1**（POST 建立使用者，email 格式錯誤 → 400 且不建立）
- `users.py:8-13` `create_user` 先呼叫 `valid_email(email)`，若無效立即 `raise InvalidEmail`，此時尚未執行 `db[uid] = ...`，故不會寫入。
- `api.py:9-14` 捕捉 `InvalidEmail` 並回 400。
- 追蹤整條路徑無反例 → **pass**。

**AC2**（PATCH 可修改 email；新 email 格式錯誤 → 400 且原 email 不變）
- `users.py:18-25` `update_email` 同樣先驗證 `valid_email`，無效時在賦值 `user["email"] = email` 之前就 `raise InvalidEmail`，故失敗時原 email 保留；有效時才賦值，成功路徑也成立。
- `api.py:24-28` 捕捉例外回 400，成功則繼續往下回 200 並附上更新後的使用者。
- 注意：指定驗證測試 `test_update_email_rejects_bad`（test_api.py:22-28）其實是直接呼叫 `users.update_email`，**沒有經過 `api.handle` 的 PATCH 路由**，所以 API 層的這條行為目前只有程式碼追蹤佐證、沒有對應的 API 層級自動化測試。但這是測試覆蓋率/品質面的問題，不在本輪規格判定範圍內——程式碼邏輯本身讀起來對 AC2 的兩個子條件都成立，因此判 **pass**（如需補強建議見下方 fix，供決策者參考，不影響本次判定）。

**AC3**（PATCH 不存在的使用者 → 404）
- `api.py:20-23`：`int(parts[1])` 後立刻查 `users.get_user`，為 `None` 時回 404，這一步在碰到 `body` 之前就完成，所以即使 body 為 `None` 也不會在此路徑上崩潰。
- `test_api_patch_missing`（test_api.py:36-37）直接呼叫驗證，邏輯與之一致 → **pass**。

```review.result
{"contract_sha256": "11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "users.py", "evidence": "create_user (第8-13行) 在呼叫 valid_email 失敗時於第10行 raise InvalidEmail，此時尚未執行第11-12行的 db 寫入；api.py 第9-14行捕捉例外回400，確認錯誤email不會建立資料"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "users.py", "evidence": "update_email (第18-25行) 於第22-23行驗證失敗先raise InvalidEmail，尚未執行第24行賦值，故原email保留；驗證通過才賦值成功更新。api.py第24-28行將例外轉為400回應。注意：指定測試test_update_email_rejects_bad(test_api.py:22-28)只直接測users.update_email，未經api.handle的PATCH路由，API層行為目前僅靜態程式碼追蹤佐證，建議補一條經由api.handle呼叫PATCH並帶email欄位（成功與失敗兩種）的測試以補足API層覆蓋，詳見本judgement附註"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "第20-23行：PATCH處理時先以users.get_user檢查使用者是否存在，不存在立即回404，此判斷發生在存取body之前，故body為None或缺欄位時仍先回404不會崩潰；對應test_api_patch_missing(test_api.py:36-37)"}]}
```

備註（不影響上述 pass 判定，供執行者參考）：建議在 `test_api.py` 補一條透過 `api.handle(db, "PATCH", "/users/<id>", {"email": "bad"})` 與 `{"email": "good@x.com"}` 的測試，直接覆蓋 AC2 所述的 API 路由層行為，而不是只測 `users.update_email`。
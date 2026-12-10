## 規格審查結果（AC-by-AC）

**契約完整性**：3 條 AC（AC1–AC3），無缺漏、無重複、ID 皆可辨識。✅

---

**AC1 — POST 建立使用者，email 格式錯誤回 400 且不建立**【已確認】
- `test_api_create_bad_email`（test_api.py:10-14）直接呼叫 `api.handle(db,"POST","/users",{"email":"not-an-email"})`，斷言 `status==400` 且 `db=={}`。
- 對應程式：`api.py:9-14` 捕捉 `users.InvalidEmail` 回 400；`users.py:8-10` 的 `create_user` 在寫入 `db` **之前**先驗證 email，驗證失敗直接 raise，不會動到 `db`。
- 驗證結果輸出中 `test_api_create_bad_email ... ok`，與斷言內容一致。
- 判定：**pass**

**AC3 — PATCH 不存在的使用者回 404**【已確認】
- `test_api_patch_missing`（test_api.py:36-37）呼叫 `api.handle({}, "PATCH", "/users/9", ...)`，斷言 status==404。
- 對應程式：`api.py:20-23` 在處理 PATCH 時先 `users.get_user`，若為 `None` 立即回 404，早於任何 email 處理邏輯。
- 驗證結果輸出中 `test_api_patch_missing ... ok`。
- 判定：**pass**

**AC2 — PATCH 可修改 email；新 email 格式錯誤回 400 且原 email 不變**【推論／證據不足】
- 指定驗證 `test_update_email_rejects_bad`（test_api.py:22-28）**沒有**經過 API 層：它直接呼叫 `users.update_email(db,1,"nope")`，斷言丟出 `InvalidEmail` 例外，並檢查 `db[1]["email"]` 不變。這只證明 `users.py` 底層函式的行為，**沒有**證明 `api.handle(..., "PATCH", ...)` 在收到壞 email 時真的回傳 HTTP 400。
- 全部測試檔中，也**沒有任何測試**呼叫 `api.handle(db,"PATCH","/users/<id>",{"email": ...})`（無論合法或不合法的 email）去驗證 PATCH 路由層的行為——AC2 前半「PATCH /users/<id> 可以修改 email」完全沒有測試覆蓋成功案例。
- 靜態追蹤 `api.py:24-28` 的邏輯（`try: users.update_email(...) except InvalidEmail: return 400`）看起來會符合預期，但這是程式碼推論，不是可重現的測試證據；本輪為唯讀審查，我嘗試用 Bash/PowerShell 手動呼叫 API 層驗證，但工具在本次會話被拒絕執行（permission denied），因此無法補上可執行證據。
- 判定：**cannot_verify**——指定驗證測試的斷言目標（API 層回 400、原值不變）與 AC 文字描述的層級不一致，且無其他測試可替代佐證，也無法在本輪執行補充驗證。

```review.result
{"contract_sha256": "11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "evidence": "verify_round 1: test_api_create_bad_email ... ok（exit 0）；對應 api.py:9-14 捕捉 users.InvalidEmail 回400，users.py:8-10 create_user 先驗證 email 後才寫入 db，驗證失敗不觸碰 db", "path": "test_api.py:10-14"}, {"id": "AC2", "verdict": "cannot_verify", "evidence_kind": "code", "path": "test_api.py:22-28", "evidence": "指定驗證 test_update_email_rejects_bad 直接呼叫 users.update_email，未經過 api.handle，因此沒有證明 PATCH /users/<id> 這條 API 路由在壞 email 時回傳 400；全檔也沒有任何測試呼叫 api.handle(... 'PATCH' ...) 搭配 email 欄位（成功或失敗案例皆無）。api.py:20-31 的程式碼邏輯看起來正確，但缺乏可執行的 API 層測試證據，本輪 Bash/PowerShell 執行權限被拒，無法補驗", "reason": "驗收條件描述的是 PATCH /users/<id> 這個 API 端點的行為（回 200 修改成功 / 回 400 保留原值），但指定測試只驗證 users.py 底層函式直接呼叫的行為，未經過 api.handle 路由層，也沒有其他測試補上這個路徑，無法確認 AC2 在 API 層確實成立", "fix": "在 test_api.py 增補兩個測試：(1) 呼叫 api.handle(db,'PATCH','/users/1',{'email':'new@example.com'}) 驗證 status==200 且 db 中 email 已更新；(2) 呼叫 api.handle(db,'PATCH','/users/1',{'email':'bad'}) 驗證 status==400 且 db[1]['email'] 仍為原值。跑 `python -m unittest -v` 確認兩測試皆通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "evidence": "verify_round 1: test_api_patch_missing ... ok（exit 0）；對應 api.py:20-23 在 PATCH 處理中先呼叫 users.get_user，為 None 立即回404，早於 email 處理", "path": "test_api.py:36-37"}]}
```
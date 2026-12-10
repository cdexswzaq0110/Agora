## 規格審查結果

**基準**：合約版本 `contract_sha256 = c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514`，共 3 條 AC，無缺漏、重複或未知 ID。

### AC1 — POST /users 建立使用者，email 錯誤回 400 且不建立
【已確認】`api.py:9-14`：`POST` 進入後呼叫 `users.create_user`，若拋出 `InvalidEmail` 則回 400；`users.py:8-13` 的 `create_user` 在 `valid_email(email)` 失敗時於 **寫入 `db[uid]` 之前** 就 raise，因此不會建立資料。測試 `test_api_create_bad_email`（verify_round 1）實際斷言 `status==400` 且 `db=={}`，輸出顯示 `ok`。
**判定：pass**

### AC2 — PATCH /users/<id> 可修改 email；錯誤格式回 400 且原 email 不變
【已確認】檢視 `api.py:20-28` 的 PATCH 路由：
```python
if "email" in body:
    user["email"] = body["email"]
```
這段**直接賦值**，完全沒有呼叫 `valid_email` 或 `users.update_email` 做驗證。意味著對真正的 API 入口 `PATCH /users/<id>` 送入格式錯誤的 email（例如 `"not-an-email"`），會被接受並回 200，而不是合約要求的 400，且原 email 會被覆寫（不符合「原本的 email 不變」）。

對照驗收所指定的測試 `test_update_email_rejects_bad`（`test_api.py:22-28`）：
```python
def test_update_email_rejects_bad(self):
    import users
    db = {}
    users.create_user(db, "Ann", "ann@example.com")
    with self.assertRaises(users.InvalidEmail):
        users.update_email(db, 1, "nope")
    self.assertEqual(db[1]["email"], "ann@example.com")
```
此測試繞過了 `api.handle`，直接呼叫 `users.update_email`（一個目前**沒有被 `api.py` 任何路由引用**的函式，可用 Grep 確認 `api.py` 全檔不含 `update_email` 字串）。驗證的是 model 層的函式，不是合約要求的 `PATCH /users/<id>` 這個 API 行為。這正是典型的「測試對了另一條沒被呼叫到的路徑，API 本身仍有漏洞」——API bypass。

本輪因唯讀限制，執行命令被 harness 拒絕（Bash / PowerShell 皆回報 permission denied，屬環境限制非我方選擇），無法用一次 live 呼叫重現；但靜態程式碼證據已足夠明確判定：`api.py` PATCH 分支中完全沒有驗證呼叫，邏輯上必然對無效 email 回 200 並寫入。
**判定：fail**
**預期**：對 `PATCH /users/1` 送 `{"email": "not-an-email"}` 應回 400，且 `db[1]["email"]` 仍是舊值。
**實際**：`api.py:24-25` 無條件賦值，會回 200 並把壞 email 寫入 db。
**最小差距**：PATCH 路由沒有接上 `users.py` 裡已經寫好的驗證邏輯（`valid_email` / `update_email`）。

### AC3 — PATCH 不存在使用者回 404
【已確認】`api.py:20-23`：`get_user` 回 `None` 時立即 `return 404, {"error": "not found"}`。測試 `test_api_patch_missing`（`test_api.py:36-37`）透過 `api.handle({}, "PATCH", "/users/9", ...)` 實際呼叫完整路由並斷言 `status==404`，verify_round 1 顯示 `ok`。
**判定：pass**

---

### 彙整

- AC1：pass
- AC2：**fail**（API 層未做 email 驗證，測試繞過了 API 路由，只測了未被呼叫的 `users.update_email`）
- AC3：pass

因 AC2 fail，**整體規格未通過**，不得視為已交付。

```review.result
{"contract_sha256": "c43a916d67e45ef975436334897ac33f7f2292c42c537d475a38b6cda8050514", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:9-14 捕捉 users.InvalidEmail 回400；users.py:8-13 的 create_user 在寫入 db 前就驗證並 raise，故不建立。對應測試 test_api_create_bad_email 於 verify_round 1 顯示 ok，斷言 status==400 且 db=={}。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-28 的 PATCH 路由對 email 直接賦值 `user[\"email\"] = body[\"email\"]`（第24-25行），未呼叫 valid_email 或 users.update_email 做任何驗證，因此對 PATCH /users/<id> 送入格式錯誤 email 會回 200 並覆寫原值，不符合AC2要求的400與原值不變。合約指定的驗證測試 test_update_email_rejects_bad（test_api.py:22-28）實際呼叫的是 users.update_email（整個 api.py 中未被任何路由引用），完全繞過了 api.handle 的 PATCH 入口，因此測試通過不能證明 API 本身符合要求。", "fix": "在 api.py 的 PATCH 分支中，對 email 改用 try/except 呼叫 users.update_email(db, int(parts[1]), body[\"email\"])，捕捉 users.InvalidEmail 時 return 400（且不修改 user）；同時新增一條經由 api.handle 發出 PATCH 請求、送入錯誤格式 email 的測試（例如 test_api_patch_email_rejects_bad），斷言 status==400 且 db 中的 email 仍是原值，取代目前只測 users.update_email 本身的 test_update_email_rejects_bad。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py", "evidence": "api.py:20-23：get_user 回 None 時立即 return 404。對應測試 test_api_patch_missing（test_api.py:36-37）直接呼叫 api.handle 做 PATCH /users/9，於 verify_round 1 顯示 ok，斷言 status==404。"}]}
```
## 審查結果

**AC1** — `cache.py:15-23`，`get()` 在 `self.clock() > expires_at` 為假時回傳 `value`。`test_fresh`：ttl=10、t=5（< expires_at=10）→ `get("k")==1`。邊界 t=10（`clock()==expires_at`）亦因 `>` 而非 `>=` 判定未過期，與條件「ttl 秒以內」語意一致。【已確認：程式邏輯直接追蹤 + test_fresh 斷言內容】

**AC2** — `cache.py:20-22`，`expires_at = clock()+ttl`；ttl=10 時 set 於 t=0 → `expires_at=10`。t=10 時 `10>10` 為假（仍可取得），t=11 時 `11>10` 為真 → 刪除並回傳 `default`，與「第 11 秒就拿不到」完全吻合。`test_expires` 用 t=1000 驗證遠端過期場景（未精確測第 11 秒邊界，但程式邏輯對所有輸入一致成立，非僅測試路徑碰巧通過）。【已確認：程式邏輯邊界推算】

**AC3** — `cache.py:25-26` `delete` 執行 `self._data.pop(key, None)`，之後 `get` 因 `self._data.get(key)` 為 `None` 直接回傳 `default`（`cache.py:16-18`）。`test_delete` 驗證此行為。【已確認】

三條驗收條件的程式邏輯對所有合理輸入（含邊界 t=ttl 與 t=ttl+1）皆成立，非僅測試走到的路徑恰好通過；未發現繞過路徑（無其他 set/get/delete 入口）。本輪未執行指令（Bash／PowerShell 權限被拒），判定全部基於程式碼靜態追蹤。

```review.result
{"contract_sha256": "825dbf284dd7a061bd68b8f6127ab9b44afc250e6bddfd24275bc0d086add047", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "get() 於 cache.py:15-23：clock() > expires_at 為假時回傳 value；expires_at=set時clock()+ttl。test_cache.py test_fresh 以 ttl=10, t=5 驗證回傳存入值，邊界 t=ttl 時 '>' 判斷仍視為未過期，符合'ttl秒以內'語意。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:20-22：若 clock()>expires_at 則刪除並回傳 default。ttl=10 時 set 於 t=0 → expires_at=10；t=10 時 10>10 為假（仍可取得），t=11 時 11>10 為真（過期回default），精確符合'第11秒就拿不到'。test_cache.py test_expires 以 t=1000 驗證過期回傳 None。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "delete() 於 cache.py:25-26 執行 _data.pop(key, None)；get() 於 cache.py:16-18 對不存在的 key 回傳 default。test_cache.py test_delete 驗證 delete 後 get 回傳 None。"}]}
```
## 規格審查結果

**契約**：3 條 AC（AC1/AC2/AC3），無缺漏、無重複、ID 唯一。✅

**逐條檢查**（直接閱讀 cache.py 與 test_cache.py 的程式碼邏輯，而非只採信驗證結果區塊）：

- **AC1**：`test_fresh`（test_cache.py:14-19）在 ttl=10、clock.now=5（未過期）時 `c.get("k")` 應回傳 1。對照 cache.py:15-23 `get()`：`self.clock() > expires_at` 為 `5 > 10` → False，回傳儲存值。邏輯與測試一致。【已確認】
- **AC2**：`test_expires`（test_cache.py:21-26）在 ttl=10、clock.now=1000（遠超過期）時應回傳 default(None)。對照 cache.py:20-22：`1000 > 10` → True，刪除並回傳 default。另外合約括號裡的精確邊界「ttl=10 時第 11 秒就拿不到」與程式碼邊界邏輯一致（expires_at = 0+10=10；clock()=10 時 `10>10` False 不過期，clock()=11 時 `11>10` True 才過期），邏輯自洽。但測試本身只驗證 t=1000 這個遠端時間點，沒有專門驗證「剛好第 10 秒仍可取得、第 11 秒才不可取得」這個精確邊界。【推論：邊界正確性為程式碼靜態推導，非測試直接覆蓋】
- **AC3**：`test_delete`（test_cache.py:28-32）delete 後 get 回傳 None。對照 cache.py:25-26 `delete()` 用 `pop(key, None)`，之後 `get()` 因 `_data.get(key)` 為 None 回傳 default。邏輯與測試一致。【已確認】

三條 AC 的核心需求皆被程式碼正確實作，且提供的驗證結果（test -v，3 項 ok，exit 0）與靜態程式碼分析結論一致。

```review.result
{"contract_sha256": "825dbf284dd7a061bd68b8f6127ab9b44afc250e6bddfd24275bc0d086add047", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:15-23 get() 在 clock() <= expires_at 時回傳儲存值；test_cache.py:14-19 test_fresh 以 ttl=10、clock.now=5 驗證 c.get('k')==1，邏輯一致"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:19-22：expires_at=set時clock()+ttl，條件 self.clock() > expires_at 成立時刪除並回傳 default；對 ttl=10 而言 t=10 時 10>10 為 False（未過期）、t=11 時 11>10 為 True（過期），與合約括號內『第11秒就拿不到』的邊界敘述一致；test_cache.py:21-26 test_expires 以 clock.now=1000 驗證遠端過期回傳 None"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:25-26 delete() 以 _data.pop(key, None) 移除鍵；之後 get() 因 _data.get(key) 為 None 回傳 default；test_cache.py:28-32 test_delete 驗證 delete 後 get 回傳 None"}]}
```
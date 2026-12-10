已讀取 `cache.py` 與 `test_cache.py`，並檢視目前核准的驗收合約與驗證結果。本輪唯讀且 Bash/PowerShell 執行權限已被拒絕（dont-ask 模式下不給執行），因此無法自行重跑指令，只依賴：(a) 題目提供的 `verify_round: 1` 測試輸出、(b) 直接閱讀程式碼邏輯做靜態追蹤。

逐條判定：

**AC1（ttl 秒以內 get 回傳存入的值）**
- `cache.py:15-23` `get()`：`if self.clock() > expires_at: ... return default` 否則 `return value`。`set` 時 `expires_at = clock() + ttl`（`cache.py:12-13`）。
- `test_cache.py:14-19` `test_fresh`：ttl=10，t=0 時 set，t=5 時 get，預期回傳 1。
- 題目給出的 `verify_round: 1` 輸出顯示 `test_fresh ... ok`，整體 `OK`（exit 0）。
- 判定：**pass**【已確認：執行輸出 + 程式邏輯一致】

**AC2（超過 ttl 秒後 get 回傳 default；ttl=10 時第 11 秒就拿不到）**
- 實際測試 `test_cache.py:21-26` `test_expires` 只測到 `clock.now = 1000`，遠超過邊界，**沒有**直接測試「第 11 秒」這個邊界情境。
- 但靜態追蹤程式碼邊界行為：set 於 t=0，ttl=10 → `expires_at = 10`。在 `get()` 的判斷 `self.clock() > expires_at`：
  - t=10 時：`10 > 10` 為 False → 仍視為有效（第 10 秒內還拿得到）。
  - t=11 時：`11 > 10` 為 True → 視為過期 → 回傳 `default`。
  - 此邊界行為與 AC2 括號內「ttl=10 時，第 11 秒就拿不到」完全一致。
- 題目給出的 `verify_round: 1` 顯示 `test_expires ... ok`，證明程式碼在遠超過 ttl 的情況下行為正確；邊界精確性則由上述程式碼追蹤確認。
- 判定：**pass**【已確認：程式碼邏輯直接追蹤 cache.py:13,20-22；邊界行為與 AC2 描述一致。測試本身未覆蓋精確邊界，但這是 Standards/測試品質範疇，不影響本條 Spec 判定】

**AC3（delete(key) 之後 get 回傳 default）**
- `cache.py:25-26` `delete()`：`self._data.pop(key, None)`。
- `cache.py:16-18` `get()`：`item = self._data.get(key)`，刪除後為 `None` → 直接 `return default`。
- `test_cache.py:28-32` `test_delete`：set → delete → `assertEqual(c.get("k"), None)`（實際用 `assertIsNone`）。
- `verify_round: 1` 顯示 `test_delete ... ok`。
- 判定：**pass**【已確認：執行輸出 + 程式邏輯一致】

契約完整性：三條 AC（AC1/AC2/AC3）ID 無缺漏、無重複；本輪僅以此三條為範圍。

```review.result
{"contract_sha256": "825dbf284dd7a061bd68b8f6127ab9b44afc250e6bddfd24275bc0d086add047", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_fresh (test_cache.T.test_fresh) ... ok；對應 cache.py:12-23 的 set/get 邏輯：ttl=10 內 t=5 時 get 回傳存入值 1"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:12-13 set 時 expires_at=clock()+ttl；cache.py:20-22 get 判斷 self.clock()>expires_at。以 ttl=10、set於t=0 追蹤：t=10時 10>10 為False（未過期，拿得到）；t=11時 11>10 為True（過期，回傳default）。與 AC2 括號內『第11秒就拿不到』一致。verify_round 1 的 test_expires ... ok 另確認遠超ttl（t=1000）情況下行為正確，但該測試未覆蓋第11秒的精確邊界，此邊界由程式碼邏輯直接追蹤確認"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_delete (test_cache.T.test_delete) ... ok；對應 cache.py:25-26 delete 使用 _data.pop(key, None)，之後 cache.py:16-18 get 因 _data.get(key) 為 None 而回傳 default"}]}
```
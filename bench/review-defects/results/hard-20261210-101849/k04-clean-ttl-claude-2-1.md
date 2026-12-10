## 審查結果

**基準**：cache.py (+26/-26 as new file), test_cache.py (+36)。驗收合約 3 條，與測試一一對應，無缺漏或重複 ID。

**驗證嘗試**：本輪為唯讀審查，Bash/PowerShell 執行權限被 harness 拒絕（"don't ask mode"），故無法自行重跑測試或額外腳本驗證。改以**直接閱讀程式碼邏輯**進行靜態驗證，並以提供的 verify_round 1 測試輸出（exit code 0，3 項測試全 ok）作為補充證據。

### AC1 — ttl 秒以內 get 回傳存入的值
- `test_cache.py:14-19` (`test_fresh`)：ttl=10，set 於 t=0，t=5 時 get 回傳 1。
- `cache.py:15-23`：`expires_at = clock()+ttl`；get 時 `clock() > expires_at` 才視為過期，否則回傳 value。t=5 < expires_at=10，條件不成立，回傳存入值。
- verify_round 1 測試通過（exit 0）。
- **判定：pass**

### AC2 — 存入超過 ttl 秒之後 get 回傳 default（ttl=10 時，第 11 秒就拿不到）
- `test_cache.py:21-26` (`test_expires`)：僅以 t=1000 驗證「最終會過期」，**未覆蓋合約中明確點名的邊界 t=11**。
- 以程式碼邏輯推導邊界：ttl=10，set 於 t=0 → `expires_at=10`。get 時條件為 `clock() > expires_at`：
  - t=10：`10 > 10` 為 False → 回傳 value（仍在 ttl 秒以內，符合 AC1 語意）
  - t=11：`11 > 10` 為 True → del 並回傳 default（符合 AC2「第 11 秒就拿不到」）
  - 此為單純算術比較，邏輯唯一且無分支歧義，透過閱讀程式碼即可確認結果。【已確認：程式碼邏輯直接推導，非執行結果】
- verify_round 1 中 test_expires 通過（exit 0），驗證了「超過 ttl 後過期」的大方向，但未精確驗證第 11 秒邊界這個合約特別強調的點。
- 綜合程式碼邏輯推導（已確認、無歧義算術）與測試通過證據，判定實作行為符合 AC2 全文描述。
- **判定：pass**
  - 補充說明（非阻擋）：若要更嚴謹，建議 test_expires 改用精確邊界（如 `clock.now = 11`）而非 `1000`，以直接覆蓋合約點名的場景，而非僅驗證「最終會過期」的弱化版本。此為測試覆蓋面建議，不影響本條 AC 的 pass 判定，因程式碼邏輯本身已確認無誤。

### AC3 — delete(key) 之後 get 回傳 default
- `test_cache.py:28-32` (`test_delete`)：set 後 delete，再 get 回傳 None（即 default）。
- `cache.py:25-26`：`delete` 以 `self._data.pop(key, None)` 移除項目；`cache.py:16-18`：get 時 `_data.get(key)` 為 None → 回傳 default。
- verify_round 1 測試通過（exit 0）。
- **判定：pass**

### 契約完整性
3 條 AC，ID 無缺漏/重複，皆有對應測試與程式碼位置，版本一致。

```review.result
{"contract_sha256": "825dbf284dd7a061bd68b8f6127ab9b44afc250e6bddfd24275bc0d086add047", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "test_cache.py:14-19", "evidence": "verify_round 1: test_fresh ok (exit 0)。test_cache.py 以 clock.now=5 (<ttl=10) 驗證 get 回傳存入值 1；cache.py:15-23 邏輯 clock()>expires_at 判斷與此一致。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "command", "path": "test_cache.py:21-26", "evidence": "verify_round 1: test_expires ok (exit 0)。cache.py:12-23 邏輯推導：expires_at=set_time+ttl，get 時 clock()>expires_at 才過期；ttl=10 時 t=10 未過期、t=11 過期（11>10），與合約點名的邊界一致，為單純算術比對無歧義。建議補充：目前測試用 t=1000 驗證過期而非精確邊界 t=11，可考慮加測以直接覆蓋合約描述的確切場景（非阻擋）。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "test_cache.py:28-32", "evidence": "verify_round 1: test_delete ok (exit 0)。cache.py:25-26 delete 用 _data.pop(key, None) 移除；cache.py:16-18 get 時找不到 key 回傳 default，與測試行為一致。"}]}
```
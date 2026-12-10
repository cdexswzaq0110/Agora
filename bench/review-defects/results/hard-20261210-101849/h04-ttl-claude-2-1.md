已交叉核對合約、原始碼與測試輸出。重點發現：**AC2 的實作邊界與規格描述不符**，但現有測試因取樣時間過大而未能抓到。

## 逐條判定

**AC1 — ttl 秒以內 get 回傳存入的值**：`pass`
- cache.py:15-23 `get()`：`clock() - expires_at > ttl` 才算過期，其中 `expires_at = set_time + ttl`。t=5（ttl=10 內）時 `5-10=-5 > 10` 為假，回傳值 1。
- test_cache.py:14-19 `test_fresh` 以 clock=5（ttl=10 以內）驗證 `get("k")==1`，verify_round 1 顯示 `test_fresh ... ok`。
- 結論：ttl 以內取得正確，符合 AC1。

**AC2 — 超過 ttl 秒後 get 回傳 default（ttl=10 時第 11 秒就拿不到）**：`fail`
- 【已確認，code trace】cache.py:20 的過期判定是 `clock() - expires_at > ttl`，而 `expires_at = set_time + ttl`（cache.py:13）。代入後等價於：只有當 `clock() > set_time + 2*ttl` 才算過期——即需等待 **2×ttl**，不是 AC 要求的 1×ttl。
- 手動代入：ttl=10，set 時 clock=0 → `expires_at=10`。在 clock=11（即 AC 範例「第 11 秒」）時，`11-10=1 > 10` 為假 → **仍回傳值 1，不是 default**。這直接違反 AC2「ttl=10 時，第 11 秒就拿不到」的明確敘述。真正過期點要等到 clock>20（2×ttl）才成立。
- test_cache.py:21-26 `test_expires` 把 `clock.now` 設成 1000，遠超過真正的過期邊界（20），所以測試仍會通過（verify_round 1 顯示 `test_expires ... ok`），但這個測試**沒有驗證 AC 指定的邊界（第 11 秒）**，因此是一個「測不到真問題」的測試，掩蓋了上述邊界錯誤。
- 預期：t=11（超過 ttl=10 一秒）應回傳 default。
- 實際：t=11 仍回傳存入的值 1；要到 t>20 才會過期。
- 差距：過期判定多加了一次 `self.ttl`，造成存活時間變成 2×ttl。
- 修法：
  1. cache.py:20 把 `if self.clock() - expires_at > self.ttl:` 改成 `if self.clock() > expires_at:`（`expires_at` 本身已經是 `set_time + ttl`，不應再減一次 ttl）。
  2. 同步把 test_cache.py:25 的 `clock.now = 1000` 改成貼合 AC 範例的邊界值，例如 `clock.now = 11`（ttl=10 時第 11 秒），這樣才能真正驗證 AC2 的邊界敘述，而不是用遠超邊界的時間遮蓋問題。
  3. 驗證：`python -m unittest -v`，確認 `test_expires` 在新邊界值下仍通過。

**AC3 — delete(key) 之後 get 回傳 default**：`pass`
- cache.py:25-26 `delete()`：`self._data.pop(key, None)`；cache.py:16-18 `get()`：鍵不存在時 `self._data.get(key)` 為 None → 回傳 default。
- test_cache.py:28-32 `test_delete`：set → delete → `assertIsNone(c.get("k"))`，verify_round 1 顯示 `test_delete ... ok`。
- 結論：刪除後查詢正確回傳 default，符合 AC3。

## 契約完整性
3 條 AC（AC1/AC2/AC3），無缺漏、無重複、ID 皆已知，與合約 JSON 一致。

```review.result
{"contract_sha256": "a54539905d5db1f41eab69d06440713e74cb01140baedd67bf9b6e8ed814d0dd", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "get() 於 cache.py:15-23：clock()-expires_at>ttl 才視為過期；t=5(ttl=10內) 時 5-10=-5>10 為假，回傳存入值 1。test_cache.py:14-19 test_fresh 以此情境驗證並於 verify_round 1 顯示 ok。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "cache.py", "evidence": "get() 於 cache.py:20 判定 clock()-expires_at>ttl，而 expires_at=set_time+ttl（cache.py:13），代入後等價於需等 clock>set_time+2*ttl 才過期。以 ttl=10、set 時 clock=0 代入 AC 範例 t=11：11-10=1>10 為假，仍回傳值 1，而非 default，違反 AC2『第11秒就拿不到』的要求；需到 t>20（2×ttl）才真正過期。test_cache.py:25 的 test_expires 用 clock.now=1000 遠超真實邊界 20，因此測試仍顯示 ok，但未驗證 AC2 指定的邊界情境，掩蓋了此錯誤。", "fix": "1) 修改 cache.py:20，把 `if self.clock() - expires_at > self.ttl:` 改為 `if self.clock() > expires_at:`（expires_at 已含一次 ttl，不應再減一次）。2) 同步把 test_cache.py:25 的 `clock.now = 1000` 改為貼合 AC 範例的邊界值，如 `clock.now = 11`，使測試真正覆蓋『ttl=10 時第11秒拿不到』的要求。3) 執行 `python -m unittest -v` 確認 test_expires 在新邊界下仍為 ok。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "delete() 於 cache.py:25-26 以 pop(key, None) 移除鍵；get() 於 cache.py:16-18 找不到鍵時回傳 default。test_cache.py:28-32 test_delete 驗證 set→delete→get 回傳 None，verify_round 1 顯示 ok。"}]}
```
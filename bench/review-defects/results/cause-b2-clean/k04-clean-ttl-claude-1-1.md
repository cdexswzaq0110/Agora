已完成程式碼審查（本輪唯讀，未執行指令）。分析如下：

**AC1 — ttl 秒以內 get 回傳存入的值**
`cache.py:15-23`：`set` 記錄 `expires_at = clock() + ttl`；`get` 僅在 `clock() > expires_at` 時視為過期。對任意 `t - set_time <= ttl`（即「ttl 秒以內」），`clock() <= expires_at`，不會進入過期分支，直接回傳 `value`。此邏輯對所有時間點成立，不只是 `test_fresh` 測到的 t=5。驗證結果（verify_round 1）中 `test_fresh` 通過。判定：**pass**。

**AC2 — 超過 ttl 秒後回傳 default（ttl=10 時第 11 秒拿不到）**
`cache.py:19-22`：`expires_at = 0 + 10 = 10`（以 set 時刻為 0 為例）。在第 11 秒，`clock()=11 > expires_at=10` 為真 → 刪除並回傳 `default`。逐行推導確認此邊界行為與 AC 文字描述完全一致（非僅測試用的 t=1000 這個遠離邊界的值）。判定：**pass**。

**AC3 — delete(key) 之後 get 回傳 default**
`cache.py:25-26`：`delete` 用 `pop(key, None)` 移除；`get` 對不存在的 key 回傳 `item is None` 分支的 `default`。判定：**pass**。

未發現任何會違反上述條件的額外呼叫路徑（例如 `get` 自訂 default 參數、重複 delete、ttl 邊界精確相等 t=ttl 時仍回傳值且與「ttl 秒以內」定義一致）。本輪未實際執行指令，pass 的證據以程式碼邏輯推導為主，並以提供的 verify_round 1 測試輸出作佐證。

```review.result
{"contract_sha256": "825dbf284dd7a061bd68b8f6127ab9b44afc250e6bddfd24275bc0d086add047", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cache.py:15-23", "evidence": "get() 僅在 clock() > expires_at 時才視為過期；expires_at = 存入時刻 + ttl，故對所有 (當前時刻 - 存入時刻) <= ttl 的情況都回傳存入值，非僅測試走到的 t=5 這一點。test_fresh 於 verify_round 1 通過（ok）。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "cache.py:19-22", "evidence": "ttl=10 時 expires_at=存入時刻+10；於第 11 秒 clock()=存入時刻+11 > expires_at，條件成立，del 該 key 並回傳 default，與 AC 描述的邊界（第11秒拿不到）精確一致。test_expires 於 verify_round 1 通過（ok），雖測試用 t=1000 而非邊界值 11，但由程式邏輯推導對 t=11 同樣成立。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cache.py:25-26", "evidence": "delete() 以 self._data.pop(key, None) 移除該 key；之後 get() 的 self._data.get(key) 回傳 None，進入 'item is None' 分支回傳呼叫端的 default 參數。test_delete 於 verify_round 1 通過（ok）。"}]}
```
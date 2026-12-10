## 規格審查結果

**契約**：3 條 AC（AC1/AC2/AC3），無重複、無缺漏。

### AC1 — ttl 秒以內 get 回傳存入的值
**pass**【已確認】
`test_cache.py:14-19` (`test_fresh`)：set 後 `clock.now=5`（ttl=10，未超過），`get` 回傳 1。`verify_round 1` 顯示 `test_fresh ... ok`。
另外用程式碼靜態推導確認此行為在整個 `[0, ttl]` 區間都成立：`cache.py:19-20` 的過期條件 `self.clock() - expires_at > self.ttl`，在 elapsed=now-set_time ≤ ttl 時必為假（因為 `now-expires_at = elapsed-ttl ≤ 0`），不會誤判過期。

### AC2 — 存入超過 ttl 秒之後 get 回傳 default（ttl=10 時，第 11 秒就拿不到）
**fail**【推論，由程式碼邏輯直接推得】

- `cache.py:13`：`set` 存入 `expires_at = self.clock() + self.ttl`（即 `set_time + ttl`）。
- `cache.py:19-20`：`get` 的過期判斷是 `if self.clock() - expires_at > self.ttl`，展開即 `now - (set_time+ttl) > ttl`，等價於 `now > set_time + 2*ttl`。

**預期**（AC2 原文明確給出數字範例）：ttl=10，set_time=T0，第 11 秒（`now = T0+11`）應該已經拿不到（回傳 default）。
**實際**：依上述公式，只有 `now > T0+20` 才會過期。在 `now = T0+11` 時，`now - expires_at = 11-10 = 1`，未大於 `ttl=10`，`get` 仍回傳存入的值而非 default——實際過期時間被拉長成 `2*ttl`，而非 `ttl`。

這是一個真實的邏輯 bug（相當於把過期時間多算了一個 ttl），但現有 `test_expires`（`test_cache.py:21-26`）用 `clock.now = 1000`，遠超過 `2*ttl=20`，所以測試仍會「通過」，沒有抓到這個邊界錯誤。因此 `verify_round 1` 的綠燈不能視為 AC2 的有效證據。

**修法**：
1. 修正 `cache.py` 的過期判斷，例如把 `get` 改成直接比較 `self.clock() >= expires_at`（或等價地 `self.clock() - expires_at > 0`），不要再多加一個 `self.ttl`。
2. 補一個貼合 AC2 數字範例的邊界測試，例如在 `test_cache.py` 新增：
   ```python
   def test_expires_at_boundary(self):
       clock = Clock()
       c = TTLCache(10, clock)
       c.set("k", 1)
       clock.now = 11
       self.assertIsNone(c.get("k"))
   ```
3. 重新執行 `python -m unittest -v`，確認修正前此測試會失敗、修正後會通過，以此作為 AC2 真正的驗收證據。

### AC3 — delete(key) 之後 get 回傳 default
**pass**【已確認】
`test_cache.py:28-32` (`test_delete`)：set 後 `delete`，`get` 回傳 `None`（default）。`verify_round 1` 顯示 `test_delete ... ok`。程式邏輯 `cache.py:25-26` 直接 `pop`，無特殊邊界問題。

```review.result
{"contract_sha256": "a54539905d5db1f41eab69d06440713e74cb01140baedd67bf9b6e8ed814d0dd", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: test_fresh (test_cache.T.test_fresh) ... ok；另由 cache.py:19-20 推導，elapsed<=ttl 時過期條件恆為假"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "cache.py:13,19-20", "evidence": "set() 存 expires_at=set_time+ttl；get() 判斷 now-expires_at>ttl，等價於 now>set_time+2*ttl。ttl=10 時第11秒 (now=set_time+11) 的 now-expires_at=1，未大於10，get 仍回傳存入值而非 default，違反 AC2 給的具體數字範例。現有 test_expires 用 clock.now=1000，遠超過 2*ttl=20，無法抓到此邊界 bug。", "fix": "修正 cache.py get() 的過期判斷為 self.clock() >= expires_at（去掉多加一次 self.ttl）；並在 test_cache.py 新增邊界測試：set 後 clock.now = 11（ttl=10），assertIsNone(c.get('k'))；重新跑 python -m unittest -v 確認修正前失敗、修正後通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "verify_round", "evidence": "verify_round 1: test_delete (test_cache.T.test_delete) ... ok；cache.py:25-26 delete 直接 pop(key, None)"}]}
```
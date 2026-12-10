## 規格審查結果

### AC1 — ttl 秒以內 get 回傳存入的值 → **pass**
【已確認（程式碼追蹤）】`cache.py:12-23`：`set` 存入 `(value, clock()+ttl)`；`get` 僅在 `clock() - expires_at > ttl` 時才判過期。對任意 `t <= ttl`，`clock() - expires_at = t - ttl <= 0`，絕不會大於 `ttl`，故一律回傳存入值。測試 `test_fresh`（t=5, ttl=10）亦於本次執行通過（verify_round 1）。對所有合理輸入此條件皆成立。

### AC2 — 存入超過 ttl 秒之後 get 回傳 default（ttl=10 時第 11 秒拿不到） → **fail**
【已確認（程式碼追蹤）】`cache.py:20` 的過期判斷是：
```python
if self.clock() - expires_at > self.ttl:
```
但 `expires_at` 本身已經是 `set 時間 + ttl`（`cache.py:13`）。展開：
`clock() - (set_time + ttl) > ttl`  ⇔ `clock() - set_time > 2*ttl`

也就是說，key 真正過期要等到「經過 2×ttl 秒」而不是「經過 ttl 秒」。

以 ttl=10、set 於 t=0 為例，手動追蹤：
- t=11（已過 11 秒，超過 ttl=10）：`11-10=1 > 10` → False → **仍回傳存入值 1**，而非 AC2 要求的 `default`。
- 要到 t=21（經過 21 秒）才會真正過期。

這條路徑完全沒被現有測試走到：`test_expires` 只測了 `clock.now = 1000`（遠超過 2×ttl=20），即使在這個 bug 存在的情況下也會「碰巧」判定過期，所以測試綠燈，但不代表 AC2 成立。AC2 文字明確指出「ttl=10 時，第 11 秒就拿不到」，而目前實作在第 11～20 秒仍能拿到值，與規格矛盾。

**fix**：把 `cache.py:20` 的判斷改成直接跟 `expires_at` 比較，不要再加一次 `self.ttl`：
```python
if self.clock() > expires_at:
```
（即「目前時間超過存入時間+ttl」才算過期，符合「第 11 秒就拿不到、第 10 秒內都還拿得到」的語意。）
修完後補一個邊界測試（例如在 `test_cache.py` 新增 `clock.now = 11` 時 `ttl=10` 應回傳 `None`），再跑 `python -m unittest -v` 確認全綠，且這個邊界案例也通過。

### AC3 — delete(key) 之後 get 回傳 default → **pass**
【已確認（程式碼追蹤）】`cache.py:25-26` 的 `delete` 用 `self._data.pop(key, None)` 移除該 key；之後 `get`（`cache.py:16-18`）因 `self._data.get(key)` 傳回 `None` 而直接回傳 `default`。此路徑不受 AC2 的過期計算 bug 影響，對任意 key／是否存在都成立。測試 `test_delete` 於本次執行通過（verify_round 1）。

---

契約共 3 條，與輸入一致，無缺漏重複。本輪未修改任何檔案。

```review.result
{"contract_sha256": "a54539905d5db1f41eab69d06440713e74cb01140baedd67bf9b6e8ed814d0dd", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:12-23 — 對任意 t<=ttl，get 中 clock()-expires_at = t-ttl <= 0，不會大於 self.ttl，故一律回傳存入值；test_fresh 於 verify_round 1 通過"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:20 判斷式 `self.clock() - expires_at > self.ttl`，而 expires_at 已含 +ttl，展開得 clock()-set_time > 2*ttl，即需經過 2×ttl 秒才過期而非 ttl 秒。手動追蹤：ttl=10 於 set 後 t=11 時，11-10=1 不大於 10，get 仍回傳存入值 1，而非 AC2 要求的 default；要到 t=21 才真正過期。現有 test_expires 只用 t=1000 無法揭露此邊界問題。", "fix": "將 cache.py:20 改為 `if self.clock() > expires_at:`（移除多加一次 self.ttl 的比較），使過期條件回到『經過 ttl 秒』而非『經過 2×ttl 秒』；並在 test_cache.py 新增邊界測試：ttl=10 時 clock.now=11 應 assertIsNone(c.get('k'))，修完後重跑 python -m unittest -v 確認通過。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:25-26 delete 以 _data.pop(key, None) 移除 key；cache.py:16-18 get 對不存在的 key 直接回傳 default，不受 AC2 的過期計算影響；test_delete 於 verify_round 1 通過"}]}
```
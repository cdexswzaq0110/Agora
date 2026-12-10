## 審查結果（規格審查，唯讀）

**執行限制說明**：本輪 Bash 與 PowerShell 工具皆被拒絕執行（"don't ask mode" 禁止），因此無法親自執行 `python -m unittest` 或自訂腳本來即時驗證邊界行為。以下 AC2 的判定是透過**逐行追蹤程式碼邏輯與代數推導**（非執行觀察）得出，證據等級為【推論】而非【已確認】，但推導過程是純算術、無模糊空間。

---

### AC1 — ttl 秒以內 get 回傳存入的值

**判定：pass**

- `cache.py:12-13` `set()`：`expires_at = self.clock() + self.ttl`
- `cache.py:15-23` `get()`：僅當 `self.clock() - expires_at > self.ttl` 才視為過期
- `test_cache.py:14-19` `test_fresh`：ttl=10，t=0 時 set，t=5 時 get，5 在 ttl 範圍內，不論程式是否有 AC2 所述的邊界 bug，此案例都落在「未過期」區間內
- 驗證結果：`verify_round=1`，`test_fresh ... ok`

證據等級：【已確認】（程式碼讀取 + 已執行的測試輸出一致）

---

### AC2 — 存入超過 ttl 秒之後 get 回傳 default（ttl=10 時，第 11 秒就拿不到）

**判定：fail**

**預期**：ttl=10，set 於 t=0，則 t=11 時 `get` 應回傳 default。

**實際**：`cache.py:20` 的過期判斷式為：
```python
if self.clock() - expires_at > self.ttl:
```
而 `expires_at = t0 + ttl`（`cache.py:13`）。代入展開：
```
now - (t0 + ttl) > ttl
⟺ now - t0 > 2 * ttl
⟺ now > t0 + 2*ttl
```
也就是「過期」實際發生在 **t0 + 2×ttl 之後**，而不是 AC2 要求的 **t0 + ttl 之後**。以 ttl=10 為例：
- 在 AC2 明確舉例的「第 11 秒」（t=11），`now - expires_at = 11 - 10 = 1`，`1 > 10` 為假 → **仍回傳存入的值，不是 default**。
- 要到 t > 20（即 2×ttl）才會真的過期。

**差距**：expiry 視窗被多算了一倍 ttl，違反 AC2 明確寫出的邊界範例。

**為何現有測試沒抓到**：`test_cache.py:21-26` 的 `test_expires` 把 `clock.now` 直接跳到 `1000`，遠超過即使有 bug 的「假性過期時間」（t=20），所以此測試對這個 bug 是**無鑑別力**的——不管程式對不對，`test_expires` 都會通過。`verify_round=1` 顯示的 `test_expires ... ok` 因此不能當作 AC2 成立的證據。

**fix**：
1. 修正 `cache.py:20`，去掉重複加總 ttl 的邏輯。兩種等價修法任選一：
   - 直接比較到期時間：`if self.clock() > expires_at:`（因為 `expires_at` 本身已是 `t0+ttl`，不需要再加一次 `self.ttl`）
   - 或改存絕對建立時間，判斷時再比較：`created_at` 存入，`get()` 用 `if self.clock() - created_at > self.ttl:`
2. 強化 `test_cache.py` 的 `test_expires`，改成貼著 AC2 範例的邊界值，例如 `clock.now = 11`（ttl=10）斷言回傳 default，才能真正鑑別此 bug（目前用 1000 無法鑑別）。
3. 修正後重跑 `python -m unittest -v`，確認新邊界測試與既有三項測試皆通過。

---

### AC3 — delete(key) 之後 get 回傳 default

**判定：pass**

- `cache.py:25-26` `delete()`：`self._data.pop(key, None)`，直接把該 key 從底層字典移除，不涉及任何時間比較，因此不受 AC2 的過期邏輯 bug 影響。
- `cache.py:15-17` `get()`：`item = self._data.get(key)`，key 已被移除 → `item is None` → 回傳 `default`。
- `test_cache.py:28-32` `test_delete`：set → delete → get，斷言回傳 `None`（即 default）
- 驗證結果：`verify_round=1`，`test_delete ... ok`

證據等級：【已確認】

---

### 契約完整性
3 條 AC（AC1/AC2/AC3），ID 無缺漏、無重複，版本一致（`contract_sha256` 與題目一致）。

### 結論
規格**不通過**。AC1、AC3 pass；**AC2 fail**——`cache.py:20` 的過期判斷把 ttl 多算了一次，使實際過期視窗變成 2×ttl，違反 AC2 明確寫出的邊界範例（ttl=10 時第 11 秒應該過期，實際要到第 21 秒才過期），且現有 `test_expires` 因使用遠超邊界的時間值而未能鑑別此 bug。

```review.result
{"contract_sha256": "a54539905d5db1f41eab69d06440713e74cb01140baedd67bf9b6e8ed814d0dd", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_fresh (test_cache.T.test_fresh) ... ok；對照 cache.py:12-23 set()/get() 邏輯，t=5 於 ttl=10 內落在未過期區間，與 bug 無關"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "cache.py", "evidence": "cache.py:13 expires_at = clock()+ttl；cache.py:20 判斷式 `clock()-expires_at > ttl` 展開得 now > t0 + 2*ttl，即實際過期視窗為 2×ttl 而非 ttl。ttl=10 範例：t=11 時 11-10=1，1>10 為假，不會過期，違反 AC2 明確要求的『第11秒就拿不到』。test_cache.py:21-26 test_expires 用 clock.now=1000 遠超 2×ttl=20，對此 bug 無鑑別力，verify_round=1 的通過不能當作 AC2 成立證據。", "fix": "修正 cache.py:20 的過期判斷，去除重複加總 ttl（例如改為 `if self.clock() > expires_at:`，因 expires_at 已含一次 ttl）；並將 test_cache.py 的 test_expires 改為貼近 AC2 邊界範例（如 clock.now=11 時斷言回傳 default）以真正鑑別此 bug；修正後重跑 `python -m unittest -v` 確認全部通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_delete (test_cache.T.test_delete) ... ok；cache.py:25-26 delete() 直接 pop 移除 key，cache.py:15-17 get() 對缺失 key 回傳 default，此路徑不涉及過期時間比較，不受 AC2 的 bug 影響"}]}
```
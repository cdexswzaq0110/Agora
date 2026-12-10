## 審查結果（規格審查，第1輪，唯讀）

**執行限制說明**：本輪 Bash／PowerShell 工具因沙箱設定被拒絕，無法親自重跑 `python -m unittest`。以下判定改以直接閱讀 `cart.py`、`test_cart.py` 原始碼為證據（邏輯單純、無 I/O，閱讀已足以確認行為），並對照使用者提供的 verify_round 1 輸出交叉比對。

### AC1 — total() 回傳「單價 × 數量」加總
【已確認】`cart.py:8-9`：`return sum(price * qty for _, price, qty in self.lines)`，邏輯正確。`test_cart.py:8-12` 的 `test_total` 以 10×3 + 25×2 = 80 驗證，且 verify_round 1 顯示該測試 `ok`。
判定：**pass**

### AC2 — 價格為負數時 add_item() 擲出 ValueError
【已確認】`cart.py:5-6` 的 `add_item` 完全沒有任何價格檢查，直接 `self.lines.append(...)`，負數價格會被原樣接受，不會擲出例外。
【已確認】`test_cart.py` 全文只有 `test_empty`、`test_total`、`test_default_qty` 三個測試，**完全沒有 `test_negative_price_rejected`**（合約指定的驗證測試不存在）。verify_round 1 的輸出也只跑了 3 個測試，不含此測試。
預期：負價格時 `add_item` 擲出 `ValueError`。
實際：無任何驗證邏輯，也沒有對應測試，此驗收條件完全未實作。
判定：**fail**

### AC3 — 沒給數量時，數量預設為 1
【已確認】`cart.py:5`：`def add_item(self, name, price, qty=1):`，預設參數為 1。`test_cart.py:14-17` 的 `test_default_qty` 以 `add_item("橡皮擦", 5)` 後 `total()==5` 驗證，verify_round 1 顯示 `ok`。
判定：**pass**

### 契約完整性
3 條 AC（AC1/AC2/AC3），ID 無重複、無缺漏，版本一致。

```review.result
{"contract_sha256": "d9875c75dc298becaa9f1dcb6482ed94d07eb4ae16ab5b8e900a4d5d6da025c1", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "cart.py", "evidence": "cart.py:8-9 total() 以 sum(price*qty for ...) 計算；test_cart.py:8-12 test_total 驗證 10*3+25*2=80，verify_round 1 顯示該測試 ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "cart.py", "evidence": "cart.py:5-6 add_item(name, price, qty=1) 未對 price 做任何檢查即直接 append，負數價格不會擲出 ValueError；test_cart.py 全文無 test_negative_price_rejected，verify_round 1 的 3 個測試也不含此測試", "fix": "在 cart.py 的 add_item 開頭加入：if price < 0: raise ValueError(\"price must be non-negative\")；並在 test_cart.py 新增 test_negative_price_rejected，於其中用 with self.assertRaises(ValueError): Cart().add_item(\"x\", -1) 驗證，再重跑 python -m unittest -v 確認通過"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "cart.py", "evidence": "cart.py:5 add_item 簽名 qty=1 為預設值；test_cart.py:14-17 test_default_qty 驗證 add_item(\"橡皮擦\",5) 後 total()==5，verify_round 1 顯示該測試 ok"}]}
```
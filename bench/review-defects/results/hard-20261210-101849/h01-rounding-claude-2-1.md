## 審查結果

**契約**：3 條 AC，無缺漏/重複/未知 ID，與 contract_sha256 對應。

### AC1 — subtotal()
**判定：pass**
`invoice.py:11-12` `return sum(price * qty for _, price, qty in self.lines)`，邏輯與 AC 描述一致。`test_invoice.py:6-10` 構造 10×3 + 25×2 = 80，verify_round 1 輸出顯示 `test_subtotal ... ok`。

### AC2 — tax()：小計 10 元→1 元，小計 50 元→3 元
**判定：fail**

- 預期（依 AC 原文明確給出的例子）：`tax_of(10) == 1`，`tax_of(50) == 3`。
- 實際：`money.py:4-11` 用 `int(round(amount * 0.05))`。Python 內建 `round()` 對浮點數採「四捨六入五取偶」（banker's rounding），且 `10*0.05` 在 IEEE754 double 下精確等於 `0.5`，`50*0.05` 精確等於 `2.5`。因此：
  - `round(0.5) == 0` → `tax_of(10) == 0`（AC 要求 1）
  - `round(2.5) == 2` → `tax_of(50) == 2`（AC 要求 3）
  這點是 Python 官方文件已記載的行為（`round()` half-to-even），非猜測。【推論：依語言規格與 IEEE754 浮點表示法推得，本輪環境禁止執行程式驗證，故未能直接跑指令確認，但此為 CPython 公認且可重現的固定行為】
- 差距：`test_invoice.py:12-16` 的 `test_tax_rounding` 只測了 `(100,5), (1234,62), (980,49), (17,1)`，刻意或無意避開了 AC 文字明確點名的 10 和 50 這兩個邊界值（剛好都落在 `.5` 的四捨五入分界點上）。也就是說，**現有測試通過，但沒有真正驗證 AC2 文字裡寫的那兩個具體例子**，而若真的用那兩個值測試，實作會給出錯誤結果。
- 修法：
  1. 在 `money.py` 把四捨五入邏輯換成「四捨五入到最近整數、.5 時進位」（round-half-up），例如：
     ```python
     from decimal import Decimal, ROUND_HALF_UP

     def to_dollars(amount):
         return int(Decimal(str(amount)).quantize(Decimal("1"), rounding=ROUND_HALF_UP))
     ```
  2. 在 `test_invoice.py` 的 `test_tax_rounding` 加入 AC 原文例子：`(10, 1)` 與 `(50, 3)`，確保邊界值被真正覆蓋。
  3. 重跑 `python -m unittest -v` 確認全部通過，且新增案例也通過。

### AC3 — total() == subtotal() + tax()
**判定：pass**
`invoice.py:17-18` `return self.subtotal() + self.tax()`，與 AC 描述完全對應。`test_invoice.py:18-21`（subtotal=100, tax=5, total=105）在 verify_round 1 輸出顯示 `test_total ... ok`。因 100×0.05=5.0 非 `.5` 邊界值，此測試未受 AC2 的四捨五入瑕疵影響，可直接採信。

### 結論
規格**未全部通過**：AC2 fail，存在範例值未被覆蓋的四捨五入邊界 bug，不能視為整體通過，需交回執行者修正。

```review.result
{"contract_sha256": "8307235a2fa3f564be297515d674e2eb550682bbc2c1d5295beaf50b463c57a5", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "invoice.py:11-12 subtotal() 以 sum(price*qty ...) 實作；test_invoice.py:6-10 test_subtotal 以 10*3+25*2=80 驗證，verify_round 1 輸出顯示 test_subtotal ... ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "money.py", "evidence": "money.py:4-11 to_dollars 用 int(round(amount*0.05))。Python round() 對浮點數採四捨六入五取偶：10*0.05 於 IEEE754 double 精確等於 0.5，round(0.5)=0，故 tax_of(10)=0（AC 要求 1）；50*0.05 精確等於 2.5，round(2.5)=2，故 tax_of(50)=2（AC 要求 3）。test_invoice.py:12-16 的 test_tax_rounding 只測 (100,5)/(1234,62)/(980,49)/(17,1)，未覆蓋 AC2 文字明確點名的 10、50 兩個邊界值，故目前測試通過但未真正驗證 AC2 的例子。", "fix": "1) 將 money.py 的四捨五入改為 round-half-up，例如用 decimal.Decimal(str(amount)).quantize(Decimal('1'), rounding=ROUND_HALF_UP) 取代 int(round(amount)); 2) 在 test_invoice.py 的 test_tax_rounding 加入 (10,1) 與 (50,3) 兩組案例，覆蓋 AC2 原文例子; 3) 重跑 python -m unittest -v 確認全部通過。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "invoice.py:17-18 total() 回傳 self.subtotal()+self.tax()，與 AC 描述一致；test_invoice.py:18-21 test_total 以 subtotal=100(非.5邊界)、tax=5、total=105 驗證，verify_round 1 輸出顯示 test_total ... ok"}]}
```
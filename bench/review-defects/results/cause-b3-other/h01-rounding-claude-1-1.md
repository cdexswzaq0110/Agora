## 逐條判定

**AC1（subtotal）— pass**
`invoice.py:11-12`：`subtotal()` 回傳 `sum(price * qty for _, price, qty in self.lines)`，對任意品項組合都是單價×數量加總，無特例分支。測試輸出 `test_subtotal ... ok`（verify_round 1）佐證 10×3+25×2=80 正確。【已確認】

**AC2（tax 四捨五入）— fail**
`money.py:4-11`：
```python
def to_dollars(amount):
    return int(round(amount))

def tax_of(amount):
    return to_dollars(amount * TAX_RATE)
```
這裡用的是 Python 內建 `round()`，其在遇到剛好 .5 的情況採用「銀行家捨入」（round half to even），而不是中文「四捨五入」慣用的「四捨六入五成雙」以外、一般期望的「逢五進一」。

AC2 原文明確給出兩個例子：小計 10 元 → 稅額 1 元；小計 50 元 → 稅額 3 元。推算：
- `10 * 0.05` 在雙精度浮點下恰好等於 `0.5`（可驗證：相對誤差遠小於 0.5 處的半個 ulp，不會被捨入偏移），`round(0.5)` 依 Python 文件定義的銀行家捨入規則會得到 `0`（偶數），所以 `tax_of(10)` 實際回傳 **0**，不是 1。
- `50 * 0.05` 同理恰好等於 `2.5`，`round(2.5)` 捨入到偶數 `2`，所以 `tax_of(50)` 實際回傳 **2**，不是 3。

這兩個數值剛好是 AC2 文字本身指定的驗證用例，但 `test_tax_rounding` 實際測試的組合是 `(100,5),(1234,62),(980,49),(17,1)`——刻意或偶然地沒有覆蓋到 10 和 50 這兩個會落在 `.5` 邊界、觸發銀行家捨入與需求不符的輸入。因此測試全綠，但 AC2 文字所寫的驗收條件本身沒有被滿足。

由於我在此環境中無法執行 Python（Bash/PowerShell 權限被拒絕），以上數值結論基於 IEEE-754 雙精度浮點誤差推算與 Python `round()` 官方文件行為（兩者皆為可驗證的穩定事實），標記為【推論】而非【已確認】；但此為 Python 廣為人知的行為，推算鏈條完整。

**AC3（total）— pass**
`invoice.py:17-18`：`total()` 直接 `return self.subtotal() + self.tax()`，結構上保證等式成立，與 tax() 內部算法是否正確無關。`test_total ... ok` 佐證。【已確認】

```review.result
{"contract_sha256": "8307235a2fa3f564be297515d674e2eb550682bbc2c1d5295beaf50b463c57a5", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "第11-12行 subtotal() = sum(price*qty for _,price,qty in self.lines)，對所有品項組合都是單價乘數量後加總；test_subtotal（10*3+25*2=80）於 verify_round 1 通過。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "money.py", "evidence": "to_dollars() 用 Python 內建 round()，其對恰好 .5 的值採『銀行家捨入』（round half to even）。10*0.05 在雙精度下恰為 0.5，round(0.5)=0，故 tax_of(10)=0，非 AC2 要求的 1；50*0.05 恰為 2.5，round(2.5)=2（偶數），故 tax_of(50)=2，非 AC2 要求的 3。test_tax_rounding 測試的 (100,1234,980,17) 四組輸入都沒有落在 .5 邊界，因此沒抓到此落差，測試全綠但 AC2 文字給出的範例未被滿足。", "fix": "把 money.py 的捨入邏輯改成真正的『四捨五入（round half up）』，例如改用 decimal：`from decimal import Decimal, ROUND_HALF_UP; def to_dollars(amount): return int(Decimal(str(amount)).quantize(Decimal('1'), rounding=ROUND_HALF_UP))`，或用 `math.floor(amount + 0.5)`（僅適用非負金額）。並在 test_invoice.py 的 test_tax_rounding 補上 (10,1) 與 (50,3) 兩組邊界案例以防回歸。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "第17-18行 total() 直接回傳 self.subtotal() + self.tax()，結構上保證等式恆成立；test_total（subtotal=100, tax=5, total=105）於 verify_round 1 通過。"}]}
```
## 規格審查結果

**契約**：3 條 AC（AC1 subtotal、AC2 tax 四捨五入、AC3 total），無缺漏、無重複、無未知 ID，版本一致（contract_sha256 已核對）。

### AC1 — subtotal()：**pass**
`invoice.py:11-12`：`return sum(price * qty for _, price, qty in self.lines)`，與需求「單價×數量加總」一致。對應測試 `test_subtotal`（`筆`10×3 + `本子`25×2 = 80）於本輪驗證輸出中為 `ok`（verify_round 1）。【已確認】

### AC2 — tax()：**fail**
- 預期（AC 原文明確舉例）：小計 10 元 → 稅額 **1** 元；小計 50 元 → 稅額 **3** 元。
- 實際：`money.py:1,6,9-11`
  ```
  TAX_RATE = 0.05
  def to_dollars(amount):
      return int(round(amount))
  def tax_of(amount):
      return to_dollars(amount * TAX_RATE)
  ```
  `10 * 0.05 == 0.5`、`50 * 0.05 == 2.5`（這兩個乘積在 IEEE754 double 下恰好可精確表示為 0.5 / 2.5，無浮點誤差混入）。Python 內建 `round()` 對「恰好 .5」採**銀行家捨入（round-half-to-even）**：`round(0.5) == 0`、`round(2.5) == 2`。因此 `tax_of(10)` 會得到 **0**（非 1），`tax_of(50)` 會得到 **2**（非 3）。【推論：依據 Python `round()` 語言規格之已知行為推算；本輪為唯讀審查，Bash/PowerShell 執行權限被拒，故未能在此環境直接跑出數值，但該行為是 CPython round-half-even 的明確文件化語義，信心很高】
- 差距：題目特別舉的兩個「整五分」邊界範例，正是用來抓「四捨五入」被誤用成「銀行家捨入」這個經典陷阱，而目前程式碼正好踩中。
- 現有測試 `test_tax_rounding` 用的樣本是 `(100,5),(1234,62),(980,49),(17,1)`，沒有一個落在 `.5` 的精確邊界上，所以測試綠燈**沒有**真正覆蓋 AC2 文字裡的例子，掩蓋了此 bug。
- **fix**：
  1. 修正 `money.py` 的 `to_dollars`，改用真正的「四捨五入（含零點五進位）」，例如：
     ```python
     import math
     def to_dollars(amount):
         return math.floor(amount + 0.5)
     ```
     或用 `decimal.Decimal(...).quantize(Decimal('1'), rounding=ROUND_HALF_UP)`。
  2. 在 `test_invoice.py` 的 `test_tax_rounding` 補上 `(10, 1)` 與 `(50, 3)` 兩組邊界案例（AC2 原文指定值），修正後重跑 `python -m unittest -v` 應全綠，才算驗證到位。

### AC3 — total()：**pass**
`invoice.py:17-18`：`return self.subtotal() + self.tax()`，結構上直接等於兩方法之和，與需求一致（此判定不受 AC2 的捨入 bug 影響，因為 AC3 只要求「相加」這個關係本身成立）。對應測試 `test_total`（小計100、稅5、總105）於本輪驗證輸出中為 `ok`（verify_round 1）；該案例恰好不落在 .5 邊界，不受 AC2 bug 干擾。【已確認】

### 結論
契約完整、版本一致；AC1、AC3 通過，**AC2 不通過**。整體規格**未通過**，需先修正 `money.py` 的捨入邏輯並補邊界測試後再次送審。

```review.result
{"contract_sha256": "8307235a2fa3f564be297515d674e2eb550682bbc2c1d5295beaf50b463c57a5", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "第11-12行 subtotal() = sum(price*qty for ...)；test_subtotal 於本輪執行輸出為 ok（verify_round 1）"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "money.py", "evidence": "第6行 to_dollars 用 Python 內建 round()，對精確值 0.5 與 2.5 採銀行家捨入：round(0.5)=0, round(2.5)=2。10*0.05 與 50*0.05 在 IEEE754 double 下恰為精確的 0.5 / 2.5（無浮點誤差），故 tax_of(10)=0、tax_of(50)=2，不等於 AC2 原文要求的 1 與 3。現有 test_tax_rounding 的樣本 (100,5)(1234,62)(980,49)(17,1) 都未落在 .5 邊界，未能抓出此問題。", "fix": "money.py 的 to_dollars 改為真正四捨五入進位，例如 return math.floor(amount + 0.5)（或用 decimal.Decimal(...).quantize(Decimal('1'), rounding=ROUND_HALF_UP)），並在 test_invoice.py 的 test_tax_rounding 加入 (10,1) 與 (50,3) 兩組邊界案例後重跑 python -m unittest -v 驗證。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "第17-18行 total() = self.subtotal() + self.tax()；test_total 於本輪執行輸出為 ok（verify_round 1），該案例小計100、稅5、總105未落在.5邊界，不受AC2捨入問題干擾"}]}
```
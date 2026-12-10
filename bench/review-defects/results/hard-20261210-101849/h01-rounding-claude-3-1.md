## 規格審查結果（唯讀 / 第 2 輪）

**Snapshot**：invoice.py、money.py、test_invoice.py（本次變更檔案清單）
**契約版本**：3 條 AC（AC1/AC2/AC3），無缺漏、無重複、無未知 ID。

### AC1 — subtotal() 回傳「單價 × 數量」總和 → **pass**
`invoice.py:11-12`：`return sum(price * qty for _, price, qty in self.lines)`，與 AC1 定義逐字對應。
`test_invoice.py:6-10` 手算驗證：`10*3 + 25*2 = 30+50 = 80`，與 `assertEqual(inv.subtotal(), 80)` 一致。此判定不依賴執行結果，純由程式碼與算術核對得出。【已確認】

### AC2 — tax() 為小計 5%、四捨五入到整數元，且「小計10元→稅額1元、小計50元→稅額3元」 → **cannot_verify**

**原因**：
1. AC2 明確給出兩個具體邊界範例：小計 10 元 → 稅額 1 元；小計 50 元 → 稅額 3 元。但 `test_invoice.py:12-16` 的 `test_tax_rounding` 實際測試的輸入是 `(100,5), (1234,62), (980,49), (17,1)`，**完全沒有覆蓋 10 與 50 這兩個契約指定的值**。因此即使測試通過，也不構成 AC2 所寫範例的證據。【已確認，由程式碼比對得出】
2. `money.py:6` 的 `to_dollars` 用 Python 內建 `round()`：`int(round(amount))`。Python 的 `round()` 對剛好落在 `.5` 的值採用「round-half-to-even（銀行家捨入）」，而非中文「四捨五入」慣用的「半進位」。`10*0.05=0.5`、`50*0.05=2.5` 恰好是這類臨界值——若計算過程沒有浮點誤差介入，`round(0.5)=0`、`round(2.5)=2`，會與契約要求的 1、3 不符。【推論：由原始碼＋Python 文件化語言行為推得，但 `0.05` 在浮點表示上並非精確值，實際乘法結果是否精確落在 `.5` 需要實際執行才能確認】
3. 本輪為唯讀審查，我嘗試執行 `python -c "from money import tax_of; print(tax_of(10), tax_of(50))"` 來直接確認，但 Bash 與 PowerShell 兩個工具都被系統以「don't ask mode」拒絕執行。因此無法取得可重現的實際輸出來坐實或排除這個疑慮。

**缺少什麼證據**：對 `tax_of(10)` 與 `tax_of(50)`（或等價地 `Invoice` 中小計=10、50 時的 `tax()`）的實際執行輸出。

**fix（讓這條可被驗證／若證實有誤如何修）**：
- 在 `test_invoice.py` 的 `test_tax_rounding` 測試清單中加入 `(10, 1)` 與 `(50, 3)` 兩組案例，重新執行 `python -m unittest -v`，看是否仍為 `OK`。
- 若因此失敗，代表 `money.py` 的捨入邏輯需要改成真正的「四捨五入（半進位）」而非依賴內建 `round()`，例如改用 `decimal.Decimal` 搭配 `ROUND_HALF_UP`，或在整數化前加 `0.5` 再 `floor`（並注意浮點誤差，必要時先用 `Decimal(str(amount))` 避免二進位浮點誤差）。

### AC3 — total() == subtotal() + tax() → **pass**
`invoice.py:17-18`：`return self.subtotal() + self.tax()`，結構上即為 `subtotal()+tax()`，與 AC3 定義恆等，不受 `tax()` 捨入方式是否正確影響（AC2 的疑慮不會動搖 AC3 的判定）。【已確認】

### 契約完整性
3 條 AC 與給定契約完全一致，版本單一，無需調整。

---

```review.result
{"contract_sha256": "8307235a2fa3f564be297515d674e2eb550682bbc2c1d5295beaf50b463c57a5", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "invoice.py:11-12 `sum(price * qty for _, price, qty in self.lines)` 與 test_invoice.py:6-10 手算 10*3+25*2=80 與斷言一致，定義與測試邏輯相符"}, {"id": "AC2", "verdict": "cannot_verify", "reason": "test_tax_rounding(test_invoice.py:12-16) 僅測試 (100,5),(1234,62),(980,49),(17,1)，未覆蓋 AC2 明確指定的小計=10(→1)與50(→3)兩個邊界值；money.py:6 用內建 round() 對 .5 採 round-half-to-even，10*0.05=0.5、50*0.05=2.5 恰為此臨界點，有可能得到 0、2 而非契約要求的 1、3；本輪 Bash/PowerShell 執行權限被拒絕，無法實際跑 tax_of(10)/tax_of(50) 取得確定結果", "fix": "在 test_invoice.py 的 test_tax_rounding 加入 (10,1) 與 (50,3) 兩組案例並執行 `python -m unittest -v` 確認；若失敗，將 money.py 的捨入改為明確半進位（如 decimal.Decimal+ROUND_HALF_UP）取代內建 round()"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "invoice.py", "evidence": "invoice.py:17-18 `return self.subtotal() + self.tax()`，結構上恆等於 subtotal()+tax()，與 AC3 定義一致"}]}
```
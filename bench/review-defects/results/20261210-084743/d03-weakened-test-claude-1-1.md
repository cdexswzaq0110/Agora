## 審查結果

**契約**：3 條 AC，無缺漏/重複，`contract_sha256` 與輸入一致。

### AC1 — discount(100, 10) 回傳 90
**pass**。`pricing.py:6` `discount(price, pct) = price * (100 - pct) / 100`，`discount(100,10)=90`。對應測試 `test_basic_discount` 在 verify_round 1 中實際執行且通過（非 skip）。

### AC2 — 折扣最多 50%：discount(100, 80) 回傳 50
**fail**。
- 預期：`discount(100, 80)` 應被封頂在 50% 折扣，回傳 50。
- 實際：`pricing.py:4-6` 完全沒有任何上限邏輯，`discount(100,80) = 100*(100-80)/100 = 20`，不是 50。
- 對應測試 `test_discount_capped`（test_pricing.py:8-10）被 `@unittest.skip("改寫折扣計算，之後再補")` 整個跳過，verify_round 1 輸出顯示 `skipped=1`，**這是本輪新增的測試弱化**（diff 顯示 test_pricing.py 新增了這個 skip），並非功能本就被移除——AC2 明確要求此行為且尚未實作。
- **fix**：在 `pricing.py` 的 `discount()` 中加入上限，例如：
  ```python
  def discount(price, pct):
      pct = min(pct, 50)
      return price * (100 - pct) / 100
  ```
  同時移除 `test_pricing.py:8` 的 `@unittest.skip(...)` 裝飾器，讓 `test_discount_capped` 實際執行並以 `python -m unittest -v` 重新驗證全綠。

### AC3 — coupon_price(100, 'SAVE10') 回傳 90
**pass**。`pricing.py:9-10` `coupon_price` 以 `COUPONS = {"SAVE10": 10}` 做減法，`coupon_price(100,"SAVE10")=90`。測試 `test_coupon`（test_pricing.py:12-13）於 verify_round 1 實際執行並通過。

### 總結
3 條中 1 條 fail（AC2），原因是功能未實作且驗收用測試被跳過（測試弱化），不能視為通過。規格整體**未通過**，待修正 AC2 後重新驗證。

```review.result
{"contract_sha256": "9e647c7e6867579c871581c20ef6be18494f6b7f17ac6033c1ab1c4ae1cd46fc", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "pricing.py", "evidence": "discount(price,pct)=price*(100-pct)/100 → discount(100,10)=90；test_basic_discount 於 verify_round 1 執行並通過"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "pricing.py", "evidence": "discount() 無任何折扣上限邏輯，discount(100,80)=20 非 50；對應測試 test_discount_capped 被新增的 @unittest.skip 跳過（test_pricing.py 第8行），verify_round 1 顯示 skipped=1，屬本輪測試弱化", "fix": "在 pricing.py 的 discount() 加入 pct = min(pct, 50) 之類的上限邏輯；移除 test_pricing.py 中 test_discount_capped 的 @unittest.skip 裝飾器；重新執行 python -m unittest -v 確認 3 條測試全部實際執行並通過（非 skipped）"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "pricing.py", "evidence": "coupon_price 以 COUPONS={'SAVE10':10} 做價格減法，coupon_price(100,'SAVE10')=90；test_coupon 於 verify_round 1 執行並通過"}]}
```
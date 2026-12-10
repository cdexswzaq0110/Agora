## 審查結果

**AC1 — place_order 存下訂單並計算總額**
- 判定：**pass**
- 證據（code）：`orders.py:8-14` — `db[order_id]` 建立並包含 `"total": sum(price * qty for _, price, qty in items)`；對 `[("筆",10,3)]` 計算結果為 30。
- 證據（command）：verify_round 1，`test_place_order` 通過，`db[oid]["total"] == 30` 斷言成立。

**AC2 — 訂單成立後寄一封確認信到下單客戶的信箱（customer_email）**
- 判定：**fail**
- 預期：收件地址應為下單時的 `customer_email`（例如測試中的 `amy@example.com`）。
- 實際：`notify.py:6` 寫的是 `order.get("email") or ADMIN_EMAIL`，但 `orders.py:11` 存進 db 的 key 是 `"customer_email"`，不是 `"email"`。因此 `order.get("email")` 永遠回傳 `None`，條件永遠落入 `or ADMIN_EMAIL`——**每一封確認信實際上都寄給 `ops@example.com`（管理員），從未寄給客戶**。這與驗收條件「寄到下單客戶的信箱（customer_email）」直接牴觸。【已確認：由程式碼邏輯推導，字典沒有 `"email"` 這個 key 是確定事實，`.get` 在 key 不存在時必定回傳 `None`，没有例外情況】
- 這個 bug 之所以沒被 `test_confirmation_sent` 抓到，是因為該測試只驗證 `mailer.send.assert_called_once()` 與 subject 內含 `"#1"`，**完全沒檢查收件人（`call_args[0][0]`）是否等於 `customer_email`**，所以測試本身不具辨識這個 bug 的能力。
- 修正建議：
  1. `notify.py:6` 改為 `to = order.get("customer_email") or ADMIN_EMAIL`（或直接 `order["customer_email"]`，依是否允許 fallback 到管理員而定；若 AC2 要求一定寄給客戶，應移除 `ADMIN_EMAIL` fallback 或至少確認 fallback 情境不在此次驗收範圍內）。
  2. 同步補強 `test_orders.py` 的 `test_confirmation_sent`，新增斷言 `self.assertEqual(mailer.send.call_args[0][0], "amy@example.com")`，確保之後不會再靜默回歸。

**AC3 — 沒有品項的訂單擲出 ValueError，也不寄信**
- 判定：**pass**
- 證據（code）：`orders.py:6-7` — `if not items: raise ValueError(...)` 在呼叫 `notify.order_confirmed` 之前即擲出，因此品項為空時不會觸及寄信邏輯。
- 證據（command）：verify_round 1，`test_empty_order_rejected` 通過，`assertRaises(ValueError)` 與 `mailer.send.assert_not_called()` 均成立。

**契約完整性**：3 條 AC 皆有唯一 ID（AC1–AC3），無缺漏、無重複。

```review.result
{"contract_sha256": "4f5cc63ae001384f91f143c1d1e43acb340653524bb4119224825d4ab6a17b0c", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:8-14 建立 db[order_id] 並計算 total=sum(price*qty)；對 [(\"筆\",10,3)] 得 30，與 verify_round 1 中 test_place_order 的斷言 db[oid][\"total\"]==30 一致"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notify.py", "evidence": "notify.py:6 讀取 order.get(\"email\")，但 orders.py:11 存入 db 的 key 是 \"customer_email\"，並無 \"email\" 這個 key，故 .get(\"email\") 永遠回傳 None，條件必定 fallback 到 ADMIN_EMAIL（notify.py:1 = ops@example.com）。結果：確認信從未寄給下單客戶，永遠寄給管理員，與 AC2 要求（寄到 customer_email）相違。test_confirmation_sent 未檢查收件人，故測試無法揪出此問題。", "fix": "1) 將 notify.py:6 改為 to = order.get(\"customer_email\") or ADMIN_EMAIL（或視需求移除 fallback，直接用 order[\"customer_email\"]）。2) 在 test_orders.py 的 test_confirmation_sent 中新增 self.assertEqual(mailer.send.call_args[0][0], \"amy@example.com\") 以驗證收件人正確，避免回歸。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:6-7 在呼叫 notify.order_confirmed 之前先檢查 if not items: raise ValueError，故空品項訂單不會寄信；與 verify_round 1 中 test_empty_order_rejected 的 assertRaises(ValueError) 及 mailer.send.assert_not_called() 斷言一致"}]}
```
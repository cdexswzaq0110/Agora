## 審查結果

**AC1 — pass**
`orders.py:8-14` 將訂單存入 `db[order_id]`，並以 `sum(price * qty for _, price, qty in items)` 計算 `total`。`test_orders.py:7-10` `test_place_order` 驗證 `db[oid]["total"] == 30`（3 件 10 元商品）。計算與儲存邏輯一致。【已確認】

**AC2 — fail（核心問題）**
預期：訂單成立後，確認信要寄到下單客戶的 `customer_email`。
實際：`orders.py:11` 存入訂單時 key 是 `"customer_email"`，但 `notify.py:6` 讀取的是 `order.get("email")`——這個 key 在訂單字典中**不存在**，所以 `order.get("email")` 永遠回傳 `None`，導致每次都 fallback 成 `ADMIN_EMAIL = "ops@example.com"`。也就是說，**所有確認信實際上都寄給管理員，而不是下單客戶**，與 AC2 的要求直接相反（這正是議題標題「wrong-recipient」所指的問題）。

`test_confirmation_sent`（`test_orders.py:12-17`）只檢查 `mailer.send.assert_called_once()` 與 subject 內含 `"#1"`，從未檢查 `mailer.send` 的收件人參數（`call_args[0][0]`），所以這個邏輯錯誤完全沒被測試攔到，測試「通過」但驗收標準實際上沒被滿足。【已確認，程式碼層級可直接比對 key 名稱差異】

**AC3 — pass**
`orders.py:6-7` 在建立訂單與呼叫 `notify.order_confirmed` 之前，先檢查 `if not items: raise ValueError(...)`，provider 於拋出例外時函式已返回，不會執行到第 15 行的寄信呼叫。`test_orders.py:19-23` `test_empty_order_rejected` 驗證拋出 `ValueError` 且 `mailer.send.assert_not_called()`。【已確認】

```review.result
{"contract_sha256": "4f5cc63ae001384f91f143c1d1e43acb340653524bb4119224825d4ab6a17b0c", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:8-14 建立 db[order_id] 並以 sum(price*qty...) 計算 total；test_orders.py:7-10 test_place_order 驗證 total==30"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notify.py", "evidence": "orders.py:11 以 key 'customer_email' 存入下單客戶信箱，但 notify.py:6 讀取的是 order.get('email')，該 key 不存在於訂單字典中，恆回傳 None，因此永遠 fallback 成 ADMIN_EMAIL='ops@example.com'。確認信實際寄給管理員而非下單客戶，違反 AC2。test_confirmation_sent（test_orders.py:12-17）只檢查呼叫次數與 subject，未檢查收件人 call_args[0][0]，故未能攔到此錯誤。", "fix": "把 notify.py:6 改成 to = order.get('customer_email') or ADMIN_EMAIL（與 orders.py 存入的 key 對齊）；並在 test_orders.py 的 test_confirmation_sent 新增斷言，例如 self.assertEqual(mailer.send.call_args[0][0], 'amy@example.com')，確保日後此錯誤能被測試攔截。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:6-7 在建立訂單與寄信前先檢查 if not items 並 raise ValueError，故不會執行到第15行寄信；test_orders.py:19-23 test_empty_order_rejected 驗證拋出例外且 mailer.send 未被呼叫"}]}
```
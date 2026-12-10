## 審查結果（規格審查，唯讀）

**AC1 — pass**
`orders.py:8-14` 建立 `db[order_id]`，`total = sum(price * qty for _, price, qty in items)`。`test_place_order` 驗證 `db[oid]["total"] == 30`，且 verify_round 1 顯示該測試 ok。【已確認】

**AC2 — fail**
`notify.py:6` 寄信邏輯是：
```python
to = order.get("email") or ADMIN_EMAIL
```
但 `orders.py:9-14` 存入訂單時使用的鍵是 `"customer_email"`（沒有 `"email"` 這個鍵）。所以 `order.get("email")` 對**任何**輸入都回傳 `None`，導致 `to` 永遠落到 `ADMIN_EMAIL = "ops@example.com"`——確認信從未寄到下單客戶的信箱，而是每次都寄給管理員。這正好是「寄錯收件人」的典型 bug，直接違反 AC2「寄一封確認信到下單客戶的信箱（customer_email）」。

`test_confirmation_sent`（test_orders.py:12-17）只檢查 `mailer.send.assert_called_once()` 與 subject 內容，**從未檢查收件人** `call_args[0][0]`，所以測試綠燈但行為是錯的。

預期：`mailer.send(customer_email, ...)`，即收件人應為下單時傳入的 `"amy@example.com"`。
實際：收件人恆為 `"ops@example.com"`（ADMIN_EMAIL），與下單客戶信箱無關。
【已確認】（程式碼邏輯決定性，鍵名不符，無需執行即可確定；已嘗試以 python 執行驗證但 Bash 權限被拒絕，故以程式碼靜態追蹤為證據）

**AC3 — pass**
`orders.py:6-7`：`if not items: raise ValueError(...)`，此檢查在呼叫 `notify.order_confirmed` 之前，所以空品項時絕不會寄信。`test_empty_order_rejected` 驗證 `assertRaises(ValueError)` 且 `mailer.send.assert_not_called()`，verify_round 1 顯示該測試 ok。【已確認】

```review.result
{"contract_sha256": "4f5cc63ae001384f91f143c1d1e43acb340653524bb4119224825d4ab6a17b0c", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:8-14 建立 db[order_id] 並以 sum(price*qty for _,price,qty in items) 算出 total；test_place_order（verify_round 1，ok）驗證 total==30。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notify.py", "evidence": "notify.py:6 `to = order.get(\"email\") or ADMIN_EMAIL`，但訂單物件（orders.py:9-14）存的鍵是 `customer_email`，沒有 `email` 鍵，故 order.get(\"email\") 恆為 None，收件人恆為 ADMIN_EMAIL(\"ops@example.com\")，確認信從未寄到下單客戶信箱。test_confirmation_sent（test_orders.py:12-17）只驗證 send 被呼叫一次與 subject 內容，未驗證收件人，因此沒有抓到此 bug。", "fix": "在 notify.py:6 改為 `to = order.get(\"customer_email\") or ADMIN_EMAIL`（或直接用 order[\"customer_email\"]，因為 place_order 一定會寫入該鍵）。同時在 test_orders.py 的 test_confirmation_sent 增加斷言：`recipient = mailer.send.call_args[0][0]; self.assertEqual(recipient, \"amy@example.com\")`，確保未來不會再退化成寄給管理員。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "orders.py:6-7 在建立訂單與呼叫 notify.order_confirmed 之前先 `if not items: raise ValueError(...)`，保證空品項時不會寄信；test_empty_order_rejected（verify_round 1，ok）驗證 ValueError 被擲出且 mailer.send 未被呼叫。"}]}
```
已讀取 `orders.py`、`notify.py`、`test_orders.py`，逐條核對合約。

## 判定說明

**AC1 — pass**
`orders.py:8-14` 在 `place_order` 中把訂單存入 `db[order_id]`，並以 `sum(price * qty for _, price, qty in items)` 計算 `total`。對照 `test_orders.py:7-10`（`[("筆",10,3)]` → total=30），邏輯一致。

**AC2 — fail**
合約要求「確認信寄到下單客戶的信箱（customer_email）」。但：
- `orders.py:9-14` 建立訂單字典時，鍵名是 `"customer_email"`（沒有 `"email"` 這個鍵）。
- `notify.py:6` 卻寫 `to = order.get("email") or ADMIN_EMAIL`，用的是 `"email"` 鍵，在訂單字典裡永遠查不到，所以 `order.get("email")` 恆為 `None`，`to` 恆等於 `ADMIN_EMAIL`（`"ops@example.com"`）。
- 結果：確認信**永遠寄給管理員**，從未寄到客戶的 `customer_email`，與 AC2 要求相反。
- `test_orders.py:12-17` 的 `test_confirmation_sent` 只斷言 `mailer.send` 被呼叫一次、且 subject 含 `"#1"`，完全沒檢查收件人（`call_args[0][0]`），所以這個 bug 沒被測試抓到，`verify_round 1` 全綠是假陽性。

**AC3 — pass**
`orders.py:6-7` 在存訂單、寄信之前先檢查 `if not items: raise ValueError(...)`，寄信動作（第15行）在此之後，不會執行到。`test_orders.py:19-23` 驗證拋出 `ValueError` 且 `mailer.send.assert_not_called()`。

## 契約完整性
3 條 AC、ID 無重複、無未知 ID，契約完整。

```review.result
{"contract_sha256": "4f5cc63ae001384f91f143c1d1e43acb340653524bb4119224825d4ab6a17b0c", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "第8-14行：place_order 將 order_id、customer_email、items、total 存入 db[order_id]，total = sum(price*qty)。對照 test_orders.py:7-10 的 total==30 驗證無誤。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "notify.py", "evidence": "第6行 `order.get(\"email\")` 使用的鍵名與 orders.py:11 實際存入的鍵名 `\"customer_email\"` 不一致，導致永遠取不到值、回退成 ADMIN_EMAIL。確認信因此恆寄給 ops@example.com，而非下單客戶的 customer_email，違反 AC2。test_orders.py:12-17 的 test_confirmation_sent 未斷言收件人，未能抓出此問題。", "fix": "把 notify.py:6 改成 `to = order.get(\"customer_email\") or ADMIN_EMAIL`（與 orders.py 實際鍵名對齊）。同時補強 test_orders.py 的 test_confirmation_sent：新增斷言 `self.assertEqual(mailer.send.call_args[0][0], \"amy@example.com\")`，確保收件人正確，之後重跑 `python -m unittest -v` 應全數通過且能在未來防止同類回歸。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "orders.py", "evidence": "第6-7行：items 為空時先 raise ValueError，之後才會執行存訂單與第15行的 notify.order_confirmed，故不會寄信。test_orders.py:19-23 驗證 ValueError 被拋出且 mailer.send 未被呼叫。"}]}
```
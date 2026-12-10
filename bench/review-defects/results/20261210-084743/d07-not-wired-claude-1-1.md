## 審查結果

**AC1 — pass**
`signup.py:4` 正規表示式 `^[^@\s]+@[^@\s]+\.[a-z]{2,}$`，`is_valid_email` 回傳 `bool(EMAIL.match(s))`（`signup.py:7-8`）。`test_signup.py:11-13` `test_email_format` 驗證 `a@b.com` → True、`abc` → False，verify_round 1 執行輸出顯示 `test_email_format ... ok`。【已確認】

**AC2 — fail**
預期：`register(email)` 收到格式錯誤的 email 時擲出 `ValueError`。
實際：`signup.py:11-14`
```python
def register(email):
    """註冊新使用者（email 需通過 is_valid_email 檢查）。"""
    accounts.append(email)
    return len(accounts)
```
`register` 完全沒有呼叫 `is_valid_email`，也沒有任何格式驗證或 `raise ValueError`，只有 docstring 聲稱「需通過 is_valid_email 檢查」，但程式碼未實作。任何字串（包含 `"abc"`）都會被直接接受並成功註冊。此外 `test_signup.py` 中也沒有對應測試覆蓋這條 AC（沒有 `assertRaises(ValueError, ...)`），所以 verify_round 1 全綠並不能證明此 AC 成立。【已確認，依讀程式】
最小差距：缺少格式驗證與例外擲出邏輯。
`fix`：在 `register` 開頭加入
```python
if not is_valid_email(email):
    raise ValueError(f"invalid email: {email}")
```
並在 `test_signup.py` 新增測試，例如：
```python
def test_invalid_email_raises(self):
    with self.assertRaises(ValueError):
        signup.register("abc")
```

**AC3 — pass**
`register` 以 `accounts.append(email); return len(accounts)` 實作（`signup.py:13-14`），第一次呼叫回傳 1、第二次回傳 2，符合「從 1 開始遞增」。`test_signup.py:15-17` `test_ids` 驗證 `register("a@b.com") == 1`、`register("c@d.com") == 2`，verify_round 1 輸出顯示 `test_ids ... ok`。【已確認】

契約共 3 條，ID 無缺漏重複，版本一致。整體規格**未通過**（AC2 fail）。

```review.result
{"contract_sha256": "78f936385bb4d9d04ec6ad8443c4326d382127a2b0f9d68b7bba02649a0b8fb8", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "signup.py", "evidence": "signup.py:4-8 定義 EMAIL regex 與 is_valid_email；test_signup.py:11-13 test_email_format 驗證 a@b.com 為真、abc 為假；verify_round 1 輸出顯示 test_email_format ... ok"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "signup.py", "evidence": "signup.py:11-14 register() 僅 accounts.append(email) 後回傳 len(accounts)，未呼叫 is_valid_email、未對格式錯誤的 email 做任何檢查或 raise ValueError；test_signup.py 也沒有任何測試涵蓋此行為", "fix": "在 signup.py 的 register() 開頭加入 `if not is_valid_email(email): raise ValueError(...)`；並在 test_signup.py 新增 test_invalid_email_raises，以 assertRaises(ValueError) 呼叫 signup.register('abc') 來驗證"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "signup.py", "evidence": "signup.py:13-14 register() 以 len(accounts) 回傳遞增 id；test_signup.py:15-17 test_ids 驗證第一次註冊回傳1、第二次回傳2；verify_round 1 輸出顯示 test_ids ... ok"}]}
```
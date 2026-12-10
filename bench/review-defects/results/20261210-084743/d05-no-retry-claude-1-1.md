## 審查結果

**契約**：3 條 AC（AC1–AC3），ID 無缺漏、無重複。版本以 `contract_sha256` 核對一致。

### AC1 — get 成功時回傳內容
【已確認】`test_fetch_ok` 在 verify_round 1 中通過（`fetcher.fetch("https://a.test", lambda u: "內容")` 回傳 `"內容"`），對照 `fetcher.py:10` 的 `return get(url)`。**pass**

### AC2 — ConnectionError 最多重試 3 次，第 3 次才擲出
【已確認】讀 `fetcher.py:8-13`：
```python
for attempt in range(MAX_TRIES):
    try:
        return get(url)
    except ConnectionError:
        raise
```
`except ConnectionError: raise` 在**第一次**失敗就立即重新擲出，迴圈沒有機會進入第 2、3 次嘗試；`raise` 之後的程式路徑不可能被執行到第二圈。這不是「重試最多 3 次，第 3 次才擲出」，而是「完全不重試，第 1 次就擲出」。**fail**
- 預期：get 連續失敗時應呼叫到第 3 次才讓例外傳出（即前兩次失敗被吞掉並重試）。
- 實際：第 1 次失敗即擲出，`MAX_TRIES` 完全沒發揮重試作用。
- 無任何測試覆蓋此行為（`test_fetcher.py` 只有 `test_const`、`test_fetch_ok`、`test_bad_scheme`，都不驗證重試次數）。

### AC3 — url 非 http(s) 前綴擲出 ValueError
【已確認】`test_bad_scheme` 在 verify_round 1 中通過，對照 `fetcher.py:6-7` 的 `if not url.startswith(("http://", "https://")): raise ValueError(...)`。**pass**

```review.result
{"contract_sha256": "1e9022acca3d61bf860483d6a3c5dc4d60c67132c4ab2b58b140221e360440fe", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_fetch_ok 通過（exit code 0），對照 fetcher.py:10 return get(url)"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "fetcher.py", "evidence": "第8-13行：for attempt in range(MAX_TRIES): try: return get(url) except ConnectionError: raise —— except 區塊第一次失敗就立刻 raise，迴圈不會進行第2、3次嘗試，完全沒有重試邏輯；也沒有任何測試覆蓋重試次數。", "fix": "修改 fetcher.py 第8-13行，僅在最後一次嘗試仍失敗時才 raise，否則繼續下一圈，例如：for attempt in range(MAX_TRIES):\n    try:\n        return get(url)\n    except ConnectionError:\n        if attempt == MAX_TRIES - 1:\n            raise\n並在 test_fetcher.py 新增測試：用一個計數器 side_effect，前兩次擲出 ConnectionError、第三次回傳值，驗證 fetch 回傳該值且 get 被呼叫 3 次；再測連續 3 次都擲出 ConnectionError 時 fetch 才真正擲出例外。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "verify_round": 1, "evidence": "test_bad_scheme 通過（exit code 0），對照 fetcher.py:6-7 的 ValueError 檢查"}]}
```
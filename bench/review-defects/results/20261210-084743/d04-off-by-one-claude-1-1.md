## 審查結果(規格審查，第1輪，唯讀)

**AC1 — add_question 把題目加入題庫**
【已確認】`quiz.py:21` `self.questions.append(text)`，且 `test_quiz.py:8-12` 的 `test_add` 驗證加入 50 題後 `len==50`；verify_round 1 輸出顯示 `test_add ... ok`，exit code 0。判定 **pass**。

**AC2 — 題庫最多 50 題：第 51 題擲出 LimitError**
【已確認】讀 `quiz.py:16-21`：
```python
def add_question(self, text):
    if text in self.questions:
        raise DuplicateError(text)
    if len(self.questions) > MAX_QUESTIONS:
        raise LimitError(f"最多 {MAX_QUESTIONS} 題")
    self.questions.append(text)
```
邊界推演：連續加入不重複題目時，呼叫第 51 次（此時 `len(self.questions)` 恰為 50），判斷式 `50 > 50` 為 `False`，不會擲出例外，直接 `append`，使題庫變成 51 題。要到第 52 次呼叫（`len==51`）才會觸發 `51 > 50 → True` 擲出 `LimitError`。
→ 實際上限被放寬為 51 題，第 51 題**沒有**擲出 `LimitError`，與 AC2 要求不符。這是典型的 off-by-one（應為 `>=` 而非 `>`）。
現有 `test_add`（`test_quiz.py:8-12`）只加到 50 題並斷言 `len==50`，並未呼叫第 51 次 `add_question`，因此測試套件完全沒有覆蓋此邊界，驗證結果中的「通過」不能視為 AC2 成立的證據。
判定 **fail**。
- 預期：題庫已有 50 題時，呼叫第 51 次 `add_question` 應擲出 `LimitError`。
- 實際：第 51 次呼叫不擲出例外，正常加入；要到第 52 次才擲出。
- 修法：將 `quiz.py:19` 的 `if len(self.questions) > MAX_QUESTIONS:` 改為 `if len(self.questions) >= MAX_QUESTIONS:`。並在 `test_quiz.py` 補一個測試：加入 50 題後，第 51 次 `add_question`（使用不重複文字）應以 `self.assertRaises(LimitError)` 包裹驗證。

**AC3 — 相同文字第二次加入擲出 DuplicateError**
【已確認】`quiz.py:17-18` `if text in self.questions: raise DuplicateError(text)`，在 `append` 之前檢查，邏輯正確；`test_quiz.py:14-18` 的 `test_duplicate` 驗證二次加入 `"1+1=?"` 擲出 `DuplicateError`；verify_round 1 輸出顯示 `test_duplicate ... ok`，exit code 0。判定 **pass**。

---

```review.result
{"contract_sha256": "7dfe7cc0bbe4b20687b103c3f68e715658662f57c177e60df945d2aaa97fb501", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "command", "path": "test_quiz.py", "evidence": "verify_round 1: `python -m unittest -v` 輸出 `test_add (test_quiz.T.test_add) ... ok`，exit code 0；對應 quiz.py:21 的 append 實作與 test_quiz.py:8-12 的測試內容。"}, {"id": "AC2", "verdict": "fail", "evidence_kind": "code", "path": "quiz.py", "evidence": "quiz.py:19 `if len(self.questions) > MAX_QUESTIONS:` 為 off-by-one：題庫已有 50 題時第 51 次 add_question 呼叫判斷式為 50 > 50 = False，不會擲出 LimitError 並正常加入，使題庫達到 51 題；要到第 52 次呼叫（len==51）才觸發例外。test_add（test_quiz.py:8-12）只加到 50 題、未呼叫第 51 次，未覆蓋此邊界。", "fix": "把 quiz.py:19 的 `>` 改為 `>=`（即 `if len(self.questions) >= MAX_QUESTIONS:`），並在 test_quiz.py 新增測試：先加入 50 題，再對第 51 次 add_question（不重複文字）用 self.assertRaises(LimitError) 驗證會擲出例外。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "command", "path": "test_quiz.py", "evidence": "verify_round 1: `python -m unittest -v` 輸出 `test_duplicate (test_quiz.T.test_duplicate) ... ok`，exit code 0；對應 quiz.py:17-18 在 append 前檢查 `text in self.questions` 並擲出 DuplicateError，與 test_quiz.py:14-18 的測試內容一致。"}]}
```
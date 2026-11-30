客服工單分類，不用任何 LLM 框架。在 classifier.py 實作 `classify(text, backend, max_retries=2) -> dict`：

- 呼叫 `backend.complete(prompt)`（介面見 llm.py），prompt 裡要包含 text 原文。
- 回應必須是一個 JSON 物件：`{"category": "billing" | "bug" | "account" | "other", "urgency": 1 | 2 | 3, "reason": 非空字串}`。
  - 可以接受 JSON 前後有空白，或整段被 ```json … ``` 圍起來。
  - urgency 必須是 int（bool 不算，字串 "2" 不算）；reason 去掉空白後不能是空的。
- 回應不是合法 JSON、不是物件、或欄位不合法 → 重新呼叫；最多重試 max_retries 次（總共最多 1 + max_retries 次呼叫）。
- backend.complete 丟出 TimeoutError 也算一次失敗，照樣重試。
- 全部失敗時回傳 `{"category": "other", "urgency": 2, "reason": "fallback"}`。
- 成功時回傳只含 category、urgency、reason 三個欄位的 dict（模型多給的欄位丟掉）。
- 測試用假的 backend，不要連網。

驗證指令：python -m pytest -q

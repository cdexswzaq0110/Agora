# 0025 · Graphify 沒有金鑰時會自己呼叫 claude CLI

2026-12-14 · 已確認

Graphify 標榜程式碼建圖「本機、無 LLM」。用 `extract --code-only` 確實沒有呼叫模型，但接著 `cluster-only` 替子系統命名時，在沒有 API key 的環境印出「naming communities via the `claude` CLI (claude -p)」。報告記錄的 Token cost 是 41,839 輸入。也就是說，程式碼摘要被送給 Claude，還用掉了訂閱額度，使用者不會察覺。

規則：

- 執行外部工具時一律清空環境，只保留路徑、使用者目錄這類必要變數。
- 並明確關閉它的模型後端（`GRAPHIFY_BACKEND=none`），不能只靠「沒設金鑰」。
- 驗收看報告的 Token cost：修正後為 0 輸入、0 輸出。

回歸檢查：`uv run --locked scripts/tools.py check` 的 Graphify 行；`vscode/lib/local-tools.js` 的 `graph()`。

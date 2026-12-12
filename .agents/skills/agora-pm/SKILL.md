---
name: agora-pm
description: 從 Agora 的階段紀錄生成非技術 PM 驗收說明，保留證據與風險。
---

在原生對話先執行 `node .agora/agent.cjs HOST pm`，以目前主機 codex 或 claude 代入 HOST，沿用相同的 --name 和 --demo。舊版可使用 `/pm` 輸出或指定的 run.json。只讀 approved、draft、build 和 applied，忽略已過期版本。用繁體中文列出使用者能做什麼、已決定事項、仍待確認的取捨、驗收步驟與預期結果。逐條列來源版本與實測證據。沒有執行紀錄的項目標「待驗證」，模擬結果明標「模擬」。不得修改工程師版或改變核准狀態。

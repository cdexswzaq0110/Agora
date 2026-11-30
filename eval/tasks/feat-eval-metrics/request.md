幫 RAG 系統做評估工具（只用標準函式庫）。

metrics.py：
- `hit_at_k(ranked, gold, k) -> float`：ranked[i] 是第 i 題檢索到的文件 id 清單（依排名），gold[i] 是正確的 id；回傳「gold[i] 出現在 ranked[i] 前 k 名」的題目比例。
- `mrr(ranked, gold) -> float`：每題取 1 / gold 的排名（從 1 起算），不在清單裡算 0，再取平均。
- `refusal_accuracy(pred_refused, should_refuse) -> float`：兩個 bool list，相同的比例。
- 共同規則：輸入是空 list 時回傳 0.0；兩個 list 長度不同時 raise ValueError；hit_at_k 的 k < 1 時 raise ValueError。

run_eval.py（命令列）：`python run_eval.py <資料.jsonl> [--k K]`（K 預設 1）
- 每一行是 `{"ranked": [...], "gold": "id 或 null", "refused": bool, "should_refuse": bool}`；空白行略過。
- hit@K 與 mrr 只算 gold 不是 null 的題目；refusal_accuracy 算全部題目。
- 印出一個 JSON 物件到 stdout：`{"n": 總題數, "hit@K": …, "mrr": …, "refusal_accuracy": …}`，鍵名裡的 K 換成實際數字（例如 "hit@3"），數值四捨五入到小數 4 位；結束碼 0。

驗證指令：python -m pytest -q

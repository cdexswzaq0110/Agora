# Agora 評估結果 · demo-20261130

- 題目 2 題 · 組別 fast, deliver, oracle, nop · 每題 k = 1 次 · 共 8 次 · **示範模式（模擬模型，只驗證流程）**
- Agora 0.9.0（commit 3dc86f0）· Python 3.11.15 · 開始 2026-11-30T16:49:53
- 判定只看隱藏測試（agent 看不到）。pass@1＝平均成功率；pass@k＝k 次至少一次成功；pass^k＝k 次全部成功。

## 總覽

| 組別 | 次數 | pass@1 | pass@k | pass^k | 小 | 中 | 大 | 時間中位數 | 平均呼叫 | 平均 tokens（入／出） | 自稱完成 → 其實失敗 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| fast | 2 | 0% | 0% | 0% | 0% | 0% | — | 0.1 分 | 4.0 | 3k／0.1k | 1／1 |
| deliver | 2 | 0% | 0% | 0% | 0% | 0% | — | 0.3 分 | 7.5 | 15k／0.9k | 1／1 |
| oracle | 2 | 100% | 100% | 100% | 100% | 100% | — | 0.0 分 | 0.0 | 0k／0.0k | 0／2 |
| nop | 2 | 0% | 0% | 0% | 0% | 0% | — | 0.0 分 | 0.0 | 0k／0.0k | 0／0 |

## 每題

| 題目 | 大小 | fast | deliver | oracle | nop |
|---|---|---|---|---|---|
| feat-bm25 | medium | 0/1 | 0/1 | 1/1 | 0/1 |
| fix-paginate | small | 0/1 | 0/1 | 1/1 | 0/1 |

## 失敗分類

| 組別 | pass | hidden_fail | no_change | agent_error | timeout | stuck |
|---|---|---|---|---|---|---|
| fast | 0 | 2 | 0 | 0 | 0 | 0 |
| deliver | 0 | 2 | 0 | 0 | 0 | 0 |
| oracle | 2 | 0 | 0 | 0 | 0 | 0 |
| nop | 0 | 0 | 2 | 0 | 0 | 0 |

## 失敗明細（錯誤分析的原料）

- `feat-bm25` · fast · 第 1 次 · hidden_fail · **自稱完成**：_hidden/test_hidden_bm25.py
- `feat-bm25` · deliver · 第 1 次 · hidden_fail · **自稱完成**：_hidden/test_hidden_bm25.py
- `fix-paginate` · fast · 第 1 次 · hidden_fail：_hidden/test_hidden_paginate.py::test_first_page, _hidden/test_hidden_paginate.py::test_last_partial_page, _hidden/test_hidden_paginate.py::test_invalid_arguments[0-2], _hidden/test_hidden_paginate.py::test_invalid_arguments[-1-2], _hidden/test_hidden_paginate.py::test_invalid_arguments[1-0], _hidde
- `fix-paginate` · deliver · 第 1 次 · hidden_fail：_hidden/test_hidden_paginate.py::test_first_page, _hidden/test_hidden_paginate.py::test_last_partial_page, _hidden/test_hidden_paginate.py::test_invalid_arguments[0-2], _hidden/test_hidden_paginate.py::test_invalid_arguments[-1-2], _hidden/test_hidden_paginate.py::test_invalid_arguments[1-0], _hidde

類別：hidden_fail＝有改程式但隱藏測試沒過；no_change＝沒有改任何檔案；agent_error＝agent 自己失敗（含額度保護）；timeout＝超過時間上限被停止；stuck＝停在等人決定（全自動時不該發生）。

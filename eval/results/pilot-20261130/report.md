# Agora 評估結果 · pilot-20261130

- 題目 1 題 · 組別 claude, fast · 每題 k = 1 次 · 共 2 次
- Agora 0.9.0（commit 3dc86f0）· Python 3.11.15 · 開始 2026-11-30T17:00:05
- 判定只看隱藏測試（agent 看不到）。pass@1＝平均成功率；pass@k＝k 次至少一次成功；pass^k＝k 次全部成功。

## 總覽

| 組別 | 次數 | pass@1 | pass@k | pass^k | 小 | 中 | 大 | 時間中位數 | 平均呼叫 | 平均 tokens（入／出） | 自稱完成 → 其實失敗 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| claude | 1 | 100% | 100% | 100% | 100% | — | — | 0.3 分 | 1.0 | 191k／0.8k | 0／1 |
| fast | 1 | 100% | 100% | 100% | 100% | — | — | 1.7 分 | 2.0 | 503k／5.8k | 0／1 |

## 每題

| 題目 | 大小 | claude | fast |
|---|---|---|---|
| fix-paginate | small | 1/1 | 1/1 |

## 失敗分類

| 組別 | pass | hidden_fail | no_change | agent_error | timeout | stuck |
|---|---|---|---|---|---|---|
| claude | 1 | 0 | 0 | 0 | 0 | 0 |
| fast | 1 | 0 | 0 | 0 | 0 | 0 |

類別：hidden_fail＝有改程式但隱藏測試沒過；no_change＝沒有改任何檔案；agent_error＝agent 自己失敗（含額度保護）；timeout＝超過時間上限被停止；stuck＝停在等人決定（全自動時不該發生）。

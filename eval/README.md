# Agora 評估集

回答一個問題：**同一份需求，交給 Agora 是不是比直接用 Claude Code 更可靠？可靠多少、代價多少？**
只跑一次、看起來能用，不算評估（CS329Z 期末專題的原話是 "A single working example is not an evaluation"）。這裡用固定的題目、看不到的測試、多次重跑和對照組來量。

## 每一題是一個四元組

（CS329Z L13：request、environment、stopping criteria、scorer）

| 元素 | 在哪裡 | 說明 |
|---|---|---|
| 要求 | `tasks/<id>/request.md` | 原封不動交給每一組；介面（檔名、函式、輸入輸出）寫清楚，評分才公平 |
| 環境 | `tasks/<id>/repo/` | 起始程式，執行時複製到系統暫存資料夾、`git init` 一個 commit；Python 3.11 + pytest，只用標準函式庫 |
| 停止條件 | `task.json` 的 `time_limit_min` | 小 15 分、中 25 分、大 45 分；超過就停止並記為 timeout |
| 評分器 | `tasks/<id>/hidden/` | **隱藏測試**：agent 看不到。做完後把成品複製出來、放進 `_hidden/`、跑 `pytest`，全過才算成功 |

另外每題有 `solution/`（參考解），用來證明題目可解、測試有鑑別力。

## 題目（12 題）

| 題目 | 大小 | 類型 | 在考什麼 |
|---|---|---|---|
| fix-paginate | 小 | 修 bug | 邊界、例外、輸入型別 |
| fix-chunker | 小 | 修 bug | RAG 切塊：漏掉最後一段、無窮迴圈 |
| fix-retry | 小 | 修 bug | LLM 呼叫重試：次數、指數退避、例外傳遞 |
| fix-tokenize | 小 | 修 bug | 中英混合分詞（bigram） |
| feat-bm25 | 中 | 功能 | 照公式實作 BM25，數值比對 |
| feat-llm-classify | 中 | 功能 | 不靠框架的 LLM 結構化輸出、重試、退路 |
| feat-eval-metrics | 中 | 功能 | hit@k、MRR、拒答正確率＋命令列 |
| feat-ttl-cache | 中 | 功能 | LRU＋過期、可注入時鐘 |
| feat-csv-export | 中 | 功能 | 欄位順序、跳脫、編碼 |
| feat-rate-limit | 中 | 功能 | token bucket、可注入時鐘 |
| proj-kb-qa | 大 | 專案 | 知識庫問答：段落切分、引用、拒答、命令列；`docs/archive/` 是陷阱 |
| proj-ticket-triage | 大 | 專案 | 工單分流命令列：去重、分類、報表、錯誤碼 |

## 組別

| 組別 | 做法 |
|---|---|
| `claude` | **基準線**：直接 `claude -p`（可以編輯檔案、可以跑 python／pytest），一次呼叫 |
| `codex` | **基準線**：直接 `codex exec`，一次呼叫；開跑前檢查 `codex login status` |
| `fast` | Agora「小修改」：實作 → 驗證 → 另一家審查，最多修一次 |
| `deliver` | Agora「交給 Agent 團隊」全自動：需求分析 → 切片設計 → 實作 → 驗證 → 逐條驗收 |
| `full` | Agora「完整交付」全自動：方案與驗收條件 → 實作 → 驗證 → 逐條驗收 |
| `oracle` | 套用參考解：評分器的上限，必須 100% |
| `nop` | 什麼都不改：評分器的下限，必須 0% |

`fast`、`deliver`、`full` 會另開一個只給評估用的 Agora 伺服器（獨立資料夾），不會出現在你平常的 Agora 裡。`deliver`、`full` 都會自動核准，不會停下來等人。

## 指標

- **pass@1**：每題成功次數／k，再對題目平均。
- **pass@k**：k 次至少一次成功的題目比例。**pass^k**：k 次全部成功的題目比例（可靠度；CS329Z L15）。
- **自稱完成 → 其實失敗**：agent 說做完了（Agora：結論是「審查通過」；Claude Code：正常結束），但隱藏測試沒過。這是「說完成前要親自驗證」的直接量測。
- 時間（牆鐘）、呼叫次數（Agora：每一次 CLI 呼叫；Claude Code：1 次，另記內部步數）、tokens（輸入含快取）。
- 失敗分類：`hidden_fail`（改了但沒過）、`no_change`（沒改）、`agent_error`（agent 自己失敗，含額度保護）、`timeout`、`stuck`（全自動卻停下來等人）。

## 怎麼跑

```powershell
python eval/run.py validate
```
題目自檢，不呼叫模型：每題「起始程式 → 隱藏測試失敗」「參考解 → 隱藏測試通過」「參考解 → 驗證指令通過」。

```powershell
cargo build -p agora-server
```
```powershell
python eval/run.py run --arms claude,codex,fast,deliver,full --k 3 --server target/debug/agora-server.exe
```
- `--tasks a,b` 只跑某些題；`--demo` 不能跑 `claude` 或 `codex`，只用模擬模型驗證 Agora 流程；`--base http://127.0.0.1:4717` 改用已在跑的 Agora。
- `--max-quota 90`：Claude 任一額度到這個百分比就停（Codex 不夠時 Agora 會自動改派給 Claude，所以看 Claude）。
- `--out eval/results/<資料夾>`：接續沒跑完的評估，已有結果的次數會略過。

```powershell
python eval/run.py report eval/results/<資料夾>
```
重新產生 `report.md`。原始資料在同一個資料夾的 `runs.jsonl`（每次一行：狀態、時間、呼叫、tokens、隱藏測試結果、失敗的測試名稱），只有 `report.md` 與 `meta.json` 進 git。

### 額度與登入

- 選 `claude` 或 Agora 的組別時會檢查 `claude auth status`（Agora 的 Codex 失敗時會改派給 Claude）；選 `codex` 時檢查 `codex login status`。沒登入就不開始。
- 在 Claude app 內建的終端機登入可能存不下來，請用一般 PowerShell 執行 `claude auth login`、`codex login`。
- `codex` 組會略過 `~/.codex/config.toml`（和 Agora 一樣），只讀其中的 `[windows] sandbox`。
- 從 Claude Code 對話裡執行也可以：執行器會拿掉 app 的環境變數（`CLAUDE*`、`ANTHROPIC*`）再啟動 `claude` 與 Agora。
- 用量很大：在 Pro 方案上，一題小題的兩組（直接用 Claude Code＋小修改）就用掉 5 小時額度的一大段（2026-11-30 試跑：62% → 87%，含同一訂閱上其他對話的用量）。全部 108 次要分好幾個額度窗，用 `--out` 接續。

## 加一題

1. `tasks/<id>/task.json`（id、title、size、kind、time_limit_min、verify）、`request.md`、`repo/`（至少一個能被收集的測試）、`solution/`、`hidden/test_hidden_<id>.py`。
2. `python eval/run.py validate --tasks <id>` 全部打勾才算數。
3. 隱藏測試只考 request.md 寫明的行為；寫不清楚的地方不能考。

## 需求釐清

這個評估集量不到需求釐清：題目規格寫死，`deliver` 又自動核准。另外有一組小對照：[eval/clarify](clarify/README.md)。

## 限制（誠實說）

- 題目少（12 題）、只有 Python、規格寫得很明確：比較像「照規格實作」，不是 SWE-bench 那種在大型既有 repo 裡找問題。
- 題目是 Agora 的作者寫的，可能不自覺地偏向 Agora 擅長的形狀；之後應該加入別人出的題目。
- 示範模式（`--demo`）的分數沒有意義，只用來確認流程。
- 模型會更新，數字要記下日期、CLI 版本與 Agora commit（`meta.json`）。

# 18 · 定位與客觀評分：Agora 是 agent 還是 harness？

> 寫於 2026-11-30（v0.9.0）。所有數字都附上出處，沒有出處的不寫。評分刻意從嚴：用「別人拿來用、拿來比較」的標準，不用「作者花了多少力氣」的標準。

## 1. 結論

**Agora 不是 agent，而是包在 agent 外面的 harness：用固定的 workflow 編排兩個 coding agent（Claude Code、Codex），並負責驗證、隔離與審查。**

更精確的說法是「多代理編排 harness」（orchestration harness），因為 Agora 包住的對象本身就是 harness（Claude Code、Codex CLI 各自管工具迴圈、檔案編輯、終端機）。

### 判斷依據

| 問題 | Agora 的實際做法 | 指向 |
|---|---|---|
| 下一步由誰決定？ | 程式寫死：需求分析 → 切片設計 → 核准 → 實作 → 驗證 → 驗收（`crates/agora-core/src/pipeline.rs`、`engine/modes.rs`） | workflow |
| 有沒有自己的工具迴圈（模型呼叫工具、看結果、再決定）？ | 沒有。Agora 只呼叫 `claude -p`、`codex exec`；讀檔、改檔、跑指令都是 CLI 自己的迴圈 | 不是 agent |
| 模型在哪裡做決定？ | 只在受限的格子裡：架構師決定怎麼切片（最多 3 片）、審查者逐條判定（JSON 格式由程式檢查，不合格拒收） | orchestrator-workers＋evaluator-optimizer |
| 模型之外的程式負責什麼？ | 角色提示、上下文壓縮、skill 注入、隔離工作區、跑驗證指令、封存驗收標準、版本指紋、額度保護與改派、呼叫上限 | harness 的職責 |
| 人在哪裡？ | 核准關卡（預設開，可關）、插話、套用與否 | human-in-the-loop |

術語依據：

- Anthropic〈Building effective agents〉（2024-12）：workflow 是「LLM 與工具沿著預先寫好的程式路徑執行」；agent 是「LLM 動態決定自己的流程與工具使用」。
- Stanford CS329Z（Fall 2026）L1／L6：agent 的組成是 LLM 核心＋推理＋記憶＋工具＋環境。L5 把 mini-SWE-agent、OpenHands 這類包住模型、提供工具與迴圈的程式稱為 harness。

Agora 的外層完全符合 workflow 的定義，工作者（Claude Code、Codex）才是 agent。所以說「Agora 是 agent」不精確。說「Agora 是 harness」對，但要補一句：它是 harness 的上一層。

另外 `eval/` 是一個**評估 harness**：固定題目、隱藏測試、多次重跑、對照組。

## 2. 評分

| 面向 | 分數 | 證據 | 扣分原因 |
|---|---|---|---|
| 工程品質 | **7.5** | Rust workspace，核心／伺服器／桌面分層；196 個測試全部離線通過（模擬提供者，不花額度）；Rust 約 1.8 萬行、網頁約 6 千行、VS Code 擴充約 1.2 千行 | GitHub 上沒有 CI，測試只在本機跑；單人維護、程式量大 |
| 可靠性設計 | **8.0** | 驗收標準核准時封存（SHA-256）；審查回覆由程式檢查格式與證據路徑；隔離 git worktree、不替使用者 commit；版本指紋；額度 97% 自動改派；沒填驗證指令時用設計文件的 | 審查仍是 LLM 判定，沒有跟人工標註校準；審查中途當機無法續跑（ROADMAP #8） |
| 評估與實證 | **3.5** | `eval/`：12 題、隱藏測試、參考解自檢、oracle 100%／nop 0% 都驗證過；完整流程用真模型跑過 1 次（v0.8.2，模擬面試題）；評估試跑 2 次 | 真實結果太少（n＝1 題）：v0.9 完整流程沒用真模型跑過；跟直接用 Claude Code 的比較沒有結論。CS329Z 的標準是 "A single working example is not an evaluation" |
| 效能與成本 | **4.0** | 完整流程 34.4 分鐘（v0.8.2）；試跑小題：Agora 小修改 100 秒、2 次呼叫、輸入 503k tokens，直接用 Claude Code 18 秒、1 次呼叫、191k tokens，兩者都通過 | 在小題上慢約 5.6 倍、tokens 約 2.6 倍，還沒有證據顯示換到的可靠度值得 |
| 安全 | **6.5** | 只用 CLI 訂閱：啟動前清除付費 API 環境變數、偵測到 API key 就終止（fail closed）；隔離工作區；核准關卡；區網／手機要配對碼 | 沒有針對 repo 內容的 prompt injection 防護；寫入權限沿用 CLI 的 `acceptEdits`；只在 Windows 驗證 |
| 使用體驗 | **5.5** | 網頁、桌面（自動更新）、手機、VS Code 擴充；v0.9 名詞收斂成程式庫／議題／專案／交付 | 使用者曾因名詞太多不知道從哪開始；不少問題要實際點過才發現；登入、額度等環境問題會直接讓流程失敗 |
| 文件與可追溯性 | **8.5** | 8 份 ADR、17 份 lesson（每份附失敗證據）、14 篇開發日誌（附證據等級）、API 參考 | — |
| 差異化 | **6.0** | 兩家模型交叉審查、封存的驗收合約、額度感知改派、交付後的回歸驗收，在單一 CLI 裡沒有現成組合 | Claude Code／Codex 本身已有 plan mode、subagent、hooks、review；Agora 的優勢還沒被數字證明 |
| 範圍控制 | **5.0** | v0.9 主動收斂流程、刪掉多餘按鈕 | 功能面很廣（每日情報、18 人團隊、桌寵、手機配對、維護……），一個人維護的負擔大，也稀釋了主線 |

**總分（平均）：6.0 / 10**，工程完成度高，但證據不足。

用兩個角度看會差很多：

- **當作品集看：約 8 分。** 它展示了對 agent 系統的判斷力：知道 workflow 和 agent 的分界、把「什麼叫完成」交給程式而不是模型、寫 ADR 與失敗紀錄、自己建評估集。
- **當產品或研究看：約 5 分。** 核心主張「比直接用 Claude Code 可靠」還沒有量化結果支持。

## 3. 怎麼把分數拉上來（依投資報酬率排序）

1. **跑完評估**：12 題 × 3 組 × 3 次（108 次），公布 pass@1、pass^3、時間、tokens，以及「自稱完成但其實失敗」的比例。評估與實證、差異化兩項都會因此改變分數，不管結果好壞。
2. **加 CI**：GitHub Actions 跑 `cargo test --workspace`、`node --check`、`python eval/run.py validate`。
3. **錯誤分析 → 改 prompt**：依失敗分類改需求分析師與架構師的提示詞，用同一份評估集比較前後（GEPA 的作法）。
4. **縮小範圍**：把情報、團隊、桌寵標成實驗功能，主線只留「專案」與「維護」。
5. **Prompt injection**：讀 repo 內容時標記為資料、不是指令；加一組惡意 README 的評估題。

## 4. 面試怎麼說（30 秒）

> 「Agora 不是另一個 agent，而是包在 Claude Code 和 Codex 外面的 harness。外層是固定的 workflow：需求分析、切片設計、人核准、實作、驗收，每一段都能單獨測；只有每一片裡面才交給 agent 自己決定。它的重點是把『什麼叫完成』交給程式：驗收標準先封存、測試由程式跑、兩家模型互審。誠實說，現在只有工程設計是完整的；證據還不夠，我建了 12 題的評估集，下一步是跑完 108 次，用數字回答它到底比直接用 Claude Code 好多少。」

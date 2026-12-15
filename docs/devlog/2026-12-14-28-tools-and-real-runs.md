# 2026-12-14 · 工具實際接上、登入自動化、兩種主責的真實模型驗收

## 做了什麼

| 需求 | 做法（程式／文件） | 驗收方式 |
|---|---|---|
| CLI 登入過期自己處理 | `vscode/lib/login.js`：開始前檢查兩家 CLI，呼叫失敗時辨識過期訊息，自動開視窗跑 `claude auth login`／`codex login`，你只按登入 | harness.mjs 斷言辨識與訊息；實際以 terminal 跑 `claude auth login` 成功 |
| DevOps 安全測試 | roles.json 加 Security Test 交付物；`validate()` 缺 SQL、XSS、command injection 任一類就退件 | harness.mjs 兩個退件案例 |
| Karpathy skills | 鎖定 commit 與 SHA-256，注入 Dev 草稿與實作提示；被竄改的檔案拒絕載入 | harness.mjs 竄改測試；`tools.py check` |
| Agent Skills | 11 個角色各注入一個技能的 Overview、Red Flags、Verification；全部先過 SkillSpector，4 個被拒（見 [工具文件](../v1-tools.md)） | `tools.py install` 退出碼 0；harness.mjs 驗每個角色有對應技能且不超過 2,600 字 |
| Graphify | 設計與 Dev 角色草稿前建本機程式碼地圖；強制 `GRAPHIFY_BACKEND=none`（[教訓 0025](../lessons/0025-graphify-called-claude-silently.md)）；沒有程式碼的新專案略過 | Agora 本身 3,902 節點、13.8 秒、Token cost 0 |
| OmniRoute | `tools.py router` 開它的儀表板；額度用完的錯誤會提示 | harness.mjs 斷言提示；`tools.py check` 印出 3.8.55 |
| Ponytail 省多少 | A/B：同一題 Sonnet 5.5 各 3 次，只計同時交出函式與測試的回覆 | 輸出 token 中位數 2,023 → 1,196（−40.9%）；第一次量到的 −95.7% 是 cmd 截斷提示的假數字（[教訓 0026](../lessons/0026-cmd-cut-multiline-prompt.md)） |
| 修訂不收斂 | `converge()`：同一角色連續被擋 3 輪就提示改修上游；被擋後的修訂意見附「優先刪減機制」 | harness.mjs 斷言；真實流程中實際觸發（見下） |

## 真實模型驗收：`node eval/v1_real.mjs gpt|claude`

用一次性的資料夾與 Git 專案、真的訂閱 CLI，從需求跑完 11 站。題目是「訂單取消退款不可重複」，要求逾時、重試、冪等與待對帳。驅動程式扮演工程師：每站選推薦方案，被擋時把高異議交回修訂，審查失敗時重審一次。原始紀錄寫在本機 `eval/results/v1-real/`（.gitignore 排除，不進版控），本頁數字取自其中。

### GPT 主責、Claude 審查：11 站全部核准

| 站 | 模型 | 審查 | 異議 | 修訂 | 秒 |
|---|---|---|---|---|---|
| pm | gpt-6.1-sol | — | — | 1（自標阻斷） | 146 |
| plan | gpt-6.3-astra | — | — | 0 | 179 |
| ux | gpt-6.1-sol | — | — | 0 | 75 |
| sa | gpt-6.2-sol | — | — | 0 | 86 |
| arch | gpt-6.2-sol | 通過 | 2 medium、2 low | 0 | 132 |
| sd | gpt-6.2-sol | 通過 | 4 medium、4 low | 0 | 182 |
| dba | gpt-6.2-sol | 通過 | 2 medium、3 low | 0 | 138 |
| dev | gpt-6.2-sol | — | — | 0 | 66 |
| qa | gpt-6.2-sol | 失敗（Claude 額度） | — | 0 | 345 |
| ops | gpt-6.2-sol | — | — | 0 | 98 |
| final | gpt-6.3-astra | 第一次失敗，額度恢復後重審通過 | 1 medium、4 low | 0 | 132＋64 |

- 實作：隔離 worktree 由 gpt-6.2-sol 撰寫、Claude Opus 審查，判定 approved。10 個檔案、新增 540 行，`pytest` 23 passed in 1.85s。
- 24 次模型呼叫（上限 36），6.3-astra 只用在 plan 與 final。
- 約 27 分鐘。中途 Claude 5 小時額度到 97%，Agora 的額度保護擋下審查，final 因審查失敗不能核准；額度恢復後用 `rereview` 重審通過。這正是設計要的行為：審查沒做完就不放行。QA 審查是選擇性的，失敗後沒有重跑。

### Claude 主責、GPT 審查：停在 Architect

- pm（Sonnet 47 秒）、plan（Opus high 174 秒）、ux（Sonnet 28 秒）、sa（Opus 141 秒）核准。
- Architect 由 Opus 撰寫、gpt-6.2-sol 審查，連續 7 輪都有 3～5 個高嚴重度異議，而且每輪幾乎是新的一批。驅動程式照 `converge()` 的建議退回 SA，縮小成單一 SQLite 交易加唯一鍵；新的 SA 核准後，Architect 又被擋 4 輪，第 3 輪後 `converge()` 再次提示。前後共 11 輪、約 55 分鐘。
- 最後幾輪的異議是具體錯誤，不是吹毛求疵：時序圖的條件式 UPDATE 漏了 `order_id`、守衛漏寫 `updated_at`、例外分支順序會讓逾時被通用分支先接住。Opus 的 Architect 文件約 2 萬字，細節越多錯誤面越大。
- 對照：同一題 GPT 寫的 Architect 一次就通過 Claude 審查。目前無法區分是 Opus 草稿較易出錯，還是 gpt-6.2-sol 審查較嚴，n=1。
- 停止原因：GPT 每週額度已用 92%，繼續修訂會吃掉使用者這週剩下的 GPT 額度。

## 證據

- `node vscode/test/harness.mjs` 4 組通過、`node vscode/test/native.mjs` 3 組通過、`node scripts/check-web.mjs` 通過。
- `cargo test --workspace` 264 項通過（本輪沒有改 Rust 邏輯，只改 mock 文字）。
- `uv run --locked scripts/tools.py install` 退出碼 0；`check` 列出 FreeLLMAPI、Agent Reach 1.6.1、agent-memory、karpathy、agent-skills、Graphify、OmniRoute 3.8.55。

## 沒有驗證

- Claude 主責沒有跑完 11 站，實作、QA、DevOps、final 沒有真實資料。
- OmniRoute 只驗證安裝與版本，沒有連接任何供應商，因為需要你自己的帳號與金鑰。
- Ponytail 的 −40.9% 只有一個題目、n=3。

## 2026-12-15 補充：審查標準校準

依教訓 0028 改了審查規則：high 要逐字引用原文、缺依據自動降為 medium，修訂稿對照上一輪 high 審，受審草稿限 12,000 字，審查者看 18,000 字，頂層圖一起送審。

接續卡住的 Claude 主責紀錄，只重跑 Architect 3 輪（Opus 撰寫、gpt-6.2-sol 審查）：high 由校準前的 3 個降到 1、1、2 個，上一輪的 high 每次都確認已解決；剩下的 high 都是修訂新加的機制帶來的。Architect 仍未通過。花了 3 次 GPT 審查，GPT 每週額度從 92% 到 93%。原始資料在 `eval/results/v1-real/arch-recheck-claude-1.json`、`-2.json`（不進版控）。

## 2026-12-15 補充：在上一版上修訂，Architect 通過

被擋後的修訂 brief 改成附上一版草稿，只改異議指到的段落（教訓 0029）。同一份 Claude 主責紀錄再跑 2 輪：第 1 輪 high 剩 1 個，第 2 輪 0 個 high，GPT 審查通過，Architect 核准。第 2 輪時已用完 36 次呼叫上限，補跑的 1 次審查超出上限，紀錄上標明。Claude 主責的 SD 之後 6 站還沒跑，要開新的紀錄，等 GPT 每週額度重置。設計前先問過 Codex gpt-6.3-astra；它建議 Sonnet 主力的改法等這次驗證完再做。

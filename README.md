<div align="center">

<img src="web/icon.svg" alt="Agora" width="96">

# Agora

**One question. Two minds. Clear answers.**

包在 **Claude Code** 與 **Codex** 外面的 coding agent harness：需求分析 → 切片設計 → 你核准 → 實作與測試 → 逐條驗收。
桌面 exe、網頁、手機是同一套介面；**只用你自己的 CLI 訂閱額度，絕不使用付費 API key。**

</div>

---

## Agora 是什麼

**Agora 不是另一個 agent，而是包在 agent 外面的 harness。** 外層是程式寫死的 workflow，每一段都能單獨測試；工作者是 Claude Code 與 Codex 這兩個 coding agent，只有在每一片實作裡面，才由它們自己決定讀哪些檔、改幾次。

Agora 負責模型之外的事：

- 決定誰做什麼：Claude 分析與實作，Codex 設計與審查。
- 把「什麼叫完成」交給程式：驗收標準核准時封存，測試由程式執行，審查回覆格式不對就拒收。
- 隔離：在 git worktree 裡寫，你按「套用」才進資料夾，Agora 不替你 commit。
- 管額度：只用 CLI 訂閱，不用 API key；額度到 97% 自動改派給另一家。

定位與評分的完整說明（含證據與扣分原因）：[技術說明 18 · 定位與客觀評分](docs/tech/18-positioning-and-assessment.md)。

## 五分鐘上手

1. 安裝：到 [Releases](https://github.com/cdexswzaq0110/Agora/releases) 下載 `Agora_<版本>_x64-setup.exe`（之後會自動更新），或見下方[快速開始](#快速開始)自己編譯。
2. 從一般的 PowerShell 登入兩個 CLI（用**訂閱帳號**）：`claude auth login`、`codex login`；用 `claude auth status` 確認 `"loggedIn": true`。
3. 打開 Agora，首頁就是「新專案」：
   - 選資料夾（或「其他資料夾…」貼路徑；必須是有一個 commit 的 git repo，沒有對應的程式庫會自動建立）。
   - 寫「做完長什麼樣」：要做什麼、怎麼算完成。
   - 按 **交給 Agent 團隊**：需求分析與設計文件好了會停下來等你核准（取消勾選「核准後才實作」就全自動）。很小、很明確的改動按 **小修改**。
4. 做完後看 diff，按「套用」；交付紀錄會寫進 `docs/agora/`，之後的回歸驗收與維護從「維護」頁開始。

開工前只問一句：**「做完長什麼樣，我講得出來嗎？」** 講得出來而且很小 → 小修改；講得出來 → 專案；講不出來 → 先寫成**議題**，請 Claude 和 Codex 討論出驗收標準，再轉成專案。

也可以在 VS Code 裡用（[`vscode/`](vscode/README.md)），或用手機連線。

## 亮點（附證據）

| 亮點 | 證據 |
|---|---|
| 驗收標準先封存，再實作 | 核准時把 AC1…n 封存（SHA-256），之後逐條驗收；[ADR-0003](docs/adr/0003-workshop-approval-gate.md)、[ADR-0006](docs/adr/0006-delivery-pipeline.md) |
| 完成由程式判定 | 每一片後自動跑驗證指令；審查回覆是 JSON，證據路徑不存在就拒收並說明原因；[技術說明 15](docs/tech/15-review-and-skills.md) |
| 兩家模型互審 | 實作者與審查者預設是不同家（Claude 寫、Codex 審） |
| 真實模型跑過完整流程 | 2026-11-30 用一道模擬面試題（知識庫問答服務）測試：34.4 分鐘、54 個測試通過、題目要求的評估 hit@1 1.00、拒答正確率 1.00；[開發日誌 v0.8.2](docs/devlog/2026-11-30-11-v0.8.2.md) |
| 自己的評估集 | 12 題、隱藏測試、參考解自檢、oracle／nop 檢查評分器，對照直接用 Claude Code；[eval/](eval/README.md) |
| 只用訂閱，不用 API key | 啟動前清除付費 API 環境變數，偵測到 API key 就終止；[ADR-0001](docs/adr/0001-cli-only-never-paid-api.md) |
| 交付之後還能維護 | 交付紀錄、回歸驗收、漂移與影響分析；[ADR-0008](docs/adr/0008-maintenance-after-delivery.md) |
| 196 個測試離線通過 | `cargo test --workspace`，用模擬模型，不花額度 |

## 限制（誠實說）

- 證據還不夠：完整流程只用真模型跑過 1 次；評估集的真實結果只有 1 題，還不能說 Agora 比直接用 Claude Code 好多少。
- 比較慢：小題上，小修改比直接用 Claude Code 慢約 5.6 倍（100 秒 vs 18 秒），兩者都通過。
- 只支援 Claude Code 與 Codex，只在 Windows 驗證過；GitHub 上還沒有 CI。

## v0.9 重點：只剩四個名詞

| 名詞 | 一句話 |
|---|---|
| **程式庫** | 一個資料夾（git repo）。Agora 在這裡工作，不替你 commit。 |
| **議題** | 一個想法，還說不出「做完長什麼樣」。記下來、請 Claude 和 Codex 討論，想清楚了就**轉成專案**。 |
| **專案** | 講得出「做完長什麼樣」的工作，**交給 Agent 團隊**：需求分析 → 垂直切片設計 → 你核准（可關）→ 每片實作並跑測試 → 逐條驗收 → 你套用。 |
| **交付** | 專案套用後留下的紀錄；回歸驗收、維護都從這裡開始。 |

捷徑：**小修改**（很小、很明確的改動：直接實作 → 測試 → 審查，不寫文件、不停下來）。

開工前只問一句：**「做完長什麼樣，你現在講得出來嗎？」** 講得出來而且很小 → 小修改；講得出來 → 專案；講不出來 → 議題。

- 首頁就是「新專案」：填資料夾路徑（沒有對應的程式庫會自動建立）、寫做完長什麼樣、按「交給 Agent 團隊」。驗證指令沒填就用架構師在文件裡寫的。
- 架構師用**垂直切片**拆任務（最多 3 片，每片自帶測試、可單獨驗證，不准有只寫測試的任務）；需求分析師先檢查環境，只用已安裝的套件。
- 討論、辯論、圓桌、工作坊、範本收進「進階」；18 人的專案團隊在議題頁的「深入規劃」。
- **評估集**（[eval/](eval/README.md)）：12 題、隱藏測試、pass@k／pass^k，對照直接用 Claude Code。
- 設計與取捨：[docs/design/2026-11-30-simplify](docs/design/2026-11-30-simplify/README.md)（從 claude-Godzilla-z 與 AI Agent 課程蒸餾的原則）。

## v0.8 重點：交付之後的維護

- **交付紀錄**：按「套用」時，Agora 把這次交付記下來並寫進程式庫的 `docs/agora/<專案>/delivery.json` 與 `docs/agora/INDEX.md`：基準 commit、改過的檔案（含內容指紋）、每條驗收條件對應的任務、檔案、最近一次判定與證據。
- **「維護」頁**：健康狀態（條件通過幾條、哪些失敗或沒有證據、哪些檔案在交付後被改過）、維護待辦、依功能線分組的交付、影響分析（改這個檔案要重驗哪些條件）。
- **交給 Agora**：待辦按一下就開工，自動帶入原交付的需求、條件與檔案；修正走快速修改（先寫會失敗的測試），延伸功能與重構走完整流程（舊條件仍要成立、重構行為不變）。
- **回歸驗收**：唯讀，對照目前的程式碼逐條判定（沿用 v0.6 的程式判定），失敗的條件自動成為待辦、通過的自動關閉。
- **VS Code「這個檔案」**（0.8.1）：在編輯器切到哪個檔案，Agora 面板就顯示它屬於哪些交付、涉及哪些驗收條件與最近結果，可以直接回歸驗收；右鍵「Agora：回報這段程式的問題…」會帶入檔案與行號，加入待辦後可以馬上交給 Agora。
- 決策見 [ADR-0008](docs/adr/0008-maintenance-after-delivery.md)、[技術說明 17](docs/tech/17-maintenance.md)。

## v0.7 重點：一鍵交辦、VS Code 擴充

- **完整流程（交付流程）**：在 VS Code 把題目交給 Agora，Claude 先寫**需求分析**（套用你的系統設計 SOP），Codex 再做**設計並把任務分派**給 Claude／Codex；文件開在編輯器裡給你改、按核准才動工；執行者依任務分工實作、每個任務後跑測試；最後依封存的驗收標準**逐條驗收**（程式判定），有問題由 lead 修。每一則發言都記錄用了哪個 Serendipity skill。設計：[ADR 0006](docs/adr/0006-delivery-pipeline.md)。
- **一鍵交辦**：不用先選模式、參與者和一堆選項。「專案」頁最上方寫下要做的事，按其中一個：
  - **快速修改**：Claude 實作 → 跑專案測試 → Codex 審查，最多修訂一次，不停下來等你；
  - **完整交付**：先產出附驗收條件的方案，**你核准後**才實作 → 測試 → 逐條審查。
- **驗證指令自動偵測**：`cargo test`、`npm test`／`pnpm test`／`yarn test`、`pytest`、`go test ./...`，可以改或清空。
- **VS Code 擴充**（[`vscode/`](vscode/README.md)）：在編輯器側邊欄交辦目前資料夾的工作，即時看每一則發言與驗證結果，在面板核准方案，用 VS Code 的 diff 編輯器比對每個檔案，再按「套用」。編輯器選取程式碼 → 右鍵就能把檔案與行號帶進任務。
- 兩者都在隔離的 worktree 寫入，**套用仍由你決定**，Agora 不 commit。設計：[ADR 0005](docs/adr/0005-one-click-presets-and-vscode.md)、[技術說明 16](docs/tech/16-quick-presets-and-vscode.md)。

```bash
python -I scripts/package_vscode.py                      # → target/agora-vscode-0.9.0.vsix（只用標準函式庫）
code --install-extension target/agora-vscode-0.9.0.vsix
```

## v0.6 重點：可稽核的審查、Serendipity skill

- **審查結論由程式判定**（參考 [review-bridge](https://github.com/fortes1219/review-bridge)）：方案核准時，驗收條件被切成 AC1…ACn 並封存；實作後先做**規格審查**（逐條判定，通過一定要有證據），全部通過才做**品質審查**。缺條件、沒證據、版本對不上的審查回覆一律不算數。專案頁直接看得到每一條的判定與證據。
- **版本指紋**：驗證前、交給審查者前、審查後各取一次 git 指紋；審查期間工作區有變動，那次審查就作廢。
- **唯讀證明**：設定頁可以實際證明審查者寫不進檔案；沒證明過的，結論最高只到「推論」。
- **Serendipity skill**：使用者自己的 harness [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) 升級為 v2.0.0——9 個核心 skill（Agent Skills 標準，Claude Code 與 Codex 共用）。Agora 依團隊階段與工作坊步驟**自己注入**對應的 skill（不靠 CLI 自動觸發），每則發言都記錄用了哪個 skill；Skills 頁看得到版本、驗證狀態與使用次數。[Serendipity-Epiphany-Codex](https://github.com/cdexswzaq0110/Serendipity-Epiphany-Codex) 改為從同一份來源同步 skill。
- **用語**：「議題」改叫**專案**；原本的「專案」（工作資料夾）改叫**程式庫**。
- 設計、互評與紅隊：[docs/design/2026-11-17-v0.6](docs/design/2026-11-17-v0.6/05-final-plan.md)；技術說明：[docs/tech/15](docs/tech/15-review-and-skills.md)；驗收清單：[docs/ACCEPTANCE.md](docs/ACCEPTANCE.md)；Skill 使用說明：[docs/SKILLS.md](docs/SKILLS.md)。

## v0.5 重點：專案團隊

- **專案團隊**（導覽「團隊」）：寫下一個構想，由 PM、UX、SA、Architect、SD、DBA、Dev、QA、DevOps/SRE、LLM、NLP、AI、系統設計師、系統架構師、資料分析師、ML、MLOps、DL 共 18 個角色，分五個階段替你做事：**構想收斂 → 可行性分析 → 需求與體驗 → 技術設計 → 任務拆分**。每個階段都停下來等你核准；可行性分析可以直接決定「不做」。任務清單核准後，每一項可以一鍵交給方案工作坊實作。
- **成本看得見**：快速 5 次、標準 9 次（AI 類 11 次）模型呼叫；開始前顯示，超過工作流上限要你確認。每個角色都留下「完整／簡查／不適用」紀錄，缺席的角色標成「缺漏」，不會假裝通過。
- 上游文件改版時，依據舊版的下游文件自動標成「已過期」；重複點擊不會多開專案；文件可以匯出到專案的 `docs/agora/`。設計與紅隊修訂：[docs/design/2026-11-16-v0.5](docs/design/2026-11-16-v0.5/05-final-plan.md)；技術說明：[docs/tech/14](docs/tech/14-team-workflow.md)。
- **動態效果與命令面板**（GPT 實作）：參考 [cdexswzaq0110.github.io](https://cdexswzaq0110.github.io/) 的動態語彙；Ctrl／⌘＋K 開命令面板；設定可選自動／開／關，降低動態時全部停用。
- **本機擴充**：個人的內容（例如自己的桌寵角色、助理人設）放在 本機擴充（`web/local/`，git 忽略，只在自己的電腦）；公開的 repo 與 Release 不包含它們，只有通用的助理聊天 API。
- **Tailscale**：讀取實際的 `tailscale serve` 設定，只在空的連接埠（443／8443／10000）加上 Agora，不覆蓋你已有的服務。

## v0.4 重點

- 一樣先讓 Claude 與 GPT 提案、互評、紅隊審視再實作（[docs/design/2026-11-16-v0.4](docs/design/2026-11-16-v0.4/05-final-plan.md)）；手機 QR 連線則直接**分派給 GPT 實作**，Claude 審查後合併。
- **推理強度可調**：每位參與者都能選 low…max（依模型實際支援的值；Codex 讀它自己的模型清單、Claude 讀 `--help`），伺服器會擋下不支援的值。
- **情報對照昨天**：新上榜、升溫（同來源同指標 +30% 且 +10 以上）、連續上榜天數、關注主題的變化；不多花任何模型呼叫。導覽列有未讀點，手機讀過電腦也算讀過。
- **方案段落留言**：核准前可以對方案的某一段留言，修訂時逐條送給總結者。結論會建議一句「存入程式庫記憶」，你可以改了再存。
- 手機底部導覽、鍵盤快捷鍵（`?` 看全部，可關閉）、情報／用量／設定三頁重整（目錄、未儲存提醒）。
- 修正：隔離 CLI 個人設定後，Codex 實作者其實寫不進檔案（[lessons/0011](docs/lessons/0011-isolating-cli-config-dropped-codex-write-sandbox.md)）。

## v0.3 重點（介面）

- 先讓 Claude 與 GPT 各自提案、互評、整合，GPT 再紅隊審視，然後才實作：過程全文在 [docs/design/2026-11-16-ui-v0.3](docs/design/2026-11-16-ui-v0.3/05-final-plan.md)。
- **首頁工作台**：第一個畫面就能寫專案；頂部的待辦列與導覽徽章告訴你哪個方案在等你核准；一行流程摘要說清楚會發生什麼。
- **專案頁先看成果**：核准面板是「方案文件＋固定的決策欄」；討論依輪收合，每則發言留一行摘要；側欄有階段目錄。
- 鍵盤操作、ARIA 語意與 `aria-live` 宣告、手機 44px 觸控、深色主題都在瀏覽器量測過（還沒用實際的螢幕閱讀器測）；示範模式現在預設只用模擬模型。

## v0.2 重點

- **方案工作坊**（預設模式）：獨立提案 → 互評 → 整合成有驗收標準的方案 →（紅隊）→ **你核准** → 在 git worktree 實作 → 驗證 → 依驗收標準審查 → 你看 diff 再決定套用。
- **每日技術情報**：每天整理 Hacker News、GitHub Trending、Lobsters、Reddit、dev.to、Hugging Face Papers 的熱門項目，產出附來源編號的繁體中文摘要。
- 另有專案範本、ADR 與 lesson 匯出、額度不足時自動改派、分岔、盲審、檢索式記憶、模式比較、排程專案、QR 配對、語音輸入、用量圖表、MCP server。
- 文件：[技術文件](docs/tech/README.md)、[開發日誌](docs/devlog/README.md)、[講解指南](docs/tech/presentation-guide.md)。

## 用手機連線

電腦上的 Agora 頁尾有「手機連線」，那裡有逐步說明、QR code 和 6 位數配對碼。

**出門也能用：Tailscale（建議，HTTPS，可以安裝成 App、收通知）**

1. 手機安裝 Tailscale App，登入和電腦**同一個帳號**，打開 App 裡的連線開關。
2. 電腦也要安裝並登入 Tailscale；在 Agora 的「手機連線」按「啟用 Tailscale 連線」。只會新增一個 HTTPS 連接埠，不會覆蓋你已有的 `tailscale serve` 設定。
3. 手機相機掃 QR code（或用 Safari／Chrome 打開顯示的 `https://<電腦名稱>.<tailnet>.ts.net…` 網址）。
4. 輸入配對碼（掃 QR 會自動帶入；10 分鐘內有效）。
5. iPhone：Safari 分享 →「加入主畫面」；Android：Chrome 選單 →「安裝應用程式」。

**在家：同一個 Wi‑Fi**：在「手機連線」勾選允許區網，Windows 防火牆詢問時在「私人網路」按「允許」，再掃 QR code、輸入配對碼。區網是 HTTP，不能安裝成 App。

打不開時：確認手機的 Tailscale 開關是開的、兩邊是同一個帳號；區網則確認同一個 Wi‑Fi、防火牆已允許，並在網卡清單裡選實體網卡（不要選 vEthernet、WSL、VMware）。

## 這個程式庫在解什麼問題

做專案時，常常想讓兩個模型各看一次、互相挑錯，或者正反方吵一架再下結論。但手動在兩個 CLI 之間複製貼上很累，也看不出還剩多少額度。

Agora 把 **Claude Code CLI** 與 **Codex CLI** 當成兩位成員，用四種固定的協作方式排程它們。每個專案都有成本上限，每個結論都附上[證據等級](#證據等級)。

```mermaid
flowchart LR
    U["你的專案"] --> E["Agora 引擎"]
    E -->|claude -p| C["Claude Code CLI<br/>（Claude 訂閱）"]
    E -->|codex exec| G["Codex CLI<br/>（ChatGPT 訂閱）"]
    C --> V["結論 + 證據等級"]
    G --> V
    E -.->|免費讀取| Q["剩餘額度"]
```

## 四種協作方式

| 模式 | 流程 | 適合 |
|---|---|---|
| **單人** | 一個模型直接回答或動手做 | 快速問答、小修改 |
| **協做** | 執行者 →（驗證指令）→ 審查者 → 不通過就修訂，修訂次數有上限 | 寫程式、修 bug；可以讓 Claude 寫、GPT 審，或反過來 |
| **討論** | 第一輪各自**獨立**作答（避免互相帶風向）→ 互相回應 → 總結共識與分歧 | 技術選型、架構方向 |
| **辯論** | 正反方攻防 → 雙方模型**交叉裁判**；裁判意見不一致就直接標示分歧 | 需要逼出風險和反例的決策 |

執行中可以隨時**插話**（下一則發言起生效），也可以**停止**。

## 絕不使用付費 API key

這是硬性規則，不是設定選項（[ADR 0001](docs/adr/0001-cli-only-never-paid-api.md)）。下面三層防護都有測試：

1. 啟動 CLI 前，清除 `ANTHROPIC_API_KEY`、`OPENAI_API_KEY`、`CODEX_API_KEY`、Bedrock／Vertex 等所有會改走付費 API 的環境變數。
2. **Claude**：`claude -p` 的第一行回報 `apiKeySource`。只要不是 `none`，就在模型回答之前終止程序。
3. **Codex**：每一輪開始前，先透過 `codex app-server` 確認登入方式是 `chatgpt`。是 `apiKey`，或者無法確認，就不執行（fail closed）。

## 用量儀表

| | 來源 | 花費 |
|---|---|---|
| **GPT（Codex）** | `codex app-server` 的 `account/rateLimits/read`：5 小時窗、每週窗的已用比例與重置時間 | 免費，每 5 分鐘自動更新 |
| **Claude** | 每次 `claude -p` 執行時附帶的 `rate_limit_event`（5 小時窗、每週窗） | 免費，跑過一次就有數字；也可以手動「主動更新」（用極少額度） |

頂部列、用量頁，以及桌面版可置頂的**用量小工具**，都用 5 格 HP 條顯示剩餘額度。任一時段用到門檻（預設 97%）時，**額度保護**會拒絕再呼叫該模型。

## 記憶與驗證

- **記憶壓縮**：每則發言都會帶入前面的討論。超過門檻（預設 24,000 字）時，最近的發言保留原文，較早的發言改成擷取式摘要，並加上看得見的標記。全文一律保留在紀錄裡。
- **程式庫記憶**：專案結束後按「存入程式庫記憶」，結論會變成一行決策紀錄，之後每個專案都會帶入（超過 3,000 字自動摘要）。
- **驗證流程**：單人和協做模式可以設定驗證指令，例如 `cargo test`。驗證失敗時，結果會回饋給審查者和執行者。

### 證據等級

沿用 [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) 的五級制，由程式強制套用，不是交給模型自己評：

| 結論 | 等級 |
|---|---|
| 協做：審查通過**且**驗證指令通過 | 已確認 |
| 協做：審查通過，但沒有設定驗證指令 | 推論 |
| 協做：到達修訂上限仍有問題 | 候選 |
| 驗證指令失敗 | 未驗證 |
| 討論／辯論的結論 | 最高「推論」（沒有直接觀察，就不能是「已確認」） |
| 辯論裁判意見分歧 | 候選 |
| 單人、沒有驗證 | 未驗證 |

## 快速開始

**需求**：Windows 10/11（內建 WebView2）、Rust 1.80+，以及已經用**訂閱帳號**登入的兩個 CLI：

```bash
claude auth login
```

```bash
codex login
```

**網頁版**（不開視窗，適合常駐）：

```bash
cargo run -p agora-server --release
```

打開 <http://127.0.0.1:4717/>。想先不花任何額度看看介面，可以加 `-- --demo`，會多出兩個離線模擬模型。

**桌面版**：不想自己編譯的話，到 [Releases](https://github.com/cdexswzaq0110/Agora/releases) 下載 `Agora_<版本>_x64-setup.exe` 安裝（沒有程式碼簽章，Windows 會跳出 SmartScreen：「其他資訊」→「仍要執行」）。自己編譯：

```bash
cargo build -p agora-desktop --release
```

產出 `target/release/agora-desktop.exe`。要做成安裝檔（NSIS），先 `cargo install tauri-cli --version "^2"`，再在 `src-tauri/` 執行 `cargo tauri build`。

**自動更新**（0.7.0 起）：桌面版啟動、再次開啟、常駐每 6 小時會檢查 GitHub Releases 的最新版，驗過簽章後自動安裝並重新開啟；有專案正在進行時會等它結束（等核准的不算）。系統匣有「檢查更新」，紀錄在資料夾的 `update.log`；`AGORA_NO_UPDATE=1` 可關閉。0.6.1 以前的版本要手動裝一次 0.7.0。發布新版：調高 `Cargo.toml` 與 `src-tauri/tauri.conf.json` 的版本號、commit 並 push，再執行 `python -I scripts/release.py --publish`（需要簽章私鑰，見 [ADR-0007](docs/adr/0007-desktop-auto-update.md)）。

**手機**：桌面版的「設定 → 手機連線」會顯示 6 位數配對碼。

- 同一個 Wi-Fi：勾選「允許區網連線」，手機打開畫面上的區網網址。
- 出門在外：在電腦執行 `tailscale serve --bg 4717`，手機打開 `https://<電腦名稱>.<tailnet>.ts.net/`。走 HTTPS 才能安裝成 App，也才能收到通知。

## 結構

```text
crates/agora-core/     引擎：CLI 提供者、四種模式、用量、記憶壓縮、驗證、儲存（無 UI 相依）
  src/provider/          claude.rs · codex.rs · mock.rs · proc.rs（環境清理）· resolve.rs · stream.rs
  src/engine.rs          專案排程、成本上限、額度保護、插話、取消
  tests/engine_modes.rs  四種模式的端到端測試（模擬提供者，不花額度）
crates/agora-server/   HTTP + SSE 伺服器與信任模型；內嵌 web/；也是無視窗版的執行檔
src-tauri/             Tauri 桌面殼：主視窗、系統匣、置頂用量小工具、原生通知
web/                   原生 HTML/CSS/JS（無建置步驟），github.io 風格，PWA
docs/adr/              架構決策
docs/lessons/          實際踩過的坑（附失敗證據）
ROADMAP.md             後續發想與優先順序
```

## 開發

```bash
cargo test --workspace
```

設計理由與模組對照見 [ARCHITECTURE.md](ARCHITECTURE.md)；共用詞彙見 [CONTEXT.md](CONTEXT.md)；接下來要做什麼見 [ROADMAP.md](ROADMAP.md)。

## 與其他作品的關係

- **[Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany)**：證據等級、lessons／ADR 的寫法、核心規則。
- **[Agent Kernel](https://github.com/cdexswzaq0110/Agent-System-Design)**：「審查機制必須限制自身成本」（其 ADR 0002）、上下文壓縮與「不默默丟資料」的原則。
- **Codex Usage Companion**：5 格 HP 條的用量呈現方式，以及從 Codex app-server 讀額度的作法。

## License

MIT — 見 [LICENSE](LICENSE)。

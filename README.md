<div align="center">

[README 地圖](#readme-地圖) · [直接開始](#在-vs-code-對話直接開始) · [驗收數據](#自動驗收與實測數據)

<img src="docs/images/agora-cover.png" alt="Agora 專案封面，兩側的卡片盒以銅色軌道連到中央閘門與收件盤" width="100%">

# Agora

**把 Claude Code 與 Codex 組成一支有流程、有驗收的開發團隊。**

需求分析 → 切片設計 → 你核准 → 實作與測試 → 逐條驗收 → 你套用。
在 VS Code 直接與 Codex 或 Claude Code 合作。桌面、網頁和手機入口仍可使用。**Agora 只允許訂閱 CLI，不提供付費 API key 路徑。**

</div>

---

## README 地圖

**第一次使用**　[側欄與截圖](#團隊工作台-0120) → [開啟對話](#在-vs-code-對話直接開始) → [看角色交接](#團隊逐站交接) → [確認如何驗收](#怎樣判斷專案完成)

**想查問題**　[記憶與退回](#角色如何記住決策) · [本機檢查](#核對自己這次的紀錄) · [重跑測試](#自己重跑)

| 我遇到的痛點 | 先看哪裡 | 想深入就查 |
|---|---|---|
| 第一次開專案，不知道怎麼開始 | [VS Code 操作](#在-vs-code-對話直接開始) | [Codex 入口](.agents/skills/start/SKILL.md) · [Claude 入口](.claude/skills/start/SKILL.md) |
| 構想只有一句話，如何定義可驗收的需求 | [PM 訪談與驗收條件](#01--pm-產品經理) | [原生訪談規則](.agora/workflow.md) |
| 同樣的問題為什麼又問一次 | [共用決策與追問](#共用決策與追問) · [前後對照](#提問前後對照) | [判定程式](vscode/lib/decisions.js) · [對照資料與評分](eval/decisions/README.md) · [設計取捨](docs/adr/0011-shared-decisions.md) |
| 想知道 Agent 做決定、程式擋錯的界線 | [痛點與實作對照](#agent-和-harness-如何分工) | [原生流程程式](.agora/agent.cjs) · [架構決策](docs/adr/0010-native-agent.md) |
| 團隊責任不清、圖畫了沒人接 | [各站責任與交付物](#團隊逐站交接) | [11 站角色資料](vscode/lib/roles.json) · [角色原圖如何對應](docs/vscode-v1.md#誰負責哪個決定) |
| API 逾時會不會導致重複退款 | [SD 的 10 項交付與預算公式](#06--sd-系統設計師) | [checkDesign 與 validate](vscode/lib/harness.js) · [反例測試](vscode/test/harness.mjs) |
| 換主機或改需求後怕用到舊決策 | [進度、版本、退回](#角色如何記住決策) · [Obsidian](#用-obsidian-累積跨專案經驗) | [交接與核准測試](vscode/test/native.mjs) · [選配記憶](vscode/lib/local-tools.js) |
| 誰寫程式、誰挑錯、何時改到我的檔案 | [實作與審查](#08--dev-開發與-claude-審查) · [工程師放行](#11--最終核對與工程師) | [隔離與套用](#71-隔離與套用) · [審查狀態機](#53-審查的狀態機) |
| 擔心誤用付費 API 或 6.3 額度 | [原生對話與委派的差異](#agent-和-harness-如何分工) · [額度](#64-額度) | [訂閱限制 ADR](docs/adr/0001-cli-only-never-paid-api.md) · [模型路由](vscode/lib/harness.js) |
| 想核實完成度，找測試及原始證據 | [實測數據](#自動驗收與實測數據) · [重跑](#自己重跑) | [原生紀錄](docs/devlog/2026-12-12-24-native-agent.md) · [SD 驗收](docs/devlog/2026-12-12-23-v1-acceptance.md) |
| 我要維護引擎、打包、找舊功能 | [架構分層](#41-分層) · [原有功能目錄](#原有功能目錄) · [uv](#為何用-uv) | [技術文件索引](docs/tech/README.md) · [打包程式](scripts/package_vscode.py) · [工具與個站](docs/v1-tools.md) |

**按角色直達**　[PM](#01--pm-產品經理) → [總規劃](#02--總規劃) → [UX/UI](#03--ux-與-ui) → [SA](#04--sa-系統分析師) → [Architect](#05--architect-架構師) → [SD](#06--sd-系統設計師) → [DBA](#07--dba-資料庫管理) → [Dev 與 Claude](#08--dev-開發與-claude-審查) → [QA](#09--qa-品質保證) → [DevOps/SRE](#10--devops-與-sre) → [最終核對](#11--最終核對與工程師)

**開發紀錄**　[從圖解到 SD 驗收](docs/devlog/2026-12-12-23-v1-acceptance.md) · [原生 Agent 實作](docs/devlog/2026-12-12-24-native-agent.md) · [本輪驗證紀錄](docs/devlog/2026-12-12-25-project-cover.md)

## 團隊工作台 0.12.0

1. 安裝 `agora-vscode-0.12.0.vsix` 並啟動同版本桌面程式。在 VS Code 開啟要開發的資料夾，按 `Ctrl+Alt+A` 或執行「Agora: 團隊工作台 · 開始或接續」。已安裝專案技能時也能在 Claude Code 用 `/start`、Codex 用 `$start`。對話入口沿用原生訪談與明確核准。
2. 寫一個想法或 `@` 加文件完整路徑，選 GPT 或 Claude 主責。面板新流程每站由另一家審查。主責隨流程保存，要換主責請取新名稱。工作台預設顯示工程細節，點 PM 看摘要。展開時間軸看模型、耗時與 token。點站名看交接、交付物、內建 Mermaid 圖及原始 Markdown。
3. 在決策卡比較優缺點。一般新問題顯示倒數時，60 秒採預設。按頂端秒數、編輯意見或選項即可暫停。文件核准、執行指令、套用與丟棄必須手動確認。高嚴重度異議會阻擋核准。可採用建議重做，重新送審。Architect 可選語言、框架、儲存、HTTP 和測試工具。
4. 下方「旁問」查進度不花回合，其他問題另開唯讀回合。「下版插話」只送指定角色下一次撰稿。「停止並修改」先停止當前工作再從指定站重做。下游舊版失效可查。「增加產出」填名稱與用途。想改語言就退回 Architect。
5. 實作前先提交要作為基準的程式，確認 Docker 可用及驗證指令。真實實作與驗證用 git worktree 和 Docker。從面板查看工作區、檔案與差異，最終核對後決定套用或丟棄。小修改另有分頁。僅使用 CLI 訂閱，不提供 API key 路徑。

| 角色圖解與對話 | 技術選型 |
|---|---|
| ![PM 與 Mermaid 圖](docs/images/workbench-role.png) | ![技術選型](docs/images/workbench-choices.png) |

截圖取自本機 Webview 元件連到模擬伺服器的實測。數字為模擬資料。[驗收紀錄](docs/devlog/2026-12-19-workbench.md)


**新版入口 · [團隊工作台操作手冊](docs/vscode-v1.md)**
V1 有兩種主責，走同一套 11 站流程：GPT 主責時 Claude 審查，Claude 主責時 GPT 審查。從哪個主機開始就由誰主責，也可用 `--lead` 指定。下方原有桌面、網頁與舊版快速交辦的模型配置保持相容。

#### 兩種主責與模型分級

| 等級 | 用在 | GPT 主責 | Claude 主責 |
|---|---|---|---|
| 1 | PM、UX、旁問 | gpt-6.1-sol，不可用升 6.2 | Sonnet，不可用升 Opus |
| 2 | SA、Architect、SD、DBA、Dev、QA、DevOps/SRE，以及審查另一家 | gpt-6.2-sol | Opus |
| 3 | 總規劃、最終核對，各限一次 | gpt-6.3-astra | Opus high（Fable 待實機確認訂閱可用再加入） |

- **升級**　等級 1 不可用就升等級 2。輸出結構不合格時，等級 1 升到等級 2，等級 2 以 high 重做一次。等級 3 重做時回到等級 2，文件會標示「第 2 級修訂稿」。
- **不自動降級**　模型被拒時流程會停下並說明。新模型被拒常是 CLI 太舊，先升級 CLI（`npm install -g @openai/codex@latest`）再到設定清除不支援紀錄。你同意等級 3 暫用等級 2 high 時，才在 start 加 `--fallback`（之後補加也會保存）。不會跨世代退回舊模型。每次降級都寫進 run.json 與進度訊息。
- **交叉審查**　Architect、SD、DBA、最終核對的草稿必須先交另一家唯讀審查；QA 在額度仍足夠完成後續必要步驟時也會審查，核對驗收條件、實作差異與測試結果。異議全部驗證後依嚴重度排序寫進文件「獨立審查」段落，high 異議一律保留並擋住核准，直到你修訂。high 必須逐字引用草稿或上游文件當依據，缺依據的自動降為 medium；屬於後續角色的細節最多 medium。修訂稿的審查會附上上一輪的 high 異議，審查者先判斷是否已解決，新的 high 只限這次修訂引入的錯誤或資料遺失、安全問題。被擋後的修訂會附上上一版草稿，只改異議指到的段落，其他原樣保留，避免整份重寫又帶出新問題。受審角色的草稿控制在 12,000 字內，審查者最多讀 18,000 字，不會只看到一半就挑缺漏。必要審查失敗或被跳過時也不能核准，可用 `rereview` 只重審、不重寫草稿。同一角色連續被擋 3 輪時，Agora 會建議改修上游文件、縮小範圍，因為每次修補都加新機制只會帶來新的異議。實作由主責寫，另一家在同一個隔離回合審查，引擎也拒絕同一家或缺審查者的 V1 實作。
- **主責不可中途更換**　主責影響作者、模型、審查者與稽核紀錄。要換就另開流程名稱。舊流程沒有主責欄位，一律視為 GPT 主責。

### 在 VS Code 對話直接開始

**快速導覽**　[程式如何把關](#agent-和-harness-如何分工) · [角色與交接](#團隊逐站交接) · [SD 設計](#06--sd-系統設計師) · [驗收實測](#自動驗收與實測數據) · [Obsidian](#用-obsidian-累積跨專案經驗)

1. 解壓 Windows 範本，在 VS Code 開啟**含 `AGENTS.md`、`CLAUDE.md`、`.agents`、`.claude`、`.agora` 的 Agora 根目錄**。需要 Git、Node.js 20 以上。真實委派與開發需兩個 CLI 已使用個人訂閱登入。只用原始碼時，先依下方說明建置一次本機引擎。
2. 在 Codex 或 Claude Code 的對話框輸入下列其中一行。用終端機時先啟動 `codex` 或 `claude`，再把指令貼到該主機的對話框。一般 PowerShell 會把 `$start` 當成變數。
3. Agent 先看上次進度，再詢問會改變設計的問題。可以直接給構想、附需求書，或只輸入啟動指令。看到草稿後先看文件和選項，再決定要核准、追問或退回。

| 對話主機 | 開始範例 | 原生角色 |
|---|---|---|
| [Codex](https://learn.chatgpt.com/docs/build-skills) | `$start 我想做企業知識庫，請先訪談我` | 新流程 GPT 主責：當前 GPT 引導、分析並直接撰寫一般階段草稿，Claude 審查。也可從 `/skills` 選 start。 |
| [Claude Code](https://code.claude.com/docs/en/skills) | `/start 我想做企業知識庫，請先訪談我` | 新流程 Claude 主責：Claude 引導並直接撰寫一般階段草稿，GPT 審查核心設計與實作。接續 GPT 主責的流程時只引導並委派。 |

**在原對話說人話即可**　「先解釋你推薦哪一個」、「退回 SD，補上 API 重試失敗矩陣」、「用 PM 版告訴我怎麼驗收」。核准時說「核准 1-pm.md 的方案 2」並換成你看到的檔名。換主機時在同一根目錄再次輸入對應的 start，未核准版本會保留。若使用命名流程，請指定相同名稱。既有 Git 專案請在首次啟動就給目標路徑及新流程名稱，預設是範本內的 `workspace/`。

**誰在工作**　Agent 負責理解需求、追問、做取捨與協作。[共用規則](.agora/workflow.md) 與[本機程式](.agora/agent.cjs) 提供角色任務、驗收、保存與交接。對話主機會代為執行短命令，依主機權限可能提示你允許本機操作。不必手動開服務或切換視窗。核准選項、執行指定測試與套用差異是三個獨立決定。

- **紀錄**　原生流程存於 `docs/agora/<流程名>/`，預設 `default`，含訪談 `intake.md`、`run.json`、編號文件及差異。`reply.json` 僅作送件暫存。不要手改核准文件，不要把私人紀錄帶到新專案。舊終端機與擴充功能的資料位置不同，不會自動遷移。
- **模型與費用**　原生對話由主機決定模型和登入方式，Agora 不能替原生聊天切換模型、驗證計費或計算該對話的用量。只使用已確認的訂閱登入。需要受控選模時可要求委派給 GPT。規劃及最終核對一律走原有模型路由。委派與隔離實作按需啟動短暫的本機引擎，沿用訂閱、額度和審查限制。不能確認就停止，不切到付費 API。
- **中斷與版本**　同一流程一次執行一個寫入動作。主機工具忙碌時能否即時回話由主機決定。中斷後先重開 start 核對 session，避免重做。原生 CLI 的主機名稱是流程標記，無法用來驗證登入者身分。確認、禁止自行執行和提問的規則仍需要 Agent 遵守。
- **排查**　若找不到 Skill，先確認開的是範本根目錄並重新開啟主機工作階段。保留舊名 `$agora-start`、`/agora-start`。看到「交接版本不符」時要求 Agent 重讀最新規格。舊的 `node agora.cjs` 和擴充選單仍可獨立使用。

### Agent 和 Harness 如何分工

**Agent 決定下一個值得問的問題，工程師決定採用哪個方案，Harness 核對版本、必填資料、可執行動作和驗證結果。** 同一段對話裡，追問原因不會自動變成同意改程式。

| 容易出錯的地方 | Agent 的工作 | 程式怎麼檢查，失敗要查哪裡 |
|---|---|---|
| 聊到一半忘了範圍 | 讀文件、找衝突、記錄假設，把答案寫成 AC（驗收條件） | `start` 依流程名找到 `run.json`，`intake` 保存確認的文字。回頭核對 `idea` 與原始需求。程式不會判定訪談是否完整。 |
| 前後兩位角色根據不同版本工作 | 讀取當站 `brief`、檢查上游依據及取捨 | `context()` 核對已核准文件的 SHA-256。原生 `submit` 再核對任務雜湊，舊版被拒就讀新 brief。`history[].stale` 保留撤回版本。 |
| 所有文件看似齊全，內容仍可能有錯 | 畫出正常與異常路徑，列反例、成本及何時改選 | `validate()` 擋缺件，`checkDesign()` 核對 SD 標籤、圖與時間預算。語義正確性由工程師及測試判斷。 |
| 主責自己說通過，缺少獨立審查 | GPT 提交差異，Claude 讀取實作並提異議 | `build()` 要求隔離工作樹、非空差異、Claude reviewer、末次驗證成功和核准判定。從 `build.session` 查 `turns / verify_runs / verdict`。 |
| 核准後又改到不同版本 | 展示實際差異、未驗證項，等工程師明確同意 | 原生 `apply` 先核對差異檔名，再比對本機與伺服器差異雜湊。已套用或版本不符即停止。核准報告本身不會套用。 |
| 擔心模型費用失控 | 先說明由誰執行。原生聊天用主機現有設定，無法由 Agora 保證計費來源。 | `route()`、`call()` 管理受控委派。6.3 只留給規劃和終審，`high` 記站名，`calls` 記預留額度。直接交稿不增加委派計數。外層聊天不計入此上限。 |

### 從原始碼建置與測試

```powershell
# Windows PowerShell，原始碼根目錄
cargo build --locked -p agora-server --bin agora-server
node vscode/test/native.mjs
```

複製 Windows 範本後可直接用 `node agora.cjs` 進入 PM 訪談。`uv run --locked scripts/package_vscode.py --portable` 會建立 VSIX 和不含私人紀錄的範本。詳見 [角色與交接規格](vscode/lib/roles.json)、[工具和個站](docs/v1-tools.md)。

### 角色如何記住決策

**每次接手都重新讀取本機紀錄。** [團隊規格](vscode/lib/roles.json) 定義職責和交付物，[流程程式](vscode/lib/harness.js) 讀取核准文件，組成當站任務。原生 Codex 直接讀任務並送交草稿，記錄 `author: native-codex` 與交接版本雜湊。委派模式另存本機 session ID。GPT 依階段切換任務，Claude 在實作時獨立審程式。這套流程不依賴模型記得上次聊天，也沒有 11 個常駐模型。

| 要查什麼 | 在哪裡看 | 下輪如何使用 |
|---|---|---|
| 誰負責、需交付哪些圖與規格 | `roles.json` 的 `pain / outputs / diagram / to / level` | 依 `approved.length` 選下一階段，連同新增的 `extras` 送入提示詞。`to` 是協作對象，程式仍依序執行。 |
| 原始需求與目前進度 | `run.json` 的 `idea / draft / approved / feedback / history` | 需求檔讀入時保存文字。重開讀取同一流程，修訂意見仍會帶入，改原始檔不會同步變更。 |
| 人選了什麼、根據哪一版 | 編號 `.md` 內的依據、勾選與核准文字，`approved[]` 的 `inputs / decision / hash / session` | 每輪讀取有效文件並比對 SHA-256。檔案被改動即停止；雜湊可偵測不一致，無法防止有人同時改寫紀錄和文件。 |
| 實際改動與驗證 | `*-dev.diff`、`build.session`、伺服器該次 session 的 `turns / verify_runs / verdict` | QA 以後可收到隔離路徑、指令、檔案、審查與測試尾端等證據，最多取前 7,000 字元，完整結果回查該次 session。 |
| 想搜過去的決策 | 選配 [agent-memory](vscode/lib/local-tools.js) 的 `memory/`、`/memory 關鍵字` | 工具可用時，核准新選擇才另寫決策到 Markdown，SQLite 可重建索引。查詢由人發起，搜尋可能找到失效版。檢索結果不會自動餵給下個角色。寫入失敗記 `memoryError`，主流程保留。 |

#### 共用決策與追問

**可以直接問 Agent「列出這個專案已定案的事、來源和下一個待決問題」。** 原生對話讀取 `start/status`，獨立終端輸入 `/decisions`。也能在流程紀錄目錄開啟 `decisions.md`，逐項核對代號、角色、來源檔、問題與答案。這份 Markdown 由程式更新，手改不會變更決策。

1. **先查再問。** [grill-me](harness/grill-me/SKILL.md) 提供逐層釐清的方法。[判定程式](vscode/lib/decisions.js) 把方法本文和各站關注點放進 11 站任務。PM 看痛點，SA 找規則衝突，SD 查介面失敗情境，QA 找驗收缺口。V1 一次只問一個關鍵取捨，未回答不視為同意。`method.version / sha256` 可核對使用的規則版本。
2. **保存明確答案。** 原生訪談把已確認的項目寫成 `- [決策 report.schedule] 何時匯出？｜週一 09:00`。確認訪談後存入 `run.json → interview`。之後用這個陣列與當前 `approved[]` 的新決策重建有效清單，再附到下游任務與實作上下文。自由文字只提供脈絡，不會自動轉成已核准答案。
3. **核對來源。** `resolution.kind` 是 `ask` 才選方案。已定案的 `report.schedule` 即使換個問法，沿用相同 `decisionKey` 就得到 `reuse`，畫面列出來源和答案。假日是否順延用另一代號 `report.schedule.holiday`，以 `dependsOn` 指向排程。前提不存在就拒收。沒有新問題時為 `review`。後兩種只需審閱本版文件，仍要你核准，`blocked` 不能放行。
4. **更改決定。** 告訴 Agent「把週報改到週二，請先說明影響」。退回來源角色後，失效文件留在歷史。若答案來自原生訪談，退回 PM 後還需更新 `intake.md`，由你確認再執行 `amend`。只退回 PM 會保留原始訪談。

代號由 Agent 提供，必須分清上傳與下載等不同範圍。缺少代號的舊題只比對正規化後的文字，換句話說可能漏掉。代號誤用可能錯誤沿用，發現來源不對就退回修訂。每個流程獨立，跨專案的 Obsidian 筆記不會自動成為有效決策。

**範例**　PM 核准「取消逾時先查原單」，規劃後發現漏掉斷網，輸入 `/revise pm 補充無網路情境`，再輸入 `/next`。舊 PM 和規劃稿留在 `history[].stale`，下游重新核准。SD 的 `inputs` 會指向新版 PM，送出的 `spec.prompt` 可查到核准選項和修訂原因。退回 Dev 或更早會一併撤銷舊實作證據，重新驗證才可套用。

**長度與保存**　需求可用一句話或 `@檔案路徑`（`.md`、`.txt`，最多 60,000 bytes，文字 1–12,000 字元）。28,000 字元扣掉需求與有效決策表後分給文件，短文件餘量分給長文件，截斷處標「節錄」。委派時單次提示超過 40,000 字元會停止。長度依 JavaScript UTF-16 計，與 Token 數不同。重要限制應寫入核准決策，工程師仍須看原文。

[終端入口](vscode/lib/team.js) 會顯示目錄。真實流程在 `~/.agora-data/v1/<專案路徑雜湊前16碼>/<流程名>/`，以同一路徑、名稱、伺服器專案和模式接續。`node agora.cjs --demo` 每次新建暫存專案。紀錄可能含需求、程式碼與對話，請勿提交、上傳或複製至新案。

### 團隊逐站交接

**實際順序**　PM → 總規劃 → UX/UI → SA → Architect → SD → DBA → Dev 計畫 → 隔離實作與另一家審查 → QA → DevOps/SRE → 最終核對 → 工程師決定是否套用。共 11 個文件階段，預設 56 項輸出。Dev 四專業共用一站，程式審查在實作回合內。下列每站的「驗收」是人的核對準則，程式能擋的項目另列於[自動驗收](#自動驗收與實測數據)。

每份草稿要說明痛點、上游依據、交付物、圖解及是否阻塞。有待決問題才列至少兩個方案各自的優缺點與推薦理由。輸入選項編號核准，`/pm` 看現有摘要，`/ask 問題` 另開唯讀回合，`/pause` 取消當輪。`/add sd 失敗矩陣 逐項說明能否重試` 可在到達該站後增列必交項目，再用 `/next` 重做。選項不合用就退回，別直接改核准檔。

#### 01 · PM 產品經理

從想法、訪談或需求文件找出誰受影響、目前怎麼做、痛點發生頻率、成功標準與限制。分清使用者、付費者與決策者。未證實的數字要標為假設。

- **PRD** 寫目標、故事、範圍、排除項、例外及驗收編號。**Persona** 比較角色動機、權限和使用情境。
- **User Flow** 畫觸發、成功、放棄、失敗與返回，讓 QA 找到漏掉的分支。**Backlog** 按價值與成本排 Epic、Story、Task。**Roadmap** 列里程碑、依賴與延後代價。
- **交 UX、SA、QA**。例 AC1「取消回應遺失後可確認結果，同一訂單最多全額退款一次」。若「取消成功」與「退款入帳」混為一談，先回訪業務確認兩者時點與量測口徑。

#### 02 · 總規劃

讀核准 PRD，找出哪些工作互相等待、誰能決定以及最小可驗收切片。**分工** 列主責、諮詢者、輸入和驗收人。**衝突** 比較兩種處理方式、成本和拍板人。**切片** 讓單一情境從介面一路走到測試。

**交全體**。交接圖要畫先後順序和退回路徑。例如先做單筆取消查詢，再做大量對帳。沒有負責人、缺少驗收方法或需要更動產品範圍就回 PM，跨角色取捨由工程師決定。

#### 03 · UX 與 UI

讀 Persona 與 User Flow。UX 找出使用者何時不知道下一步，UI 讓視覺、鍵盤和輔助工具都能傳達同一狀態。

- **User Journey** 標出接觸點、等待、情緒與阻力。**Wireframe** 定義資訊層次、焦點與導覽。串成 Wireframe Flow 檢查錯誤後能否返回。
- **Prototype** 寫可操作原型或走查步驟，註明哪些互動已實作。**Mockup** 描繪空白、載入、成功、失敗與未知。**Design System** 定義共用元件、色彩、間距、焦點、鍵盤與讀屏規則。
- **交 SA、前端、Mobile、QA**。斷網後畫面要能顯示「結果確認中」及下一步，重新開啟仍可查詢。未知狀態怎麼判定回 SA，使用者要不要等通知回 PM。

#### 04 · SA 系統分析師

讀 PRD 和畫面流程，將業務口語轉成可逐條判斷的規則。

- **Use Case** 列操作者、前置條件、主流程、替代路徑與後置條件。**State Diagram** 畫狀態、觸發事件、轉移條件與禁止轉移。活動圖補上分支和人工處理。
- **Business Rule** 編號並寫清邊界、時間單位、優先順序。**Data Dictionary** 統一欄位語義、型別、可空性。**Permission Matrix** 比對誰能對哪個資源執行什麼動作。**Exception Flow** 規定逾時、部分成功、補償與人工接管。
- **交 Architect、SD、DBA、QA**。例如 pending 不可當作失敗而重新退款。驗收時逐一問「其他使用者、已完成、逾時、重複事件會如何」。缺產品規則回 PM。

#### 05 · Architect 架構師

讀 SA 的狀態、資料所有權需求及產品限制，決定系統邊界、技術與語言選擇、流量和故障下的行為。

- **Architecture Diagram** 用 C4、部署和資料流圖標示系統、外部依賴、信任邊界與單點故障。**ADR** 記候選方案、限制、決定、成本、後果和重評條件。
- **NFR Spec** 定出效能、可用性、安全、可靠性、擴展、維護和觀測的量法與窗口。**Service Boundary** 指定誰能寫哪份資料。**Integration Pattern** 比較同步與非同步的延遲、一致性和故障隔離。
- **交 SD、DBA、SRE**。驗收時模擬支付商不回應，沿圖指出哪裡停止等待、哪些功能仍可用。目標欠缺流量或預算依據要回問，新增服務需說明其成本與必要性。

#### 06 · SD 系統設計師

**SD 要讓不同工程師拿到同一份規格，就能做出相容的行為。** 上游給 PRD、操作狀態、業務規則、權限、NFR 和架構決策。先釐清哪些資料絕不能出錯，再設計介面與失敗處理。業務規則交還 SA，跨服務政策回 Architect，索引及交易實作交 DBA。工程師決定取捨。

依使用者提供的《系統設計 SOP》Stage 0–9、《系統設計決策深度解析》、API 設計、交易、過載保護、可靠傳遞、可觀測性與案例整理。規則已寫入 [SD 角色定義](vscode/lib/roles.json) 和 [checkDesign](vscode/lib/harness.js)。複製範本即可沿用，執行時不會讀取原始教材。原圖對應、掃描範圍與限制見[驗證紀錄](docs/devlog/2026-12-12-23-v1-acceptance.md)。

| SD 交付物 | 解決的問題與逐項驗收 |
|---|---|
| 1. Design Scope | **需求依據、不做、待確認**。從需求抽出角色、名詞、動作、數字、紅線，需求編號要能指到一條讀寫路徑和測試。未知條件會改變設計就停下提問。 |
| 2. Capacity | **估算依據、尖峰負載、資料量、瓶頸**。列日操作量、讀寫比、尖峰倍數、每筆大小、保留期、副本和頻寬。假設每日 86,400 次取消，尖峰 5 倍，則平均 1 次/s、尖峰 5 次/s。每次查兩次即 10 次讀取/s。追問會先卡在同筆鎖競爭還是外部限流，如何量測。 |
| 3. Data Integrity | **不變量、保護機制、一致性**。畫出重要狀態，找出併發寫入、讀到舊資料、重複事件的後果。每條不能破壞的規則都要有對應保護和反例，不能只寫「加鎖」。 |
| 4. Module Design | 模組圖把需求追到責任、檔案、讀寫方向。例如取消模組寫退款意圖，查詢模組只讀。找出循環依賴和同一規則被兩處實作的風險。 |
| 5. API Spec | **權限、冪等、限流、相容性**。HTTP 寫 OpenAPI YAML，逐項核對資源、操作、讀取一致性、冪等鍵與重複請求、分頁、版本、授權、速率限制、追蹤。列方法、路徑、欄位與驗證、成功及錯誤範例。事件或本機函式則寫訊息或型別契約。 |
| 6. Sequence Diagram | **逾時處理、重試條件、禁止重試、補償**。時序圖逐步追到「已寫入、回應遺失」發生的位置，標明等待、退避、查詢與人工對帳由誰做，防止每層都重試。 |
| 7. Component Design | 元件圖和介面表列呼叫方向、輸入輸出、隔離方式。逐個說明元件解決何種故障、帶來何種成本、移除後會怎樣。 |
| 8. Class Diagram | 類別圖讓工程師看懂物件結構、欄位、方法、生命週期及基數。例「一筆訂單對應零或一筆全額退款」，若支援部分退款就得回 SA 確認上限。函式式專案可畫型別關係。 |
| 9. Trade-offs | **最小方案、替代方案、選擇代價、改選條件**。用一致的延遲、成本、正確性和維護負擔比較方案。明寫何時需改選，例如查詢已達供應商上限時才評估通知加週期對帳。 |
| 10. Verification | **驗收反例、觀測指標、過載處理、回滾驗證**。按需求寫測試檔案、故障條件和預期資料狀態，交 QA 重現。交 SRE 檢查告警、降級、恢復後如何查漏補缺。 |

**走一遍 AC1 的取捨**　假設只允許全額退款，支付商支援冪等鍵與狀態查詢。

1. 客戶端請求 `POST /v1/orders/42/cancel`。後端核對擁有者，交易內以訂單唯一鍵保存退款意圖。受理可回 `202`，前端仍顯示處理中。支付端使用穩定冪等鍵。資料庫唯一約束本身無法保證外部只扣一次。
2. 回應遺失時優先 `GET /v1/orders/42/cancel`。方案一查原單，成本是多一次讀取。方案二直接人工對帳，避免重送但等待較久。若供應商無法確認結果，保留 pending 並交人工，不自行宣告失敗。若連是否支援冪等都未知，先問清楚再核准。
3. 下列為**模擬查單**的預算，與退款寫入分開。只有 UI 在讀取暫時斷線時再查一次，無權限就停止。等待上限含隨機退避。其他耗時仍須留在總期限內。

```json
{"budget":{"operation":"查原單","deadlineMs":2000,"timeoutMs":800,"backoffMs":[200]}}
```

**檢查公式**　`最長配置時間 = 單次上限 × (1 + 等待次數) + 等待總和`。本例為 `800 × 2 + 200 = 1800 ms`。期限設為 1,800 ms 仍符合公式，改成 1,799 ms 則退件。這是單一依賴的配置上限，沒有量測網路、排隊和其他處理時間。禁止重試時用 `[]`。預算未定可回 `budget: null` 且 `blocked: true`，不能核准。純本機流程可填 `budget: null` 並用 `noBudgetReason` 解釋原因，至少 8 字元。

**送下游前**　DBA 核對併發約束，Dev 核對契約能否實作，QA 模擬回應遺失，SRE 看 pending 時長和重複退款告警。需要完整 OpenAPI 校驗、圖形渲染或實際壓測時，另列驗證指令和結果。升級前已核准的舊文件保持原樣。尚未套用時可用 `/revise sd 依新版設計規格重做`，再 `/next`，後續需要重新核准。

#### 07 · DBA 資料庫管理

讀 SA 字典、SD 的不變量、查詢模式、容量與一致性要求，負責資料正確、查得動、救得回。

- **ERD** 標主外鍵、基數、可空性與孤兒資料。**Schema + Index** 給 DDL、關鍵查詢計畫、寫入成本、遷移與回滾。**Transaction** 用交易圖框出鎖、唯一約束、重複事件、提交點與跨服務補償。
- **Backup Plan** 定可容忍遺失多久的資料（RPO）、多久要恢復（RTO），附還原演練方法。**Data Governance** 指定權限、保留、稽核及清理規則。
- **交後端、Data、QA、SRE**。用兩個併發取消檢查唯一性，讀寫路徑對照索引，還原後比對筆數和業務總額。跨庫失敗沒有對帳機制時回 SD 和 Architect。

#### 08 · Dev 開發與獨立審查

讀核准介面、狀態、權限、資料約束與例外。先提交實作計畫，標示哪些專業適用。規格缺少重試條件回 SD，資料一致性衝突回 DBA。按需分工，四類工作不會自動各開一次模型。

| 專業 | 具體工作 | 交 QA 核對 |
|---|---|---|
| Front-end | 依設計系統拆元件、表單與查詢狀態，處理連點、讀屏與焦點 | 弱網時畫面可恢復，鍵盤可操作，重複點擊不觸發重複動作 |
| Back-end | 依契約實作驗證、物件權限、業務規則、交易和整合，記錄追蹤 ID | 不同身分權限、重送結果、資料庫及外部副作用次數 |
| Mobile | 處理平台權限、離線佇列、切到背景、程序重啟和重新連線 | 中途關閉再開能查原單，離線同步沿用同一操作識別 |
| Data | 定義來源、轉換、去重、重跑、延遲資料與報表口徑 | 同批重跑總額不變，資料管線圖能追到來源和異常列 |

**五項交付**　Code 對應變更檔案與原因，程式依賴圖對照 SD。Unit Tests 留反例與回歸結果。Documentation 說明用法、決策、風險與測試。Build Artifacts 列可重建指令、環境及產物位置。Tech Spike 以最小實驗驗證高風險假設，無需實驗時說明理由。

**實作與審查**　Dev 計畫核准後，由工程師指定 `/build` 的本機驗證命令。主責模型在隔離工作樹實作，另一家以 reviewer 角色獨立查規格落差、退化、測試盲點及風險，意見留在 session 的 `turns`。失敗至多自動修訂一次，修訂改用 high。須有實際差異、末次驗證通過、另一家的審查回合和核准結果才進 QA。審查不能代替人核准或產品測試。

#### 09 · QA 品質保證

依 PRD 的 AC、SA 例外、SD 契約、實作差異與審查結果找反例。測試設計應從需求開始，正式 QA 文件在實作之後交付。

- **Test Case** 寫前提、動作、預期、優先級、邊界與負例。**Test Plan** 指派單元、整合、端到端、負載與授權範圍內的防禦測試。AI 輸出需固定案例、評分規則和基準。
- **Bug Report** 記環境、重現、預期、實際、嚴重度與證據。**Test Automation** 記資料、指令與結果。**Coverage Report** 用需求對照圖列已覆蓋、未驗證與失敗項，附可重跑證據。
- **交 Dev 修正、PM 驗收、SRE 評估**。AC1 同時檢查 API、退款紀錄與支付端測試替身的成功次數。只有畫面截圖無法證明沒有重複退款。規則矛盾回 SA，缺失敗路徑回 SD。

#### 10 · DevOps 與 SRE

讀建置產物、NFR、資料復原要求與 QA 風險。DevOps 負責可重複交付，SRE 負責使用者感受到的可靠度與復原。

- **CI/CD Pipeline** 列檢查、測試、掃描、建置、預備環境、放行、冒煙測試與回滾。**Infra as Code** 記環境差異、配置、最小權限與祕密來源。用部署圖判斷故障波及範圍。
- **Monitoring Dashboard** 定義量測指標 SLI、目標 SLO、對外承諾 SLA、時間窗與錯誤預算。**Runbook** 的決策圖串起告警、定位、降級、回滾、驗證和聯絡順序。**Incident Report** 區別演練與真實事故，記時間線、根因、改善、負責人。**Security Test** 必須分別寫 SQL injection、XSS、command injection 的攻擊面、測試案例、預期攔截結果與執行指令，缺任一類就退件重寫。
- **交工程師、Dev、PM**。只在本機或已授權環境驗證 SQL 參數化、XSS 情境輸出編碼、命令與參數隔離等防護。查測試報告、失敗時的攔截結果和復原證據。演練未做就標未驗證，這一站不會自動部署。

#### 11 · 最終核對與工程師

**驗收矩陣** 將每條 AC 連到決策、版本、檔案、驗證輸出、Claude 異議與結論。**風險** 列出未知、回滾方法和負責人。追溯圖要能從失敗測試返回需求。工程師逐條判定通過、未通過或未知，有缺口就退回責任角色。確認當前差異後才使用 `/apply`，這一步只套用到工作目錄，不會推送或上線。

### 怎樣判斷專案完成

**先判斷流程有沒有正確執行，再判斷交付的軟體有沒有解決問題。** 一份 PRD、11 個核准、一個綠色測試結果各自回答不同問題。以「斷線重送不得重複退款」為例，驗收要能沿著同一條 AC 找到下面的證據。

| 驗收層次 | 可接受的證據 | 不能下結論的情況 |
|---|---|---|
| 需求可驗收 | PM 明訂角色、觸發條件、可觀察結果，SA 記錄狀態與禁止的轉移 | 只有「體驗要更好」或「要穩定」 |
| 設計可追溯 | SD 把 AC1 對到介面、時序、失敗復原，DBA 指出併發保護 | 只有成功路徑，沒有說明外部已成功但本機沒收到回應時怎麼辦 |
| 實作有反例 | 同一測試先在舊版重現，再在新版通過。對照帳務及支付替身，重送後成功退款筆數為 1 | 只有畫面截圖、Git 狀態或模型說「已測試」 |
| 審查與放行 | QA 回填 AC1 的測試位置、指令、輸出及版本，保留 Claude 異議，SRE 列告警與回滾驗證，人核對當前差異 | 測試沒跑、異議未釐清、版本已改或關鍵指標未知 |

**建議每個專案另記三項數據**。需求驗收率 = 有證據通過的 AC 數 ÷ 承諾的 AC 總數。追溯完整率 = 能連到決策、檔案、測試與結論的 AC 數 ÷ 承諾的 AC 總數。另列關鍵失敗與未知的件數，不讓平均值掩蓋阻塞。總數為零時標「未定義」。這些是專案驗收方法，目前需由 QA 與工程師核對，沒有自動算出真實產品的通過率。

#### 核對自己這次的紀錄

在 VS Code 打開 `docs/agora/<流程名>/`。先看 `run.json` 的當前版本，再看核准文件與 `*-dev.diff`。原生對話的引擎紀錄在同一流程的 `.agora-data/sessions/`。只有直接交稿的階段可能只有 `author / revision`，沒有引擎 session。以下唯讀指令在本機列出有效版本、檔案雜湊及實作審查結果，無須提供金鑰。

```powershell
# Windows PowerShell，填入原生流程目錄，例如 docs/agora/default
$dir = Read-Host '含 run.json 的原生流程目錄'
$run = Get-Content -LiteralPath (Join-Path $dir 'run.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$run.approved | Select-Object id,file,author,session,@{Name='HashOK';Expression={
    (Get-FileHash -LiteralPath (Join-Path $dir $_.file) -Algorithm SHA256).Hash -eq $_.hash
}} | Format-Table
if ($run.build.session) {
    $path = Join-Path $dir ".agora-data/sessions/$($run.build.session).json"
    $build = Get-Content -LiteralPath $path -Raw -Encoding UTF8 | ConvertFrom-Json
    $build.turns | Select-Object provider,role,ok | Format-Table
    $build.verify_runs | Select-Object ok,output_tail | Format-List
    $build.verdict.outcome
} else { '尚無已通過的實作證據' }
```

只要有 `HashOK=False` 就先停下核對文件。若沒有實作紀錄，回查 Dev 的核准版本、驗證命令及失敗原因，不要把設計稿視為實作成果。

### 自動驗收與實測數據

#### 提問前後對照

2026-12-13，比較 `4749669` 與 v0.11.0。每列各有自己的分母。離線重播測程式如何處理候選問題，真模型測 SA 會提出什麼問題。

| 測量方式 | 舊版 | v0.11.0 |
|---|---|---|
| 離線，6 道已答題仍被拿來問 | 6/6 | 0/6 |
| 離線，4 道新題仍有提問 | 4/4 | 4/4 |
| Codex 訂閱，週報遇國定假日 | 追問假日排程 | 保留追問，引用週一 09:00 |
| Codex 訂閱，需求已完整的待辦清單 | 另問內部識別方式 | 僅審閱文件 |
| 兩案合計，重問已答題／額外問內部細節 | 0／1 | 0／0 |
| 兩案合計，輸入／輸出 Token | 49,036／4,583 | 50,716／4,226 |

兩個合成案例各跑一次新舊版，共 4 次 GPT-6.2-Sol。兩版都沒有重問已答題，新版少問一次內部細節，但輸入量增加。樣本不足以推論真實重問率或節省額度。完整原始碼可用 `node eval/decisions/replay.mjs` 離線重播，需含基準提交的 Git 歷史。逐案數字見原始碼 `eval/decisions/README.md`。

**同日模擬交接**　11 站對話各有方法紀錄，3 個新選擇、8 次沿用，仍核准 11 份文件。原生案例另有 1 項訪談決策。終端案例在 PM 和規劃後退回再跑，外部記憶關閉時寫入 0 次，開啟時寫入 5 次（2 項後來失效、3 項仍有效）。沿用答案不重複寫入。

#### 先前的流程驗收

**2026-12-12，Windows，使用暫存專案。** 下表按測試案例分列。同一流程重跑不會累加成更多功能。

| 驗證什麼 | 實際觀察 | 可以證明的範圍 |
|---|---|---|
| 主機能找到入口嗎 | Codex CLI 0.147.0 的 `skills/list` 和 Claude Code 2.1.252 的初始化命令清單皆列出 `start`、`agora-start`、`agora-pm` | 兩個 CLI 可探索專案 Skill。未操作 VS Code 圖形介面。 |
| 新版原生流程如何交接 | 可攜版重跑 1 案。11 份有效文件、56 項輸出、11/11 雜湊一致、1 份失效。有效文件中 1 份由測試程式直接交稿、10 份由模擬委派產生。 | 兩個入口可接續同一版，退回後舊核准失效。沒有把模型評分當成測試。 |
| 本案的模型活動 | 11 個引擎 session、14 個模擬回合，含 2 個 Claude 審查回合。 | 這是本案的引擎記錄，不含原生直接交稿與外層對話。 |
| 實作與放行 | 本機命令 2/2 次成功，修改本機差異檔後拒絕套用，恢復正確版本後只允許套用一次。 | 測試用 `git status --short`，產物為 `agora-mock.txt`。沒有串接金流或執行退款。 |

**原生入口驗收**　[原生測試](vscode/test/native.mjs) 以不同 Node 行程模擬兩個主機操作同一專案，成功時有兩行 PASS。第一組驗證訪談、交稿、換主機接續與拒絕過期核准。第二組走完 11 站，驗證隔離實作、審查及拒絕被改動的差異檔。測試資料由程式建立，暫存目錄獨立。若失敗先看斷言與標準錯誤，再檢查本機引擎是否重新建置。另已用實際 CLI 查詢 Skill 清單。未向模型提交真實需求，未驗證 VS Code 圖形介面的自動選技或對話品質。

**另一組對照實驗**　以下的 V1 終端機與擴充測試在規劃後退回 PM，所以每次有 2 份失效文件。上表原生測試在 PM 草稿就退回，只有 1 份失效。兩組都沒送出真實模型需求或使用付費 API。這些數字無法衡量 AI 判斷正確率、Token 節省率、安全覆蓋率或生產效能。

| 問題 | 程式驗收與本次觀察 |
|---|---|
| 角色有沒有漏交 | 11 站、56 項預設輸出。程式檢查欄位、內容長度、選項、推薦範圍、blocked、圖解開頭等。結構失敗至多重做一次。等級與模型見[兩種主責與模型分級](#兩種主責與模型分級)。上限 36 是呼叫預留數，非實際 Token。 |
| SD 如何證明會擋錯 | 對 10 項輸出和 26 個標籤分別抽掉一項驗證拒絕，另驗兩種圖的 Mermaid 圍欄、標頭和非空內容，時間預算檢查型別、負數、邊界、無重試和不適用。程式不判讀整份語義、不解析 OpenAPI，也不保證 Mermaid 能渲染。 |
| 有無外部記憶能否交接 | 關閉、開啟工具各跑一次。每次核准 11 份有效文件，退回 PM 保留 2 份失效版，11 份雜湊皆相符。決策另存成功分別為 0、13 次。SD 確實收到新版 PM 選擇和修訂，Dev 在此案例收到完整 SD，修改副本後交接被擋。 |
| 有沒有審查、測試和人工放行 | 每次實作中模擬 Claude 審查 2 回合，本機驗證執行 2 次。`git status --short` 僅驗證指令可執行。套用前原專案沒有模擬檔，重開後套用一次成功，重複套用、超額旁問被拒。另測旁問和 VS Code 選單替身，未操作真實編輯器。 |
| 專案回歸 | Rust 工作區測試 257 通過、0 失敗、3 略過。前端 24 個模組、2 支一般腳本完成語法、引用與離線快取檢查。這些是測試件數，不是程式碼覆蓋率。 |

#### 自己重跑

以下在原始碼根目錄執行，需要 Rust、Git、Node.js 20 以上，測試會自行建立暫存訂單專案與模擬伺服器。預設使用本機 4799、4800 兩個埠，可用 `AGORA_TEST_PORT` 改起始埠。可攜版使用者可先按操作手冊做 `--demo` 手動走查。

```powershell
# Windows PowerShell，原始碼根目錄
cargo build --locked -p agora-server --bin agora-server
cargo test --workspace
node scripts/check-web.mjs
$env:AGORA_TOOL_ROOT = ''
node vscode/test/harness.mjs
# 選用，依工具說明安裝本機 agent-memory 後，在同一終端再跑
$env:AGORA_TOOL_ROOT = "$PWD\target"
node vscode/test/harness.mjs
```

每次 `harness.mjs` 測試應看到三行 `PASS`，分別為 SD 與記憶、11 站流程、旁問與選單。若第二次仍是 `memory records 0`，先檢查本機工具是否已安裝，再查 `history[].memoryError`。取 `PASS · 11 stages … apply` 後的資料夾路徑，可自行核對數據。

```powershell
# Windows PowerShell，輸入剛才顯示的測試資料夾
$root = Read-Host '測試資料夾'
$dir = Join-Path $root 'history'
$r = Get-Content (Join-Path $dir 'run.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$r.approved | Select-Object id,file,decision,@{Name='HashOK';Expression={
    (Get-FileHash -LiteralPath (Join-Path $dir $_.file) -Algorithm SHA256).Hash -eq $_.hash
}} | Format-Table
$r.history | Where-Object { $_.stale } | Select-Object reopen,reason,stale | Format-List
$session = Get-Content (Join-Path $root "data/sessions/$($r.build.session).json") -Raw -Encoding UTF8 | ConvertFrom-Json
$session.turns | Select-Object provider,role,ok | Format-Table
$session.verify_runs | Select-Object ok,output_tail | Format-List
```

**真實專案的放行條件**　把示範的 Git 指令換成能檢查業務的測試。以 AC1 為例，在隔離環境讓支付替身成功但遺失回應，再重送相同操作，查詢狀態及帳務，預期同一筆訂單只有一筆退款成功。留存修正前失敗、修正後通過的測試、資料筆數、差異和審查意見。沒有可重現證據就標「未知」。驗收通過率可用「有證據通過的 AC 數 ÷ 本輪承諾的 AC 總數」，未測項保留在分母，另列失敗與未知。若關鍵條件仍未知，先退回責任角色。

### 用 Obsidian 累積跨專案經驗

可以用 Obsidian 管理**值得再用的決策**。例如把「結果未知」連到「查單取代重送」與「斷線回歸案例」。[Properties](https://obsidian.md/help/properties) 可記角色、來源和版本，[內部連結](https://obsidian.md/help/links) 可串起原因、證據與後來推翻它的案例。這能讓人回查脈絡，但沒有量測模型準確率提升。V1 不會自動索引整個 Vault，也沒有啟用同步、外掛或付費服務。

**建議分開保存**　以獨立本機 Vault 整理筆記，別把流程目錄當作可自由編輯的筆記庫。下例從測試的 `history` 或正式流程目錄擷取當前核准的 SD，核對雜湊後新增一份來源副本和一張決策卡。先確認允許複製完整文件到所選位置，避免雲端同步資料夾。資料夾需已存在。相同檔名會停止，原始檔保持不變。

```powershell
# Windows PowerShell，$historyDir 填入含 run.json 的目錄
$historyDir = Read-Host '流程目錄'
$vault = Read-Host '獨立本機 Vault 目錄'
$run = Get-Content -LiteralPath (Join-Path $historyDir 'run.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$sd = $run.approved | Where-Object { $_.id -eq 'sd' }
if (!$sd -or $sd.file -notmatch '^\d+-sd\.md$') { throw '找不到有效的 SD 版本' }
$source = Join-Path $historyDir $sd.file
$sha = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant()
if ($sha -ne $sd.hash) { throw '版本不符，請先回 Agora 確認' }
$id = $sha.Substring(0,12)
$snapshot = Join-Path $vault "SD-$id.md"
$card = Join-Path $vault "Decision-$id.md"
if ((Test-Path -LiteralPath $snapshot) -or (Test-Path -LiteralPath $card)) { throw '此版本已存在' }
[IO.File]::Copy($source, $snapshot, $false)
@"
---
role: sd
source_file: $($sd.file)
source_sha256: "$sha"
status: snapshot
---
# 決策與依據
$($sd.decision)

來源 [[SD-$id]]
## 適用前提與失效條件
## 反例、測試結果與重評日期
"@ | Set-Content -LiteralPath $card -Encoding UTF8
```

在 Obsidian 開啟 `Decision-…`，點來源連結看當時的完整設計。填上適用前提、測試結果與失效條件。退回重做後，以當前 `run.json → approved` 的檔名和雜湊為準，舊卡自行標為過期。**帶到新案**時另寫一份脫敏的需求摘要，包含新需求、適用前提和選定經驗，在 PM 第一次提問輸入 `@摘要檔完整路徑.md`。只讀指定檔案，`[[連結]]` 不會自動展開。

### 為何用 uv

**原理**　uv 是用 Rust 寫的單一執行檔，取代 pip、venv、pip-tools 與 pyenv 的組合。

1. 解析器讀 `pyproject.toml` 的需求，一次算出所有平台都適用的相依版本，寫成 `uv.lock`。
2. 下載的套件放在全域快取，各專案的 `.venv` 用硬連結或複製取用，同一版本只下載一次。
3. `uv run` 執行前先比對 `.venv` 與鎖檔，不一致就先同步，所以每次跑的都是鎖定的版本。
4. Python 直譯器本身也由 uv 下載與管理，不依賴系統安裝的版本。

**為什麼用在這裡**　工具版本要能重現：同一份鎖檔，你的電腦、CI 和新複製的 Agora 會裝出一樣的環境。不碰系統 Python，也就不會和其他專案互相污染。一個指令就能建環境並執行，不必先手動 `python -m venv`、`activate`、`pip install`。

Python 工具統一由 uv 管理。`pyproject.toml` 描述 Python 版本與專案需求，`uv.lock` 固定解析結果。`uv run --locked` 在專案的 `.venv` 同步後執行，鎖檔不符即停止，避免把套件裝入系統 Python。腳本目前只用標準函式庫。SkillSpector、Agent Reach 與 Graphify 各由 `uv tool install` 建立獨立環境，agent-memory 用上游工作區的 `uv sync --frozen`。這些工具的版本另外固定在 `scripts/tools.py` 與 `scripts/tools.lock.json`，未由根目錄鎖檔代管。各角色注入哪個技能、掃描結果與實測數據見[工具和個站](docs/v1-tools.md)。Rust 仍由 Cargo 管理，JavaScript 工具沿用 Node。

## 原有功能目錄

以下章節說明原有桌面、網頁、快速交辦與通用引擎。VS Code 團隊工作台 的角色、記憶、額度及驗收方式以上方專節為準。

1. [Agora 是什麼](#1-agora-是什麼)
2. [快速開始](#2-快速開始)
3. [使用方法（由核心到進階）](#3-使用方法由核心到進階)
4. [系統架構：分層與互動](#4-系統架構分層與互動)
5. [核心流程是怎麼寫出來的](#5-核心流程是怎麼寫出來的)
6. [怎麼呼叫 Claude 與 Codex](#6-怎麼呼叫-claude-與-codex)
7. [隔離、套用與證據等級](#7-隔離套用與證據等級)
8. [MCP](#8-mcp)
9. [用到的技術與軟體](#9-用到的技術與軟體)
10. [這套系統是怎麼開發出來的](#10-這套系統是怎麼開發出來的)
11. [專案結構與開發指令](#11-專案結構與開發指令)
12. [限制](#12-限制)
13. [文件地圖](#13-文件地圖)

版本紀錄不放在這裡，請看 [docs/CHANGELOG.md](docs/CHANGELOG.md)。

---

## 1. Agora 是什麼

**Agora 不是另一個 agent，而是包在 agent 外面的 harness。**
外層的工作流程由程式寫死，每一段都能單獨測試；真正動手寫程式的是 Claude Code 與 Codex 這兩個 coding agent。只有在每一片實作裡面，才由它們自己決定讀哪些檔、改幾次。

Agora 負責模型以外的事：

| 職責 | 做法 |
|---|---|
| 決定誰做什麼 | Claude 分析與實作，Codex 設計與審查；修訂一定交給「不是審查者」的那一家 |
| 把「什麼叫完成」交給程式 | 驗收標準在你核准時封存（SHA-256）；測試由程式執行；審查回覆是 JSON，逐條查證 |
| 不清楚就問，但一定附答案 | 分析師對每個不清楚的地方都給預設答案；你沒回答就照預設做 |
| 不合格就給修法 | 每條沒通過的驗收條件都附「建議修法」，自動送回修訂，也顯示給你 |
| 隔離 | 在 git worktree 裡寫；你按「套用」才會改到你的資料夾；Agora 不替你 commit；套用前掃描新增的程式有沒有寫死的金鑰 |
| 管額度 | 只用 CLI 訂閱，不用 API key；額度到門檻（預設 97%）就改派給另一家或停下 |

### 四個名詞

| 名詞 | 一句話 |
|---|---|
| **程式庫** | 一個資料夾。Agora 在這裡工作，不替你 commit。 |
| **議題** | 一個想法，還說不出「做完長什麼樣」。先記下來，請 Claude 和 Codex 討論，想清楚了再轉成專案。 |
| **專案** | 講得出「做完長什麼樣」的工作，交給 Agent 團隊。 |
| **交付** | 專案套用後留下的紀錄；回歸驗收、維護都從這裡開始。 |

開工前只問一句：**「做完長什麼樣，我講得出來嗎？」**
- 講得出來而且很小 → **小修改**
- 講得出來 → **專案**
- 講不出來 → **議題**

---

## 2. 快速開始

### 需求

- Windows 10／11（內建 WebView2）
- [Claude Code CLI](https://docs.claude.com/en/docs/claude-code) 與 [Codex CLI](https://github.com/openai/codex)，都用**訂閱帳號**登入
- git（隔離工作區需要）
- 自己編譯時另需 Rust 1.80+

### 安裝

到 [Releases](https://github.com/cdexswzaq0110/Agora/releases) 下載 `Agora_<版本>_x64-setup.exe` 安裝。安裝後會自動更新，更新檔都經過簽章驗證。
安裝檔沒有程式碼簽章，Windows 會跳出 SmartScreen，請按「其他資訊」→「仍要執行」。

### 登入兩個 CLI

在一般的 PowerShell 執行：

```powershell
claude auth login
```

```powershell
codex login
```

用 `claude auth status` 確認 `"loggedIn": true`。

### 第一個專案

1. 打開 Agora，首頁就是「新專案」。
2. **程式庫**：選一個已加入的資料夾，或選「新資料夾或其他資料夾…」貼上路徑。路徑不存在時，Agora 會建立這個資料夾。
3. **做完長什麼樣**：寫要做什麼、怎麼算完成，可以直接貼題目。
4. 按 **交給 Agent 團隊**。

接下來的流程見下一節。

---

## 3. 使用方法（由核心到進階）

```mermaid
flowchart TB
    subgraph L1["第 1 層・核心：交給 Agent 團隊"]
        A1["寫下做完長什麼樣"] --> A2["核准關卡<br/>回答問題、核准"] --> A3["自動實作、測試、驗收"] --> A4["結果頁<br/>回答、接續或套用"]
    end
    subgraph L2["第 2 層・捷徑與前置"]
        B1["小修改<br/>很小、很明確的改動"]
        B2["議題<br/>想法還不清楚：先討論出驗收標準"]
    end
    subgraph L3["第 3 層・交付之後"]
        C1["維護頁<br/>健康狀態、待辦、影響分析"]
        C2["回歸驗收"]
    end
    subgraph L4["第 4 層・進階與其他介面"]
        D1["討論／辯論／圓桌／單人／協做／工作坊"]
        D2["專案團隊（18 個角色）"]
        D3["VS Code／手機／MCP"]
    end
    B2 -->|轉成專案| A1
    A4 -->|套用| C1
    C1 --> C2
```

### 3.1 核心：交給 Agent 團隊（完整流程）

**① 需求分析（Claude）與設計（Codex）**

- 分析師會先確認執行環境（語言版本、已安裝的套件），再寫需求分析文件。
- 你沒說的細節（數字、上限、計算方式……），分析師會直接決定，寫進「假設與待確認問題」。
- 說得不清楚、選錯會改變做法的，寫進「**需要你確認（沒回答就照預設）**」，而且每一條都附**預設答案**和選錯的影響。
- 查得到的事分析師自己查，不拿來問你；你回答之後，只會再問這個回答新打開的問題（方法是 [grill-me](docs/SKILLS.md#grill-me需求釐清)，最多 3 輪）。
- 驗收標準只來自你的要求；分析師自己補的要求不會列入驗收。
- 架構師用**垂直切片**拆任務（最多 3 片），每片都自帶測試、可以單獨驗證，並分派給 Claude 或 Codex。

**② 核准關卡（停下來等你）**

右邊的決策欄會列出：

- **需要你回答（N）**：每題一個輸入框，框裡寫著「留空就照預設：…」。
- **我替你決定的（M）**：預設收起來；不同意就直接改。
- 驗證指令：自動偵測（`cargo test`、`npm test`、`pytest`、`go test ./...` 等），可以修改。

按鈕會依你有沒有填答案改變：

| 你做了什麼 | 按鈕 | 結果 |
|---|---|---|
| 什麼都沒填 | 核准並開始實作 | 全部照預設做 |
| 填了任何一題 | 送出回答，更新文件 | 分析師依你的回答更新需求與驗收標準，再讓你核准 |
| 想改文件本身 | 切到「編輯」，或對段落留言後「要求修訂」 | 最多修訂 2 次 |

核准時，程式會把驗收標準切成 AC1…ACn 並**封存**，之後的驗收都只對照這一份。每一條都要寫「（驗證：怎麼判定）」；有缺漏時，程式會先自動請分析師補一次，再交給你核准。
取消勾選「核准後才實作」，就會全自動進行，不停下來。

**③ 實作、測試、驗收（自動）**

1. 每一片在隔離工作區實作，做完立刻跑驗證指令。
2. **規格審查**：審查者逐條判定每條驗收條件（通過／不通過／無法確認），通過一定要附證據。
3. 有不通過的條件 → 審查者附上**建議修法** → 由另一家依修法修改 → 再驗證、再審查（有修訂上限）。
4. 全部通過才做**品質審查**；有高嚴重度的問題也會送回修訂。高嚴重度的發現要指得出工作區裡的檔案位置；查不到位置的會降為「中」，不單獨觸發修訂。

**④ 結果頁**

- **結論**：附證據等級（見 [7.2](#72-證據等級)）。
- **驗收合約**：每條的判定、證據，沒通過的附「建議修法」。
- **需要你回答**：每條沒通過或無法確認的條件，都有 ○要修 ○算通過 和說明欄。預設選「要修」；說明欄留空，就照建議修法做。
  - 按 **交給團隊繼續修** 會開一個**接續專案**：沿用同一份文件、驗收合約和工作區，先處理你的回答，再重新逐條驗收。
  - 全部選「算通過」就不用再修，直接套用。
- **工作區**（在結論正下方）：看 diff，按 **套用到程式庫**（不 commit）或 **丟棄**。套用前會掃描新增的行；看起來像真的金鑰（私鑰、Anthropic／OpenAI／GitHub／AWS 等 token）就先停下來，你確認後才套用。

套用時，交付紀錄會寫進程式庫的 `docs/agora/`。

> 執行中隨時可以**插話**（下一則發言起生效）或**停止**。

### 3.2 小修改

適合很小、很明確的改動：實作 → 測試 → 審查，最多修訂一次，不寫文件、不停下來。一樣在隔離工作區，套用仍由你決定。

### 3.3 議題 → 專案

想法還說不出「做完長什麼樣」時，先建一個議題，請 Claude 和 Codex 討論出驗收標準，再「轉成專案」。

### 3.4 交付之後：維護

「維護」頁會顯示：

- 健康狀態：通過幾條、哪些沒有證據、哪些檔案在交付後被改過。
- 維護待辦。
- 影響分析：改這個檔案要重驗哪些條件。

待辦可以一鍵交給 Agora。**回歸驗收**是唯讀的，會對照目前的程式碼重新逐條判定。

### 3.5 進階

| 功能 | 說明 |
|---|---|
| 單人 | 一個模型直接回答或動手做 |
| 協做 | 執行者 →（驗證）→ 審查者 → 不通過就修訂 |
| 討論 | 第一輪各自獨立作答 → 互相回應 → 總結共識與分歧 |
| 辯論 | 正反方攻防 → 雙方模型交叉裁判；意見不一致就標示分歧 |
| 方案工作坊 | 獨立提案 → 互評 → 整合成方案 →（紅隊）→ 核准 → 實作 |
| 專案團隊 | 18 個角色、五個階段（構想收斂 → 可行性 → 需求與體驗 → 技術設計 → 任務拆分），每個階段都等你核准 |
| 每日技術情報 | Hacker News、GitHub Trending、Lobsters、Reddit、dev.to、Hugging Face Papers，整理成附來源的繁體中文摘要 |
| 用量 | Claude／GPT 的 5 小時窗與每週窗剩餘額度、歷史與統計 |

### 3.6 稍後看：網址、圖片、影片 → Obsidian 筆記

常常存了網址、截圖或影片卻忘記看？導覽列 **稍後看**：

- 貼上網址或文字、Ctrl+V 貼圖片、把圖片或影片拖進來；手機可以選相簿，或從 YouTube、瀏覽器「分享 → Agora」。
- Agora 先自己讀內容：網頁全文、`yt-dlp` 抓影片字幕（沒有字幕就在這台電腦上把語音轉成文字，[要先設定](docs/tech/20-inbox-obsidian.md#沒有字幕的影片語音轉文字)）、`ffmpeg` 截影片畫面；再交給一個 CLI 模型整理成「一句話、重點、細節與數字、可以做的事、要不要看原文」。
- 每一則自動分類，存成 **Obsidian 筆記**：`筆記庫/稍後看/<分類>/<日期> <標題>.md`，附屬性（來源、標籤、未看／已看）；`稍後看/首頁.md` 列出還沒看的。
- 每則都寫明「整理時看到的是什麼」（全文、字幕、只有標題……），內容不夠時模型不會亂編。

詳見 [技術說明 20](docs/tech/20-inbox-obsidian.md)。

### 3.7 備忘錄

導覽列 **備忘錄**：一面便利貼牆。每張便利貼是一個**大類**（例如「考試」），底下列出它的**項目**。

- 大類：新增、改名、換顏色（六種）、釘選到最前面、刪除（連同裡面的項目）。
- 項目：按 Enter 連續新增，打勾完成，點文字修改，✕ 刪除；已完成的排到下面，可以一次清除。
- 存在電腦的 `memos.json`，配對過的手機看到的是同一份。
- 不經過模型，不花額度。

### 3.8 其他介面

- **VS Code**：側邊欄交辦目前的資料夾，在面板核准，用 VS Code 的 diff 編輯器比對再套用；選取程式碼按右鍵，可以把檔案與行號帶進任務。見 [vscode/README.md](vscode/README.md)。

  ```powershell
  uv run --locked scripts/package_vscode.py
  ```

- **手機**：頁尾「手機連線」有 QR code 與 6 位數配對碼。
  - 出門在外：用 Tailscale（HTTPS，可以安裝成 App、收通知）。
  - 在家：同一個 Wi‑Fi，走區網 HTTP。
- **MCP**：在 Claude Code 或 Codex 裡呼叫 Agora，見 [第 8 節](#8-mcp)。

---

## 4. 系統架構：分層與互動

### 4.1 分層

```mermaid
flowchart TB
    subgraph UI["介面層（同一套 web/）"]
        DESK["桌面視窗<br/>Tauri 2 + WebView2"]
        BROW["瀏覽器"]
        PWA["手機 PWA"]
        VSC["VS Code 擴充<br/>webview"]
    end
    MCPC["Claude Code／Codex<br/>（MCP 用戶端）"] -->|stdio JSON-RPC| MCPS["agora-mcp.exe"]
    subgraph SRV["伺服器層 agora-server（axum）"]
        GUARD["信任模型<br/>本機信任、配對 cookie、同源 JSON、CSP"]
        API["REST API + SSE 事件流"]
    end
    subgraph CORE["引擎層 agora-core"]
        ENG["Engine<br/>排程、成本上限、額度保護、改派"]
        RUN["Runner<br/>一個專案一個執行者"]
        MODES["modes<br/>交付流程、工作坊、協做、討論、辯論"]
        PIPE["pipeline / prompts<br/>分析師、架構師、執行者的提示詞"]
        REV["review<br/>驗收合約、解析、查證、救回"]
        GIT["git<br/>初始快照、worktree、diff、套用、指紋"]
        SK["skills<br/>harness 方法注入與收據"]
        ST["store<br/>%APPDATA%\\Agora 的 JSON"]
    end
    subgraph PROV["提供者層 Provider trait"]
        PC["ClaudeProvider"]
        PX["CodexProvider"]
        PM["MockProvider<br/>測試、示範"]
    end
    subgraph EXT["外部 CLI（你的訂閱）"]
        CL["claude -p<br/>stream-json"]
        CX["codex exec --json"]
        CA["codex app-server<br/>帳號與額度"]
    end
    DESK & BROW & PWA & VSC --> GUARD --> API --> ENG
    MCPS -->|HTTP| API
    ENG --> RUN --> MODES
    MODES --> PIPE & REV & GIT & SK
    ENG --> ST
    MODES --> PC & PX & PM
    PC --> CL
    PX --> CX
    PX --> CA
```

| 層 | 位置 | 負責 |
|---|---|---|
| 介面 | `web/`（原生 HTML／CSS／JS、無建置步驟）、`vscode/`、`src-tauri/` | 畫面、核准、回答框、diff；桌面殼另有系統匣、用量小工具、通知、自動更新 |
| 伺服器 | `crates/agora-server` | HTTP API、SSE 即時事件、配對與信任、內嵌前端、MCP server |
| 引擎 | `crates/agora-core` | 所有流程與規則；不依賴任何 UI |
| 提供者 | `crates/agora-core/src/provider` | 啟動 CLI、解析串流、計費防護、讀額度 |

為什麼只用一個 HTTP 伺服器：手機一定要走 HTTP，所以桌面也走 HTTP，只維護一套前端，頁面裡沒有 Tauri IPC（[ADR-0002](docs/adr/0002-rust-core-embedded-http-tauri-shell.md)）。

### 4.2 一次「交給 Agent 團隊」的互動

```mermaid
sequenceDiagram
    actor U as 你
    participant W as 介面（web／VS Code）
    participant S as agora-server
    participant E as Engine／Runner
    participant C as Claude Code CLI
    participant X as Codex CLI
    participant G as git worktree

    U->>W: 寫下做完長什麼樣，按「交給 Agent 團隊」
    W->>S: POST /api/quick
    S->>E: start_quick（建立程式庫、偵測驗證指令）
    E->>C: 需求分析（唯讀）
    C-->>E: 需求分析文件（含「需要你確認」與預設答案）
    E->>X: 設計與任務分派（唯讀）
    X-->>E: 切片設計 T1…T3
    E-->>W: SSE：等待核准
    U->>W: 回答問題／核准
    W->>S: POST /api/sessions/{id}/decide
    S->>E: 封存驗收合約 AC1…ACn
    E->>G: 初始快照（非 git 時）＋建立 worktree
    loop 每一片
        E->>C: 實作 Tn（可寫入 worktree）
        E->>G: 執行驗證指令
    end
    E->>X: 規格審查（唯讀，回傳 review.result JSON）
    X-->>E: 逐條判定＋證據＋建議修法
    alt 有不通過
        E->>C: 依建議修法修訂（另一家）
        E->>X: 再驗證、再審查
    end
    E->>X: 品質審查
    E-->>W: SSE：結論、驗收合約、需要你回答
    U->>W: 交給團隊繼續修／套用
    W->>S: POST /continue 或 /workspace/apply
```

所有畫面都透過 **SSE**（`/api/sessions/{id}/events`）即時更新：發言逐字串流、階段、驗證結果、審查判定。

### 4.3 大 agent 調度小 agent

- **大 agent 是程式**：`Engine` 管所有專案，每個專案有一個 `Runner`，依固定流程決定下一步做什麼、叫哪個模型、給什麼權限、看得到哪些發言。
- **小 agent 是一次 CLI 呼叫**：Runner 填一張派工單（`TurnPlan`：模型、角色、任務、唯讀或可寫、注入的 skill），啟動 `claude -p` 或 `codex exec`，做完就結束。
- 三種調度：依序、平行（tokio `JoinSet`，同一輪的成員看不到彼此）、有上限的迴圈（實作 → 驗證 → 審查 → 修訂）。
- 小 agent 之間不直接對話，只透過存在紀錄裡的文件交接；重要說法（測試通過、檔案存在）都由程式查證。
- 怎麼減少幻覺，以及真實紀錄的數據：[技術文件 21](docs/tech/21-agent-hierarchy.md)。

---

## 5. 核心流程是怎麼寫出來的

### 5.1 程式對照

| 步驟 | 程式 |
|---|---|
| 一鍵開始、選程式庫、建立資料夾、偵測驗證指令 | `engine/quick_ops.rs::start_quick`、`quick.rs::suggest_verify` |
| 交付流程主體 | `engine/modes.rs::deliver` |
| 分析師、架構師、切片執行者的提示詞 | `pipeline.rs::ask_requirements`、`ask_design`、`ask_build_task` |
| 方法論（harness skill） | `skills.rs` 依階段注入 `harness/se/*`、`harness/sd/*`；skill 本體點名的參考資料一起注入；每則發言記錄用了哪個 skill、版本與參考資料 |
| 核准關卡、修訂、封存合約 | `engine/modes.rs::approval_loop`、`engine/ops.rs::decide` |
| 實作 → 驗證 → 審查 → 修訂 | `engine/modes.rs::plan_build_loop` |
| 一次審查最多兩次回覆、查證、救回 | `engine/modes.rs::review_attempts`、`review.rs::parse_spec_review`、`SpecParse::salvage` |
| 建議修法 | `review.rs::AcResult::fix`、`fix_or_reason`；`prompts.rs::ask_spec_review` |
| 接續（結果頁的回答） | `engine/ops.rs::continue_deliver`、`engine/modes.rs::deliver_continued` |
| 證據等級 | `grade.rs`、`review.rs` |
| 隔離 | `git.rs::ensure_baseline`、`create_worktree`、`diff`、`apply`；`engine/runner.rs::ensure_workspace` |
| 驗收合約補齊、品質發現位置查證 | `review.rs::contract_gaps`、`split_verification`、`check_quality_locations`；`engine/modes.rs::approval_loop` |
| 套用前金鑰掃描 | `secrets.rs::scan_patch`；`engine/ops.rs::apply_workspace_checked` |
| 驗收條件寫的測試由程式核對 | `review.rs::apply_test_checks`；`engine/modes.rs::review_attempts` |
| 偵測測試被改弱 | `testguard.rs::weakened`；`engine/modes.rs::weakened_tests` |
| 失敗變教訓（記憶建議） | `review.rs::lesson`；`engine/runner.rs::set_verdict` |
| 登入過期時改派 | `engine/mod.rs::single_call`、`mark_unavailable` |
| 稍後看（網址、圖片、影片 → Obsidian 筆記） | `inbox.rs`、`engine/inbox_ops.rs`、`agora-server/src/inbox_api.rs`、`web/js/inbox.js` |
| 備忘錄 | `engine/memo_ops.rs`、`store.rs::memos`、`agora-server/src/memo_api.rs`、`web/js/memos.js` |

### 5.2 設計原則（每一條都寫進程式並有測試）

1. **先核准再實作**：最花額度、風險最高的實作，一定排在人的判斷之後（[ADR-0003](docs/adr/0003-workshop-approval-gate.md)）。
2. **驗收合約先封存**：核准時從「驗收標準」切出 AC1…ACn，計算 SHA-256；審查回覆的 `contract_sha256` 對不上就不算（[ADR-0006](docs/adr/0006-delivery-pipeline.md)）。
3. **審查由程式查證，但不全有或全無**：
   - 回覆是 `review.result` JSON；每條恰好一次。
   - 通過一定要有證據：`command`（引用真的跑過的驗證輪次）、`code`（工作區裡存在的檔案）、`doc`。
   - 查不到證據的「通過」只會降為「無法確認」，其他判定照常採用；不通過一定送回修訂。
   - 條件寫了測試名稱時，程式自己到驗證輸出和工作區核對；測試被刪弱時，程式從改動裡找出來交給審查者。
4. **版本指紋**：驗證前、審查前、審查後各取一次 git 指紋；審查期間工作區有變動，那次審查就作廢。
5. **成本一定有上限**：每個專案都有發言上限（硬上限 24）、修訂上限、方案修訂上限（2 次）；到上限就交付目前的結果，並記錄原因。
6. **不默默丟資料**：記憶壓縮、拒收、防護、改派、來源失敗，都會寫成看得見的紀錄。

### 5.3 審查的狀態機

```mermaid
stateDiagram-v2
    [*] --> 第1次回覆
    第1次回覆 --> 採用: 格式與證據都對
    第1次回覆 --> 第2次回覆: 有問題（附上次的不通過，要改判必須說明理由）
    第2次回覆 --> 採用: 格式與證據都對
    第2次回覆 --> 部分採用: 只剩「通過但查不到證據」
    第2次回覆 --> 無法採用: JSON 壞掉／合約不符／缺條件
    部分採用 --> 採用: 那幾條降為「無法確認」
    採用 --> 品質審查: 全部通過
    採用 --> 修訂: 有不通過（附建議修法）
    採用 --> 等你回答: 只剩無法確認
    修訂 --> [*]: 再驗證、再審查
    品質審查 --> [*]
    等你回答 --> [*]
    無法採用 --> [*]
```

---

## 6. 怎麼呼叫 Claude 與 Codex

Agora 不使用任何 SDK 或 API，而是**直接啟動你電腦上的兩個 CLI**，所以它們就是在你的訂閱、你的資料夾裡真正能動手的 agent。

### 6.1 實際的命令列

**Claude Code**（`provider/claude.rs::build_args`）：

```text
claude -p --output-format stream-json --verbose --include-partial-messages --no-session-persistence
       [--model <模型>] [--effort <low…max>]
       [--strict-mcp-config --setting-sources project,local]       # 隔離你的個人 MCP、外掛、hooks
       唯讀：--permission-mode dontAsk --allowedTools Read,Grep,Glob,WebSearch,WebFetch
       寫入：--permission-mode acceptEdits
```

**Codex**（`provider/codex.rs::build_args`）：

```text
codex exec --json --skip-git-repo-check --ephemeral -C <工作目錄>
           -s read-only | workspace-write
           [-m <模型>] [-c model_reasoning_effort="<強度>"]
           [-c windows.sandbox="<你的設定>"] [--ignore-user-config]
           -                                                          # 提示詞從 stdin 傳入
```

**Codex 帳號與額度**：短暫啟動 `codex -c features.plugins=false app-server`，用 JSON-RPC 呼叫 `account/read`、`account/rateLimits/read`。

### 6.2 一則發言的生命週期

```mermaid
sequenceDiagram
    participant R as Runner
    participant P as Provider
    participant O as proc::command
    participant CLI as claude／codex
    R->>P: TurnRequest（提示詞、權限、模型、工作目錄）
    P->>P: 額度保護：到門檻就拒絕或改派
    alt Codex
        P->>CLI: app-server account/read
        CLI-->>P: account.type 必須是 chatgpt，否則不執行
    end
    P->>O: 建立子行程（清除付費 API 環境變數、不開視窗）
    O->>CLI: 啟動，提示詞從 stdin 傳入
    loop 串流
        CLI-->>P: 一行一個 JSON 事件
        P->>P: 解析文字差量、工具使用、用量、額度事件
        P-->>R: 即時差量（SSE 推給畫面）
    end
    Note over P,CLI: Claude 的 system/init 回報 apiKeySource ≠ none → 立刻終止
    P-->>R: Turn（全文、工具紀錄、token 用量、錯誤）
```

### 6.3 絕不使用付費 API key（三層防護）

這是硬性規則，不是設定選項（[ADR-0001](docs/adr/0001-cli-only-never-paid-api.md)）：

1. 啟動前清除 `ANTHROPIC_API_KEY`、`OPENAI_API_KEY`、`CODEX_API_KEY`、Bedrock／Vertex 等環境變數（`proc::PAID_API_ENV`）。
2. **Claude**：串流第一行的 `apiKeySource` 只要不是 `none`，就在模型回答前終止。
3. **Codex**：每一輪前確認帳號類型是 `chatgpt`；是 `apiKey` 或無法確認時，一律不執行（fail closed）。

### 6.4 額度

| | 來源 | 花費 |
|---|---|---|
| GPT（Codex） | `codex app-server` 的 `account/rateLimits/read`：5 小時窗、每週窗 | 免費，每 5 分鐘更新 |
| Claude | 每次 `claude -p` 串流附帶的 `rate_limit_event` | 免費，跑過一次就有數字 |

任一時段用到門檻（預設 97%）時，額度保護會在呼叫前拒絕，並改派給另一家。

---

## 7. 隔離、套用與證據等級

### 7.1 隔離與套用

```mermaid
flowchart LR
    F["你的資料夾"] -->|不是 git| B["git init＋初始快照<br/>只多出 .git"]
    F -->|是 git| W
    B --> W["git worktree<br/>分支 agora/&lt;專案&gt;"]
    W -->|模型只在這裡寫| D["diff<br/>git add -A ＋ diff --cached"]
    D -->|你按「套用」| A["git apply --3way<br/>成為未 commit 的修改"]
    D -->|你按「丟棄」| X["刪除 worktree 與分支"]
```

- Agora **從不 commit 你的程式**（初始快照是唯一例外，存在新建立的 `.git` 裡）。
- 沒有 `.gitignore` 時，`node_modules/`、`.env` 這類檔案不會進入快照。
- 關掉「隔離」時，會直接修改資料夾，也不會建立 `.git`。
- 套用前會掃描新增的行：高信度的金鑰格式會阻擋，必須確認才套用；寫死的密碼只記錄。訊息不會重複秘密本身。
- 詳見 [ADR-0004](docs/adr/0004-worktree-without-commits.md)、[技術說明 04](docs/tech/04-workspace-isolation.md)。

### 7.3 隔離執行（Docker）

設定 →「隔離執行（Docker）」開啟後，實作者的 CLI 和驗證指令都在 Docker 容器裡執行，**弄不壞這台電腦**：
- 只看得到這個專案的工作區，`.git` 是唯讀的；看不到你的其他檔案、`~/.ssh` 和環境變數。
- `node_modules`、`.venv` 裝在容器自己的 volume，不會寫進你的專案。
- 用執行環境**自己的登入**，不碰你本機的登入。
- 沒有 Linux 權限，不是 root，一次只跑一個；Agora 啟動時會清掉殘留的容器。

分析、設計、審查、diff、套用仍在本機。執行環境（`agora-runner:1`）由 Agora 自己建立。詳見 [技術說明 19](docs/tech/19-docker-and-security.md)。

### 7.4 誰能連到 Agora

- 預設只監聽 `127.0.0.1`。區網要手動開，手機要配對（6 位數、10 分鐘、錯 8 次鎖定）。
- 只接受本機、私有網段（10/8、172.16/12、192.168/16）、Tailscale（100.64/10）的來源；公網 IP 一律拒絕。
- 30 天沒使用的已配對裝置自動失效；API 回應不進快取。
- QR code 在網路改變時自動更新。
- 詳見 [技術說明 08](docs/tech/08-security-model.md)、[19](docs/tech/19-docker-and-security.md)。

### 7.2 證據等級

沿用 [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) 的五級制，由程式決定上限，不交給模型自己評：

| 情況 | 最高等級 |
|---|---|
| 驗證指令通過，而且每條驗收條件都在同一個版本通過 | 已確認 |
| 審查通過，但沒有驗證指令或版本未知 | 推論 |
| 有條件無法確認，或到達修訂上限 | 候選 |
| 驗證指令失敗 | 未驗證 |
| 討論、辯論的結論 | 最高「推論」 |

---

## 8. MCP

### 8.1 Agora 提供的 MCP server

`agora-mcp.exe` 是 stdio MCP server（JSON-RPC 2.0，一行一個訊息），透過 Agora 的本機 HTTP API 工作，所以 Agora 必須開著。

| 工具 | 作用 |
|---|---|
| `agora_discuss` | 讓 Claude 和 GPT 回答、討論、辯論或產出方案（solo、roundtable、debate、workshop）；**一律唯讀** |
| `agora_session` | 讀取一個專案的 Markdown |
| `agora_digest` | 讀取每日技術情報 |
| `agora_usage` | 讀取剩餘額度 |

註冊方式（設定頁會顯示這台電腦上的實際路徑）：

```powershell
claude mcp add agora -- "C:\path\to\agora-mcp.exe"
```

```toml
# ~/.codex/config.toml
[mcp_servers.agora]
command = "C:\\path\\to\\agora-mcp.exe"
```

例如在 Claude Code 裡說：「用 agora_discuss 問 codex 這個設計有什麼風險」。

### 8.2 Agora 驅動的 CLI 不會用到你的 MCP

設定「隔離 CLI 的個人設定」預設開啟：

- Claude 帶 `--strict-mcp-config --setting-sources project,local`。
- Codex 帶 `--ignore-user-config`，只帶回 `[windows] sandbox` 這一個設定。

這樣，你為自己裝的 MCP（例如電腦操控）、外掛和 hooks，都不會被交辦出去的 agent 拿到（[lessons/0007](docs/lessons/0007-cli-personal-config-leaks-into-agent-runs.md)）。

---

## 9. 用到的技術與軟體

| 類別 | 技術 | 用在哪裡 |
|---|---|---|
| 語言 | Rust 2021（1.80+） | 引擎、伺服器、桌面殼 |
| 非同步 | tokio、tokio-util、async-trait、futures-util | 子行程、串流、取消、排程 |
| HTTP 伺服器 | axum 0.8、tokio-stream（SSE） | REST API、即時事件 |
| HTTP 用戶端 | reqwest（rustls） | 每日情報爬取、MCP 呼叫本機 API |
| 序列化與雜湊 | serde、serde_json、sha2 | 紀錄、驗收合約封存、版本指紋 |
| 內嵌資源 | rust-embed | 把 `web/` 與 harness skill 編進執行檔 |
| 其他 | chrono、getrandom、qrcode、anyhow | 時間、ID 與 token、配對 QR、錯誤處理 |
| 桌面 | Tauri 2（系統匣）、tauri-plugin-notification／single-instance／updater、WebView2 | 視窗、通知、單一實例、簽章自動更新 |
| 安裝檔 | NSIS（`cargo tauri build`）、`scripts/release.py` | 簽章安裝檔與更新清單 |
| 前端 | 原生 HTML／CSS／ES modules，無框架、無建置步驟；PWA（service worker） | 所有介面；CSP `script-src 'self'` |
| 圖表與動態 | SVG、CSS；尊重「降低動態」 | 用量、流程、動態效果 |
| VS Code 擴充 | VS Code Extension API（webview view）、`scripts/package_vscode.py` | 編輯器內交辦、diff、套用 |
| 版本控制 | git（worktree、apply --3way、hash-object） | 隔離、diff、套用、指紋 |
| 容器 | Docker（`docker/runner.Dockerfile` → `agora-runner:1`；node:22、Python、pytest、兩個 CLI） | 隔離執行：實作與驗證在容器裡 |
| AI 工具 | Claude Code CLI、Codex CLI（`exec`、`app-server`） | 實際寫程式與審查 |
| 協定 | MCP（stdio JSON-RPC 2.0）、JSON-RPC（Codex app-server）、SSE | 與外部工具、CLI、畫面溝通 |
| 網路 | Tailscale（`tailscale serve`）、區網 | 手機連線 |
| 稍後看 | `yt-dlp`（影片字幕與資訊）、`faster-whisper`（選用，沒有字幕的影片轉成文字）、`ffmpeg`／`ffprobe`（影片畫面）、Obsidian（筆記庫，就是一個 Markdown 資料夾）、PWA `share_target`（手機分享） | 把網址、圖片、影片整理成筆記 |
| 方法論 | [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) 9 個核心 skill（`harness/se/`）、需求釐清的 grill-me（`harness/grill-me/`，改寫自 [mattpocock/skills](https://github.com/mattpocock/skills)，MIT）、系統設計 SOP（`harness/sd/`） | 每個階段注入的方法 |
| 腳本 | Python（只用標準函式庫）、Node（`scripts/check-web.mjs`） | 打包、發布、圖示、前端檢查 |
| 評估 | Python + pytest（`eval/`） | 12 題隱藏測試評估集 |

---

## 10. 這套系統是怎麼開發出來的

Agora 是用 Claude Code 與 Codex 開發的，而且大部分功能都經過「兩個模型先討論，再實作」。

```mermaid
flowchart LR
    N["使用者的需求<br/>（引用原話）"] --> P1["Claude 提案"]
    N --> P2["GPT 提案"]
    P1 & P2 --> CR["互評"]
    CR --> RT["紅隊審視"]
    RT --> FP["最終方案<br/>docs/design/"]
    FP --> IMP["實作<br/>Claude Code 主寫；部分分派給 Codex，再交叉審查"]
    IMP --> T["離線測試<br/>MockProvider，不花額度"]
    T --> REAL["真模型實跑<br/>桌面版＋內建瀏覽器確認畫面"]
    REAL --> DOC["開發日誌＋ADR＋lesson<br/>每個完成都附證據"]
    DOC -->|下一輪| N
```

- **設計討論全文**：[docs/design/](docs/design/)，包括兩邊的提案、互評、紅隊和最終方案。
- **決策**　[docs/adr/](docs/adr/) 收錄只走 CLI、核准關卡、工作區隔離與共用決策等設計取捨。
- **踩過的坑**：[docs/lessons/](docs/lessons/INDEX.md)，每一則都附失敗證據（重現步驟或修正前會失敗的測試）。
- **向別的專案學**：讓 Claude 和 Codex 用 Agora 自己掃描參考專案、互評、整合，再只採用兩家都同意、而且有證據的部分，例如 [2026-12-02 的心法蒸餾](docs/design/2026-12-02-distill/README.md)。
- **過程與證據**：[docs/devlog/](docs/devlog/README.md)，每一輪都記錄起點、決策、實作、證據、坑、還沒做的事。
- **可離線驗證**：`MockProvider` 是確定性的，用標記（例如 `[mock:review-unverified]`）模擬各種審查結果。交付流程、核准關卡、worktree、審查救回、接續、MCP 都能在不呼叫 CLI 的情況下測試。
- **真模型實跑**：每個只在真實執行才看得到的問題，例如 Windows 沙盒、worktree 路徑、審查回覆的寫法，都會修正並寫成 lesson。
- **評估集**（[eval/](eval/README.md)）：12 題，每題都有隱藏測試、參考解自檢與 oracle／nop 檢查，並對照直接用 Claude Code。

---

## 11. 專案結構與開發指令

```text
crates/agora-core/        引擎（無 UI 相依）
  src/engine/               Engine、Runner、modes（交付流程、工作坊…）、ops（核准、套用、接續）
  src/provider/             claude.rs · codex.rs · mock.rs · proc.rs（環境清理）· stream.rs · resolve.rs
  src/pipeline.rs           分析師、架構師、執行者的提示詞與任務解析
  src/review.rs             驗收合約、審查解析與查證、救回、建議修法
  src/git.rs                初始快照、worktree、diff、套用、指紋
  src/skills.rs             harness skill 登錄與注入
  src/inbox.rs              稍後看：輸入分類、網頁與字幕轉文字、筆記與首頁
  src/{quota,history,compact,memory,repo,digest,team,maintenance,store}.rs
  tests/                    端到端測試（模擬模型）
crates/agora-server/      axum 伺服器、信任模型、內嵌 web/；bin/agora-mcp.rs
src-tauri/                Tauri 桌面殼：視窗、系統匣、用量小工具、通知、自動更新
web/                      前端（原生 JS 模組，無建置步驟）
vscode/                   VS Code 擴充
harness/se/  harness/sd/  注入給模型的方法論（Serendipity skill、系統設計 SOP）
eval/                     評估集
scripts/                  release.py · package_vscode.py · check-web.mjs · make_icons.py
docs/                     adr · tech · devlog · lessons · design · CHANGELOG
```

### 開發指令

```powershell
cargo test --workspace
```

全部測試都在離線環境執行，不呼叫 CLI，也不花額度。

```powershell
cargo run -p agora-server -- --demo --port 4799 --data $env:TEMP\agora-dev
```

啟動網頁版，並加入模擬模型；資料寫在暫存資料夾，不會碰到 `%APPDATA%\Agora`。打開 <http://127.0.0.1:4799/>。

```powershell
cargo build -p agora-desktop -p agora-server --release
```

建置桌面 exe、無視窗版和 `agora-mcp.exe`。

```powershell
node scripts/check-web.mjs
```

檢查前端：module 語法、具名 import，以及 service worker 的快取清單。

```powershell
uv run --locked scripts/release.py
```

建置簽章安裝檔與更新清單。加 `--publish` 才會上傳；需要簽章私鑰（[ADR-0007](docs/adr/0007-desktop-auto-update.md)）。

### 資料放在哪裡

`%APPDATA%\Agora\`：

| 路徑 | 內容 |
|---|---|
| `settings.json` | 設定、連接埠、配對裝置 |
| `projects.json` | 程式庫與程式庫記憶 |
| `sessions/*.json` | 每個專案的完整紀錄 |
| `quota.json` | 額度快照 |
| `worktrees/` | 隔離工作區 |
| `sandbox/` | 臨時問題用的預設資料夾 |

伺服器預設使用連接埠 4717；被占用時會改用備用埠並通知。

### Docker（草稿，尚未建置驗證）

`Dockerfile`、`compose.yml` 會把無視窗版和兩個 CLI 包進容器。連接埠只發布到主機的 `127.0.0.1`，以非 root 身分執行，並用管理權杖 `AGORA_ADMIN_TOKEN` 取代「本機信任」。做法與待驗證事項見 [技術說明 19](docs/tech/19-docker-and-security.md)。

在這個 repo 工作的規則見 [CLAUDE.md](CLAUDE.md)／[AGENTS.md](AGENTS.md)。

---

## 12. 限制

- **證據還不夠**：
  - 完整流程只用真模型跑過少數幾次；面試那次之後的修正（救回、回答框、建議修法、接續）還沒用真模型跑過。
  - 評估集的真實結果只有 1 題，還不能說 Agora 比直接用 Claude Code 好多少。
- **比較慢**：小題上，小修改比直接用 Claude Code 慢約 5.6 倍（100 秒 vs 18 秒），兩者都通過。
- **LLM 審查不穩定**：同一份程式，兩次審查的結論可能不同；這就是為什麼要附證據，並由程式查證。
- 只支援 Claude Code 與 Codex，只在 Windows 上驗證過；GitHub 上還沒有 CI。

---

## 13. 文件地圖

| 想知道 | 去哪裡 |
|---|---|
| 每個版本做了什麼 | [docs/CHANGELOG.md](docs/CHANGELOG.md) |
| 為什麼這樣切模組 | [ARCHITECTURE.md](ARCHITECTURE.md) |
| 每個子系統的細節、API、資料模型 | [docs/tech/](docs/tech/README.md) |
| 決策 | [docs/adr/](docs/adr/) |
| 踩過的坑 | [docs/lessons/INDEX.md](docs/lessons/INDEX.md) |
| 開發過程與證據 | [docs/devlog/](docs/devlog/README.md) |
| 共用詞彙 | [CONTEXT.md](CONTEXT.md) |
| 接下來要做什麼 | [ROADMAP.md](ROADMAP.md) |
| 出問題時 | [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) |
| 驗收清單 | [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) |

### 與其他作品的關係

- **[Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany)**：證據等級、lessons／ADR 的寫法、核心規則，以及注入給模型的 skill。
- **[Agent Kernel](https://github.com/cdexswzaq0110/Agent-System-Design)**：「審查機制必須限制自身成本」、上下文壓縮與「不默默丟資料」的原則。
- **[review-bridge](https://github.com/fortes1219/review-bridge)**：審查結論由程式判定的做法。
- **Codex Usage Companion**：5 格 HP 條的用量呈現方式，以及從 Codex app-server 讀額度的作法。

## License

MIT — 見 [LICENSE](LICENSE)。

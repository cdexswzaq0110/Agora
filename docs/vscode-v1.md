# Agora V1 · 從構想到工程驗收

這一版有兩種主責：GPT 主責時 Claude 審查，Claude 主責時 GPT 審查。主責負責訪談、規劃、實作與修訂，另一家獨立審查核心設計文件與程式。模型分級與升級規則見 [README](../README.md#兩種主責與模型分級)。你負責拍板、挑選驗證指令和最後套用。舊版桌面與側欄的「交給 Agent 團隊」仍保留原本分工。

## 第一次使用

建議直接在 VS Code 的 Codex 對話輸入 `$start`，或在 Claude Code 輸入 `/start`，後面可接構想。只想試流程可說「請用 --demo 模式」，外層對話仍由原生主機計費。新案會先進入訪談，舊案接續未完成的決策。完整步驟見 [原生 Agent 操作](../README.md#在-vs-code-對話直接開始)。下方的獨立終端流程是選用入口。

選用功能見[工具與個站說明](v1-tools.md)。

Windows 需要 Git、Node.js 20 以上、VS Code。真實模式需要 Codex CLI、Claude Code CLI 與可用的個人訂閱。已有 Windows 範本可直接解壓縮，每個專案複製乾淨範本，勿複製舊案的 `workspace`、`.agora-data`、`.git`、`.venv` 或工具快取。用 VS Code 開啟解壓後的 Agora 資料夾。

從原始碼開始才需 Rust 和 uv。在程式庫根目錄執行下列指令產生 Windows 範本和擴充。

```powershell
# Windows PowerShell
cargo build --locked -p agora-server --bin agora-server
uv run --locked scripts/package_vscode.py --portable
```

先用不花額度的示範，在 VS Code 終端機輸入下列指令。每次建立全新的暫存專案。

```powershell
# Windows PowerShell
node agora.cjs --demo
```

確認畫面顯示「模擬 GPT → 模擬 Claude」。要試 Claude 主責，改用 `node agora.cjs --demo --lead=claude`。輸入「訂單取消逾時，避免重複退款」。示範固定回傳這個案例。輸入方案編號核准，每次只核准當前文件。到實作關卡輸入 `/build git status --short` 進行隔離與指令執行示範。這個指令只驗證 Git 能讀取狀態，沒有驗證退款功能。完成後打開紀錄目錄的 `.diff`，輸入 `/apply` 才會將模擬文字檔套用到暫存專案。

### 真實模式

先透過訂閱登入，已登入可略過。不要提供 API key。

```powershell
# Windows PowerShell
codex login
claude auth login
node agora.cjs
```

`node agora.cjs` 是直接啟動 PM 訪談的入口。它會使用本機 4717 上的相容伺服器，未啟動則用本包的伺服器與本機資料夾。預設建立獨立 `workspace` Git 專案。它會透過伺服器呼叫 Codex 和 Claude，無需手動開兩個 CLI。示範用 4799。若顯示版本或模式不相符，請確認既有伺服器後重試。

原生對話也保留 `$agora-start`、`/agora-start` 相容指令及 `$agora-pm`、`/agora-pm` 摘要。原生流程記錄在 `docs/agora/<流程名>/`，與下方獨立終端流程分開。外層聊天的模型和登入方式由主機控制。

```powershell
# Windows PowerShell，既有專案請使用專案根目錄，第二個參數為流程名稱
node agora.cjs "D:\Projects\shop" cancel-order
```

輸入一行想法或 `@D:\Projects\shop\requirements.md`。需求上限 12000 字，僅接受本機 Markdown 或純文字。請移除個資、金鑰與未授權內容。既有 Git 專案以 HEAD 為準，請先保存未提交工作。沒有 Git 歷史的資料夾在核准實作後會由既有引擎建立初始快照，請先檢查忽略清單。

| 終端機輸入 | 行為 |
|---|---|
| `/status` | 顯示工作、草稿或輸出資料夾 |
| `/ask 為什麼不直接重送？` | 另開唯讀模型回合，不改核准狀態，也消耗一次額度 |
| `/pm` | 用同版文件顯示摘要、決策與待選事項 |
| `/decisions` | 查看當前決策代號、來源與答案。原生對話中可直接問「現在已決定哪些事？」 |
| `/pause` | 停止目前模型工作，已核准文件保留，未完成回合須重做 |
| `/revise arch 改用 Rust，列出遷移成本` | 退回架構師，保留舊版並讓下游失效 |
| `/add sd 失敗矩陣 每種錯誤列出可否重試` | 新增指定角色必備產出 |
| `/next` | 依目前版本重新產生草稿 |
| `/memory 查詢文字` | 若已安裝工具，查本次流程的本機決策記憶，舊紀錄以核准版本為準 |
| `/build cargo test` | 只在 Dev 核准後啟動實作，使用你指定的本機測試指令，請按專案替換 |
| `/apply` | 最終核准且差異未變時，套用變更到工作目錄，可能進入 Git 暫存區，不推送 |

同一目錄與流程名稱可重開接續。每次只開一個介面操作同一流程。若關閉時仍有工作，先到伺服器查看 session 紀錄，再用 `/pause` 停止舊輪、`/next` 重試。已套用的流程請用新名稱開新一輪。編號 Markdown 檔是核准依據，修訂透過指令完成，外部直接修改會觸發雜湊檢查。

### VS Code 選單

用「Extensions: Install from VSIX」安裝 `agora-vscode-0.11.0.vsix`。原始碼建置後此檔在 `target`。先啟動本機伺服器，再開啟**要開發的專案**。在範本根目錄可用以下指令啟動伺服器。

```powershell
# Windows PowerShell
.\target\debug\agora-server.exe --port 4717 --data .agora-data
```

按 Ctrl+Shift+P 選「Agora: GPT 團隊 · 開始或接續」，確認模式後逐頁看草稿。可用 Markdown 預覽檢視圖解，若編輯器沒有 Mermaid 支援則顯示原始碼。星號是建議，選擇即核准。Esc 保留草稿，重開同名流程可繼續。命令面板另有「唯讀旁問」「停止本輪」「PM 驗收摘要」。要在擴充中使用示範，請在暫存專案開伺服器時加 `--demo` 並指定暫存 `--data`，連接埠須與 `agora.serverUrl` 一致。

## 誰負責哪個決定

[角色規格](../vscode/lib/roles.json) 是啟動器、擴充、`GET /api/team` 的 `gpt_v1` 共用資料。每項輸出都列出用途，`source` 對應原圖檔名。圖 1–14 指導分工與衝突處理，4 和 5 相同。SA3 標頭寫五項，表格實際有六項，全數保留。DBA1 的幾條 SD 文字和 DBA2–6 不一致，資料決策以 DBA2–6 為準。圖中的數字是舉例，不直接當產品目標。

| 代號 | 拍板問題與交接 | 等級 |
|---|---|---|
| pm | 誰的問題、如何衡量、哪些情境先做。PRD、Persona、User Flow、Backlog、Roadmap 交 UX、SA、QA | 1 |
| plan | 依需求把工作切成能驗收的小段，列負責人、跨角色衝突與選項 | 3 |
| ux | Journey、Wireframe、Prototype、Mockup、Design System 找出卡關點和介面狀態 | 1 |
| sa | Use Case、狀態、業務規則、資料字典、權限矩陣、例外流程定義系統判斷 | 2 |
| arch | C4 架構圖、ADR、NFR、服務邊界、整合方式定義可量測的可靠度、成本與技術選擇 | 2 |
| sd | 定範圍、估容量、核對資料不變量。設計模組、API、時序、元件與類別圖，交付方案比較和驗收反例。自動檢查十項輸出、26 個標籤、兩張圖的格式與依賴時間預算 | 2 |
| dba | ERD、表與索引、交易、備份復原、治理。和 Architect 對齊一致性，再交後端與資料工程師 | 2 |
| dev | 前端互動、後端契約、Mobile 弱網、Data 重跑。按需交付程式、單測、文件、建置產物與技術實驗 | 2 |
| qa | 測試案例、計畫、缺陷、回歸自動化與覆蓋報告。用反例回查 PRD，AI 任務另訂評分準則 | 2 |
| ops | CI/CD、環境、監控、Runbook、事故檢討。定義 SLO、告警、回滾，驗證 SQL 參數化、XSS 編碼、命令參數隔離 | 2 |
| final | 逐項追查需求、決策、檔案、測試和 Claude 異議，列出未知事項 | 3 |

完整交付清單、SD 案例、記憶機制、驗收數據與 Obsidian 操作見 [README](../README.md#角色如何記住決策)。舊流程已核准的設計保留，舊版 SD 草稿請用 `/revise sd 依新版設計規格重做` 再 `/next`。

V1 的 11 站共用 grill-me。先查文件與已確認的答案，有新取捨才問一題。只有「核准本版文件」時，請核對來源與交付物，仍需明確核准。若碰到不同情境卻沿用同一代號，請退回該站拆分代號。若要改訪談答案，請告知 Agent 退回 PM 修訂訪談，確認後重新開始審閱。

各階段依序核准，允許回到任一已到達的角色。多個角色可以提供意見，改動業務條件退回 SA，介面細節退回 SD，跨服務取捨退回 Architect。只有工程師能接受取捨。Dev 的第一份文件是實作計畫，實際成果看隔離 diff、驗證紀錄與 Claude 審查。測試或審查失敗只有一次自動修訂。QA 和 SRE 文件不能證明已完成部署或安全測試。

每輪先檢查主責的模型清單與已知拒絕紀錄。新模型被拒常是 CLI 太舊：2026-12-14 codex-cli 0.147.0 拒絕所有 6.x，升級到 0.177.4 後 6.1、6.2、6.3 全部可用。等級 1 不可用或缺件時改等級 2，等級 2 重做時在可用時選 high。等級 3 只在分工與核對各用一次，重做回到等級 2。模型不可用時停下，加 `--fallback` 才會讓等級 3 暫用等級 2 high，不會退回舊世代模型。必要的交叉審查失敗或被跳過時不能核准，用 `rereview` 重審。同一角色連續被擋 3 輪會提示改修上游、縮小範圍，被擋後的修訂意見自動附上「優先刪減機制」的原則（見教訓 0027）。審查標準：high 要逐字引用原文，缺依據降為 medium；修訂稿對照上一輪的 high 審，不再每輪換一批新問題（見教訓 0028）。被擋後在上一版上修訂，只改異議段落（見教訓 0029）。CLI 登入過期時自動開登入視窗；額度用完時提示 OmniRoute。整個流程預留最多 36 次呼叫，實作含 Claude 審查預留 4 次。碰額度限制即停止，不改派給另一家。模型輸出只做結構與缺件檢查，內容正確性需由人與測試查證。

`run.json`、版本文件與差異存在啟動時顯示的目錄。真實流程使用家目錄下的 `.agora-data/v1`，示範使用系統暫存。長文件會標示節錄，完整內容保留在本機。PM 摘要不另改工程規格。第一版不安裝全域 hooks，不代理正式上線，也不會自動發布文章。

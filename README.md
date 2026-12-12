<div align="center">

<img src="docs/images/agora-cover.webp" alt="Agora — One question. Two minds. Clear answers." width="100%">

# Agora

**把 Claude Code 與 Codex 組成一支有流程、有驗收的開發團隊。**

需求分析 → 切片設計 → 你核准 → 實作與測試 → 逐條驗收 → 你套用。
桌面 exe、網頁、手機、VS Code 用的是同一套介面。**只用你自己的 CLI 訂閱額度，絕不使用付費 API key。**

</div>

---

## 目錄

**新版入口 · [VS Code GPT 團隊操作手冊](docs/vscode-v1.md)**
第一版由 GPT 主責、Claude 唯讀審查。下方原有桌面、網頁與舊版快速交辦的模型配置保持相容。

```powershell
# Windows PowerShell，原始碼根目錄
cargo build --locked -p agora-server --bin agora-server
node agora.cjs --demo
```

複製 Windows 範本後可直接用 `node agora.cjs` 進入 PM 訪談。`uv run --locked scripts/package_vscode.py --portable` 會建立 VSIX 和不含私人紀錄的範本。詳見 [角色與交接規格](vscode/lib/roles.json)、[工具和個站](docs/v1-tools.md)。

### 為何用 uv

Python 工具統一由 uv 管理。`pyproject.toml` 描述 Python 版本與專案需求，`uv.lock` 固定解析結果。`uv run --locked` 在專案的 `.venv` 同步後執行，鎖檔不符即停止，避免把套件裝入系統 Python。腳本目前只用標準函式庫。SkillSpector 與 Agent Reach 各由 `uv tool install` 建立獨立環境，agent-memory 用上游工作區的 `uv sync --frozen`。這三個工具的版本另外固定，未由根目錄鎖檔代管。Rust 仍由 Cargo 管理，JavaScript 工具沿用 Node。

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
- **決策**：[docs/adr/](docs/adr/)，共 8 份 ADR，例如只走 CLI、核准關卡、worktree 不 commit、交付流程。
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

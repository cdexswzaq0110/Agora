# V1 本機工具與公開筆記

需要 Git、uv、Node.js 20 以上與 npm。所有安裝都在本機 `target`，不修改全域 CLI 設定。只下載固定來源，安裝需要網路。啟動器不會自動下載外掛。

```powershell
# Windows PowerShell
uv run --locked scripts/tools.py install
uv run --locked scripts/tools.py check
uv run --locked scripts/tools.py scan .agents/skills/agora-start
uv run --locked scripts/tools.py router   # 額度用完時開啟 OmniRoute 儀表板
```

| 工具 | 用途與界線 |
|---|---|
| [SkillSpector](https://github.com/NVIDIA/SkillSpector) | 用固定版本掃描暫存的 Skill，`--no-llm` 關閉模型分析。套件名稱與版本仍可能送 OSV。發現風險或掃描不完整時停止一般安裝。掃描無法保證執行安全。 |
| [Ponytail](https://github.com/DietrichGebert/ponytail) | 安裝後，Dev 階段檢查 SHA-256，再載入精簡程式與保留驗證的規則。實測（2026-12-14，Sonnet 5.5，同一題各 3 次，回覆都含函式與測試）：輸出 token 中位數 2,023 → 1,196，**少 40.9%**；代價是每次提示多約 2,356 字。n=3、單一題目，不代表所有任務。 |
| [agent-memory](https://github.com/tigerless-labs/agent-memory) | 啟動器於核准時寫入本次流程的 `memory` 目錄。Markdown 存決策，索引可重建。`/memory 關鍵字` 查歷史。撤銷後以 run.json 核准清單為準。未啟用自動清除、背景歸納或全域 hooks。 |
| [Agent Reach](https://github.com/Panniantong/agent-reach) | 使用 doctor 檢查能力。公開來源可手動指定，沒有登入社群或讀取瀏覽器 cookie。下例會把公開網址送到 Jina，勿輸入私人連結。 |
| [FreeLLMAPI](https://github.com/tashfeenahmed/freellmapi) | 只執行 `freellmapi@0.8.7 list`，檢查支援的 CLI。未設定 provider key、啟動代理或轉送提示詞。免費額度和自動切換未驗證。 |
| [andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | 固定版本的 CLAUDE.md（先想再寫、保持簡單、只改必要處、定義成功條件），SHA-256 相符才注入 Dev 草稿與實作提示。上游未標授權，只在安裝時下載到 `target`，不放進本倉庫。 |
| [Agent Skills](https://github.com/addyosmani/agent-skills) | 每個角色注入一個對應技能的 Overview、Red Flags、Verification 段落（每段上限 2,400 字）：PM interview-me、規劃 planning-and-task-breakdown、UX accessibility-engineering、SA constraint-driven-development、Architect documentation-and-adrs、SD api-and-interface-design、DBA deprecation-and-migration、Dev incremental-implementation、QA debugging-and-error-recovery、DevOps observability-and-instrumentation、終審 code-review-and-quality。全部先經 SkillSpector。security-and-hardening、ci-cd-and-automation 被評 HIGH，spec-driven-development、test-driven-development 有 MEDIUM 發現，都沒有採用；DevOps 的安全要求改由 Security Test 交付物強制。 |
| [Graphify](https://github.com/Graphify-Labs/graphify) | `graphifyy==0.9.130`。SA、Architect、SD、DBA、Dev 草稿前，對既有專案以本機 tree-sitter 建程式碼地圖，取摘要、主要節點與子系統放進提示；commit 不變就沿用。輸出寫在流程紀錄，不寫進專案。強制 `GRAPHIFY_BACKEND=none` 並移除 API key：未設定時它會自動改用 `claude -p` 命名子系統，等於把程式碼摘要送出並消耗額度。實測 Agora 本身 3,902 節點、10,288 邊、13.8 秒、0 token。 |
| [OmniRoute](https://github.com/cheaper-inference/OmniRoute) | `omniroute@3.8.55`，`--ignore-scripts` 安裝在 `target`。額度用完時，錯誤訊息會提示 `uv run --locked scripts/tools.py router` 開啟它的本機儀表板，由你連接自己的供應商帳號。Agora 不輸入金鑰，也不會自動把角色改派到第三方供應商，因為那會讓提示離開訂閱 CLI，並破壞跨家審查保證。 |
| [Lemo Opuscar](https://github.com/lemomo-ai/lemo-opuscar) | 只採用固定版 Assembly-Line Diagram 風格與本機渲染模組。上游 setup.sh 有重建環境時刪除 .venv 的行為，掃描列為 HIGH，未執行或安裝該 Skill。渲染模組靜態檢查只能完整分析 4/8 檔，另核對命令、版本與輸出目錄。僅手動渲染信任的本機範例。 |

```powershell
# Windows PowerShell，僅限公開網址
.\target\bin\agent-reach.exe web read https://cdexswzaq0110.github.io/ --backend jina

# Windows PowerShell，需本機 Chrome 與 ffmpeg
$env:PLAYWRIGHT_CHROME = "C:\Program Files\Google\Chrome\Application\chrome.exe"
uv run --locked scripts/tools.py render
```

影片位於 `target/agora-flow.mp4`。重跑會重新產生同名影片。編輯 `docs/film/film.js` 可調整案例。VSIX 本身不執行外部記憶工具或下載 Skill。

## 每日情報移到個人網站

由 Agora 原有每日情報功能產生當日 JSON。本機資料目錄下 `digests/YYYY-MM-DD.json` 含來源編號。先不指定網站目錄預覽，核對標題、網址與發布權限。第二次指定目錄才會把選取內容加入網站的 `notes/daily.json`，不會自動推送。若原始網址帶查詢參數或同日已有內容，匯出器會停止，請人工確認。

```powershell
# Windows PowerShell，將日期和項目編號換成實際值
node scripts/export-digest.mjs .agora-data/digests/2026-12-12.json 1,3
node scripts/export-digest.mjs .agora-data/digests/2026-12-12.json 1,3 ../github.io
node ../github.io/notes/build.mjs
node ../github.io/tests/portfolio.mjs
```

在網站 `notes` 目錄以 `YYYY-MM-DD-slug.md` 新增文章。第一行使用 `# 標題`，小標使用 `## 小標`，段落間留空行。公開頁只需要 HTML 和 CSS，不從讀者的瀏覽器連接本機 Agora。

## 掃描規則

一般 Skill 必須 SkillSpector 判定 SAFE 且分析完整。只作文字注入、不執行的 Markdown 技能另有一條較窄的規則：0 項發現、最高嚴重度 NONE、未完整項目只有程式範例無法解析、提到不存在的路徑或裝飾符號，且本機另查沒有格式控制字元、私用字元或 60 字以上的編碼字串。任何一項發現都不採用。

## 登入過期

Agora 在開始前與每次呼叫失敗時檢查 CLI 登入。過期時自動開一個視窗執行 `claude auth login` 或 `codex login`，你只需要在瀏覽器按登入。Agora 不碰帳號或金鑰。

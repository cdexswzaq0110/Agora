# V1 本機工具與公開筆記

需要 Git、uv、Node.js 20 以上與 npm。所有安裝都在本機 `target`，不修改全域 CLI 設定。只下載固定來源，安裝需要網路。啟動器不會自動下載外掛。

```powershell
# Windows PowerShell
uv run --locked scripts/tools.py install
uv run --locked scripts/tools.py check
uv run --locked scripts/tools.py scan .agents/skills/agora-start
```

| 工具 | 用途與界線 |
|---|---|
| [SkillSpector](https://github.com/NVIDIA/SkillSpector) | 用固定版本掃描暫存的 Skill，`--no-llm` 關閉模型分析。套件名稱與版本仍可能送 OSV。發現風險或掃描不完整時停止一般安裝。掃描無法保證執行安全。 |
| [Ponytail](https://github.com/DietrichGebert/ponytail) | 安裝後，`node agora.cjs` 的 Dev 階段檢查 SHA-256，再載入精簡程式與保留驗證的規則。未量測 token 節省率。 |
| [agent-memory](https://github.com/tigerless-labs/agent-memory) | 啟動器於核准時寫入本次流程的 `memory` 目錄。Markdown 存決策，索引可重建。`/memory 關鍵字` 查歷史。撤銷後以 run.json 核准清單為準。未啟用自動清除、背景歸納或全域 hooks。 |
| [Agent Reach](https://github.com/Panniantong/agent-reach) | 使用 doctor 檢查能力。公開來源可手動指定，沒有登入社群或讀取瀏覽器 cookie。下例會把公開網址送到 Jina，勿輸入私人連結。 |
| [FreeLLMAPI](https://github.com/tashfeenahmed/freellmapi) | 只執行 `freellmapi@0.8.7 list`，檢查支援的 CLI。未設定 provider key、啟動代理或轉送提示詞。免費額度和自動切換未驗證。 |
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

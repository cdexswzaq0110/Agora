# 16 · 一鍵預設與 VS Code 擴充（v0.7）

原始碼：`crates/agora-core/src/quick.rs`（預設、驗證指令偵測，純函式）、`crates/agora-core/src/engine/quick_ops.rs`（程式庫對應、選模型、開始）、`crates/agora-server/src/lib.rs`（`quick_preview`、`quick_start`）、`web/js/quick.js`（網頁入口）、`vscode/`（擴充）。決策見 [ADR 0005](../adr/0005-one-click-presets-and-vscode.md)。

## 交付流程（完整流程，`deliver`）

決策見 [ADR 0006](../adr/0006-delivery-pipeline.md)。是方案工作坊的一個變體（`spec.deliver`），沿用工作坊的核准關卡與 v0.6 的驗收。

| 步驟 | 誰 | 權限 | 注入的方法 | 產出 |
|---|---|---|---|---|
| 需求分析 | lead（`participants[0]`，預設 Claude），角色「需求分析師」| 唯讀 | `harness/sd/requirements.md`（SOP Stage 0–2）、grill-me（[15](15-review-and-skills.md)）、se-product-contract | `## 需求分析`（問題重述、需求清單、功能／非功能需求、不做的事、假設、**驗收標準**、第一個風險） |
| 設計與任務分派 | 另一家（預設 Codex），角色「架構師」| 唯讀 | `harness/sd/design.md`（Stage 3–9、七條鐵律、決策卡）、se-technical-design、se-work-order | `## 設計`、`## 任務分派`（`### T1：…` ＋ 負責／檔案／依賴／對應驗收）、`## 驗證指令` |
| ★ 核准 | 你 | — | — | 驗收標準封存成 AC1…ACn；可以先改文字；可以要求修訂（由 lead 重寫整份文件，最多 2 次） |
| 分工實作 | 依任務指定 Claude 或 Codex，角色「執行者」| 寫入 worktree | se-minimal-implementation | 每個任務後跑驗證指令；任務看板更新 |
| 驗收 | 做得比較少的那一家 | 唯讀 | se-spec-review、se-quality-review | 規格審查逐條、程式判定；品質審查；需要時由 lead 修訂 |

- `pipeline::compose` 把兩份產出合成你核准的文件；`pipeline::parse_tasks` 從核准後的文字解析任務（最多 4 個，多的併入最後一個）。
- 核准後文件寫進 worktree 的 `docs/agora/<專案>/需求分析與設計.md`；任務看板存在 `SessionRecord.pipeline`，事件 `pipeline`。
- `plan_build_loop` 多了 `prebuilt`：交付流程的最後一個任務就是第一次實作，驗收從驗證開始，省一次呼叫。
- `git` 指令一律帶 `-c core.quotePath=false`：非 ASCII 的檔名（例如這份中文文件）在 diff 清單裡保持原樣，VS Code 才打得開。

## 兩個預設

| | 快速修改 `fast` | 完整交付 `full` |
|---|---|---|
| 模式 | 協做 `relay` | 方案工作坊 `workshop`，1 位提案者 |
| 流程 | 執行者 → 驗證 → 審查者 →（修訂一次）| 提案 → 自評 → 整合（驗收條件）→ **核准** → 實作 → 驗證 → 規格審查 → 品質審查 |
| 誰 | 執行者 Claude、審查者另一家 | 提案／實作 Claude（`spec.builder`），審查另一家（`spec.reviewer`）|
| 呼叫數 | 2–4 | 規劃 3 ＋ 實作每輪最多 5（`BUILD_ROUND_CALLS`）|
| 寫入 | worktree（`isolate`，預設開）| 核准後才建立 worktree |

`quick::spec_for` 只產生一般的 `SessionSpec`；之後的驗證、發言上限、額度保護、worktree、事件全部和手動建立的專案相同，所以兩個預設不需要另外的執行路徑。

## 選模型（`Engine::quick_cast`）

1. 有指定（`builder`／`reviewer` 提供者 id）就用，不存在的 id 回 400。
2. 沒指定：執行者找 Claude 家族、審查者找另一家；示範模式（設定或 `AGORA_DEMO=1`）優先用模擬模型，否則優先用真的 CLI。
3. 健康檢查失敗的提供者跳過；還沒檢查過的算可用（和改派的規則一致）。
4. 另一家都不可用時，由同一家審查，並在回應的 `notes` 說明。

## 驗證指令偵測（`quick::suggest_verify`）

只看檔案，不執行任何程式；第一個符合的生態系決定：

| 標記檔 | 指令 |
|---|---|
| `Cargo.toml` | `cargo test` |
| `package.json` 有 `scripts.test`（npm 預設的 `no test specified` 不算） | `npm test`；有 `pnpm-lock.yaml` → `pnpm test`；有 `yarn.lock` → `yarn test` |
| `pytest.ini`、`pyproject.toml`、`setup.cfg`、`tox.ini`，或根目錄／`tests/` 有 `test_*.py` | `python -m pytest`；有 `uv.lock` → `uv run pytest` |
| `go.mod` | `go test ./...` |

請求的 `verify_command`：沒帶或 `null` → 偵測；`""` → 不驗證；其他字串 → 照用。回應的 `verify_source` 是 `detected`／`given`／`none`。

## 資料夾 → 程式庫（`Engine::project_for_path`）

路徑先 `canonicalize`，去掉結尾的分隔符號，Windows 上不分大小寫比較。找到就沿用，否則以資料夾名稱建立新的程式庫。`quick_preview` 只查詢、不建立。

## VS Code 擴充（`vscode/`）

```
extension.js     面板、伺服器偵測與啟動、SSE 追蹤、diff、套用／丟棄、狀態列、通知
lib/client.js    HTTP 與 SSE 用戶端、事件歸約（reduce）、面板用的 view model、diff 路徑對應（不依賴 vscode，可單獨測試）
media/panel.js   webview：一次建立骨架，之後只更新內容；重繪時保留焦點、游標、捲動、展開狀態
media/panel.css  只用 VS Code 的主題變數
test/e2e.mjs     對示範模式的伺服器跑完整流程
```

- **信任**：擴充只接受本機網址；Node 的 fetch 不帶 Origin，伺服器把它視為本機的非瀏覽器用戶端（docs/tech/08）。
- **即時進度**：`/api/sessions/{id}/events`；斷線時若專案仍在進行就重連，重連會先收到完整快照，所以不會漏。`reduce` 和網頁版的規則相同（`delta` 依 `seq` 去重）。端到端測試確認「只靠事件重建的紀錄」和伺服器的紀錄一致。
- **diff**：API 的路徑相對於 worktree 根目錄；程式庫可能是 repo 的子資料夾，所以 `diffSides` 先算出子資料夾的相對路徑，再對應回原本的 repo 根目錄。新檔案或刪除的檔案用空白的虛擬文件（`agora-empty:`）當另一側。
- **套用**：呼叫既有的 `workspace/apply`，變更成為未 commit 的修改（已加入暫存區）。丟棄要先在對話框確認。
- **備用連接埠**（v0.6.1 合併後）：先試 `agora.serverUrl`，找不到再試 47170；自己啟動的 `agora-server` 綁不上就結束，擴充改用 47170 再啟動一次（`vscode/test/fallback.mjs`）。
- **伺服器**：`agora.serverPath` → 開啟中資料夾的 `target/release`、`target/debug` → `%LOCALAPPDATA%\Agora`；`agora-server` 在背景啟動（`detached`，關掉 VS Code 不會中斷進行中的專案），桌面版則開視窗。版本 < 0.7.0 時提示更新。
- **打包**：`python -I scripts/package_vscode.py` 用標準函式庫產生 `.vsix`（OPC zip：`[Content_Types].xml`、`extension.vsixmanifest`、`extension/…`），不需要 npm 或 vsce。

## 測試

| 測試 | 內容 |
|---|---|
| `agora-core` 單元測試（`quick.rs`）| 每個生態系的偵測、優先順序、npm 預設字串、兩個預設的 spec、`verify_command` 的三種語意 |
| `crates/agora-core/tests/quick.rs` | 快速修改在 worktree 完成並交叉審查；完整交付停在核准、3 次規劃呼叫、核准後實作；偵測／指定／清空；同一資料夾對應同一程式庫（含 Windows 大小寫）；單一家族自我審查；錯誤請求 |
| `crates/agora-server/tests/api.rs::quick_preset_from_a_folder_path` | 預覽不建立東西；沒有 Origin 的本機請求可以開始；未配對裝置 401；缺預設 400 |
| `vscode/test/e2e.mjs` | 對 `--demo` 伺服器：預覽 → 快速修改（事件重建紀錄 ＝ 伺服器紀錄）→ diff 路徑 → 套用 → 完整交付（核准 → 完成）→ 丟棄 |
| `crates/agora-core/tests/deliver.rs` | 需求分析師（Claude）→ 架構師（Codex）→ 停在核准、任務依指派解析 → 核准 → T1 Claude、T2 Codex → 驗收第一次不通過、lead 修正 → 已確認；文件與變更都在 diff；修訂後結構不變、只保留文件不實作；你改了任務分派就照你改的指派、改由另一家驗收 |
| `vscode/test/deliver.mjs` | 用替身 `vscode` 模組驅動擴充：完整流程 → 文件開在編輯器、跳出核准通知 → 你在文件加一條驗收標準 → 核准 → 4 條全部 ✅、任務完成、文件在變更裡 → 丟棄需要確認 |
| `vscode/test/controller.mjs` | 用替身 `vscode` 模組驅動 `extension.js` 的真實控制器：面板送出開始 → 完成 → 通知 → 套用 |
| 面板 | 用瀏覽器載入 `media/panel.js` 與 Dark+ 主題變數，四種狀態（伺服器未執行、進行中、等核准、完成）的畫面與訊息；重繪時保留輸入 |
| VS Code 實機 | 安裝 `.vsix` 後走完：連線 → 等核准的方案 → 核准 → 即時進度與狀態列 → 完成通知 → diff 編輯器 → 套用（[devlog v0.7](../devlog/2026-11-28-07-v0.7.md)）|

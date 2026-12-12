# Agora Agent（VS Code 擴充）

**V1 新入口**　按 Ctrl+Shift+P 找「Agora: GPT 團隊 · 開始或接續」。GPT 主責，Claude 審查。請先啟動支援 `gpt_harness` 的新版伺服器。另有「唯讀旁問」「停止本輪」「PM 驗收摘要」。詳見[完整操作手冊](../docs/vscode-v1.md)。以下按鈕保留舊版流程。

在 VS Code 裡把寫程式的工作交給 Agora：**Claude Code 實作、Codex 審查**，在隔離的 git worktree 完成並跑專案自己的測試；你在 VS Code 的 diff 編輯器看過變更，再按「套用」。只用你的 CLI 訂閱額度，Agora 不替你 commit。

## 兩個按鈕（0.9）

| 按鈕 | 流程 | 會停下來等你嗎 |
|---|---|---|
| **交給 Agent 團隊**（專案） | 需求分析 → 垂直切片設計 → **你核准** → 每片實作並跑測試 → 依驗收標準逐條驗收 | 預設會，在文件完成時；取消勾選「核准後才實作」就全自動（需要伺服器 0.9.0 以上） |
| **小修改** | 執行者實作 → 跑測試 → 另一家模型審查，最多修訂一次 | 不會。完成後你決定要不要套用 |

驗證指令會依專案自動偵測（`Cargo.toml` → `cargo test`、`package.json` 的 `scripts.test` → `npm test`／`pnpm test`／`yarn test`、Python → `pytest`、`go.mod` → `go test ./...`），可以在面板裡修改；清空＝不驗證（結論最高只到「推論」）。

## 使用

1. 左側活動列點 **Agora** 圖示（或 `Ctrl+Alt+A`）。
2. 寫下要做什麼、做完長什麼樣，按「交給 Agent 團隊」或「小修改」。`Ctrl+Enter`＝小修改。
3. 面板即時顯示每一則發言、驗證結果與審查結論；專案會在需求分析與設計文件完成時跳出通知（文件開在編輯器裡可以直接改），在面板裡核准、要求修訂或只保留文件。
4. 完成後點變更的檔案，用 VS Code 的 diff 編輯器比較「目前 ↔ Agent 的版本」；按「套用到資料夾」會變成未 commit 的修改（已加入暫存區），或按「丟棄」。

編輯器裡選取程式碼 → 右鍵「Agora：把選取的程式碼交辦給 Agent…」，會把檔案與行號帶進任務。

## 這個檔案（0.8.1，需要伺服器 0.8.0 以上）

在編輯器切到哪個檔案，面板就多一個「這個檔案」區塊：

- 這個檔案屬於哪些**交付**（點標題在 Agora 開啟交付紀錄），涉及哪些**驗收條件**，以及每條最近一次的結果（✓ 通過、✗ 未通過、? 沒有證據）——改它之前，這些條件要重新驗證。
- **回歸驗收**：唯讀，對照目前的程式碼逐條判定；結果會出現在面板，失敗的條件自動加入維護待辦。
- **回報這個檔案的問題…**（也在編輯器右鍵：「Agora：回報這段程式的問題…」）：選類型（修正／改善／預防／調適）、寫標題與重現步驟，選取的行號會自動帶入；加入待辦後可以選「交給 Agora 處理」，會自動帶入交付的需求、條件與檔案開工。

交付紀錄來自 Agora 的「套用」（見 [ADR-0008](../docs/adr/0008-maintenance-after-delivery.md)）；這個資料夾還沒有交付過時，區塊會顯示「沒有交付紀錄涉及這個檔案」。伺服器比 0.8.0 舊時不顯示這個區塊。

![這個檔案](../docs/images/vscode-file-context.jpg)

## 伺服器

擴充呼叫本機的 Agora 伺服器（預設 `http://127.0.0.1:4717`，只接受本機位址）。找不到時也會試 Agora 的備用連接埠 **47170**（Windows 開機時可能把 4717 保留給 Hyper-V／WSL，桌面版這時會改用 47170，見 `docs/TROUBLESHOOTING.md`）。沒有在執行時，面板會提供「啟動伺服器」：

- `agora.serverPath` 指定的程式（`agora-server.exe` 在背景執行；`agora-desktop.exe` 會開視窗）；
- 沒設定時，依序找開啟中資料夾的 `target/release`、`target/debug`，以及 `%LOCALAPPDATA%\Agora`；
- 都找不到就請你選擇檔案，並記在設定裡。
- `agora-server` 綁不上設定的連接埠會立刻結束；擴充這時改用 47170 再啟動一次。

一鍵交辦需要伺服器 **0.7.0 以上**；版本太舊時面板會提示。

## 設定

| 設定 | 預設 | 說明 |
|---|---|---|
| `agora.serverUrl` | `http://127.0.0.1:4717` | 伺服器網址（只能是本機） |
| `agora.serverPath` | 空白 | 要啟動的伺服器或桌面版 |
| `agora.builder` / `agora.reviewer` | 空白 | 提供者 id，例如 `claude`、`codex`；空白＝Claude 實作、另一家審查 |
| `agora.isolate` | `true` | 關閉後直接修改資料夾（開始前會再確認一次） |

## 開發

```bash
uv run --locked scripts/package_vscode.py                  # → target/agora-vscode-<版本>.vsix（只用標準函式庫）
code --install-extension target/agora-vscode-0.10.0.vsix
# 端到端測試：示範模式（模擬模型，不花額度）
cargo run -p agora-server -- --demo --port 4799 --data <暫存資料夾>
node vscode/test/e2e.mjs http://127.0.0.1:4799 <一個 git 程式庫資料夾>
node vscode/test/controller.mjs http://127.0.0.1:4799 <同一個資料夾>   # 用替身 vscode 模組驅動擴充的控制器
node vscode/test/maintenance.mjs http://127.0.0.1:4799 <暫存資料夾>     # 「這個檔案」：交付 → 影響 → 回報問題 → 交給 Agora → 回歸驗收
```

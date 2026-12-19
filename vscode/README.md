# Agora Agent

## 團隊工作台 0.12.0

1. 安裝 `agora-vscode-0.12.0.vsix` 並啟動同版本桌面程式。在 VS Code 開啟要開發的資料夾，按 `Ctrl+Alt+A` 或執行「Agora: 團隊工作台 · 開始或接續」。已安裝專案技能時也能在 Claude Code 用 `/start`、Codex 用 `$start`。對話入口沿用原生訪談與明確核准。
2. 寫一個想法或 `@` 加文件完整路徑，選 GPT 或 Claude 主責。面板新流程每站由另一家審查。主責隨流程保存，要換主責請取新名稱。工作台預設顯示工程細節，點 PM 看摘要。展開時間軸看模型、耗時與 token。點站名看交接、交付物、內建 Mermaid 圖及原始 Markdown。
3. 在決策卡比較優缺點。一般新問題顯示倒數時，60 秒採預設。按頂端秒數、編輯意見或選項即可暫停。文件核准、執行指令、套用與丟棄必須手動確認。高嚴重度異議會阻擋核准。可採用建議重做，重新送審。Architect 可選語言、框架、儲存、HTTP 和測試工具。
4. 下方「旁問」查進度不花回合，其他問題另開唯讀回合。「下版插話」只送指定角色下一次撰稿。「停止並修改」先停止當前工作再從指定站重做。下游舊版失效可查。「增加產出」填名稱與用途。想改語言就退回 Architect。
5. 實作前先提交要作為基準的程式，確認 Docker 可用及驗證指令。真實實作與驗證用 git worktree 和 Docker。從面板查看工作區、檔案與差異，最終核對後決定套用或丟棄。小修改另有分頁。僅使用 CLI 訂閱，不提供 API key 路徑。

[完整手冊](../docs/vscode-v1.md) · [截圖](../docs/images/workbench-role.png)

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
code --install-extension target/agora-vscode-0.12.0.vsix
# 端到端測試：示範模式（模擬模型，不花額度）
cargo run -p agora-server -- --demo --port 4799 --data <暫存資料夾>
node vscode/test/e2e.mjs http://127.0.0.1:4799 <一個 git 程式庫資料夾>
node vscode/test/controller.mjs http://127.0.0.1:4799 <同一個資料夾>   # 用替身 vscode 模組驅動擴充的控制器
node vscode/test/maintenance.mjs http://127.0.0.1:4799 <暫存資料夾>     # 「這個檔案」：交付 → 影響 → 回報問題 → 交給 Agora → 回歸驗收
```

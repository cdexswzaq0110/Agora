# 0018 — 唯讀的 Codex 審查者沒帶 Windows 沙盒，看不到任何改動

- **Date**: 2026-12-01
- **Grade**: 已確認（同一個 worktree、同一個指令，只差一個設定的 A/B 實驗）

## 發生了什麼

2026-12-01 第一次在 Codex 額度足夠時，用真實模型跑「小修改」，審查者是 Codex（題目：`textstats` 新增 `top_words`）。結果：

- Claude 在 worktree 裡寫對了：7 條隱藏驗收測試全過，驗證指令兩次都通過。
- Codex 兩輪都判「核心功能未實作、沒有匯出、沒有測試、README 沒改」，標成【已確認】，結論是「已達修訂上限，仍有未解決的問題」。

原因：[lessons/0011](0011-isolating-cli-config-dropped-codex-write-sandbox.md) 只在**需要寫入**時帶回 `[windows] sandbox`。唯讀的審查者用 `-s read-only --ignore-user-config` 啟動，Codex 在 Windows 上沒有沙盒時，**每一個 shell 指令都被擋下**（`blocked by policy`），回傳空輸出。Codex 把 `git status --short` 的空輸出當成「沒有任何改動」。

之前沒發現：v0.8.2 的完整流程與評估集試跑時，Codex 週額度都在 97% 以上，審查全部改派給 Claude，Codex 當審查者從來沒有真的跑過。

## 證據

在那個 worktree，同一個提示詞（`Get-Location; git status --short; Select-String … top_words`），`-s read-only --ignore-user-config`：

| 實驗 | 額外參數 | 結果 |
|---|---|---|
| A | 無 | `rejected: blocked by policy`，沒有任何輸出 |
| B | `-c windows.sandbox="elevated"` | 位置是 worktree；`git status` 列出 7 個改動；找到 `def top_words` |

唯讀仍然有效：B 的設定加上「建立 ok.txt」，檔案沒有被建立。

## 規則

- `codex::build_args`：隔離個人設定時，只要 config.toml 有 `[windows] sandbox`，**不論唯讀或寫入**都用 `-c windows.sandbox="<值>"` 帶回去。測試：`args_pick_sandbox_from_access_and_read_prompt_from_stdin`。
- 「唯讀不需要沙盒」是錯的假設：在 Windows 上，沒有沙盒等於連讀取用的指令都不能跑。
- 每個角色 × 每家模型的組合，都要至少用真實模型跑過一次才算支援；額度保護會改派，所以「流程跑完了」不代表每個組合都跑過。
- 尚未處理【候選】：審查者的指令被擋下時，應該變成看得見的錯誤，而不是讓空輸出被當成證據。

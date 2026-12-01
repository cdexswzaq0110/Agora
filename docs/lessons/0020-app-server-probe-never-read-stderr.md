# 0020 — 探測用的 app-server 從來不讀 stderr，桌面版的 Codex 健康檢查一直失敗

- **Date**: 2026-12-01
- **Grade**: 現象與修正【已確認】；機制【推論】

## 發生了什麼

修完 [0018](0018-read-only-codex-reviewer-had-no-windows-sandbox.md)、[0019](0019-prompt-named-the-project-folder-not-the-worktree.md) 後重裝 0.9.1，第三次驗證的「小修改」審查者變成 Claude，筆記只寫「執行者與審查者是同一家模型」。原因是 Codex 健康檢查失敗：`無法讀取 Codex 帳號狀態：app-server 提前結束`，`quick_cast` 就改用同一家審查。

- 從檔案總管重新啟動桌面版、連按三次重新檢查：每次都失敗。
- 同一個執行檔、同樣參數，在 bash、Python（含 `CREATE_NO_WINDOW`）和 `cargo test` 呼叫 `app_server_call`：全部成功。
- `~/.codex/logs_2.sqlite` 在桌面版探測的時間點沒有任何 app-server 的紀錄。

`app_server_call` 把子程序的 stderr 接成管線（`proc::command`），卻從來不讀；錯誤訊息只有「提前結束」，看不到原因。

## 證據

| 版本 | `app_server_call` | 桌面版 Codex 健康檢查 |
|---|---|---|
| A | stderr 接管線、不讀 | 連續 4 次失敗（`app-server 提前結束`） |
| B | 另開一個工作把 stderr 讀完；失敗時把最後幾行附在錯誤裡 | 連續 4 次成功（`已登入（ChatGPT 訂閱）`） |

兩版只差這一處；都從檔案總管啟動、同一台機器、相隔幾分鐘。

【推論】桌面版（GUI 行程）裡，沒人讀的 stderr 管線讓 app-server 啟動失敗；2026-12-01 22:20 的 0.9.0 曾經成功，所以這個條件不是每次都成立。B 版之後如果再失敗，錯誤訊息會帶 stderr，可以直接看到原因。

## 規則

- 接成管線的 stdout／stderr 一定要有人讀；不需要就用 `Stdio::null()`。
- 子程序失敗的錯誤訊息要附上 stderr 的最後幾行（`codex::stderr_tail`）。
- 「審查者被換成同一家」要寫明原因（哪一家的健康檢查失敗、錯誤是什麼），不能只說「同一家」。【候選，尚未實作】

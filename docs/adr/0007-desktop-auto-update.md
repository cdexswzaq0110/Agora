# ADR-0007: 桌面版自動更新（簽章安裝檔＋GitHub Releases）

- **Status**: accepted
- **Date**: 2026-11-29
- **Evidence grade of the problem statement**: 已確認（使用者原話：「這是 0.6 版，我要怎麼開啟 0.7 版本？而且為何都有舊版，不該是每次開啟都是最新版嗎」）

## Context

v0.7 寫好、測完、推上 PR 之後，使用者打開 Agora 看到的仍是 0.6.1：

- 安裝版（`%LOCALAPPDATA%\Agora`）是某次安裝檔的快照，網頁介面也編譯在 exe 裡；原始碼變了它不會變。
- 關掉視窗只是收進系統匣（手機連線、進行中的專案不中斷），所以它很少真的重新啟動。
- 單一實例（v0.6.1）：再點一次 exe 只會叫回舊視窗；VS Code 擴充找到的也是它。

結果是每次改版都要人記得「重新編安裝檔、關掉舊的、再安裝」，否則永遠在用舊版。

## Options considered

1. **只寫文件提醒**：不解決問題，下一版還是會發生。
2. **啟動時比對本機原始碼、自動重編**：只對開發者這台電腦有效，重編要好幾分鐘，也會把未完成的程式碼裝進日常使用的版本。
3. **Tauri 官方 updater＋GitHub Releases（選這個）**：已安裝的 Agora 讀最新 Release 的 `latest.json`，下載用私鑰簽過的安裝檔、以內建公鑰驗章後安裝並自動重開。「發布一版」＝所有安裝的人下次開啟就是新版。

## Decision

選 3，細節：

- **何時檢查**：啟動後 5 秒；再次開啟（點 exe、系統匣「開啟 Agora」或點圖示，距上次超過 10 分鐘）；常駐時每 6 小時；系統匣「檢查更新（目前 x.y.z）」。
- **不中斷工作**：`Engine::busy()` 回報有專案正在進行、技術情報正在整理或助理正在回答時，先下載好、等它們結束才安裝（重啟會把進行中的專案標成中斷）。等核准的專案不算——它們重啟後照樣可以核准。背景定期檢查找到新版時，只在視窗收進系統匣後才安裝，不會在使用者操作時突然重開。
- **安裝**：NSIS 被動模式（只顯示進度條），裝完自動重開；重開後通知「Agora 已更新到 x.y.z」（比對資料夾的 `last-version.txt`）。
- **安全**：安裝檔必須通過公鑰驗章，而且簽章裡記載的版本要等於 `latest.json` 宣稱的版本（外掛內建的檢查），換掉網址或竄改清單都裝不進去。端點只接受 https。私鑰只在發布者電腦（`~/.tauri/agora-updater.key`），不進 repo。
- **發布**：`python -I scripts/release.py --publish`。版本號以根目錄 `Cargo.toml` 為準，`src-tauri/tauri.conf.json` 必須一致；工作目錄要乾淨、HEAD 要已 push，tag 指向那個 commit，標成 Latest。`createUpdaterArtifacts` 只在這支腳本裡開，所以沒有私鑰的人照樣能 `cargo tauri build`。
- **可觀察**：每一步寫進資料夾的 `update.log`（超過 256 KB 會輪替）。
- **開關**：`AGORA_NO_UPDATE=1` 關閉；`AGORA_UPDATE_URL` 改用別的清單（自架鏡像）；開發版（debug build）預設不檢查。

## Consequences

- 0.6.1 以前的安裝版沒有 updater，要手動裝一次 0.7.0；之後就會自己更新。
- 私鑰遺失＝無法再推送更新給已安裝的人（只能請大家手動重裝新公鑰的版本），要另外備份。
- 「發布」是對外的動作：所有安裝的人都會收到；腳本要求乾淨的工作目錄與已 push 的 commit，避免裝出對不上原始碼的版本。
- 只做 Windows（NSIS）。`agora-server` 單獨執行檔與 VS Code 擴充不在這個機制內。

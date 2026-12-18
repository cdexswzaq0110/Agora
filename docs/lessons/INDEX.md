# Lessons Index

格式沿用 [Serendipity-Epiphany](https://github.com/cdexswzaq0110/Serendipity-Epiphany) 的 `docs/lessons/`。每一則都要附**失敗證據**，例如重現步驟，或修正前會失敗、修正後會通過的測試。「聽起來很對」的經驗法則不算。

| # | 標題 | 失敗證據等級 | 改變了哪條規則 |
|---|---|---|---|
| 0001 | [Claude CLI 的錯誤會包成 `subtype: "success"` 的 result](0001-claude-is-error-hides-in-success-subtype.md) | 已確認 | `ClaudeStreamParser` 一律檢查 `is_error` |
| 0002 | [CLI 設定檔的預設模型不一定在你的方案裡](0002-codex-configured-model-not-on-plan.md) | 已確認（12-14 更正） | 被拒絕的模型要記下並標示，名稱從錯誤訊息解析；新模型被拒先升級 CLI |
| 0003 | [JSON-RPC 的 `params` 是否必填，每個方法各自不同](0003-app-server-params-are-per-method.md) | 已確認 | `app_server_call` 改成逐方法帶 `params` |
| 0004 | [作者寫的 `display` 會蓋掉 `hidden` 屬性](0004-hidden-attribute-vs-author-display.md) | 已確認 | 全域 `[hidden] { display: none !important }` |
| 0005 | [頁面在背景時，`requestAnimationFrame` 不會觸發](0005-raf-does-not-fire-in-hidden-pages.md) | 候選（同症狀的確認原因見 0012）；v0.5 在瀏覽器面板量到 rAF 不觸發，已確認 | 重繪一律用 `nextFrame()`（rAF 加計時器備援），v0.5 起放在 `util.js` 共用 |
| 0006 | [Reddit 的匿名存取只能盡力而為](0006-reddit-anonymous-access-is-best-effort.md) | 現象已確認／根因候選 | 每個來源獨立失敗；Reddit 用 curl 重試 |
| 0007 | [CLI 會把你的個人設定帶進 agent 執行](0007-cli-personal-config-leaks-into-agent-runs.md) | 已確認 | `isolate_cli_config` 預設開啟 |
| 0008 | [`node --check x.js` 沒抓到 ES module 裡的語法錯誤](0008-node-check-misses-esm-syntax-errors.md) | 已確認 | 前端檢查改用 `scripts/check-web.mjs`，並在瀏覽器確認 module 載入 |
| 0009 | [示範模式的預設參與者用了真的 CLI](0009-demo-mode-defaulted-to-real-cli.md) | 已確認 | 示範模式預設選模擬模型；測試前先看流程摘要 |
| 0010 | [長期存在的綁定，會比被重繪的節點活得更久](0010-long-lived-bindings-outlive-rerendered-nodes.md) | 已確認 | 跨頁節點的委派只綁一次；觀察器跟著節點重新觀察 |
| 0011 | [隔離 CLI 個人設定時，連 Codex 的 Windows 寫入沙盒也一起丟了](0011-isolating-cli-config-dropped-codex-write-sandbox.md) | 已確認 | 隔離時只帶回 `[windows] sandbox`；隔離旗標要用真的寫入驗證 |
| 0012 | [合併重繪時，「只重畫一則」吃掉了「整頁重畫」](0012-coalesced-repaint-dropped-the-full-paint.md) | 已確認 | 強的請求升級已排程的畫格；即時畫面要測「中途進入」某個狀態 |
| 0013 | [「動態效果：開」被三層「降低動態」的限制吃掉](0013-explicit-motion-on-was-clamped-at-three-layers.md) | 已確認 | 能覆寫系統偏好的設定要在每一層都檢查（`motion-forced`）；兩種系統設定都要驗收 |
| 0014 | [在 Windows 用 Python 文字模式改檔，會把 LF 換成 CRLF](0014-python-text-mode-writes-crlf-on-windows.md) | 已確認 | 腳本改檔一律 `newline=''`；`CRLF will be replaced` 警告不能略過 |
| 0015 | [在這個環境用 Bash heredoc 跑 Python，反斜線會被減半](0015-bash-heredoc-halves-backslashes.md) | 已確認 | 含反斜線的改檔腳本寫成檔案再執行；`PYTHONUTF8=1` |
| 0016 | [連接埠綁不上，不代表已經有另一個 Agora 在跑](0016-a-refused-port-is-not-another-instance.md) | 已確認 | 綁不上時先問 `/api/whoami`；改用備用埠並通知；單一實例 |
| 0017 | [查額度的 `codex app-server` 會順手升級外掛市集，被我們砍在 git 啟動中途](0017-codex-probe-killed-git-mid-startup.md) | 已確認 | 探測用的 app-server 帶 `-c features.plugins=false`；只讀資料的子行程要關掉啟動時的背景工作 |
| 0018 | [唯讀的 Codex 審查者沒帶 Windows 沙盒，看不到任何改動](0018-read-only-codex-reviewer-had-no-windows-sandbox.md) | 已確認 | 唯讀也要帶回 `[windows] sandbox`；每個角色 × 模型組合都要用真模型跑過 |
| 0019 | [提示詞寫的是程式庫資料夾，不是 worktree](0019-prompt-named-the-project-folder-not-the-worktree.md) | 已確認 | 提示詞的工作目錄一律用實際執行的資料夾；隔離要用另一家模型當審查者驗證 |
| 0020 | [探測用的 app-server 從來不讀 stderr，桌面版的 Codex 健康檢查一直失敗](0020-app-server-probe-never-read-stderr.md) | 現象已確認／機制推論 | 管線接了就要讀；子程序失敗要附 stderr 最後幾行 |
| 0021 | [審查回覆兩次被拒收是解析器太死；分析師把自己補的要求寫進驗收](0021-review-parser-rejected-two-real-answers.md) | 已確認 | 審查不能全有或全無：查不到的通過降為無法確認，不通過照樣觸發修訂；修訂者與審查者不同家；沒說的細節分析師自己決定，驗收只來自使用者 |
| 0022 | [skill 叫模型去讀 `references/…`，但那個檔案只在 Agora 的執行檔裡](0022-skill-named-a-reference-the-model-could-not-read.md) | 已確認 | skill 本體點名的參考資料跟著注入（有上限），收據記錄送了哪些；交給別的執行環境前，確認方法文件引用的路徑讀得到 |
| 0023 | [修訂提示只列出幾個標題，模型就把其他章節刪掉](0023-revision-prompt-listed-some-headings-and-lost-the-rest.md) | 現象已確認／原因推論 | 寫「每一節都要保留」，並由程式比對少了哪些章節 |
| 0024 | [推薦方案與模擬額度](0024-team-pick.md) | 已確認 | 選單與推薦編號統一，分開驗證額度和功能 |
| 0025 | [Graphify 沒有金鑰時會自己呼叫 claude CLI](0025-graphify-called-claude-silently.md) | 已確認 | 外部工具清空環境並明確關閉模型後端，以報告的 token 數驗收 |
| 0026 | [Windows cmd 把多行提示截在第一行，量出假的 95% 節省](0026-cmd-cut-multiline-prompt.md) | 已確認 | 多行提示走標準輸入；先確認樣本完成任務再算節省 |
| 0027 | [每輪修訂都換一批高嚴重度異議，Architect 修了 6 次仍不收斂](0027-revisions-did-not-converge.md) | 已確認 | 連續被擋 3 輪就改修上游、縮小範圍，修訂優先刪減機制 |
| 0028 | [審查標準校準：high 要附原文、複審對照上一輪](0028-review-standard-calibration.md) | 已確認 | high 需逐字依據；修訂稿對照上一輪 high 審；圖一起送審 |
| 0029 | [修訂要在上一版上改，不能整份重寫](0029-revise-on-the-previous-draft.md) | 已確認 | 被擋時 brief 附上一版草稿，只改異議段落 |
| 0030 | [單一 agent 對照：同一題快 6 倍、盲審沒有 high](0030-single-agent-baseline.md) | 已確認（n=1） | 推薦選項不能悄悄刪需求；GPT 恢復後用同模型重跑 |
| 0031 | [BrandRadar 實測：盲審第一、成本約 5 倍；設計看主機、實作在容器](0031-brandradar-vscode-run.md) | 已確認（n=1） | 抽指令要測程式碼區塊；讀與跑的環境不同要告知決策者；對照結論 n≥3 |
| 0032 | [GPT 主責重跑 BrandRadar：login shell 吃掉 venv，共用 home 的舊套件掩蓋相容問題](0032-gpt-lead-and-login-shell.md) | 已確認（n=1） | 實機測試走正式路徑；容器不用 login shell；共用 home 不放使用者套件；測試框架版本要釘；盲審至少兩家 |

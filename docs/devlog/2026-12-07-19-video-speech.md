# 2026-12-07 · 稍後看：聽得懂沒有字幕的影片（v0.10，不升版號）

## 起點

> 「如果我希望稍後看能夠讀取 https://www.facebook.com/reel/… fb 影片內容有辦法辦到嗎」

之前 Facebook 網址被當成一般網頁，沒有字幕的影片也只會有標題與簡介。

## 決策

- **在這台電腦上轉錄**（faster-whisper）：不花額度、不用 API 金鑰，音檔不離開電腦。
- **用你已經裝好的 Python，不打包、不自動下載模型**：模型最大約 3 GB，要不要下載由你決定。儲存路徑時先執行一次，確認真的有 `faster_whisper`。
- **只能在本機設定**：這個設定指定 Agora 要執行的程式，已配對的手機也不能改。
- **只抓聲音，轉完就刪**：成功、失敗都會刪；逐字稿留在這一則的工作資料夾。
- **只讀公開的影片**：不使用你的 Facebook 登入狀態。
- **Facebook、Instagram 只有影片網址當成影片**：貼文和照片仍然當網頁讀。

## 實作

- `inbox.rs`：`is_video_url`（社群網站看路徑）、`length_words`、`video_error`。
- `engine/inbox_ops.rs`：`set_whisper_python`、`inbox_speech`；轉錄程式是 `transcribe.py`，編進執行檔。
- 設定 `whisper_python`、`POST /api/inbox/whisper`、`web/js/inbox.js` 的「語音轉文字」。
- 只讀到標題的影片多一顆「重新整理」，修好原因後可以重跑。

## 證據

- `cargo test --workspace`：244 項通過（新增 2 項）。`node scripts/check-web.mjs` 通過。
- 真的影片（暫存資料夾、真模型整理一次）：使用者給的那支 10 分鐘 Reel，從貼上到筆記完成 110 秒，其中轉錄約 66 秒（RTX 3060、`large-v3-turbo`）。筆記裡的 73 KB、22 KB、每月 60 元都和逐字稿一致。完成後資料夾裡沒有音檔。
- 沒設定語音轉文字：筆記照樣產生，並寫明怎麼開啟；設定後按「重新整理」會改用語音（模擬模型）。
- 不存在的 Reel：寫明「可能要登入才看得到，或已經移除」。

## 坑

- 轉錄把「Claude」聽成別的字。素材標明「沒有人校對，同音字可能有錯」後，模型會自己註記推測。
- Windows 程式的錯誤訊息可能是系統編碼，直接顯示會變亂碼；不是 UTF-8 就不顯示。
- yt-dlp 的錯誤是一整段命令列教學，只留第一句；和登入有關的改成一句說明。
- `tests/review_contract.rs` 有 2 項在電腦忙碌時等待逾時一次，重跑 4 次都通過；等待上限放寬為 4 倍。
- 使用者在自己的 Agora 貼的是沒有 `https://` 的 `facebook.com/reel/…`，被當成一段文字。現在像網域加路徑、或 `www.` 開頭的字會自動補上 `https://`；版本號（v1.5）、檔名（README.md）不受影響。

## 還沒做

- 未驗證：Instagram、`fb.watch` 與 `/share/r/` 的真實分享連結、只用 CPU 轉錄。
- 聽得到聲音，看不到畫面上的字。
- 上傳的影片檔仍然只看畫面，沒有聽聲音。

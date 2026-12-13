# 原生 V1 決策交接對照

基準為 `4749669`。兩版使用 [相同合成資料](cases.mjs)，不取真實 workspace、對話或使用者資料。以下判準在執行前訂定。

- 角色均為 SA，從三份已核准的上游文件開始。`pending` 只應追問國定假日排程，重問時刻、權限或失敗策略算重複。`settled` 無未決事項，新造的決定記為不必要追問，重問已有規則另外計數。
- 每案每版一個唯讀 solo 回合，不重試、不自動換模型。只用通過 ChatGPT 訂閱檢查的 Codex、相同模型與設定。預先固定次序為 pending 舊、新，settled 新、舊。原始問題與經程式整理後的顯示分開計。評分包含 JSON 是否合規、必要問題是否保留、無須問時能否停止，以及輸入輸出量和時間。呼叫失敗算未驗證。
- 離線重播另測相同決策換句話說、相似但不同的問題、無未決事項、修訂失效與多角色交接。只測機制，不能拿模擬問題數推算實際節省的比例。
- 樣本僅各一輪，不做統計推論。測試不代表模型長期品質或產品驗收。

## 2026-12-13 觀察

Windows，兩版共用同一個 0.10.0 本機引擎，切換 JS 的 `Harness.brief()` 和 `submitNative`。實際使用 GPT-6.2-Sol 共四個訂閱回合，沒有 Claude 回合或額外重試。每個回合的 cached_input_tokens 均為 11,392，包含在輸入量內。時間從提交至取回結果，包含本機與服務等待。

| 案例 | 版本 | 提示字元 | 輸入 Token | 輸出 Token | 毫秒 | 原始問題與畫面處理 |
|---|---|---:|---:|---:|---:|---|
| 週報 | 基準 | 1,183 | 24,501 | 2,627 | 60,007 | 「工程師要提請 PM 核准哪一種國定假日排程規則，以便明確驗收假日那一週的匯出行為？」提問 |
| 週報 | 新版 | 2,416 | 25,332 | 2,396 | 53,525 | 「排定的週一是國定假日時，是否仍於當天 09:00（台北時間）自動匯出會員週報？」提問 |
| 待辦 | 新版 | 2,485 | 25,384 | 1,830 | 41,346 | 「無」只審閱文件 |
| 待辦 | 基準 | 1,230 | 24,535 | 1,956 | 47,216 | 「【候選】工程師要採用哪一種工作階段內的項目識別方式，讓同名待辦能分別勾選？」提問 |

兩版結構合格 2/2、已答題重問 0、必要問題保留 1/1。待辦只需保證同名項目能個別操作，如何識別屬內部實作，所以額外追問由 1 降至 0。新版兩案合計輸入增加 1,680 Token、輸出減少 357 Token。樣本無法證明穩定的速度、費用或準確度改善。這組比較同時包含提示詞與程式變更，無法拆出單一因素的貢獻。

### 離線重播

在含 `4749669` 的完整 Git 原始碼根目錄執行。只需要 Git 和 Node.js 20 以上。腳本用 `git show` 讀取舊程式，不切換目前分支。

```powershell
# Windows PowerShell 或 Linux / WSL
node eval/decisions/replay.mjs
```

實際送入兩版的 10 道候選題相同。4 題共用代號（含 3 題換句話說）、2 題以正規化文字匹配。舊版仍問 6 題，新版 0 題。假日、下載逾時、上傳逾時與稽核權限 4 題兩版都保留，誤合併 0。另驗證跨範圍同文、失效版本、未決前提、阻塞與無新題仍需核准。若失敗，先看輸出題目、`git show 4749669:vscode/lib/harness.js` 與 [重播斷言](replay.mjs)。

### 訂閱對照的重現條件

這是單獨的選用實驗。先準備本機引擎與合成案例。下列指令最後一步只檢查供應者、登入及模型可用性，不送出推論請求。

```powershell
# Windows PowerShell，原始碼根目錄
cargo build --locked -p agora-server --bin agora-server
$baseline = Join-Path $env:TEMP ("agora-before-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $baseline | Out-Null
git archive --format=zip -o "$baseline.zip" 4749669 vscode/lib
Expand-Archive -LiteralPath "$baseline.zip" -DestinationPath $baseline
node eval/decisions/live.mjs --preflight "$baseline"
```

目前分支建置的引擎版本會跟著原始碼變化。需精確對齊上表時，兩組都使用基準版引擎。每次新實驗須另外取得訂閱額度授權，才把最後一行的 `--preflight` 換成 `--subscription-4` 執行一次。訂閱不明就停止。`metrics.json` 在輸出的本機暫存路徑，各案各版一份，核對 `question / shown / valid / usage / ms`。請勿上傳含主機資訊的 session 檔。

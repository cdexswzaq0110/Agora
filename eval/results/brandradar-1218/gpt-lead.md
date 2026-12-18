# BrandRadar 實測（二）：GPT 主責、Claude 審查，以及兩家各自盲審四份實作

2026-12-18 · Agora 0.11.0（zh-TW `60d7adb`，含 `9c3d954` 的修正）· session `s-1a2898734f5804b3e`

## 設定

- **題目與起點**：和 `report.md` 相同，同樣從 `11b8dbb` 開始，資料夾是 `Desktop\面試\brandradar-1218-gpt`。
- **送出**：`/api/quick`，內容與 VS Code 擴充的按鈕相同。參數 `builder: codex`、`reviewer: claude`、`isolate: true`，並開啟隔離執行。
- **人的介入**：
  1. 需求文字經 API 送出（VS Code 只有點擊權限）。
  2. 在 VS Code 擴充裡按「核准並實作」。驗證指令是 Agora 從文件自動帶入的，我沒有修改。
  3. 在擴充裡按「套用到資料夾」。

## 時間與 token

| # | 角色 | 家族 | 秒 | 輸入（快取） | 輸出 | 注入的 skill |
|---|---|---|---:|---|---:|---|
| 0 | 需求分析師 | Codex | 138 | 76,582（59,798） | 5,797 | grill-me、se-product-contract |
| 1 | 架構師 | Claude | 107 | 71,562（49,977） | 10,649 | se-technical-design、se-work-order |
| 2 | 執行者 T1 | Claude | 191 | 651,599（589,446） | 22,764 | se-minimal-implementation |
| 3 | 執行者 T2 | Codex | 140 | 565,333（521,078） | 5,334 | se-minimal-implementation |
| 4 | 規格審查 | Claude | 77 | 349,487（297,194） | 8,394 | se-spec-review |
| | 合計 | | 653 | 1,714,563（1,517,493 = 88.5%） | 52,938 | |

- **牆上時間 745 秒**：文件 245 秒，等待核准 62 秒，實作到驗收 438 秒。
- 架構師把 T1 派給 Claude、T2 派給 Codex。`builder: codex` 只是預設值，每一片由架構師決定給誰。

## 結果

| 項目 | 結果 |
|---|---|
| 驗證指令自動帶入 | ✅ 核准框自動填入 `python -m pytest -q`，紀錄中註明來源為文件（`9c3d954` 修正 1 實機確認） |
| Agora 的驗證（3 次） | ❌ 全部 `sh: 1: python: not found`（exit 127）→ 見 lesson 0032 |
| 規格審查 | 25 條中 23 條通過；AC24（真實 token 不在版控）需要人工、AC25（離線測試全過）因驗證沒跑起來無法確認 |
| 證據等級 | 候選（程式依「有條件無法確認」決定的上限） |
| Windows 主機 `python -m pytest -q` | 70 passed |
| 乾淨容器 `--network none`，pytest 7.2.1 | 22 passed、48 errors（`tests/test_run.py:23` 有一個函式叫 `setup`，pytest 7 會把它當 nose setup 呼叫） |
| 容器＋共用 runner home（pytest 8.3.4 留在 `~/.local`） | 70 passed：執行者看到的通過靠的是 0031 留下的污染 |
| 端對端（`e2e/fake_upstream_log.py`，請求紀錄 `e2e/gpt_req.log`） | 全部符合：缺 token exit 2、0 請求；錯 token 遇 401 只送 1 個就停；`retry` 只送失敗組合；全部成功後 `run` 0 請求；第 51 題整份拒絕；中文原樣送出；曝光率正確 |
| Python 行數（含測試） | 1,051 |

## 四份匿名盲審（兩家各審一次）

同一個資料夾 `blind4/`（代號見 `blind4_key.txt`：W＝Agora GPT 主責、X＝Claude 單一、Y＝Agora Claude 主責、Z＝Codex 單一），同一份提示 `blind4_prompt.txt`，唯讀、不執行。

這一次把 `docs/agora`（會透露身分）和 `.gitignore` 從四份都拿掉。後者造成 W、X 各一條 low「README 說有 `.gitignore` 但沒有」，這是我匿名化的副作用，不算缺點。

### Claude Opus 5.5（全新 `claude -p`，只允許 Read／Glob／Grep）

235 秒、55 輪、輸出 25,666 token（含思考 14,318），原文 `blind4_review.md`。

| | W（Agora GPT 主責） | X（Claude 單一） | Y（Agora Claude 主責） | Z（Codex 單一） |
|---|---|---|---|---|
| high | 0 | 0 | 0 | 1（`fcntl`，Windows 不能跑） |
| 正確／維護／測試／部署 | 8／8／9／8 | 8／9／9／8 | 8／7／8／7 | 6／5／5／3 |
| 合計（/40） | 33 | **34** | 30 | 19 |
| 選哪份 | 「很接近的第二名」 | **選它** | | 不建議 |

我抽查 Y 的兩條 medium，都屬實：
- 跨週時，剩下的 pending 被標成 `week_changed`，而 `retry` 只處理當週（`runner.py:99-105`、`:41`）。
- 報表把 pending 顯示成「失敗」（`db.py:183-185`）。

### gpt-6.3-astra（`codex exec` read-only）

7 個讀檔指令（全部成功，未執行程式），輸入 302,254（快取 259,787）、輸出 12,187。原文 `blind4_gpt_review.md`。

| | W | X | Y | Z |
|---|---|---|---|---|
| high | 1 | 2 | **0** | 1（`fcntl`） |
| 正確／維護／測試／部署 | 7.5／8.5／9／8 | 6.5／8／9／8.5 | 9／9／9.5／8.5 | 8.5／7.5／8／5.5 |
| 合計（/40） | 33 | 32 | **36** | 29.5 |
| 選哪份 | 第二 | | **選它** | |

我抽查 W 的 high（W-01：歷史報表的品牌用目前設定，不用當週快照），屬實。
- 重現步驟：把品牌從「老王牛肉麵」改成「路易莎」後，看 W51 的報表。
- 結果：抬頭顯示「路易莎」，但 `results.brand` 是「老王牛肉麵」。

X 的兩個 high 是：
- 改品牌後同週混用兩個品牌；
- 兩個程序同時新增可以突破 50 題。

這兩條和 0031 的 GPT 盲審抓到的「歷史資料一致性」同一類。

## 讀法

| | W（Agora GPT 主責） | X（Claude 單一） | Y（Agora Claude 主責） | Z（Codex 單一） |
|---|---|---|---|---|
| Claude 盲審 | 33 | **34** | 30 | 19 |
| GPT 盲審 | 33 | 32 | **36** | 29.5 |
| 兩家合計（/80） | 66 | 66 | 66 | 48.5 |

1. **三份打平，審查者家族決定第一名。**
   - Claude 選 X，X 由 Claude 一手寫成。
   - GPT 選 Y，Y 的架構、3 片中的 2 片、修訂都由 Codex 完成。
   - 兩家都把 W 排第二、給 33 分，也都判定 Z 在 Windows 不能跑。
   - 這是同家族偏好的直接證據（n=1），也是 Agora 要求「寫和審必須不同家族」的理由。0031 只用 GPT 盲審，得出「Agora 第一」，這個結論要降級。
2. **嚴重度的校準兩家差很多。** 同一類「歷史資料一致性」問題：
   - GPT 列 high；
   - Claude 列 low，甚至沒提。

   單一審查者的 high 數不能直接拿來比較。
3. **Agora 兩輪的實際差異在流程，不在分數。**
   - 只有 Agora 兩份留下需求→設計→AC→證據的紀錄。
   - 程式依證據決定等級：GPT 主責那輪的驗證沒跑起來，就停在「候選」，沒有宣稱完成。
   - 成本仍是單一 agent 的 2.5～4 倍時間、3～5.6 倍輸入 token。
4. **這輪找到的 Agora 問題**：
   - 驗證走 login shell，lesson 0032，已修（`1f79c16`）。
   - 共用 runner home 的舊套件掩蓋相容問題，待使用者決定是否清除。

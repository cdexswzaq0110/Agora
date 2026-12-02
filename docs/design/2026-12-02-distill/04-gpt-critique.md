## 評論結論

【推論】Claude 提案較適合作為近期實作清單：缺口較具體、修改範圍較小，而且多數可直接由單元測試驗證。

【推論】我上一輪的 GPT 提案較適合作為中期 roadmap，但明顯過度擴張；若目標是「下一輪就提高 Agent 團隊可靠度」，整體不如 Claude 提案精準。我會直接刪除或延後其中至少三項。

---

## 提案一：Claude 提案

### 優點

1. 【已確認】抓到了非常具體的 skill 注入缺陷。

   - `harness/se/se-quality-review/SKILL.md:16` 要求讀取 `references/smell-baseline.md`。
   - `crates/agora-core/src/skills.rs:284-297` 實際只注入 `s.body`，receipt 則把 `references_omitted` 設為 true。
   - 這不是抽象建議，而是「prompt 要求讀取、執行環境卻沒有提供」的可重現矛盾。
   - 建議修改 `skills.rs` 並補注入測試，方向正確且成本小。

2. 【已確認】品質審查與規格審查的程式查證強度確實不對稱。

   - `review.rs:237-243` 已有規格證據用的 `EvidenceContext`。
   - `parse_quality_review()` 在 `review.rs:405-430` 只解析 JSON、檢查 finding ID 重複。
   - `QualityFinding.location` 在 `review.rs:228-235` 存在，但沒有檢查位置是否有效。
   - 因此補 location 查證是合理的小步改進。

3. 【已確認】baseline verify 缺口建立在實際流程順序上。

   - `engine/modes.rs:862-889` 是 builder 完成後才跑 verify。
   - 現有流程沒有修改前的驗證紀錄。
   - 對 bug-fix 任務而言，這確實無法證明測試曾經抓得到原始問題。

4. 【已確認】任務相依目前主要停留在文字欄位。

   - `pipeline.rs:161-162` 解析 `依賴`。
   - `engine/modes.rs:862-889` 仍直接依陣列順序逐項執行。
   - 因此至少做引用與順序檢查，有實際程式依據。

5. 【推論】建議大多可獨立交付，符合 Agora 現有 Rust pipeline、worktree、review parser 與 receipt 架構，不需要換框架。

### 缺點與風險

1. 【候選】baseline verify 的觸發條件尚未設計清楚。

   Claude 建議用 `Op::Fix` 或 relay 情境判斷，但目前 `deliver()` 的逐片建置是 `Op::Build`，最後修訂則透過 `plan_build_loop()`；「這是一個 bug-fix 任務」未必能由現有 enum 穩定辨識。

   風險：

   - 錯把新功能開發當成 bug fix，預期紅燈其實不合理。
   - 同一個全域 `verify_command` 可能在未修改前就因其他既有問題失敗，不能證明目標 bug 被覆蓋。
   - 僅記錄 baseline failed，仍不能證明後來通過的是同一個失敗原因。

   改進方式：先只對使用者或核准文件明確標記為 fix 的 session 啟用，並保存 exit code 加摘要，而不是直接套用所有 relay/deliver。

2. 【推論】secret 掃描做成「只警示、不阻擋」與它引用的心法不完全一致。

   提案先強調危險操作要由機制擋，後面卻建議命中 secret 只顯示警告。若使用者快速按下套用，可靠度提升有限。

   比較合適的分級：

   - 私鑰標頭、已知高信度 token 格式：硬擋，要求人工明確覆核。
   - `password=` 等高誤報模式：警告。
   - 只掃新增行，不輸出完整疑似 secret。

3. 【候選】`QualityFinding.location` 不能直接當普通 path 檢查。

   現有範例是 `src/db.rs:12`，若直接交給 `path_exists`，檔案不存在。必須先定義並解析：

   - `path`
   - `path:line`
   - Windows drive path
   - 路徑中本身含冒號的情形

   此項雖然程式量小，但格式規格不能省略。

4. 【推論】任務相依只做 warning 太弱。

   如果 `T1` 依賴尚未完成的 `T3`，目前執行器仍會先跑 `T1`。警告雖然留痕，卻沒有阻止錯誤執行。

   更可靠的最小版本應在核准前：

   - 拒絕不存在的 task ID。
   - 拒絕 self-dependency。
   - 拒絕 forward dependency 或 cycle。
   - 暫時仍保留文件順序執行，不必立刻實作 DAG scheduler。

5. 【推論】新增 eval 題目的優先度高於其實際修復價值。

   評估題能量測漏判，但本身不會修正漏判。應先完成 reference 注入與品質 location 查證，再用 eval 題防止回歸。

6. 【未驗證】三個參考專案的部分主張標成「由 Explore agent 回報」，沒有在提案中逐項證明已由主評論者直接覆核。這不代表內容錯，但證據等級宜維持【未驗證】或【推論】，不宜與直接讀檔混用。

### 遺漏

- 【已確認】沒有處理 Markdown fallback 產生空 `verification` 的問題：`review.rs:168-173` 明確建立 `verification: String::new()`。
- 【已確認】核准流程在無 contract 時只記 warning，仍會繼續：`engine/modes.rs:1040-1049`。
- 【候選】沒有明確處理 reference 注入後的 receipt 語意：若只注入部分 reference，`references_omitted` 不能簡單改成 false，最好記錄實際注入哪些 reference 或其 hash。

---

## 提案二：GPT 提案（我上一輪的提案）

### 優點

1. 【已確認】正確抓到 acceptance contract 的結構缺口。

   - `Criterion` 只有 `id`、`text`、`verification`：`review.rs:13-20`。
   - JSON parser 只要求 ID 合法、唯一及 text 非空：`review.rs:108-123`。
   - Markdown fallback 的 verification 為空：`review.rs:168-173`。
   - 因此「核准前至少要求可驗證 AC」是合理且重要的方向。

2. 【推論】把 AC 覆蓋、驗證步驟及版本指紋放進同一條追溯鏈，系統觀點完整，適合長期演進。

3. 【推論】pre-apply secret gate 比只依賴 LLM 品質審查更可靠，而且 `engine/ops.rs:249-255` 與 `git.rs:210-220` 有明確掛載位置。

4. 【推論】提出 MockProvider 的免費 deterministic smoke profile，符合不增加付費 API 的限制，也比較適合做硬性回歸門檻。

5. 【推論】明確指出 AC1、AC2、AC3 會共同修改 `review.rs`、`model.rs`、`modes.rs`，不宜平行實作；這項衝突分析是有價值的。

### 缺點與風險

1. 【推論】整體明顯過度設計，偏離「最多六項、直接提高可靠度」的近期目標。

   特別是：

   - interaction receipt
   - 多步結構化驗證計畫
   - 全面階段化 trace schema

   三者都會同時觸及核心資料模型、session 相容、Web UI 與測試，風險遠高於 Claude 找到的局部缺陷。

2. 【推論】AC 完整性要求過多，而且未區分普遍必要欄位與特定任務欄位。

   要求每條 AC 都具備「所需資料」不一定合理，例如：

   - 純重構 AC
   - 文件修正
   - 編譯成功
   - 靜態規則檢查

   最小硬閘門應先只要求：

   - 唯一 ID
   - 非空成果描述
   - 非空 verification
   - 任務覆蓋

   「資料與可觀察結果」可先作建議欄位。

3. 【推論】interaction 證據超出 Agora 當前能力邊界。

   Agora 目前是 Claude/Codex CLI harness，沒有通用瀏覽器操作或 UI capture substrate。若沒有可重現的執行器，interaction receipt 很可能退化成另一段 Agent 自述。

   這項應延後，除非先明確支援某種本機 UI 測試或人工 receipt。

4. 【推論】單一 `verify_command` 升級為完整驗證計畫成本被低估。

   這不只是修改 `verify.rs`：

   - plan schema
   - approval editing
   - session serialization
   - continuation
   - task board
   - review evidence
   - Web UI
   - 舊紀錄遷移

   都可能受影響。這更像版本級功能，不適合與小缺陷修復放在同一批建議中。

5. 【推論】eval hard gate 的名稱與實際效果有落差。

   MockProvider 能驗證 parser、流程、證據降級和 worktree 行為，但不能量測真實 Agent 是否能理解規格或找到 bug。它應稱為 harness deterministic regression，而不是完整 agent reliability baseline。

6. 【推論】trace 與失敗分類不是當前最高優先級。

   它改善可觀測性，但不會直接修復已知的：

   - quality skill reference 不可讀
   - quality location 未查證
   - 修改前 baseline 缺失

7. 【已確認】我上一輪漏掉了最具體的 smell-baseline 注入矛盾。這是我提案不如 Claude 提案的主要原因。

8. 【已確認】我也漏掉 `parse_quality_review()` 幾乎不驗證 finding location 的不對稱問題。

### 遺漏

- 【已確認】未建議修復 `se-quality-review` 引用不可達問題。
- 【已確認】未建議 baseline verify。
- 【已確認】未處理 task dependency 雖被解析、卻沒有程式驗證的情況。
- 【候選】secret gate 沒有先定義高信度硬擋與低信度警告的分級政策。
- 【推論】使用 AC1、AC2 作為「修改建議編號」容易與產品本身的 acceptance criteria 混淆，命名不佳。

---

## 評分

評分說明：

- 正確性、簡潔度、可測試性：5 分最佳。
- 風險：5 分代表風險最低。
- 成本：5 分代表成本最低、最容易落地。

| 提案 | 正確性 | 簡潔度 | 風險 | 成本 | 可測試性 |
|---|---:|---:|---:|---:|---:|
| Claude 提案 | 4 | 4 | 4 | 4 | 4 |
| GPT 提案 | 4 | 2 | 2 | 2 | 4 |

【推論】兩者正確性都不差，但 Claude 提案更貼近已觀察到的程式缺口。GPT 提案的主要問題不是方向錯，而是一次改動太多核心抽象，近期投入產出比較差。

---

## 可以組合的部分

### 推薦保留

從 Claude 提案保留：

1. 修復品質審查 reference 注入。
2. 品質 finding location 查證。
3. 明確 fix 任務的 baseline verify。
4. task dependency 核准前校驗。

從 GPT 提案保留：

5. acceptance contract 最小完整性閘門。
6. pre-apply secret 掃描，但採風險分級。

### 推薦延後

- 多步結構化驗證計畫。
- interaction evidence。
- 全面階段化 trace。
- 大型 eval 指標 baseline。

這些不是錯，而是應等上述已知缺陷修好後，再根據實際失敗資料決定是否需要。

---

## 我推薦的組合方案

| 優先序 | 修改 | 主要檔案 | 驗證 | 成本 |
|---:|---|---|---|---|
| 1 | 讓 `se-quality-review` 實際收到所需 smell baseline，receipt 記錄注入／省略狀態 | `skills.rs`、`harness/se/se-quality-review/`、skills tests | prompt 含 baseline 關鍵內容；receipt 與實際注入一致 | 小 |
| 2 | 核准前拒絕空 contract、空 verification、重複 ID 與未被 task 覆蓋的 AC | `review.rs`、`pipeline.rs`、`engine/modes.rs`、contract tests | 不完整文件不能進入 build；完整舊格式有明確相容策略 | 中 |
| 3 | `QualityFinding.location` 使用明確 `path[:line]` parser 並查證工作區位置 | `review.rs`、quality review tests | 存在位置通過；越界、絕對路徑及不存在檔案產生問題或降級 | 小 |
| 4 | task dependency 做存在性、self、forward reference 與 cycle 檢查 | `pipeline.rs`、`engine/modes.rs`、pipeline tests | 非法 dependency 在核准前被阻止 | 小 |
| 5 | 對明確 fix session 執行修改前 baseline verify，保存結果摘要 | `engine/modes.rs`、model/verify record、deliver tests | 可區分原本失敗、原本已成功及修改後成功 | 中 |
| 6 | pre-apply secret scan 分成高信度硬擋、低信度警告 | `git.rs`、`engine/ops.rs`、apply tests、必要 UI | 私鑰與高信度 token 阻擋；placeholder 不誤擋；不回顯完整 secret | 中 |

【推論】這個組合比兩份原提案都好：它採用 Claude 的具體缺陷定位，加上 GPT 提案中最有價值的 contract 與 pre-apply gate，同時拿掉 interaction、全面驗證計畫與 trace 等大型擴張。

本輪只做唯讀評論；沒有修改檔案，也沒有執行測試。
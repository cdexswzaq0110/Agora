# 17 · 交付之後的維護

決策與取捨見 [ADR-0008](../adr/0008-maintenance-after-delivery.md)；設計草案見 [docs/design/2026-11-29-maintenance](../design/2026-11-29-maintenance/README.md)。

## 模組

| 位置 | 內容 |
|---|---|
| `crates/agora-core/src/maintenance.rs` | 資料與純函式：`Delivery`、`WorkItem`、`delivery_from_session`、`items_from_delivery`、`apply_recheck`、`reconcile_after_recheck`、`drift`、`impact`、`context_prompt`、`render_index` |
| `crates/agora-core/src/engine/maint_ops.rs` | I/O：套用時建立紀錄並寫進程式庫、維護頁資料、待辦、帶背景開工、回歸驗收的開始與寫回 |
| `crates/agora-core/src/engine/modes.rs` → `recheck()` | 回歸驗收的執行：驗證指令 → 規格審查（沿用 `review_attempts`）→ 結論 → 寫回 |
| `crates/agora-core/src/git.rs` | `changed_paths`（worktree 相對 base 的檔案）、`hash_files`（git blob hash）、`head` |
| `crates/agora-server/src/maint_api.rs` | HTTP 端點 |
| `web/js/repo.js` | 「維護」頁與交付詳情 |
| `vscode/extension.js`、`vscode/media/panel.js` | VS Code 面板的「這個檔案」區塊、回報問題、回歸驗收（v0.8.1） |

## 生命週期

```
完整流程／快速修改 ──套用──▶ Delivery（store + docs/agora/<專案>/delivery.json + INDEX.md）
                                 │            └▶ WorkItem：未通過、沒有證據、審查意見、驗證失敗
                                 ├─ 回歸驗收（唯讀）──▶ 每條 AC 的 last 更新、checks 追加
                                 │                     └▶ 失敗 → 回歸失敗的待辦；通過 → 關閉自動待辦
                                 └─ 待辦／延伸／重構 ──▶ 維護專案（spec.maintenance）──套用──▶ 同一條功能線的新 Delivery
```

## 交付紀錄的欄位

- `files[]`：`path`（相對 repo 根目錄）與 `hash`（套用後的 git blob hash；刪除的檔案為空）。排除 `docs/agora/`。
- `criteria[]`：來自核准時封存的合約；`tasks` 由任務分派的「對應驗收」反查（`AC1、AC2` 或 `1、2` 都可以）；`files` 是那些任務的「檔案」欄加上審查引用的 `path`；`last` 是最近一次判定（`pass`／`fail`／`cannot_verify`／`none`）、證據與來源（`acceptance`／`recheck`）。
- `kind`、`parent`、`lineage`：初次交付的 `lineage` 是自己；維護交付沿用 parent 的 `lineage`。
- `checks[]`：回歸驗收紀錄，最多 20 筆。

## 規則

- **功能線目前的條件**：`contract_owner` = 功能線裡最新一筆有條件的交付。回歸驗收、健康統計與維護背景都用它。
- **漂移**：每個檔案以「最新一筆包含它的交付」的 hash 為準，和目前內容比對；狀態有 `modified`、`deleted`、`restored`。
- **影響分析**：路徑相同、在查詢的資料夾裡、或是同一個檔案以不同起點寫的相對路徑（`path_matches`）。
- **待辦去重**：自動項目用 `key`（`<交付>:<AC>:<來源>`）；同一條條件的回歸失敗在還沒處理完之前不會重複產生。
- **處理中的待辦**：專案結束但沒有套用（失敗、取消、丟棄）就回到「待處理」並註明原因；已完成、等你套用的不會。
- **沒有 commit 的提醒**：交付過的檔案和 HEAD 不同（`git diff --name-only HEAD` ＋未追蹤的新檔），開始維護時提醒先 commit。

## 回歸驗收的提示詞

`prompts::ask_regression_review`：和規格審查同樣的 `review.result` 格式與規則（每條恰好一次、pass 要有證據、不確定就 `cannot_verify`），差別是「這不是新的實作，請檢查目前的版本」並附上「交付後有變動的檔案」。結論等級：全部通過＋驗證通過＋審查者唯讀已證明 → 已確認；全部通過但缺其中之一 → 推論；有失敗 → 未驗證。

## 測試

- `maintenance.rs` 單元測試：路徑與 AC 解析、漂移以最新交付為準、回歸結果與待辦的對帳、影響分析、維護背景與 INDEX。
- `crates/agora-core/tests/maintenance.rs`（模擬模型、真的 git）：交付 → 套用 → 紀錄寫進程式庫 → 影響分析 → 回歸全部通過 → 手動修改造成漂移 → 回歸 AC1 失敗 → 待辦 → 帶背景以快速修改修正 → 套用 → 同一條功能線、待辦完成；以及回報／不處理／重新打開、延伸走完整流程、沒有 commit 的提醒、公開 API 不能偽造、取消的維護專案讓待辦回到待處理。
- `crates/agora-server/tests/api.rs` → `maintenance_api`：端點、配對保護、id 驗證。
- `vscode/test/maintenance.mjs`（替身 vscode 模組＋示範伺服器）：交付 → 「這個檔案」顯示 AC1、AC2 與結果 → 沒有交付涉及的檔案、資料夾外的檔案 → 從編輯器回報問題並交給 Agora（帶入行號與條件）→ 從面板回歸驗收。
- 實機（示範模式＋瀏覽器）：見 [devlog](../devlog/2026-11-29-09-v0.8.md)；VS Code 實機見 [devlog v0.8.1](../devlog/2026-11-29-10-v0.8.1.md)。

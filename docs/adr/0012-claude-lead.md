# 0012　Claude 主責、GPT 審查，與 GPT 主責版共用一套流程

2026-12-14，採用。延續 [0009](0009-vscode-gpt-lead.md)、[0011](0011-shared-decisions.md)。由 Claude Opus 5.5 起草，交 Codex 審查後定案。

## 要解決的問題

0009 的 V1 固定 GPT 起草、Claude 審查，模型分級寫死在 GPT 型號，Rust 端只認 `agora-gpt-v1`。使用者要另一版由 Claude 主責、GPT 審查，並且兩版要整合，不是兩套程式。

## 決定

1. **一套 Harness，主責存在 run.json**　`lead` 只在第一次 start 寫入：Codex 入口預設 `gpt`，Claude 入口預設 `claude`，`--lead` 可指定。舊流程沒有此欄位一律視為 `gpt`，不能由接續的主機推導。換主責要另開流程。
2. **分級依主責切換**　等級沿用 roles.json：1 為 PM、UX、旁問；2 為其餘工程站與審查；3 為 plan、final。GPT 為 6.1-sol／6.2-sol／6.3-astra，Claude 為 Sonnet／Opus／Opus high。
3. **另一家審查**　實作 relay 的審查者是另一家的等級 2，驗收要求出現該 provider 的 `role=reviewer` 回合。
4. **核心設計文件交叉審查**　只審 Architect、SD、DBA、final，唯讀回 JSON 異議，在寫檔與計算雜湊前附進文件。high 異議讓草稿 blocked。開始前檢查額度，保留實作 4 次與終審 1 次，不足就跳過並註明。
5. **Rust**　`team::is_v1_harness` 同時接受兩個模板，覆蓋禁止改派、禁止直接寫入、修訂改 high 三處。`whoami` 加 `harness_leads`，保留 `gpt_harness`。
6. **原生交稿**　`submit` 只接受與主責同家的主機（codex→gpt）；作者記為 `native-<host>`。需交叉審查的站會啟動本機引擎。
7. **文件與角色檔**　roles.json 改為中性的「獨立審查者」；workflow、start skill、CLAUDE.md、README、操作手冊依主責描述。

## 研討紀錄

Codex 審查草案時提出 19 項風險，以下改變了原草案：

| 原草案 | Codex 意見 | 結果 |
|---|---|---|
| 所有等級 2 站都交叉審查 | 多約 7 次呼叫，Dev、QA、Ops 應看實際差異與測試 | 只審 Arch、SD、DBA、final，並預留實作與終審額度 |
| Claude 等級 3 用 Fable，不可用退 Opus | Fable 沒有實機證據，靜態列入等於宣稱支援；不應自動降級 | 等級 3 先用 Opus high；所有降級都需 `--fallback` 明確同意 |
| 異議「不阻擋」但 high 設 blocked | 語義矛盾 | 明訂一般異議不阻擋、high 阻擋 |
| 異議事後附加 | 會破壞已核准文件的雜湊 | 改在 saveDraft 之前完成 |
| `host === lead` | host 是 codex／claude，lead 是 gpt／claude | 加明確對照表 |

第一輪研討用的是 gpt-5.6-sol。當時以為帳號不接受 6.x，後來查明是本機 codex-cli 0.147.0 太舊：升級到 0.177.4 後，6.3-astra、6.2-sol、6.2-astra、6.1-sol、6.1-terra 全部實測可用。

### 第二輪：gpt-6.3-astra

使用者要求研討用 6.3-astra。它讀了實作後的版本（d94a705），在記憶體內模擬 JS 邏輯，找出 5 項 P0、6 項 P1。處理如下：

| 問題 | 處理 |
|---|---|
| 審查失敗、跳過或解析失敗時仍可核准 | 必要審查（Arch、SD、DBA、final）狀態需為 passed 才能核准；新增 `rereview` 只重審不重寫 |
| 先截 12 項再判斷 high；`HIGH` 被當 medium | 先驗證全部異議、大小寫不分；未知嚴重度讓審查失敗；high 一律保留 |
| Rust `parse_review` 把 `VERDICT: NOT APPROVED` 當核准 | 只看 VERDICT 後第一個完整單字 |
| 上下文 28,000 字加草稿 12,000 字超過 40,000 字上限 | `context(limit)` 依剩餘空間分配，需求、修訂意見、實作證據先扣 |
| 既有流程 `start --fallback` 沒寫入 run.json | 有新授權時改走加鎖、保存的路徑 |
| 送出前就扣最高階額度，被拒後重做自動降級 | session 建立後才扣；沒有任何成功回合就退回額度 |
| Claude effort 探測未完成時 Opus high 靜默變普通 | 等待探測最多 10 秒；第 3 級沒有 high 就停下 |
| Codex 錯誤分類漏了 catalog 與舊 CLI | 加 `model_not_in_accessible_catalog`；「需要較新版 Codex」不記為不支援並提示升級 |
| Claude「不適用於你的方案」不會觸發等級 1 升級 | 升級條件加入「不適用」 |
| 引擎允許 V1 實作同家或單人審查 | V1 relay 必須兩家不同 |
| 5.6-sol 保底 | 移除，不跨世代降級 |
| 審查額度只算實作與終審 | 改算剩餘必要步驟；QA 在額度足夠時加審 |

Fable 5.2 仍不放進第 3 級：需先實機確認訂閱、模型 ID 與結果解析，再用相同的 Plan、Final 案例和 Opus high 比較。

## 後果

- 同一份角色規格、決策帳本、核准雜湊與測試覆蓋兩種主責。新增的 `node vscode/test/harness.mjs` 第四組、`native.mjs` 第二組驗證 Claude 主責。
- GPT 主責使用 6.1／6.2／6.3 需要新版 codex-cli（2026-12-14 實測 0.177.4 可用、0.147.0 全部被拒）。
- Fable 要等 Claude CLI 實機確認訂閱可用才加入等級 3。

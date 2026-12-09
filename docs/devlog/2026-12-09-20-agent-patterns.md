# 2026-12-09 · 參考三個 agent 專案的四項改進（v0.10，不升版號）

## 起點

> 「參考這三個 LLM agent 專案，就目前的 agora 系統架構深度思考有哪些部分架構可以根據這三個專案改進優化」
> 「4 項依序做」

三個專案：`agent-design-patterns-handbook`（感知、記憶、推理、行動、反思、協作的參考實作）、`claude-code-engineering-workshop`（CLAUDE.md、hooks、subagents、skills、CI）、`keras-llm-lab`（深度學習教材）。

## 決策

先對照 Agora 已經有的，只做真的缺的：

| 參考做法 | Agora 原本 | 這次 |
|---|---|---|
| 路由信心不足時走備援（handbook） | 只在額度到門檻時改派 | 登入過期、額度用完也改派（單次呼叫） |
| 測試名稱對應驗收條件（workshop） | 條件可寫「驗證：test_x」，只給審查模型讀 | 程式自己核對 |
| 「不要放寬斷言」寫成 hook（workshop） | 沒有 | 程式從改動找出被改弱的測試 |
| 反思記憶（handbook） | 記憶要手動寫，檢索端已有 | 退回又修好的條件，程式擬成教訓 |

不做：
- 依成功率自動分派：交付次數太少，統計不可靠。
- 切片平行實作：同一個工作區平行改會互相衝突。
- 文字格式的 ReAct：Agora 直接用 CLI 本身的工具。
- keras-llm-lab：沒有能套用到 Agora 架構的部分。

其他決策：
- **改派只用在單次呼叫**：交付流程裡另一家不一定適合那個角色，所以只記下來，不自動換家。
- **核對到「失敗」才改判不通過**：找不到測試只降成「無法確認」，和原本「查不到證據的通過降為無法確認」同一條規則。
- **改弱只提醒、不擋**：刪測試有時是對的（功能本來就移除了），交給審查者判斷。
- **教訓要你按了才存**：不自動寫進記憶。

## 實作

- 改派：`TurnOutput.unavailable`（`claude.rs`、`codex.rs`）、`Engine::mark_unavailable`、`health_for_pick`、`single_call`；稍後看與情報改用 `single_call`；交付流程的 `runner.rs` 只記錄。
- 測試核對：`review.rs::test_names`、`test_seen`、`apply_test_checks`；`AcResult.program_check`；`modes.rs::review_attempts`、`tree_contains`；驗收合約畫面顯示核對結果。
- 改弱偵測：新模組 `testguard.rs`；`modes.rs::weakened_tests`，規格審查前寫進紀錄並交給審查者。
- 教訓：`review.rs::lesson`；`runner.rs::set_verdict` 優先用它當記憶建議；結果頁標示「程式依審查退回又修好的條件擬的」。
- 模擬模型新增 `[mock:down-claude]`、`[mock:down-gpt]`、`[mock:named-tests]`、`[mock:weaken]`。

## 證據

- `cargo test --workspace`：253 項通過（新增 9 項）。`node scripts/check-web.mjs` 通過；clippy 沒有新增警告。
- 端到端（模擬模型）：
  - Claude 登入過期：筆記改由 GPT 整理，並寫明原因；Claude 被記成不可用。兩家都過期時，這一則失敗並說明原因。
  - 條件寫了 `test_feature_works`，驗證輸出有它通過：程式確認。另一條寫了不存在的 `test_empty_input_rejected`：審查者判通過，程式改成無法確認，結論停下來交給你。
  - 實作者刪掉兩個斷言、加了 skip：紀錄寫「少了 2 個斷言或測試、新增 1 處跳過」，並交給審查者。
  - 第 1 次實作沒過、第 2 次修好：記憶建議是那一行教訓。
- 起因的實例：2026-12-09 稍後看選了已過期的 Claude；之後 Claude 重新登入，Agora 還把它記成不可用。

## 坑

- 「輪次」是專案的發言回合，不是第幾次實作。教訓第一版寫成「第 4 次實作」，改成依實作的先後計算。
- 「latest」被當成測試名稱：改成只認 `test` 開頭、`_test` 結尾或大寫 `Test` 結尾。

## 還沒做

- 未驗證：真模型跑一次完整交付，看核對與改弱提醒的實際效果。
- 改弱偵測看不出「斷言還在但被改寬」（`== 3` 改成 `>= 0`）。
- 依成功率分派模型：先累積交付紀錄。

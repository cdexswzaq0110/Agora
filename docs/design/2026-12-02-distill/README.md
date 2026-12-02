# 2026-12-02 · 從三個 agent 專案蒸餾心法，修改 Agora

## 起點

> 「調用 codex 討論參考（awesome-ai-agent-tutorials-2026、SDD-agent-coding-beginner、agent-skills-starter）……深度解析、掃描專案，蒸餾這三個 agent AI 心法，並根據結論修改我的 agora」

## 怎麼做的

用 Agora 自己的「方案工作坊」（唯讀、只產出方案）讓 Claude 和 Codex 討論。專案是 `s-1a235f7c893567881`，程式庫是 `D:\Agent開發`，三個 repo 都 clone 在這裡。流程：

1. 兩家各自掃描三個 repo 和 Agora 原始碼，提出方案：[01](01-claude-proposal.md)、[02](02-gpt-proposal.md)。
2. 交叉評論、打分：[03](03-claude-critique.md)、[04](04-gpt-critique.md)。
3. Codex 整合成最終方案：[05](05-final-plan.md)。

題目原文在 [00](00-prompt.md)。

## 蒸餾出的共同心法（兩家都同意的）

1. **把確定性放在 agent 外層**：流程、權限、測試、停止條件由程式控制；模型只在每一步裡面自主。
2. **模型只提出主張，由程式或人決定要不要相信**：證據要能查證，不能只是自述。
3. **能用腳本判斷的規則就做成閘門**，不要寫成提示詞裡的一句話。例如 starter 的 `guard-secrets.sh`、`check-skill-map.sh`。
4. **先凍結「做完長什麼樣」，而且每一條都寫怎麼驗證**（SDD 的 PRD → 驗收 → 測試追溯）。
5. **成功、失敗、不做的事都要寫**：只寫理想流程，agent 最容易自行擴張範圍。
6. **分工只為可證明的理由存在**，例如上下文隔離、寫審分離、權限邊界，不是為了模仿人類組織。
7. **方法漸進載入，常駐的部分要小**：skill 本體＋需要時才看的參考資料。
8. **不默默丟資訊**：每個降級、防護、略過都要留下紀錄。

## Agora 對照後找到的缺口，以及這一批的處理

| 缺口（誰找到的） | 證據 | 處理 |
|---|---|---|
| skill 叫模型讀 `references/…`，但那個檔案只在 Agora 執行檔裡，模型根本讀不到（Claude 找到；我發現不只品質審查，共有 5 個核心 skill 都這樣） | `harness/se/se-quality-review/SKILL.md` 第 3 步；`skills.rs::inject` 只送本體 | **已修**：本體提到的參考資料，連同本體一起注入（每份最多 2,500 字，經 SHA-256 驗證），收據記錄送了哪些（`references_injected`）。lesson [0022](../../lessons/0022-skill-named-a-reference-the-model-could-not-read.md) |
| Markdown 驗收標準的 `verification` 永遠是空的，沒有任何地方要求寫驗證方式（GPT 找到） | `review.rs` 的 Markdown 解析 | **已修**：分析師每條寫「（驗證：…）」，程式解析成 `verification`。核准時合約不完整，先自動請分析師補一次，再交給你核准；仍不完整就照樣開始並警告（使用者的要求：不要卡住） |
| 品質審查的發現位置從來沒查證，憑空的「高」可以觸發修訂（Claude 找到） | `review.rs::parse_quality_review` | **已修**：位置解析成工作區相對路徑（支援 `:行號`、`#L3`，拒絕絕對路徑和 `..`）。高嚴重度但位置查不到的發現降為中，不單獨觸發修訂，並寫進紀錄 |
| 套用前沒有獨立於 LLM 的金鑰檢查（兩家都提到；GPT 建議分級） | `engine/ops.rs::apply_workspace` | **已修**：`secrets.rs` 只掃新增的行。私鑰標頭與已知 token 格式（Anthropic、OpenAI、GitHub、AWS、Google、Slack）會阻擋，必須確認才套用；`password = "…"` 只記錄不阻擋；訊息永遠不重複秘密本身 |
| 修改前沒有 baseline verify | `engine/modes.rs` | **延後**：兩家都同意目前分辨不出「這是修 bug 的任務」，貿然加會把新功能的正常綠燈誤判成異常 |
| 任務依賴只解析、不檢查 | `pipeline.rs` | **延後**：還沒有實際錯序的證據 |
| 多步驗證計畫、操作（interaction）證據、全面 trace | — | **延後**：會牽動合約、紀錄格式、介面與相容性，超出這次最小可靠度修補（兩家一致） |

## 不建議搬過來的

- LangGraph／Deep Agents 重寫：Agora 已經用 Rust 狀態流程做到固定外層。
- 依職能增加常駐 agent：課程本身也把「manager → 多部門 agent」列為反模式。
- 把 starter 的 git hooks 裝進使用者專案：Agora 不該改使用者的 `core.hooksPath`；規則放在 Agora 自己的 worktree、權限與套用閘門。
- LoRA、GraphRAG、向量資料庫、付費觀測平台：和「可靠地交辦、實作、驗收」的瓶頸無關。

## 證據

`cargo test --workspace`：217 項全部通過。新增的測試：
- `a_reference_the_skill_names_is_sent_with_it`
- `each_condition_carries_its_verification_method`
- `a_contract_without_verification_methods_is_sent_back_once_then_sealed`
- `quality_locations_are_worktree_relative_paths`
- `a_high_finding_with_no_real_location_does_not_send_the_work_back`
- `real_looking_tokens_and_private_keys_block`、`placeholders_environment_reads_and_removed_lines_pass`、`a_literal_password_is_only_a_warning`
- `a_hard_coded_key_stops_apply_until_you_confirm`

**還沒用真模型跑過**。

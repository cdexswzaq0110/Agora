【任務】深度掃描三個參考專案，蒸餾出 AI agent 開發的「心法」，再對照 Agora 提出具體修改建議。

本輪唯讀，不要修改任何檔案。工作目錄是 `D:\Agent開發`，三個參考專案都在這裡：

1. `awesome-ai-agent-tutorials-2026/`：AI Agent 課程，有 8 個模組，例如 RAG、GraphRAG、agent harness、MCP、LoRA、eval；另有一個專案 `projects/incident-autonomous-agent` 和 `.claude/skills`。
2. `SDD-agent-coding-beginner/`：SDD（Spec-Driven Development）AI coding agent 企業內訓，有 handbook 和 starter-kit/skill-deck。
3. `agent-skills-starter/`：Claude Code／Codex 共用的 skills 起始專案，包含 `.claude/skills`、`.agents/skills`、hooks、output-styles，以及 `scripts/check-*.sh`（檢查 skill map 與 Codex 是否同步）。

要對照的系統是 Agora，原始碼在 `D:\Github repo\Agora`。
- 先讀它的 README.md、ARCHITECTURE.md、`crates/agora-core/src/pipeline.rs`、`engine/modes.rs`、`review.rs`、`skills.rs`、`harness/se/`、`harness/sd/`。
- Agora 是包在 Claude Code／Codex 外面的 harness，流程是：
  1. 需求分析（Claude）→ 切片設計與分派（Codex）→ 使用者核准，同時封存驗收合約。
  2. 在 worktree 裡逐片實作，並跑驗證指令。
  3. 規格審查：逐條、附證據，由程式查證 → 修訂由另一家依建議修法負責 → 品質審查。
  4. 結果頁讓使用者回答，或交給團隊接續修正。
  5. 方法論由 harness skill 依階段注入，並留下收據。

【請依序輸出】
## 三個專案各自的核心心法
每個專案寫 3–6 條。每條都要附上**檔案路徑作為證據**，並說明它實際怎麼做：是程式碼、md 規則、hook、腳本，還是測試。

## 共同心法（蒸餾）
跨專案都成立的原則，最多 8 條。每條一句話，再加上「為什麼有效」。

## 對照 Agora：已經做到的／缺的
表格欄位：心法｜Agora 現況（附 Agora 的檔案路徑）｜缺口。

## 建議修改（依優先順序，最多 6 項）
每一項都要寫：
- 改什麼
- 改哪些檔案
- 怎麼驗證（測試或可觀察的行為）
- 成本：小／中／大

只建議能在 Agora 現有架構內完成、而且對「交給 Agent 團隊」流程的可靠度有直接幫助的修改。不要建議換框架，也不要建議加付費 API。

## 不建議做的
三個專案裡有，但不適合 Agora 的做法，並說明理由。

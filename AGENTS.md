# AGENTS.md

透過 Agora 啟動或接續專案時，使用 [$start](.agents/skills/start/SKILL.md) 在當前對話協作。若收到純文字「/start」也依此處理。維護 Agora 本身時沿用下列開發規則，不啟動訪談。

給非 Claude Code 的 agent（Codex、Gemini CLI……）的入口指標。規則與 [CLAUDE.md](CLAUDE.md) 相同，請先讀它。

最重要的三條：

1. 絕不加入使用 API key 的路徑（見 `docs/adr/0001-cli-only-never-paid-api.md`）。
2. 改完之後執行 `cargo test --workspace`，並用 `node scripts/check-web.mjs` 做前端檢查（module 語法、import、離線快取清單）。
3. 手動測試用 `cargo run -p agora-server -- --demo --data <暫存資料夾>`，不要動到使用者真正的資料夾；開議題前確認流程摘要裡的參與者都是「模擬」（lessons/0009）。

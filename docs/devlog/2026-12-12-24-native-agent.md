# 2026-12-12 · 從 Codex 或 Claude Code 直接啟動

[設計決策](../adr/0010-native-agent.md) · [操作說明](../../README.md#在-vs-code-對話直接開始)

在 Windows 比對原生對話與舊入口。使用者提供的參考專案用專案 Skill 與任務語意載入能力，未提供固定 start。Agora 新增兩個主機入口及共用規則，未複製參考專案的設定、hook 或憑證。

## 驗證

- Rust 從只包含本次伺服器變更的 Git 暫存區快照執行 `cargo build --locked --offline -p agora-server --bin agora-server` 及 `cargo test --workspace --quiet`，257 通過、0 失敗、3 略過。開發目錄的其他供應商改動與測試未混入。`node scripts/check-web.mjs` 通過 24 個模組及 2 支一般腳本。
- `node vscode/test/harness.mjs` 舊流程三組 PASS。`node vscode/test/native.mjs` 在原始碼與解壓後範本各兩組 PASS。原生測試用程式提供 PM 草稿，後續由 demo 模型回覆。不同 Node 行程共用同一份進度，拒絕無效草稿、舊交接雜湊、舊核准版本、提前實作、提前套用、異動過的本機差異以及第二次套用。模擬流程實際啟動短暫的本機引擎、建立隔離工作樹、完成 11 站及一次套用。
- 透過 uv 執行 skill-creator 的 quick_validate，兩個 start 及 Codex 的兩個舊入口通過。`uv run --locked scripts/package_vscode.py --portable` 打包後核對 ZIP 的 33 個項目、README 本機連結、共用規格、引擎與擴充檔案，不含執行紀錄。
- 解壓到獨立暫存資料夾，以乾淨的主機設定啟動 Codex CLI 0.147.0 的 app-server，只查 `skills/list`，看到 start、agora-start 與 agora-pm 均已啟用，技能清單錯誤 0。Codex 提示不能在暫存目錄建立 PATH 別名，未影響列出技能。Claude Code 2.1.252 的控制協定初始化回傳相同三個命令。未送出模型對話。另以兩個入口執行本機 start，均回報 `next=interview`、`role=pm`、`calls=0` 並指向相同紀錄。
- 未驗證 VS Code 圖形介面的互動、真實模型產出、實際訂閱可用額度、主機強制中止後的恢復或正式部署。外層聊天模型由使用者主機決定，不能將本機呼叫數解讀為聊天費用。

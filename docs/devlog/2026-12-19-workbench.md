# 2026-12-19　團隊工作台 0.12.0 驗收

- `node scripts/check-web.mjs` 通過。Node 逐檔執行 vscode/test 下的測試，含 harness、native、workbench 與需指定資料夾及示範伺服器的 controller、e2e、deliver、maintenance，另檢查 fallback 的 retry 與 discover。stub 是測試輔助模組。`node vscode/test/*.mjs` 直接執行只會載入第一個腳本，請分開跑。
- `cargo test --workspace` 在平行編譯期間出現交付測試等待逾時。Windows 以 `$env:RUST_TEST_THREADS=1` 重跑相同命令，264 通過、0 失敗、6 忽略。
- 在 VS Code 開發主機確認側欄、PM 圖表和暫停倒數。完整互動另以 Chromium 載入同一 Webview 腳本，透過測試用 VS Code 介面接實際控制器和 demo 伺服器。PM 期間旁問與指定 SD 意見，UX 期間停止並退回規劃，11 站到待套用。截圖為這次元件測試。`node vscode/test/workbench.mjs` 額外驗證舊版失效、新交付物及指標。
- 真模型用本機 CLI 訂閱，透過程式呼叫相同 Harness，GPT 主責、Claude 審查，合成題 ParityLab。代理人代選 Node.js 22 CommonJS、無框架、無儲存、無 HTTP、node:test，代核准 11 份文件與 `node --test parity.test.cjs`。SD 補齊審查所需逾時預算資訊，QA 補容器實測證據。額度保護曾中止流程，恢復後續跑。最終 11 站審查通過，預留 31/36 回合。隔離環境 17 項通過。沒有套用到原始專案。這是一次小題，無法比較兩種主責的品質。
- `cargo build --release -p agora-server`、在 src-tauri 執行 `cargo tauri build`、NSIS `/S`、`uv run --locked scripts/package_vscode.py` 與 `code --install-extension target/agora-vscode-0.12.0.vsix --force`。桌面和擴充都確認 0.12.0。未發布 Latest。
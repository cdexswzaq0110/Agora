# 2026-12-12 · Agora 專案封面、README 地圖與驗收

README 首圖換成使用者提供的 [PNG 原圖](../images/agora-cover.png)。檔案與來源的 SHA-256 相同，尺寸為 1448 × 1086。沿用 100% 寬度，依 4:3 比例顯示。舊版 WebP 保留供回復。

## 導覽與驗收

- Git 暫存快照執行 `cargo test --workspace --quiet`，257 通過、3 略過、0 失敗。`node scripts/check-web.mjs` 核對 24 個模組和 2 支一般腳本。
- 從解壓縮範本執行原始碼的 `vscode/test/native.mjs`，兩組 PASS。以 `run.json` 的 `approved` 和 `history[].stale` 分開計算，逐檔核對 SHA-256，再加總該流程的 session。11 份有效文件、56 項輸出、1 份失效，11 個 session、14 個模擬回合、2 個審查回合、2 次驗證成功。這些數據描述單一模擬案例，無法衡量真實模型或產品品質。

# 13 · 測試策略

```bash
cargo test --workspace
```

離線執行，不呼叫任何 CLI，不花額度。目前 156 個測試通過（v0.6），另有 1 個需要網路的探測測試預設略過。前端另用 `node scripts/check-web.mjs` 檢查 module 語法、具名 import 與離線快取清單。

## 原則（來自 Agent Kernel 的 core rules）

- **測要保證的行為，不測實作它的小函式**（Agent Kernel lessons/0005）。例如「審查通過但沒有驗證指令，就不能是已確認」是端到端測試，不是去測某個解析函式。
- **外部 CLI 的格式以實測為準**：解析器寫成純函式，用錄下來的真實格式當測試資料（lessons/0001、0002、0003）。
- **防護一定有測試**：計費防護、額度保護、發言上限、信任模型、路徑穿越，每一個都有。

## 分層

| 層 | 位置 | 數量 | 重點 |
|---|---|---|---|
| 單元 | `agora-core/src/**`（`#[cfg(test)]`） | 79（另 1 個略過） | 解析器（Claude、Codex、6 個情報來源）、額度對應與合併、記憶壓縮、檢索記憶、提示詞解析、git worktree 完整流程、匯出、排程判斷、歷史取樣、證據等級 |
| 引擎端到端 | `agora-core/tests/engine_modes.rs` | 26 | 五種模式、核准（編輯、修訂、退回）、worktree 實作後套用、紅隊、只產出方案、直接寫入、分岔、盲審、額度保護與改派、插話、搜尋、比較實驗、情報整理與備援、排程 |
| 專案團隊端到端 | `agora-core/tests/team_workflow.rs` | 9 | 階段跑到核准關卡、核准帶動下一階段、角色紀錄、並行開始只建一個專案、可行性「不做」讓工作流停止、上游重核准讓下游過期且舊專案不能落地、重啟後對帳、惡意構想與長度上限、空的角色小節記為缺漏、工作流呼叫上限與確認提高、任務交付冪等、匯出路徑（[14](14-team-workflow.md)） |
| 伺服器 | `agora-server/src/auth.rs`、`tests/api.rs` | 13 + 10 | 本機判定、同源檢查、配對（一次性、鎖定）、cookie；API 生命週期、DNS rebinding、CSRF、只限本機的匯出、QR 權限；MCP 交握與工具列表 |

模擬提供者（`provider/mock.rs`）是確定性的，並支援幾個測試用標記：

| 標記 | 效果 |
|---|---|
| `[mock:fail]` | 這則發言失敗 |
| `[mock:slow]` | 變慢，用來測試取消 |
| `[mock:split]` | GPT 裁判判另一方勝，用來測試裁判意見分歧 |
| `[mock:write]` | 執行者真的寫一個檔案，用來測試 worktree |
| `[mock:echo-headers]` | 把看到的逐字稿標題回傳出來，用來測試盲審 |
| `[mock:thin]` | 團隊階段的角色小節只有標題沒有內容，用來測試「缺漏」 |
| `【團隊階段】`（提示詞裡） | 依這次被指派的角色逐一寫小節，並依階段補上待你回答的問題、建議、任務、保留的異議（不是測試標記，是團隊提示詞本身的標記） |

## 只做過實機驗證的項目（2026-11-16）

| 項目 | 結果 |
|---|---|
| Codex 健康檢查與免費額度查詢 | Plus 方案；5 小時窗與每週窗的數字正確 |
| Codex 單人問答 | `gpt-5.6-sol`，6 秒 |
| Codex 在 worktree 實作 | 新增 12 行，`findstr` 驗證通過，套用流程正常 |
| 每日情報 | 5 個來源 131 則 → 保留 36 則 → Codex 整理成摘要，74 個引用連結 |
| 個人設定隔離 | Claude 的 `mcp_servers: []`；Codex 輸入 tokens 下降 |
| 介面完整走過一次工作坊 | 瀏覽器面板：核准面板、編輯、diff、套用 |
| release 版 exe | 可以啟動，內嵌的網頁資源都能正常存取 |

## 植入缺陷的審查基準（2026-12-10）

`bench/review-defects/`：11 題、33 條驗收條件，其中 8 條被故意做錯，測試照樣全部通過。用真模型走一次規格審查，比較模型單獨的漏判率和經過程式查證後的漏判率。結果與限制見 [21 §12.5](21-agent-hierarchy.md)。

`bench/review-defects/hard/` 是較難的一組：13 題、9 個缺陷，條件寫的測試存在、通過，但測不到缺陷。結果見 [21 §12.6](21-agent-hierarchy.md)。

```powershell
cargo run -p agora-core --example review_bench -- --providers claude,codex
```

```powershell
cargo run -p agora-core --example review_bench -- --providers claude,codex --cases bench/review-defects/hard --runs 3
```

## 真實 CLI 輸出（2026-12-10）

模擬提供者只證明管線接得通；這類系統最容易壞的是解析 CLI 的真實輸出。所以補了兩層：

| | 位置 | 什麼時候跑 | 抓得到什麼 |
|---|---|---|---|
| 錄下來的真實輸出 | `tests/fixtures/cli/claude-2.1.252-write.jsonl`、`codex-0.147.0-write.jsonl`；測試是兩個 provider 裡的 `recorded_real_write_turn_is_read_end_to_end` | 每次 `cargo test` | 解析器改壞了：文字、工具、額度事件、用量、最後的回覆 |
| 真機冒煙測試 | `tests/cli_smoke.rs`，預設略過 | CLI 升級後手動跑 | CLI 改了輸出格式：一次寫檔、一次規格審查，審查的回覆要能通過 `review::parse_spec_review` |

```powershell
cargo test -p agora-core --test cli_smoke -- --ignored --nocapture
```

- 兩家各 2 次呼叫，約 1 分鐘。2026-12-10：Claude 2.1.252、Codex 0.147.0 都通過。
- 冒煙測試失敗、但錄下來的測試通過，代表 CLI 改了輸出：照下面的方式重錄，再修解析器。
- 重錄：用和 Agora 一樣的參數（`claude.rs`、`codex.rs` 的 `build_args`）跑一個小任務，把輸出存成 `<cli>-<版本>-write.jsonl`。存之前把使用者名稱換掉，並清空 `system/init` 裡這台電腦的 skill、指令清單。

## 還沒驗證

- 真實手機透過區網或 Tailscale 配對、QR 掃描、PWA 安裝、手機語音輸入。
- 系統匣選單的點擊、原生通知是否真的出現。
- NSIS 安裝檔的互動安裝畫面（靜默安裝 `/S` 每次更新都有用到）。

## 手動測試建議

```bash
cargo run -p agora-server -- --demo --port 4799 --data <暫存資料夾>
```

`--data` 指到暫存資料夾，就不會動到真正的 `%APPDATA%\Agora`。示範模式會多出兩個模擬模型，可以在不花任何額度的情況下走完所有流程。

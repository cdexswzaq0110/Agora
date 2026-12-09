# 03 · CLI 提供者與計費防護

原始碼：`crates/agora-core/src/provider/`。

## Provider trait

```rust
#[async_trait]
pub trait Provider: Send + Sync {
    fn id(&self) -> &str;                 // "claude"、"codex"、"mock-claude"…
    fn family(&self) -> Family;           // Claude | Gpt
    fn display_name(&self) -> String;
    fn models(&self) -> Vec<ModelOption>;
    async fn health(&self) -> Health;                    // 免費：執行檔在不在、有沒有登入、是不是訂閱
    async fn poll_quota(&self) -> Option<QuotaSnapshot>; // 免費查額度（Claude 沒有 → None）
    async fn run(&self, req: TurnRequest, sink: Sink) -> TurnOutput;
}
```

`run` 收到 `TurnRequest`（提示詞、模型、工作目錄、權限、逾時、取消、`clean_config`），把 `ProviderEvent`（文字片段、工具、額度、警告）送進 `sink`，最後回傳 `TurnOutput`（成功與否、最終文字、用量、模型是否被拒、是否觸發防護）。

## Claude Code（`claude.rs`）

```
claude -p --output-format stream-json --verbose --include-partial-messages --no-session-persistence
       [--model X] [--strict-mcp-config --setting-sources project,local]
       唯讀：--permission-mode dontAsk --allowedTools Read,Grep,Glob,WebSearch,WebFetch
       可寫：--permission-mode acceptEdits
```

提示詞一律從 **stdin** 傳入，避免 Windows 命令列長度限制和引號問題。串流的解析（`ClaudeStreamParser`）：

| 事件 | 處理 |
|---|---|
| `system/init` | 讀 `apiKeySource`，**不是 `none` 就立刻中止**（計費防護） |
| `stream_event` → `content_block_delta/text_delta` | 文字片段 |
| `assistant` 裡的 `tool_use` | 工具紀錄（摘要 `file_path`、`command`……） |
| `rate_limit_event` | 額度快照（見 [06](06-quota-and-usage.md)） |
| `result` | **看 `is_error`，不看 `subtype`**（[lessons/0001](../lessons/0001-claude-is-error-hides-in-success-subtype.md)）；認證錯誤轉成 `claude auth login` 提示 |

健康檢查：執行 `claude --version` 和 `claude auth status --json`（`loggedIn`、`authMethod`、`apiProvider`）。

## Codex（`codex.rs`）

```
codex exec --json --skip-git-repo-check --ephemeral -C <cwd> -s read-only|workspace-write [-m X] [--ignore-user-config] -
```

| 事件 | 處理 |
|---|---|
| `item.completed/agent_message` | 文字（最後一則訊息就是最終答案） |
| `item.started/command_execution`、`file_change`、`mcp_tool_call`、`web_search` | 工具紀錄 |
| `item.completed/error` | 非致命警告 |
| `turn.completed` | 用量（`input_tokens`、`cached_input_tokens`、`output_tokens`） |
| `turn.failed` / `error` | 轉成可讀的錯誤；`model_not_found` 會從訊息解析出模型名稱並標成「方案不支援」 |

**`codex app-server`**（JSON-RPC over stdio）：先 `initialize`，再送 `initialized`，然後：

- `account/read`（`params: {}`，**必填**）→ 帳號類型（`chatgpt`／`apiKey`……）和方案。
- `account/rateLimits/read`（`params` 不帶）→ 5 小時窗和每週窗。

一次查詢兩個方法，快取 15 秒（健康檢查）或 10 分鐘（計費防護）。

## 三層計費防護（ADR 0001）

| 層 | 做法 | 測試 |
|---|---|---|
| 1. 環境 | `proc::command` 移除 `PAID_API_ENV`（Anthropic、OpenAI、Bedrock、Vertex、Azure……共 11 個變數） | `command_scrubs_every_paid_api_variable` |
| 2. Claude | `apiKeySource != "none"` → 在模型回答前終止程序 | `api_key_billing_source_aborts_before_any_answer` |
| 3. Codex | 每輪之前確認 `account.type == "chatgpt"`；無法確認也不執行（fail closed） | `account_parsing_distinguishes_api_key_from_chatgpt` |

## 登入過期或額度用完時改派（2026-12-09）

起因：稍後看選了 Claude，但 Claude 的登入已經過期，這一則就失敗了，沒有改用當時可用的 Codex。原因是模型可不可用是快取的檢查結果（30 分鐘查一次）。

- 兩個 CLI 回報「未登入、登入過期、達到使用上限」時，回傳的 `TurnOutput.unavailable` 為真。
- 程式把那一家記成不可用（`Engine::mark_unavailable`），之後選模型會跳過它。
- 稍後看、情報這種只呼叫一次的工作（`Engine::single_call`）：馬上改派另一家重試一次，筆記與情報上寫明「X 無法使用，已改派：原因」。圖片只能由 Claude 讀，沒有其他家可以代替。
- 交付流程不在中途換家（另一家不一定適合那個角色），只記下來。
- 選模型前，如果有某家上次檢查不可用、而且已經超過 1 分鐘，就先重新檢查（`Engine::health_for_pick`），所以重新登入後不用等 30 分鐘。

## 個人設定隔離（lessons/0007）

`isolate_cli_config`（預設開啟）讓 CLI 不載入你的使用者層 MCP 工具、外掛和 hooks：

- Claude：`--strict-mcp-config --setting-sources project,local`
- Codex：`--ignore-user-config`；需要寫入時，**只**把 config.toml `[windows] sandbox` 的值用 `-c windows.sandbox="<值>"` 帶回去。少了它，Codex 在 Windows 上沒有寫入沙盒，會靜默地把 `workspace-write` 當成唯讀（[lessons/0011](../lessons/0011-isolating-cli-config-dropped-codex-write-sandbox.md)）。

## 推理強度（v0.4）

- `Effort`：`low | medium | high | xhigh | max | ultra`。外部來源一律先讀成字串，再逐值對應；這個版本不認得的值會跳過，不會讓整份清單失敗。
- 能力清單（`ModelOption.efforts`／`default_effort`，經 `/api/providers` 送到前端）：
  - Codex：讀 `~/.codex/models_cache.json` 的 `supported_reasoning_levels`／`default_reasoning_level`（和 `codex app-server` 的 `model/list` 同一份資料，但不必啟動程序）。「CLI 預設」那一項是所有模型的交集；沒有快取時用保守的 low/medium/high。
  - Claude：健康檢查時解析一次 `claude --help` 裡 `--effort` 列出的值；沒有這個選項或格式不符就是不支援。
- 參數：Codex `-c model_reasoning_effort="<值>"`；Claude `--effort <值>`；沒有指定時兩者都不帶。
- 驗證：建立專案時（介面、範本、排程、同題比較、MCP 都經過 `Engine::validate`），指定的值不在該模型的清單裡就回 400，不會靜默降級。設定頁的預設值只在模型支援時才套用，否則記一則說明；改派到另一個提供者時不帶原本的值。
- 稽核：`Turn.effort` 是實際傳出的值；`Turn.effective_effort` 是傳出的值，或 CLI 回報的模型預設值，否則為空（未知）。

## 行程管理（`proc.rs`、`stream.rs`、`resolve.rs`）

- **找到真正的執行檔**：Windows 上 npm 裝的是 `.cmd` 包裝，`CreateProcess` 無法直接執行。改找 `node_modules/@anthropic-ai/claude-code/bin/claude.exe`、`@openai/codex-win32-*/vendor/*/bin/codex.exe`。
- **不閃視窗**：每個子行程都設定 `CREATE_NO_WINDOW`，否則桌面版每次呼叫都會閃出主控台視窗。
- **取消與逾時**：`taskkill /T /F` 終止整個行程樹，因為 CLI 會再啟動工具子行程。
- **輸出編碼**：逐行讀取、lossy 解碼，單一個非 UTF-8 位元組不會中斷整個串流。

## 新增一個提供者

1. 實作 `Provider`。串流解析器要寫成純函式，並用**錄下來的真實輸出**做單元測試。
2. 計費防護三件事都要有測試：
   - 把該 CLI 會讀的 API key 環境變數加進 `PAID_API_ENV`。
   - 能用程式確認「這次執行用的是訂閱」，例如 init 事件或帳號查詢。
   - 無法確認時不執行。
3. 健康檢查不能花額度。
4. 在 `engine::cli_providers` 註冊；介面會自動出現在參與者選單和用量頁。
5. 寫一則 devlog，記下實測證據。

第三家模型（例如 Gemini CLI）目前**被擋住**：這台電腦沒有安裝，無法完成第 2 步的實測。

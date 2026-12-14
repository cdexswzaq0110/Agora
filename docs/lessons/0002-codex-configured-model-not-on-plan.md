# 0002 — CLI 設定檔的預設模型不一定在你的方案裡

- **Date**: 2026-11-16
- **Grade**: 已確認（2026-12-14 更正：原因多半是 CLI 太舊，見文末）

## 發生了什麼

`~/.codex/config.toml` 設定的是 `model = "gpt-6.1-sol"`，`models_cache.json` 也把它列為 `visibility: "list"`。但用 ChatGPT Plus 帳號執行 `codex exec` 時：

```text
The 'gpt-6.1-sol' model is not supported when using Codex with a ChatGPT account.  (code: model_not_found)
```

在 Agora 裡實測，`gpt-6-sol` 一樣被拒絕，`gpt-5.6-sol` 可以用。也就是說，**「模型清單裡有」不代表「你的方案能用」**。而 CLI 用的是設定檔裡的預設模型時，請求本身根本沒有模型名稱，所以引擎一開始無法記下是哪個模型被拒絕。

## 證據

- 實測：codex-cli 0.147.0，Plus 方案，2026-11-16。分別用預設模型、`gpt-6-sol`、`gpt-5.6-sol` 各跑一次單人議題；前兩次被拒絕，第三次完成（輸入 24,926 tokens，輸出 84 tokens）。
- 測試：`model_not_found_is_flagged_and_readable`、`rejected_model_is_named_even_when_none_was_requested`。

## 規則

- `model_not_found` 一律轉成可以照做的訊息，並把模型記到 `unsupported_models`，模型選單會標示「方案不支援」。
- 被拒絕的模型名稱**從錯誤訊息解析**（`The '<name>' model…`），不能只依賴請求裡帶的參數。
- 被拒絕的如果是 CLI 預設模型，就提示使用者到「設定 → 預設模型」選一個能用的。

## 更正（2026-12-14）

上面的結論「清單有但方案不能用」很可能是錯的。真正原因是 CLI 太舊：同樣是 codex-cli 0.147.0，2026-12-14 所有 6.x 都回「not supported when using Codex with a ChatGPT account」，`gpt-6-astra` 則明確回「requires a newer version of Codex」。升級到 0.177.4 後，6.3-astra、6.2-sol、6.2-astra、6.1-sol、6.1-terra 全部可用。

- 模型被拒時，先比對 `codex --version` 和 `npm view @openai/codex version`。
- 「需要較新版 Codex」不再記為不支援，訊息直接給升級指令。其他「不支援」仍會記錄，但訊息會先提示升級 CLI，再到設定清除紀錄。
- 測試：`old_cli_errors_point_to_an_upgrade`。

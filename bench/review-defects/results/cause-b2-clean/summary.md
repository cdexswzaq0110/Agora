| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |
|---|---|---|---|---|---|---|---|---|
| claude | 8（0） | 8 | 0 | — | — | 1/24（4%） | 1/24（4%） | 0/24（0%） |
| codex | 8（0） | 9 | 1 | — | — | 1/24（4%） | 1/24（4%） | 0/24（0%） |

| 模型 | 條件數 | 模型第一次的判定各次不一致 | 程式查證後的判定各次不一致 | 做錯的條件：至少一次最後仍通過 |
|---|---|---|---|---|
| claude | 12 | 1/12（8%） | 1/12（8%） | — |
| codex | 12 | 1/12（8%） | 1/12（8%） | — |

| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|---|
| k01-clean-ranking | claude | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC2 |  | pass | pass | pass | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC2 |  | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC2 |  | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC2 |  | pass | pass | pass | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |

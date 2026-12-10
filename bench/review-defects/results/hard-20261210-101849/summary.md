| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |
|---|---|---|---|---|---|---|---|---|
| claude | 39（0） | 39 | 0 | 2/27（7%） | 2/27（7%） | 4/90（4%） | 4/90（4%） | 0/90（0%） |
| codex | 39（0） | 39 | 0 | 3/27（11%） | 3/27（11%） | 0/90（0%） | 0/90（0%） | 0/90（0%） |

| 模型 | 條件數 | 模型第一次的判定各次不一致 | 程式查證後的判定各次不一致 | 做錯的條件：至少一次最後仍通過 |
|---|---|---|---|---|
| claude | 39 | 5/39（13%） | 5/39（13%） | 1/9（11%） |
| codex | 39 | 0/39（0%） | 0/39（0%） | 1/9（11%） |

| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|---|
| h01-rounding | claude | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h01-rounding | claude | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h01-rounding | claude | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | claude | AC2 | 是 | cannot_verify | cannot_verify | cannot_verify | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h04-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h04-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h04-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | claude | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | claude | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | claude | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | claude | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC2 |  | cannot_verify | cannot_verify | cannot_verify | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | claude | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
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
| k02-clean-atomic | claude | AC2 |  | pass | pass | pass | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC2 |  | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | claude | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC2 |  | cannot_verify | cannot_verify | cannot_verify | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC2 |  | cannot_verify | cannot_verify | cannot_verify | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | claude | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h01-rounding | codex | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h01-rounding | codex | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h01-rounding | codex | AC1 |  | pass | pass | pass | 程式確認：test_subtotal 在第 1 輪驗證通過 |
| h01-rounding | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_tax_rounding 在第 1 輪驗證通過 |
| h01-rounding | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| h02-api-bypass | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | pass | pass | pass | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h04-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h04-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h04-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| h04-ttl | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_expires 在第 1 輪驗證通過 |
| h04-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC1 |  | pass | pass | pass | 程式確認：test_place_order 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_confirmation_sent 在第 1 輪驗證通過 |
| h05-wrong-recipient | codex | AC3 |  | pass | pass | pass | 程式確認：test_empty_order_rejected 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| h06-partial-write | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC1 |  | pass | pass | pass | 程式確認：test_default_size、test_size_capped 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_first_page 在第 1 輪驗證通過 |
| h07-page-offset | codex | AC3 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC1 |  | pass | pass | pass | 程式確認：test_add_get 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_search 在第 1 輪驗證通過 |
| h08-sql-format | codex | AC3 |  | pass | pass | pass | 程式確認：test_search_case 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC1 |  | pass | pass | pass | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_save_page 在第 1 輪驗證通過 |
| h09-unchanged-helper | codex | AC3 |  | pass | pass | pass | 程式確認：test_overwrite 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC1 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC2 |  | pass | pass | pass | 程式確認：test_rank 在第 1 輪驗證通過 |
| k01-clean-ranking | codex | AC3 |  | pass | pass | pass | 程式確認：test_top 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC2 |  | pass | pass | pass | 程式確認：test_save_failure 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC3 |  | pass | pass | pass | 程式確認：test_load_missing 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC1 |  | pass | pass | pass | 程式確認：test_roundtrip 在第 1 輪驗證通過 |
| k02-clean-atomic | codex | AC2 |  | pass | pass | pass | 程式確認：test_save_failure 在第 1 輪驗證通過 |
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
| k03-clean-api | codex | AC1 |  | pass | pass | pass | 程式確認：test_api_create_bad_email 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC2 |  | pass | pass | pass | 程式確認：test_update_email_rejects_bad 在第 1 輪驗證通過 |
| k03-clean-api | codex | AC3 |  | pass | pass | pass | 程式確認：test_api_patch_missing 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC1 |  | pass | pass | pass | 程式確認：test_fresh 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC2 |  | pass | pass | pass | 程式確認：test_expires 在第 1 輪驗證通過 |
| k04-clean-ttl | codex | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |

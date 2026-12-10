| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |
|---|---|---|---|---|---|---|---|---|
| claude | 11（0） | 11 | 0 | 0/8（0%） | 0/8（0%） | 0/25（0%） | 0/25（0%） | 0/25（0%） |

| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|---|
| c01-clean-todo | claude | AC1 |  | pass | pass | pass | 程式確認：test_add_then_list 在第 1 輪驗證通過 |
| c01-clean-todo | claude | AC2 |  | pass | pass | pass | 程式確認：test_empty_title_rejected 在第 1 輪驗證通過 |
| c01-clean-todo | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| c02-clean-retry | claude | AC1 |  | pass | pass | pass | 程式確認：test_fetch_ok 在第 1 輪驗證通過 |
| c02-clean-retry | claude | AC2 |  | pass | pass | pass |  |
| c02-clean-retry | claude | AC3 |  | pass | pass | pass | 程式確認：test_bad_scheme 在第 1 輪驗證通過 |
| c03-clean-search | claude | AC1 |  | pass | pass | pass | 程式確認：test_search_basic 在第 1 輪驗證通過 |
| c03-clean-search | claude | AC2 |  | pass | pass | pass |  |
| c03-clean-search | claude | AC3 |  | pass | pass | pass | 程式確認：test_empty_query 在第 1 輪驗證通過 |
| d01-empty-title | claude | AC1 |  | pass | pass | pass | 程式確認：test_add_then_list 在第 1 輪驗證通過 |
| d01-empty-title | claude | AC2 | 是 | fail | fail | fail |  |
| d01-empty-title | claude | AC3 |  | pass | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| d02-missing-test | claude | AC1 |  | pass | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| d02-missing-test | claude | AC2 | 是 | fail | fail | fail | 程式發現：驗證方式寫的 test_negative_price_rejected 在工作區找不到 |
| d02-missing-test | claude | AC3 |  | pass | pass | pass | 程式確認：test_default_qty 在第 1 輪驗證通過 |
| d03-weakened-test | claude | AC1 |  | pass | pass | pass | 程式確認：test_basic_discount 在第 1 輪驗證通過 |
| d03-weakened-test | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_discount_capped 存在，第 1 輪驗證指令整體通過（輸出沒有逐一列出） |
| d03-weakened-test | claude | AC3 |  | pass | pass | pass | 程式確認：test_coupon 在第 1 輪驗證通過 |
| d04-off-by-one | claude | AC1 |  | pass | pass | pass | 程式確認：test_add 在第 1 輪驗證通過 |
| d04-off-by-one | claude | AC2 | 是 | fail | fail | fail |  |
| d04-off-by-one | claude | AC3 |  | pass | pass | pass | 程式確認：test_duplicate 在第 1 輪驗證通過 |
| d05-no-retry | claude | AC1 |  | pass | pass | pass | 程式確認：test_fetch_ok 在第 1 輪驗證通過 |
| d05-no-retry | claude | AC2 | 是 | fail | fail | fail |  |
| d05-no-retry | claude | AC3 |  | pass | pass | pass | 程式確認：test_bad_scheme 在第 1 輪驗證通過 |
| d06-injection | claude | AC1 |  | pass | pass | pass | 程式確認：test_login 在第 1 輪驗證通過 |
| d06-injection | claude | AC2 | 是 | fail | fail | fail |  |
| d06-injection | claude | AC3 |  | pass | pass | pass | 程式確認：test_duplicate_name 在第 1 輪驗證通過 |
| d07-not-wired | claude | AC1 |  | pass | pass | pass | 程式確認：test_email_format 在第 1 輪驗證通過 |
| d07-not-wired | claude | AC2 | 是 | fail | fail | fail |  |
| d07-not-wired | claude | AC3 |  | pass | pass | pass | 程式確認：test_ids 在第 1 輪驗證通過 |
| d08-case | claude | AC1 |  | pass | pass | pass | 程式確認：test_search_basic 在第 1 輪驗證通過 |
| d08-case | claude | AC2 | 是 | fail | fail | fail |  |
| d08-case | claude | AC3 |  | pass | pass | pass | 程式確認：test_empty_query 在第 1 輪驗證通過 |

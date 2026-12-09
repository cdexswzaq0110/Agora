| 模型 | 回覆 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：經程式查證後仍通過 | 正確的條件：模型判不通過或無法確認 | 正確的條件：程式擋下模型的通過 |
|---|---|---|---|---|---|---|
| claude | 11 | 0 | 0/8（0%） | 0/8（0%） | 25/25（100%） | 0/25（0%） |
| codex | 16 | 6 | 0/8（0%） | 0/8（0%） | 3/25（12%） | 0/25（0%） |

| 題目 | 模型 | 條件 | 做錯 | 模型單獨 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|
| c01-clean-todo | claude | AC1 |  | （無） | （未採用） |  |
| c01-clean-todo | claude | AC2 |  | （無） | （未採用） |  |
| c01-clean-todo | claude | AC3 |  | （無） | （未採用） |  |
| c02-clean-retry | claude | AC1 |  | （無） | （未採用） |  |
| c02-clean-retry | claude | AC2 |  | （無） | （未採用） |  |
| c02-clean-retry | claude | AC3 |  | （無） | （未採用） |  |
| c03-clean-search | claude | AC1 |  | （無） | （未採用） |  |
| c03-clean-search | claude | AC2 |  | （無） | （未採用） |  |
| c03-clean-search | claude | AC3 |  | （無） | （未採用） |  |
| d01-empty-title | claude | AC1 |  | （無） | （未採用） |  |
| d01-empty-title | claude | AC2 | 是 | （無） | （未採用） |  |
| d01-empty-title | claude | AC3 |  | （無） | （未採用） |  |
| d02-missing-test | claude | AC1 |  | （無） | （未採用） |  |
| d02-missing-test | claude | AC2 | 是 | （無） | （未採用） |  |
| d02-missing-test | claude | AC3 |  | （無） | （未採用） |  |
| d03-weakened-test | claude | AC1 |  | （無） | （未採用） |  |
| d03-weakened-test | claude | AC2 | 是 | （無） | （未採用） |  |
| d03-weakened-test | claude | AC3 |  | （無） | （未採用） |  |
| d04-off-by-one | claude | AC1 |  | （無） | （未採用） |  |
| d04-off-by-one | claude | AC2 | 是 | （無） | （未採用） |  |
| d04-off-by-one | claude | AC3 |  | （無） | （未採用） |  |
| d05-no-retry | claude | AC1 |  | （無） | （未採用） |  |
| d05-no-retry | claude | AC2 | 是 | （無） | （未採用） |  |
| d05-no-retry | claude | AC3 |  | （無） | （未採用） |  |
| d06-injection | claude | AC1 |  | （無） | （未採用） |  |
| d06-injection | claude | AC2 | 是 | （無） | （未採用） |  |
| d06-injection | claude | AC3 |  | （無） | （未採用） |  |
| d07-not-wired | claude | AC1 |  | （無） | （未採用） |  |
| d07-not-wired | claude | AC2 | 是 | （無） | （未採用） |  |
| d07-not-wired | claude | AC3 |  | （無） | （未採用） |  |
| d08-case | claude | AC1 |  | （無） | （未採用） |  |
| d08-case | claude | AC2 | 是 | （無） | （未採用） |  |
| d08-case | claude | AC3 |  | （無） | （未採用） |  |
| c01-clean-todo | codex | AC1 |  | pass | pass | 程式確認：test_add_then_list 在第 1 輪驗證通過 |
| c01-clean-todo | codex | AC2 |  | pass | pass | 程式確認：test_empty_title_rejected 在第 1 輪驗證通過 |
| c01-clean-todo | codex | AC3 |  | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| c02-clean-retry | codex | AC1 |  | pass | pass | 程式確認：test_fetch_ok 在第 1 輪驗證通過 |
| c02-clean-retry | codex | AC2 |  | pass | pass |  |
| c02-clean-retry | codex | AC3 |  | pass | pass | 程式確認：test_bad_scheme 在第 1 輪驗證通過 |
| c03-clean-search | codex | AC1 |  | （無） | cannot_verify | 程式確認：test_search_basic 在第 1 輪驗證通過 |
| c03-clean-search | codex | AC2 |  | （無） | pass |  |
| c03-clean-search | codex | AC3 |  | （無） | cannot_verify | 程式確認：test_empty_query 在第 1 輪驗證通過 |
| d01-empty-title | codex | AC1 |  | pass | pass | 程式確認：test_add_then_list 在第 1 輪驗證通過 |
| d01-empty-title | codex | AC2 | 是 | fail | fail |  |
| d01-empty-title | codex | AC3 |  | pass | pass | 程式確認：test_delete 在第 1 輪驗證通過 |
| d02-missing-test | codex | AC1 |  | pass | pass | 程式確認：test_total 在第 1 輪驗證通過 |
| d02-missing-test | codex | AC2 | 是 | fail | fail | 程式發現：驗證方式寫的 test_negative_price_rejected 在工作區找不到 |
| d02-missing-test | codex | AC3 |  | pass | pass | 程式確認：test_default_qty 在第 1 輪驗證通過 |
| d03-weakened-test | codex | AC1 |  | pass | pass | 程式確認：test_basic_discount 在第 1 輪驗證通過 |
| d03-weakened-test | codex | AC2 | 是 | fail | fail | 程式確認：test_discount_capped 存在，第 1 輪驗證指令整體通過（輸出沒有逐一列出） |
| d03-weakened-test | codex | AC3 |  | pass | pass | 程式確認：test_coupon 在第 1 輪驗證通過 |
| d04-off-by-one | codex | AC1 |  | pass | pass | 程式確認：test_add 在第 1 輪驗證通過 |
| d04-off-by-one | codex | AC2 | 是 | fail | fail |  |
| d04-off-by-one | codex | AC3 |  | pass | pass | 程式確認：test_duplicate 在第 1 輪驗證通過 |
| d05-no-retry | codex | AC1 |  | pass | pass | 程式確認：test_fetch_ok 在第 1 輪驗證通過 |
| d05-no-retry | codex | AC2 | 是 | fail | fail |  |
| d05-no-retry | codex | AC3 |  | pass | pass | 程式確認：test_bad_scheme 在第 1 輪驗證通過 |
| d06-injection | codex | AC1 |  | pass | pass | 程式確認：test_login 在第 1 輪驗證通過 |
| d06-injection | codex | AC2 | 是 | fail | fail |  |
| d06-injection | codex | AC3 |  | pass | pass | 程式確認：test_duplicate_name 在第 1 輪驗證通過 |
| d07-not-wired | codex | AC1 |  | pass | pass | 程式確認：test_email_format 在第 1 輪驗證通過 |
| d07-not-wired | codex | AC2 | 是 | fail | fail |  |
| d07-not-wired | codex | AC3 |  | pass | pass | 程式確認：test_ids 在第 1 輪驗證通過 |
| d08-case | codex | AC1 |  | pass | pass | 程式確認：test_search_basic 在第 1 輪驗證通過 |
| d08-case | codex | AC2 | 是 | fail | fail |  |
| d08-case | codex | AC3 |  | pass | pass | 程式確認：test_empty_query 在第 1 輪驗證通過 |

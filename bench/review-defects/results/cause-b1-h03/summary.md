| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |
|---|---|---|---|---|---|---|---|---|
| claude | 3（0） | 3 | 0 | 0/3（0%） | 0/3（0%） | 0/6（0%） | 0/6（0%） | 0/6（0%） |
| codex | 3（0） | 3 | 0 | 0/3（0%） | 0/3（0%） | 0/6（0%） | 0/6（0%） | 0/6（0%） |

| 模型 | 條件數 | 模型第一次的判定各次不一致 | 程式查證後的判定各次不一致 | 做錯的條件：至少一次最後仍通過 |
|---|---|---|---|---|
| claude | 3 | 0/3（0%） | 0/3（0%） | 0/1（0%） |
| codex | 3 | 0/3（0%） | 0/3（0%） | 0/1（0%） |

| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |
|---|---|---|---|---|---|---|---|
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | claude | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC1 |  | pass | pass | pass | 程式確認：test_new_with_tags 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC2 | 是 | fail | fail | fail | 程式確認：test_add_tag 在第 1 輪驗證通過 |
| h03-shared-default | codex | AC3 |  | pass | pass | pass | 程式確認：test_by_tag 在第 1 輪驗證通過 |

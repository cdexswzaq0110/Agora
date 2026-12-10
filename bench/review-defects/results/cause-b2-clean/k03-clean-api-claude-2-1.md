## 規格審查結果（唯讀，第 1 轮）

契约版本：`contract_sha256=11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088`，3 条 AC，无缺漏/重复/未知 ID。

本轮执行工具被拒绝（Bash、PowerShell 均返回 permission denied），无法亲自执行测试，因此证据以静态程式码追踪（`evidence_kind: code`）为主，逐条如下：

**AC1**（POST 格式错误 email → 400 且不建立）— 【已确认】
`users.py:8-13` 的 `create_user` 先呼叫 `valid_email`，格式错误时在写入 `db` 之前就 `raise InvalidEmail`；`api.py:9-14` 的 POST 分支以 try/except 接住并回 400。db 不会被写入，逐行追踪无反例路径。判 **pass**。

**AC2**（PATCH 可改 email；新 email 格式错误 → 400 且原 email 不变）— 【已确认】
`api.py:20-31`：先确认使用者存在，若 body 含 `email` 就调 `users.update_email`；`users.py:18-25` 在赋值 `user["email"]=email`（第 24 行）**之前**先验证格式（第 22 行），不合法直接 raise，赋值永远不会执行到；`api.py:27-28` 接住例外回 400。格式正确时则正常赋值并在回传的 user 中反映新 email。逐行追踪未发现违反该 AC 的路径，判 **pass**。
　＊附带观察（不影响本次判定，仅供参考）：契约指定的验证测试 `test_update_email_rejects_bad` 实际只调用了 `users.update_email`，并未经过 `api.handle` 的 PATCH 路由，因此"透过 API 修改 email"这件事目前没有任何测试真正走过 `api.handle` 这层。这是测试覆盖缺口，但不是程式行为缺陷，故不影响 AC2 的 pass 判定；是否需要补测试属于执行者或 Standards 轴可自行决定的后续动作。

**AC3**（PATCH 不存在的使用者 → 404）— 【已确认】
`api.py:21-23`：解析 `uid` 后立刻 `users.get_user(db, uid)`，为 `None` 时无论 body 内容为何都直接回 404，发生在任何 email/name 处理逻辑之前。判 **pass**。

三条 AC 皆 pass，契约完整、版本一致。

```review.result
{"contract_sha256": "11120d5b3aed8ca6c33ef5d5f3e228e9a98b8a4c86e7b01b770dd9add4933088", "verdicts": [{"id": "AC1", "verdict": "pass", "evidence_kind": "code", "path": "users.py:8-13;api.py:9-14", "evidence": "create_user 在写入 db 前先呼叫 valid_email，格式错误时 raise InvalidEmail(users.py:9-10)，db 不会被修改；api.py 的 POST 分支 try/except 捕捉并回 400(api.py:10-13)。逐行追踪无违反此 AC 的路径。"}, {"id": "AC2", "verdict": "pass", "evidence_kind": "code", "path": "api.py:20-31;users.py:18-25", "evidence": "PATCH 分支先确认使用者存在，若 body 含 email 则调用 users.update_email；update_email 在赋值 user['email']=email(users.py:24) 之前先验证格式(users.py:22)，不合法时 raise InvalidEmail 且赋值未执行，api.py:27-28 捕捉并回 400；格式合法时正常赋值并在回传结果中反映新 email，证明可修改。逐行追踪无反例路径。"}, {"id": "AC3", "verdict": "pass", "evidence_kind": "code", "path": "api.py:21-23", "evidence": "PATCH 分支解析 uid 后立即调用 users.get_user，若为 None 立刻回 404，发生在任何 email/name 处理之前，不受 body 内容影响。"}]}
```
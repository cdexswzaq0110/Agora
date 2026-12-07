# 09 · API 參考

伺服器：`agora-server`。預設在 `http://127.0.0.1:4717`；開啟區網連線時另外監聽 `0.0.0.0:4718`。
所有會改變狀態的請求都要帶 `Content-Type: application/json`（`DELETE` 例外）。權限欄位：**L** = 只限本機；**P** = 已配對裝置也可以；**公開** = 不必配對。

## 身分與配對

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/whoami` | 公開 | `{local, paired, device, version, demo}` |
| POST | `/api/pair` | 公開 | `{code, name}` → 設定 `agora_token` cookie |
| GET | `/api/pairing` | L | 配對碼、到期時間、區網或 Tailscale 網址、已配對的裝置；v0.4 起多了 `lan_candidates:[{ip,name,virtual}]`（這台電腦的私有 IPv4 與網卡名稱）與 `lan_running` |
| POST | `/api/pairing/rotate` | L | 換一組配對碼 |
| DELETE | `/api/pairing/devices/{id}` | L | 撤銷裝置 |
| GET | `/api/pairing/qr.svg?target=lan\|tailscale&ip=` | L | 配對用的 QR code（網址片段帶配對碼）。`ip` 必須是 `lan_candidates` 裡的位址，否則 400 |
| POST | `/api/network` | L | `{lan_enabled}` → 啟動或停止區網監聽 |

## 系統

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/health` | P | `{ok, version, data_dir, mcp_path}` |
| GET / PATCH | `/api/settings` | P / L | 設定（不含配對 token）；PATCH 只更新有帶的欄位。v0.4：`default_efforts:{provider: effort\|null}`、`digest.effort`；不認得的推理強度回 400 |
| GET | `/api/providers` | P | 提供者、模型清單、健康狀態、額度、不支援的模型；v0.4：每個模型的 `efforts`（可用的推理強度）與 `default_effort`，以及提供者的 `default_effort`（設定值） |
| POST | `/api/providers/refresh` | P | 重新做健康檢查並查詢額度 |
| GET | `/api/usage` | P | 所有額度快照 |
| POST | `/api/usage/refresh` | P | 免費查詢額度 |
| POST | `/api/usage/probe-claude` | P | 送一個極短的請求給 Claude haiku，更新額度（會用到極少額度） |
| GET | `/api/usage/history?days=7` | P | 額度歷史樣本 |
| GET | `/api/usage/stats?days=30` | P | 依日期、模式、提供者彙整的發言數與 tokens |

## 專案、範本

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET / POST | `/api/projects` | P | 列出專案；建立專案 `{name, path}`（路徑必須存在） |
| PATCH | `/api/projects/{id}` | P | `{name?, path?, memory?}` |
| GET / POST | `/api/templates` | P | 內建加自訂範本；儲存自訂範本 |
| DELETE | `/api/templates/{id}` | P | 刪除自訂範本 |

## 專案

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/sessions?project=&q=` | P | 專案摘要清單；`q` 會搜尋標題、專案內容和所有發言 |
| POST | `/api/sessions` | P | 用 `SessionSpec` 建立專案（見 [10](10-data-model.md)） |
| GET | `/api/sessions/{id}` | P | 完整紀錄 |
| GET | `/api/sessions/{id}/events` | P | **SSE**：先送 `snapshot`，之後是即時事件 |
| POST | `/api/sessions/{id}/interject` | P | `{text}` |
| POST | `/api/sessions/{id}/cancel` | P | 停止（等待核准中的專案也可以） |
| POST | `/api/sessions/{id}/decide` | P | `{"action":"approve","plan"?,"verify_command"?}`、`{"action":"revise","feedback"?,"comments"?:[{block_id,heading,quote,text}],"plan_revision"?}`、`{"action":"reject","reason"?}`。段落留言最多 20 則、必須對應**目前版本**的段落（`plan.blocks`）、`plan_revision` 要相符；`feedback` 與留言不能都空，否則 400 |
| GET | `/api/sessions/{id}/diff` | P | `{files:[{path,added,removed}], added, removed, patch, truncated}` |
| POST | `/api/sessions/{id}/workspace/apply` | P | 把 worktree 的變更套用到程式庫（不 commit） |
| POST | `/api/sessions/{id}/workspace/discard` | P | 丟棄 worktree |
| POST | `/api/sessions/{id}/remember` | P | 把結論加進程式庫記憶。body 可省略（空的或 `{}` → 舊格式）；`{"line":"…"}` → 去掉換行、上限 300 字、不可為空，寫成 `- [日期] …【證據等級】` |
| GET | `/api/sessions/{id}/export.md` | P | 下載 Markdown（`Content-Disposition: attachment`） |
| POST | `/api/sessions/{id}/export` | L | `{kind:"adr"\|"lesson"}` → 寫進專案的 `docs/adr/` 或 `docs/lessons/` |

## 一鍵預設（v0.7）

設計見 [16 · 一鍵預設與 VS Code 擴充](16-quick-presets-and-vscode.md)。開始後就是一般的專案：用上面的 events、decide、diff、apply、discard 跟進。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/quick/preview?project_id=\|path=` | P | `{project_id, path, verify:{command,reason}\|null, builder, reviewer, presets:[{id,label,description}], notes}`；不建立任何東西（`path` 還不是程式庫時 `project_id` 是 null） |
| POST | `/api/quick` | P | `{project_id? \| path?, preset:"deliver"\|"fast"\|"full", prompt, verify_command?, builder?, reviewer?, isolate?, title?, auto_approve?}` → `{session, project, preset, verify_command, verify_source:"detected"\|"given"\|"none", verify_reason, notes}`。`verify_command` 沒帶或 null＝偵測、`""`＝不驗證；`path` 找不到對應的程式庫時以資料夾名稱建立。`deliver`（專案）沒有驗證指令時改用設計文件「驗證指令」段落的第一個指令；`auto_approve: true`（v0.9，只對 `deliver`）不停在核准關卡 |

## 議題（v0.9）

議題是還說不出「做完長什麼樣」的想法：`{id, project_id, title, text, status:"idea"|"discussing"|"promoted"|"closed", discussions:[session id], project_session, created_at, updated_at}`，存在 `issues/<id>.json`。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/issues?project=` | P | 新的在前；`project` 只列一個程式庫 |
| POST | `/api/issues` | P | `{project_id?, title?, text}` → 議題；沒帶程式庫用第一個，沒帶標題取想法的開頭 |
| GET | `/api/issues/{id}` | P | 一個議題 |
| POST | `/api/issues/{id}` | P | `{status:"idea"\|"closed"}`：重新打開或先擱置 |
| DELETE | `/api/issues/{id}` | P | 只刪議題本身；它的討論與專案保留 |
| POST | `/api/issues/{id}/discuss` | P | Claude 和 Codex 圓桌討論（唯讀、2 輪、有整合者），目標是講出 3–6 條可驗證的驗收標準 → session |
| POST | `/api/issues/{id}/promote` | P | `{verify_command?, auto_approve?}` → 同 `/api/quick` 的回應；以 `deliver` 開專案，帶入想法與最近一次完成的討論結論（「## 討論結論」） |

## 刪除（v0.8.2）

只刪 Agora 的紀錄，**不會刪資料夾裡的任何檔案**；還沒套用的隔離工作區（在 Agora 的資料夾裡）會一起丟棄。正在進行（或停在核准關卡）的專案要先停止。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| DELETE | `/api/sessions/{id}` | P | 刪除一個專案紀錄 → `{sessions, workflows, deliveries, worktrees}`；專案團隊的階段要刪整個工作流 |
| DELETE | `/api/workflows/{id}` | P | 刪除工作流與它的階段紀錄（已交給工作坊的任務是一般專案，不刪） |
| DELETE | `/api/projects/{id}` | P | 從 Agora 移除程式庫與它的專案、議題、工作流、交付紀錄、維護待辦；最後一個移除後會補回沙盒。資料夾不動，加回來時交付紀錄從 `docs/agora/` 匯入 |

## 維護（v0.8）

設計見 [17 · 交付之後的維護](17-maintenance.md)。維護專案與回歸驗收開始後就是一般的專案。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/projects/{id}/maintenance` | P | `{project, is_repo, head, branch, deliveries[], items[], health:{lines,criteria,pass,fail,unverified,last_check_at,open_items}, drift[], imported}`；會先匯入程式庫 `docs/agora/*/delivery.json` 裡 Agora 還沒有的紀錄 |
| GET | `/api/projects/{id}/impact?path=` | P | `{path, hits:[{delivery_id,title,kind,criteria[],conditions:[{id,text,verdict}],tasks[],changed}]}`（`conditions` 從 0.8.1 起） |
| POST | `/api/projects/{id}/items` | P | `{title, detail?, kind?, delivery_id?, criteria?, files?}` → 你回報的維護待辦 |
| POST | `/api/items/{id}` | P | `{status:"open"\|"done"\|"dismissed"}`；「處理中」只能由開工設定 |
| POST | `/api/items/{id}/start` | P | `{preset?}` → 和 `/api/quick` 相同的回應；修正預設快速修改、其他預設完整流程；`notes` 可能有「交付還沒 commit」的提醒 |
| GET | `/api/deliveries/{id}` | P | `{delivery, project, lineage[], contract_owner, items[], drift[]}` |
| POST | `/api/deliveries/{id}/recheck` | P | 開始回歸驗收（唯讀）→ 專案紀錄 |
| POST | `/api/deliveries/{id}/change` | P | `{kind:"corrective"\|"adaptive"\|"perfective"\|"preventive", prompt, preset?}` → 和 `/api/quick` 相同的回應 |

## 備忘錄（v0.10）

每個大類（group）是一張便利貼，裡面有項目（item）。更新時沒給的欄位不變。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/memos` | P | `{groups:[{id, title, color, pinned, created_at, items:[{id, text, done, created_at}]}]}`；大類新的在前，項目舊的在前 |
| POST | `/api/memos` | P | `{title, color?}`：新增大類；名稱最多 60 字，最多 100 個。`color`：`yellow`（預設）、`orange`、`pink`、`purple`、`blue`、`green` |
| POST | `/api/memos/{id}` | P | `{title?, color?, pinned?}` |
| DELETE | `/api/memos/{id}` | P | 刪除大類和裡面的項目 |
| POST | `/api/memos/{id}/items` | P | `{text}`：新增項目；最多 2,000 字，每個大類最多 500 個 |
| POST | `/api/memos/{id}/items/{item}` | P | `{text?, done?}` |
| DELETE | `/api/memos/{id}/items/{item}` | P | 刪除項目 |
| POST | `/api/memos/{id}/clear-done` | P | 刪除這個大類裡已完成的項目 → `{removed}` |

## 比較實驗、情報、排程

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| POST | `/api/experiments` | P | `{spec, modes:[…]}`：依序跑多種模式，一律唯讀 |
| GET | `/api/experiments` / `/{id}` | P | 實驗清單；單一實驗與各專案的摘要 |
| GET | `/api/digests` | P | `{dates, running, enabled, time}` |
| GET | `/api/digests/{date\|latest}` | P | 一份情報（`Digest`）；v0.4 起含 `compared_with`、`topic_trends` 與每個項目的 `trend`（v0.4 以前存的檔案在讀取時補算，不回寫） |
| GET | `/api/digests/state` | P | `{latest, generated_at, unread, running}`：導覽列「情報」的未讀點 |
| POST | `/api/digests/{date}/read` | P | `{generated_at}`：必須等於伺服器上那一份的 `generated_at`，否則 400；游標只會變大；所有裝置共用 |
| POST | `/api/digests/run` | P | 立即整理今天的情報（在背景執行） |
| GET / POST | `/api/schedules` | P | 列出或新增、更新排程 |
| DELETE | `/api/schedules/{id}` | P | 刪除排程 |
| POST | `/api/schedules/{id}/run` | P | 立即執行一次 |

## 專案團隊（v0.5）

設計與紅隊修訂見 [14 · 專案團隊工作流](14-team-workflow.md)。階段就是一般的 plan-only 工作坊專案：核准、修訂、段落留言都用 `/api/sessions/{id}/decide`。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/team` | P | 18 個角色（`id, name, title, group, group_label, duty`）、5 個階段、各深度的呼叫數與上限（`depths.{quick,standard,full}.{general,ai}.{calls,cap}`）、`max_idea_chars` |
| GET | `/api/workflows?project_id=` | P | `WorkflowView[]`；每次讀取都先從專案狀態對帳 |
| POST | `/api/workflows` | P | `{project_id, title?, idea, depth, kind, claude?, gpt?}` → `WorkflowView`；構想上限 8,000 字 |
| GET | `/api/workflows/{id}` | P | `WorkflowView`：工作流本身，加上 `next`、各階段的呼叫計畫 `plans`、`calls_used`、`cap`；不存在 404 |
| POST | `/api/workflows/{id}/stages/{kind}/start` | P | `kind` = `discovery`／`feasibility`／`product`／`design`／`tasks`；body `{}` 或 `{"raise_cap": true}`。回傳該階段的專案（進行中或等待核准時回傳同一個，冪等）。會超過工作流呼叫上限時 **409**，帶 `raise_cap` 確認後才開始；上游未核准或已過期時 400 |
| POST | `/api/workflows/{id}/tasks/{task}/start` | P | 把任務交給工作坊（Claude＋GPT、隔離 worktree）；同一個任務重複點擊回傳同一個專案 |
| POST | `/api/workflows/{id}/export` | L | 把各階段文件寫進專案 `docs/agora/<id>/<nn>-<stage>-r<rev>.md`，回傳 `{paths}` |

## Skills 與審查（v0.6）

設計見 [15 · 可稽核的審查與 Serendipity skill](15-review-and-skills.md)。

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| GET | `/api/skills` | P | `{bundle_version, source_repo, source_commit, ok, problem, skills: [{name, description, tier, sha256, ok, problem, references, used_by, injected, truncated, review_accepted, review_rejected}]}` |
| POST | `/api/skills/prove-readonly` | L | `{provider}`：以唯讀模式請該 CLI 在暫存資料夾寫檔，檔案不存在才算證明；回傳 `{ok, at, detail}`，記在設定裡 |

`/api/providers` 的每一項多了 `readonly_proof`（最後一次證明）與 `readonly_proven`；`/api/sessions/{id}` 的紀錄多了 `plan.contract`（驗收合約）、`reviews`（每次審查）與每則發言的 `skills`（收據）。結論的 `outcome` 新增 `acceptance_unverified`（有條件無法確認，交給你）與 `review_unusable`（審查回覆兩次都無法採用）。

## 助理聊天（v0.5）

| 方法 | 路徑 | 權限 | 說明 |
|---|---|---|---|
| POST | `/api/assistant/ask` | P | `{message, history?}`（訊息 ≤ 2,000 字、history 取最後 8 筆、role 只接受「使用者」「助理」）→ `{text, provider, model}`。唯讀、推理強度 low（模型支援時）、逾時 3 分鐘、沿用額度保護。同時只允許一個請求（409）；沒有可用模型 503；模型失敗 502。角色段落預設是中性的「Agora 的助理」；本機擴充可用 `web/local/persona.txt` 替換（只換角色段落，規則固定附上） |

## SSE 事件

`/api/sessions/{id}/events` 送出的事件（JSON 的 `type` 欄位）：

| type | 欄位 | 說明 |
|---|---|---|
| `snapshot` | `session` | 連線時先送一份完整快照 |
| `status` | `status, title, error` | `running`、`awaiting_approval`、`done`、`failed`、`cancelled` |
| `phase` | `phase` | 提案、互評、整合、紅隊審視、修訂方案、等待核准、實作、驗證、審查、修訂實作 |
| `turn_started` / `turn_ended` | `turn` | 一則發言開始或結束（`turn_ended` 帶最終文字與用量） |
| `delta` | `index, seq, text` | 串流文字片段；用 `seq` 去重 |
| `tool` | `index, note` | 工具呼叫 |
| `note` | `note` | 過程紀錄（Info、Warn、Guard） |
| `interjection` / `verify` / `verdict` / `plan` / `workspace` | … | 對應欄位更新 |
| `quota` | `snapshot` | 額度更新 |
| `lagged` | — | 用戶端跟不上，應該重新抓一次紀錄 |

`/api/events`（全域串流）只送低頻事件：先送 `hello`（附目前所有額度），之後是 `status`、`quota`、`digest`、`workflow`、`maintenance`（v0.8，欄位 `project_id`：交付或待辦有變動）。`digest` 的欄位是 `status`（running、done、failed）、`date`、`error`。`workflow`（v0.5）的欄位是 `workflow_id`、`title`、`status`（active、stopped、done）、`next`（下一個要處理的階段）、`awaiting`（等你核准的階段專案 id）。

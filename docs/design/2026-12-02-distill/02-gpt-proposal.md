## 我理解的目標

【已確認】本輪要從三個參考專案蒸餾 AI Agent 開發心法，核對 Agora 現況，提出最多 6 項能直接提高「交給 Agent 團隊」可靠度的改進。

【已確認】本輪僅閱讀檔案；沒有修改檔案，也沒有執行測試、build 或其他會改變狀態的命令。

---

## 方案

### 三個專案各自的核心心法

#### 1. `awesome-ai-agent-tutorials-2026/`

1. 【已確認】外層流程必須確定，內層調查才容許 Agent 自主。

   - 證據：`docs/03-langgraph-and-agents/08-state-checkpoint-and-hitl.md`
   - 證據：`docs/03-langgraph-and-agents/09-harness-architecture.md`
   - 做法：Markdown 架構規則明定「調查 → 計畫 → 審批 → 執行 → 驗證」；寫入不能只靠 prompt，而由固定 LangGraph 節點、`interrupt()` 與恢復流程控制。
   - 實作：`projects/incident-autonomous-agent/oncall_agent/workflow.py` 以 `StateGraph` 實作審批、執行及事後指標驗證。

2. 【已確認】調查工具唯讀，寫入能力與推理模型分離。

   - 證據：`projects/incident-autonomous-agent/oncall_agent/harness.py`
   - 證據：`projects/incident-autonomous-agent/tests/test_tools.py`
   - 做法：harness 只把唯讀工具交給調查 Agent；測試確認工具列表沒有 restart，SQL 會拒絕寫入及私有表查詢。
   - 類型：程式碼加測試，不只是文字規則。

3. 【已確認】Skills 傳授方法，Tools 提供能力，避免建立「一個業務場景一個 Agent」。

   - 證據：`docs/03-langgraph-and-agents/09-harness-architecture.md`
   - 證據：`projects/incident-autonomous-agent/skills/ops-runbook/SKILL.md`
   - 做法：業務知識放入可漸進載入的 `SKILL.md`；harness 載入三個 skills，由通用 Agent 配合唯讀工具完成調查。
   - 類型：MD 方法規則加程式載入。

4. 【已確認】長流程必須可恢復，並有明確迴圈保險絲。

   - 證據：`docs/03-langgraph-and-agents/08-state-checkpoint-and-hitl.md`
   - 證據：`projects/incident-autonomous-agent/oncall_agent/models.py`
   - 證據：`projects/incident-autonomous-agent/oncall_agent/workflow.py`
   - 做法：以 memory 或 PostgreSQL checkpointer 保存狀態；workflow 接受執行上限，不把狀態散落在程序內變數。

5. 【已確認】不能只看最終答案；要保留 trace，並以固定題庫做回歸評測。

   - 證據：`docs/04-eval-and-mcp/11-observability-and-evaluation.md`
   - 證據：`modules/module-08-eval-career/test_regression.py`
   - 做法：文件要求記錄每一步輸入、輸出、耗時與 token；固定題庫比較 baseline 與候選版，退步就擋下。
   - 類型：方法文件加 pytest 回歸測試。

6. 【已確認】模型輸出的結構驗證失敗時應停止，不能替模型補造授權。

   - 證據：`projects/incident-autonomous-agent/oncall_agent/harness.py`
   - 做法：本機模型未產出 `Diagnosis` 時，可再用 JSON schema 整理；再次失敗就停止，程式不會自行製造 approval 或 action。
   - 類型：程式碼防線。

---

#### 2. `SDD-agent-coding-beginner/`

1. 【已確認】先把已確認需求收斂成規格，再進入設計與實作。

   - 證據：`README.md`
   - 證據：`handbook/site/day1.html`
   - 證據：`handbook/site/day2.html`
   - 做法：第一天先觀察 Agent 假設、形成 PRD；第二天依序走 PRD → SRS → 流程 → 最小設計 → 測試案例 → 實作。
   - 類型：HTML/Markdown 教學工作流。

2. 【已確認】規格必須同時寫成功、失敗與不做事項。

   - 證據：`handbook/d1-prompts.md`
   - 證據：`handbook/site/day1.html`
   - 做法：PRD 要有核心流程、範圍、待決事項及至少三條 Given/When/Then；至少一條是失敗情境，而且不得補入未確認需求。
   - 類型：提示規則與人工驗收清單。

3. 【已確認】AI 可以提測試案例，但預期結果由人決定。

   - 證據：`handbook/site/day2.html`
   - 做法：人從候選中選 6–12 個代表案例，確認預期結果，再建立 AC → FR → API → TC → 測試結果的追溯鏈。
   - 類型：教學流程與人工決策關卡。

4. 【已確認】驗收必須碰到實際產品主流程，不能只看測試綠燈。

   - 證據：`handbook/site/day1.html`
   - 證據：`handbook/site/day2.html`
   - 做法：要求親手操作成功與失敗路徑，記錄通過項、人工介入及修復前後結果；自動化測試與人工操作都要有證據。
   - 類型：操作驗收清單。

5. 【已確認】需求變更要沿追溯鏈由上而下更新，且舊測試仍需通過。

   - 證據：`handbook/site/day2.html`
   - 做法：範例把理由長度由 200 改成 100，順序是規格 → 案例 → 測試 → 程式；修改後重跑舊測試。
   - 類型：教學演練與 checkpoint。

6. 【已確認】失敗版本與未驗證事項也要保留。

   - 證據：`handbook/site/day1.html`
   - 做法：第一版失敗仍保留；未實際執行的條件明記「未驗證」，不能用成品外觀代替證據。
   - 類型：Markdown/HTML 規則。

---

#### 3. `agent-skills-starter/`

1. 【已確認】Claude Code 與 Codex 應讀同一份 skill 真源。

   - 證據：`README.md`
   - 證據：`.agents/skills`
   - 證據：`scripts/check-codex-parity.sh`
   - 做法：`.agents/skills` 指向 `.claude/skills`；腳本檢查 hooks、skill、output style 與 Codex 設定是否同步。
   - 類型：symlink 加檢查腳本。

2. 【已確認】安全規則若可機械判斷，就要變成硬閘門。

   - 證據：`.claude/hooks/guard-git.sh`
   - 證據：`.claude/hooks/guard-secrets.sh`
   - 證據：`.githooks/pre-commit`
   - 證據：`.githooks/pre-push`
   - 做法：阻擋 bulk `git add`、force push、危險 reset、跳過 hooks、合併 PR，以及 staged diff 中疑似憑證。
   - 類型：Agent hook 與 Git hook 雙層防線。

3. 【已確認】Skill 生態本身也必須可測。

   - 證據：`scripts/check.sh`
   - 證據：`scripts/check-skill-map.sh`
   - 證據：`scripts/test-check-skill-map.sh`
   - 做法：一個入口檢查 frontmatter、路由表、Codex parity 及 hook 測試；任何失敗都回傳非零狀態。
   - 類型：腳本與腳本測試。

4. 【已確認】規格承諾 ID 一旦發布就不重編。

   - 證據：`.claude/skills/to-spec/SKILL.md`
   - 做法：Promise ID 發出後凍結；刪除需求改標 `retired`，不重用編號，避免測試與追溯表靜默指向錯誤需求。
   - 類型：Skill 規則。

5. 【已確認】工程判斷最後應固化為腳本或設定。

   - 證據：`.claude/skills/test-blueprint/SKILL.md`
   - 做法：需要判斷的部分先提案給人核准；固定、可重複的判斷轉成 lint、型別、測試或 CI 硬閘門。
   - 類型：Skill 規則及產物模板。

6. 【已確認】交接文件只放跨邊界所需狀態，不複製既有真源。

   - 證據：`.claude/skills/handoff/SKILL.md`
   - 做法：交接記錄目前狀態、下一步、阻塞與建議 skills；規格、ADR、diff 只引用路徑，避免產生會過期的第二份副本。
   - 類型：Skill 規則。

---

### 共同心法（蒸餾）

1. 【推論】把確定性放在 Agent 外層：流程、權限、測試和停止條件由程式控制；因為模型服從文字規則仍是機率性的。

2. 【推論】先凍結「做完長什麼樣」，再讓 Agent 實作；因為規格持續漂移時，任何驗收都失去共同基準。

3. 【推論】每個重要主張都要能回到交付物、指令輸出或實際操作；因為模型自述與測試名稱本身都不是完成證據。

4. 【推論】成功路徑、失敗路徑與不做事項要同時定義；因為只寫理想流程最容易讓 Agent 自行擴張或漏掉拒絕行為。

5. 【推論】長流程要可恢復、可接手且有輪數上限；因為 Agent 工作會中斷、偏航或消耗過多 context。

6. 【推論】方法應模組化成 skills，但能寫成腳本的規則要升級為硬閘門；因為語意判斷適合模型，固定判斷適合確定性程式。

7. 【推論】需求、任務、測試與結果要有穩定 ID 及追溯關係；因為多人、多模型接力時，名稱漂移會造成錯修與錯驗。

8. 【推論】要累積失敗樣本並做固定題庫回歸，而不是只測單次成功；因為 Agent 或 prompt 的改版常會讓某類任務改善、另一類退步。

---

### 對照 Agora：已經做到的／缺的

| 心法 | Agora 現況（附路徑） | 缺口 |
|---|---|---|
| 外層固定流程、內層自主 | 【已確認】`crates/agora-core/src/engine/modes.rs` 固定分析、核准、實作、驗證、規格審查、修訂及品質審查；`pipeline.rs` 只讓切片內部自由實作。 | 【候選】流程已成熟；目前主要缺口不是再增加角色，而是提高各關卡輸入的結構完整性。 |
| 先封存可驗收契約 | 【已確認】`crates/agora-core/src/review.rs` 從核准文件切出 AC 並計算 SHA-256；`tests/review_contract.rs` 測試合約一致性。 | 【已確認】Markdown fallback 產生的 `Criterion.verification` 為空；程式目前沒有強制每條 AC 都具備驗證方式、資料及可觀察通過結果。 |
| 穩定 ID 與追溯 | 【已確認】`review.rs` 生成 AC1…ACn；`pipeline.rs` 解析任務對應驗收；`maintenance.rs` 保存交付後的 AC 與影響關係。 | 【候選】AC 在單次封存後穩定，但文件修訂前後的 AC 身分延續、retired 語意與任務覆蓋完整性仍可更嚴格。 |
| 證據式規格審查 | 【已確認】`review.rs` 驗證 `command`、`code`、`doc` 證據；偽造驗證輪次或不存在的路徑會被拒絕。 | 【已確認】沒有獨立的「實際操作／互動」證據種類；UI 主流程可能只憑程式碼或自動測試判 pass。 |
| 寫審分離與唯讀審查 | 【已確認】`engine/modes.rs` 安排不同模型家族審查與修訂；`tests/deliver.rs` 驗證修訂者不是審查者；指紋檢查審查期間是否改檔。 | 【候選】已相當完整，無需加入更多 Agent 拓撲。 |
| Skills 模組化及可追溯 | 【已確認】`crates/agora-core/src/skills.rs` 按階段確定性注入，驗證 `harness/se/manifest.json` 的逐檔 SHA-256，並留下版本與雜湊收據。 | 【已確認】參考檔目前不注入，receipt 標示 `references_omitted`；依賴 reference 的完整方法可能只收到摘要版。 |
| 可恢復與停止上限 | 【已確認】`engine/modes.rs` 有修訂上限與格式重試；session、worktree、接續專案保留狀態；README 說明硬發言上限。 | 【候選】已有核心能力；更值得補的是「停止原因分類與階段成本」的可比較資料。 |
| 安全寫入與隔離 | 【已確認】`git.rs` 建立 worktree、保護原資料夾並在使用者核准後套用；`.env` 不進初始快照。 | 【已確認】沒有看到像 starter 的通用 pre-apply secrets 掃描；敏感字串若寫進普通程式檔，僅靠 `.env` 忽略不足以攔截。 |
| 固定題庫回歸 | 【已確認】`eval/` 有任務、隱藏測試、runner、時間／呼叫／token 與「自稱完成但失敗」指標。 | 【候選】評測目前是獨立操作；沒有看到把 harness 核心變更與已核准 baseline 門檻自動連接的確定性回歸閘門。 |
| Trace 與失敗分析 | 【已確認】`model.rs` 彙總輸入、輸出 token；turn、verify run、review 與事件均有紀錄。 | 【候選】尚缺統一的階段耗時、重試原因、證據降級原因與失敗類別摘要，不利於按失敗大宗決定下一項改進。 |

---

### 建議修改（依優先順序）

#### 1. AC1：把工作單完整性變成核准前的程式閘門

- 改什麼：
  - 封存前驗證每條 AC 都有唯一穩定 ID、成果描述、驗證方式、所需資料及可觀察通過結果。
  - 同時檢查任務是否覆蓋所有 AC，並要求文件明列不做事項、前置相依、外部相依、順序限制、寫入衝突及未決事項。
  - 缺欄位時停在核准頁，不開始實作。
- 改哪些檔案：
  - `crates/agora-core/src/review.rs`
  - `crates/agora-core/src/pipeline.rs`
  - `crates/agora-core/src/engine/modes.rs`
  - `crates/agora-core/tests/review_contract.rs`
  - `crates/agora-core/tests/deliver.rs`
  - 若要顯示欄位問題，再調整 `web/js/` 對應核准頁模組。
- 驗證：
  - JSON 合約缺 `verification`、資料或通過結果時，核准被拒並指出 AC ID。
  - Markdown fallback 不能再靜默產生空驗證方式。
  - 任務漏掉 AC2 時顯示「AC2 未被任何任務覆蓋」。
  - 完整 AC1…ACn 可正常封存，SHA-256 在接續專案保持一致。
- 成本：中。資料模型與 parser 需要調整，但不必改變整體流程。

#### 2. AC2：加入「主要操作流程」證據種類

- 改什麼：
  - 在 `command/code/doc` 之外加入 `interaction` 證據。
  - 對有操作介面的 AC，要求記錄操作步驟、實際結果、版本指紋及附件或可導航紀錄；自動測試只能作補充。
  - 沒有操作證據時，該條只能是 `cannot_verify`，不能以「程式碼看起來有做」判 pass。
- 改哪些檔案：
  - `crates/agora-core/src/review.rs`
  - `crates/agora-core/src/model.rs`
  - `crates/agora-core/src/prompts.rs`
  - `crates/agora-core/src/engine/modes.rs`
  - `crates/agora-core/tests/review_contract.rs`
  - 結果頁相關 `web/js/` 模組。
- 驗證：
  - UI AC 只有 `code` 證據時被降為 `cannot_verify`。
  - 有完整 interaction receipt 時可通過。
  - receipt 指紋與受審版本不同時作廢。
  - 結果頁能直接展開操作步驟與實際結果。
- 成本：大。需要擴充證據模型與 UI，但可沿用現有審查、指紋及 receipt 架構。

#### 3. AC3：把單一驗證指令升級為結構化驗證計畫

- 改什麼：
  - 由一個 `verify_command` 改為有 ID 的驗證步驟，例如 unit、integration、build、primary-flow。
  - 每一步記錄適用 AC、工作目錄、timeout、結果及版本指紋。
  - 切片只跑相關快速檢查；交付前跑完整必要集合。
- 改哪些檔案：
  - `crates/agora-core/src/model.rs`
  - `crates/agora-core/src/pipeline.rs`
  - `crates/agora-core/src/verify.rs`
  - `crates/agora-core/src/engine/modes.rs`
  - `crates/agora-core/src/review.rs`
  - `crates/agora-core/tests/deliver.rs`
  - `crates/agora-core/tests/review_contract.rs`
- 驗證：
  - AC1 引用不存在的驗證步驟會被拒絕。
  - 切片 T1 只觸發其關聯步驟。
  - 最終審查引用的步驟必須在相同指紋上成功。
  - 任一步驟 timeout 或失敗時，結果頁能顯示具體步驟，不只是一個總體失敗。
- 成本：大。會碰到既有資料模型與相容性；應保留舊 `verify_command` 自動轉成單一步驟。

#### 4. AC4：套用前增加 secrets 與高風險檔案硬閘門

- 改什麼：
  - 在「套用到程式庫」前掃描新增內容中的憑證形狀、私鑰、非範例 `.env` 及常見 token。
  - 命中時阻擋套用，列出檔案和原因；只能由使用者明確處理或覆核。
  - 掃描規則由程式執行，不交給模型自行宣稱安全。
- 改哪些檔案：
  - `crates/agora-core/src/git.rs`
  - `crates/agora-core/src/engine/ops.rs`
  - `crates/agora-core/src/model.rs`
  - `crates/agora-core/tests/deliver.rs`
  - 對應 workspace apply API 與結果頁顯示。
- 驗證：
  - 普通檔案加入假 API key 時，套用被阻擋。
  - `.env.example` 的明顯 placeholder 不誤擋。
  - 環境變數讀取程式碼不誤擋。
  - 掃描只讀 worktree diff，不掃描或輸出使用者既有 secrets。
- 成本：中。可參考 starter 的 hook 規則，但應做成 Agora 原生 pre-apply gate。

#### 5. AC5：把現有 eval 變成 harness 回歸閘門

- 改什麼：
  - 保留目前 `eval/` 架構，新增一個不需付費 API 的確定性 smoke profile：MockProvider、真實 worktree、隱藏測試與解析器對抗案例。
  - 以版本化 baseline 比較合約封存成功率、審查格式救回率、錯誤 pass 攔截率及自稱完成但實際失敗率。
- 改哪些檔案：
  - `eval/run.py`
  - `eval/README.md`
  - `eval/tasks/` 新增或擴充 parser、evidence、work-order 類任務
  - `crates/agora-core/tests/review_contract.rs`
  - 可新增 `scripts/check-eval-smoke.*`；具體檔名應先按現有 scripts 慣例確認。
- 驗證：
  - 不登入 Claude/Codex 也能完成 smoke profile。
  - 故意放寬證據查證時，回歸閘門必須紅燈。
  - 報告顯示與 baseline 的逐指標差異，而不是只給總分。
- 成本：中。評測骨架已存在，主要工作是建立穩定的免費 smoke subset 與門檻。

#### 6. AC6：建立階段化 trace 與失敗分類摘要

- 改什麼：
  - 為分析、設計、等待核准、各切片、驗證、規格審查、修訂、品質審查記錄開始／結束、耗時、token、重試及停止原因。
  - 將失敗分類為 provider、格式、證據不足、驗證失敗、指紋漂移、額度、使用者停止等。
  - 優先使用現有 event、turn 與 usage 資料，不導入外部平台。
- 改哪些檔案：
  - `crates/agora-core/src/model.rs`
  - `crates/agora-core/src/event.rs`
  - `crates/agora-core/src/engine/modes.rs`
  - `crates/agora-core/src/provider/stream.rs`
  - `crates/agora-core/tests/deliver.rs`
  - 結果頁或維護頁對應 `web/js/` 模組。
- 驗證：
  - 一次完整交付能重建所有階段順序，且總 token 與既有 usage 彙總一致。
  - 格式重試、驗證失敗與指紋漂移會落入不同分類。
  - 中途停止的階段仍有結束原因，不會只留下「未完成」。
- 成本：中。現有資料已不少，重點是統一 schema 與摘要。

---

### 不建議做的

1. 【推論】不建議導入 LangGraph 或 Deep Agents 重寫 Agora。

   Agora 已經以 Rust 狀態流程、session 與 worktree 完成固定 workflow；換框架會增加遷移風險，沒有直接補上目前的證據與工作單缺口。

2. 【推論】不建議依文件、資料庫、前端、測試等業務職能建立更多常駐 Agent。

   課程專案本身主張先用通用 Agent、skills 與唯讀子任務；Agora 現有 Claude/Codex 寫審分離已足夠，再加角色會增加 token、交接與責任模糊。

3. 【推論】不建議加入 LoRA、GraphRAG 或向量資料庫。

   這些是課程涵蓋的能力，但與 Agora 目前「可靠交辦、實作、驗收」的主要瓶頸無直接關係。

4. 【推論】不建議接入付費 observability 平台或 LLM judge API。

   Agora 已有本機事件、turn 與 token 資料；先補結構化 trace 即可，而且專案紅線是不使用付費 API key。

5. 【推論】不建議把 starter 的 Git hooks 原樣搬進使用者專案。

   Agora 不應擅自改使用者的 `core.hooksPath`。安全規則應落在 Agora 自己的 worktree、provider 權限與 pre-apply gate。

6. 【推論】不建議把所有 extended skills 一次注入 prompt。

   Agora 現有每回合最多注入有限 skills 的設計可控制 context。若完整方法依賴 reference，應針對該 skill 選擇性注入，而不是展開整套 bundle。

---

## 實作步驟

1. 先完成 AC1：擴充工作單／合約 schema 與核准前檢查。
2. 再完成 AC4：加入不影響核心流程的 pre-apply 安全閘門。
3. 建立 AC5 的免費 smoke eval，先為後續修改建立回歸基準。
4. 實作 AC3 的相容資料模型，將舊單一指令自動轉換。
5. 在結構化驗證穩定後完成 AC2 的 interaction receipt。
6. 最後用 AC6 彙整前述各關卡的階段資料與失敗類型。

順序限制：【推論】AC2 依賴 AC3 的驗證步驟與證據模型；AC5 應在大型資料模型修改前先建立 baseline。

寫入衝突：【推論】AC1、AC2、AC3 都會同時修改 `review.rs`、`model.rs`、`modes.rs`，不適合平行實作，應依序完成。

---

## 會動到的檔案

核心範圍：

- `crates/agora-core/src/review.rs`
- `crates/agora-core/src/pipeline.rs`
- `crates/agora-core/src/model.rs`
- `crates/agora-core/src/verify.rs`
- `crates/agora-core/src/git.rs`
- `crates/agora-core/src/event.rs`
- `crates/agora-core/src/engine/modes.rs`
- `crates/agora-core/src/engine/ops.rs`
- `crates/agora-core/tests/review_contract.rs`
- `crates/agora-core/tests/deliver.rs`
- `eval/run.py`
- `eval/README.md`
- `eval/tasks/`
- 對應的 `web/js/` 核准頁、結果頁或 workspace 模組；具體檔名應在實作前按事件與 API 使用位置再確認。

不做事項：

- 不換框架。
- 不新增付費 API。
- 不修改使用者專案 Git hooks。
- 不增加常駐 Agent 角色。
- 不導入 RAG、GraphRAG、LoRA 或外部 observability 平台。

---

## 風險與對策

- 【推論】合約 schema 變嚴可能破壞舊交付紀錄。  
  對策：保留 schema version；舊資料讀取時轉成 legacy criterion，但新核准必須使用完整格式。

- 【推論】interaction 證據若只允許人工輸入，可能被形式化填寫。  
  對策：綁定工作區指紋、步驟、實際結果與附件；標明人工或 Agent 執行者，不把人工自述標成程式已確認。

- 【推論】多步驗證會增加時間。  
  對策：切片跑關聯步驟，最終才跑完整必要集合；每步可設定 timeout。

- 【推論】secret 掃描會有誤報。  
  對策：只掃新增行、排除模板及環境變數模式；覆核權留給使用者，不讓 Agent 自行關閉規則。

- 【推論】eval baseline 可能因模型非確定性波動。  
  對策：硬閘門先只使用 MockProvider 與 deterministic parser 測試；真實 CLI 評測作趨勢報告，不作單次硬阻擋。

---

## 驗證方式

本輪沒有執行下列指令；這些是實作後的建議驗證：

```powershell
# Windows PowerShell
cargo test -p agora-core --test review_contract
cargo test -p agora-core --test deliver
cargo test -p agora-core --test engine_modes
cargo test -p agora-core
```

再執行免費 smoke eval；實際參數應以修改後的 `eval/README.md` 為準：

```powershell
# Windows PowerShell
python eval/run.py --help
```

逐條驗收：

- AC1：缺驗證方式或漏 AC 覆蓋的工作單不能核准。
- AC2：UI 條件沒有 interaction receipt 時不得判 pass。
- AC3：每個驗證步驟有獨立結果、timeout 與指紋。
- AC4：普通檔案中的假憑證能阻擋套用，placeholder 不誤擋。
- AC5：故意放寬證據驗證時，smoke baseline 必須退步並失敗。
- AC6：一次完整 session 可重建階段耗時、token、重試與停止原因。

---

## 成本估計

整體：大。

原因是 AC1、AC2、AC3 會調整合約、證據與驗證資料模型，必須處理舊資料相容與 UI；AC4、AC5、AC6 可各自以中型切片完成。

本輪產出是唯讀研究與方案，涵蓋三個專案的心法、Agora 現況、缺口與六項穩定 AC 的修改建議；不涵蓋任何實作或實際測試結果。
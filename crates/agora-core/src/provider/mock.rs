//! Deterministic offline provider. Used by the test suite and by demo mode
//! (`AGORA_DEMO=1` or the "示範模式" setting) so the whole UI can be exercised without
//! spending any quota.
//!
//! Prompt markers for tests: `[mock:fail]` fails the turn, `[mock:slow]` makes it slow
//! (for cancellation), `[mock:split]` makes the GPT judge disagree.

use async_trait::async_trait;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use super::{Health, ModelOption, Provider, ProviderEvent, Sink, TurnOutput, TurnRequest};
use crate::model::{now_ms, Effort, Family, TokenUsage, ToolNote};
use crate::quota::{QuotaSnapshot, QuotaStatus, QuotaWindow};

pub struct MockProvider {
    id: String,
    family: Family,
    pub delay: Duration,
    calls: AtomicU64,
    efforts: Vec<Effort>,
}

impl MockProvider {
    pub fn new(id: &str, family: Family) -> Self {
        MockProvider { id: id.into(), family, delay: Duration::from_millis(60), calls: AtomicU64::new(0), efforts: Effort::ALL.to_vec() }
    }

    /// Restrict the efforts this mock lists (tests of validation and defaults).
    pub fn with_efforts(mut self, efforts: &[Effort]) -> Self {
        self.efforts = efforts.to_vec();
        self
    }

    pub fn with_delay(mut self, d: Duration) -> Self {
        self.delay = d;
        self
    }

    fn role_of(prompt: &str) -> &'static str {
        if prompt.contains("每日技術情報編輯") {
            return "情報編輯";
        }
        for r in ["審查者", "執行者", "與談人", "總結者", "正方", "反方", "裁判", "提案者", "評論者", "需求分析師", "架構師", "探測", "單人"] {
            if prompt.contains(&format!("本輪身分：**{r}**")) {
                return r;
            }
        }
        "單人"
    }

    /// 專案團隊 stage turns: one section per assigned role (from the `【指派角色】` list of
    /// this turn's ask), plus what the stage requires. `[mock:thin]` writes empty sections.
    fn team_answer(&self, prompt: &str) -> String {
        let ask = prompt.rsplit("## 你這一輪的任務").next().unwrap_or("");
        let thin = prompt.contains("[mock:thin]");
        let names: Vec<&str> = ask
            .split("【指派角色】")
            .nth(1)
            .map(|list| list.lines().skip_while(|l| l.trim().is_empty()).take_while(|l| l.starts_with("- ")).filter_map(|l| l[2..].split('（').next()).collect())
            .unwrap_or_default();
        let mut s = format!("（模擬 {}）\n\n", self.family.label());
        if ask.contains("修訂本階段文件") {
            s.push_str("## 修訂說明\n- 依你的意見補充並修正。\n\n");
        }
        s.push_str("## 階段文件\n");
        for n in &names {
            if thin {
                s.push_str(&format!("### {n}（完整）\n略\n"));
            } else {
                s.push_str(&format!("### {n}（完整）\n- {n} 的模擬分析：已整理這個構想在本階段的重點、風險與建議做法。\n"));
            }
        }
        if ask.contains("審查與整合者") || ask.contains("保留的異議") {
            s.push_str("### 整合結論\n- 綜合各角色的產出，修正了互相矛盾之處。\n## 保留的異議\n無\n## 需要你決定的事\n無\n");
        }
        if ask.contains("待你回答的問題") {
            s.push_str("## 待你回答的問題\n1. 主要使用者是誰？（預設：你自己）\n2. 第一版要在多久內完成？（預設：兩週）\n");
        }
        if ask.contains("## 建議`") {
            s.push_str("## 建議\n做\n理由：模擬評估顯示風險可控。\n");
        }
        if ask.contains("### 任務 N") {
            s.push_str("### 任務 1：建立資料模型\n- 驗收：遷移可以重複執行\n- 驗證：`cargo test`\n### 任務 2：實作 API\n- 驗收：GET /items 回傳清單\n- 驗證：`cargo test`\n");
        }
        s.push_str("整體證據等級：推論");
        s
    }

    /// The build number the review prompt names (「這是第 N 次實作」).
    fn build_no(prompt: &str) -> u32 {
        prompt.split("這是第 ").nth(1).and_then(|r| r.split(' ').next()).and_then(|n| n.trim().parse().ok()).unwrap_or(1)
    }

    /// v0.6 spec review: a `review.result` block over the contract named in the prompt.
    /// Default: the first build fails AC1, later builds pass every condition. Markers:
    /// `[mock:review-garbage]` (invalid JSON every time), `[mock:review-unverified]` (AC1
    /// cannot be verified), `[mock:review-pass]` (everything passes from the first build),
    /// `[mock:review-badpath]` (AC2 passes citing a file that does not exist, every time).
    fn spec_review_answer(&self, prompt: &str) -> String {
        if prompt.contains("[mock:review-garbage]") {
            return "全部通過！\n```review.result\n{oops\n```".into();
        }
        let sha = prompt.split("contract_sha256：").nth(1).and_then(|r| r.lines().next()).unwrap_or("").trim().to_string();
        let mut ids: Vec<String> = Vec::new();
        for part in prompt.split("\"id\": \"").skip(1) {
            let id: String = part.chars().take_while(|c| *c != '"').collect();
            if id.starts_with("AC") && !ids.contains(&id) {
                ids.push(id);
            }
        }
        let first = Self::build_no(prompt) <= 1 && !prompt.contains("[mock:review-pass]");
        let verdicts: Vec<String> = ids
            .iter()
            .map(|id| {
                if id == "AC2" && prompt.contains("[mock:review-badpath]") {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"pass\",\"evidence_kind\":\"code\",\"path\":\"no/such/file.rs:3-9,12-14\",\"evidence\":\"模擬：引用了不存在的檔案\"}}")
                } else if id == "AC1" && prompt.contains("[mock:review-unverified]") {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"cannot_verify\",\"reason\":\"模擬：需要實機才能確認\",\"fix\":\"模擬：補一個不需要實機的整合測試\"}}")
                } else if id == "AC1" && first {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"fail\",\"evidence\":\"模擬：第一次實作還沒有處理空輸入\",\"fix\":\"模擬：在入口檢查空輸入並回傳錯誤訊息，補一個測試\"}}")
                } else {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"pass\",\"evidence_kind\":\"doc\",\"evidence\":\"模擬審查：已對照實作確認\"}}")
                }
            })
            .collect();
        format!(
            "（模擬 {}）逐條判定如下。\n```review.result\n{{\"contract_sha256\":\"{sha}\",\"verdicts\":[{}]}}\n```",
            self.family.label(),
            verdicts.join(",")
        )
    }

    /// v0.6 quality review: one low finding; `[mock:quality-high]` adds a high one on build 1
    /// (located in the file the mock builder writes); `[mock:quality-badloc]` adds a high one
    /// whose location does not exist, every time.
    fn quality_review_answer(&self, prompt: &str) -> String {
        let mut findings = vec!["{\"id\":\"Q1\",\"severity\":\"low\",\"text\":\"模擬：命名可以更清楚\",\"location\":\"src/feature.rs:1\"}".to_string()];
        if prompt.contains("[mock:quality-high]") && Self::build_no(prompt) <= 1 {
            findings.push("{\"id\":\"Q2\",\"severity\":\"high\",\"text\":\"模擬：沒有處理錯誤\",\"location\":\"agora-mock.txt:1\"}".into());
        }
        if prompt.contains("[mock:quality-badloc]") {
            findings.push("{\"id\":\"Q3\",\"severity\":\"high\",\"text\":\"模擬：憑空的問題\",\"location\":\"src/nowhere.rs:42\"}".into());
        }
        format!("（模擬 {}）\n```review.result\n{{\"findings\":[{}]}}\n```", self.family.label(), findings.join(","))
    }

    /// v0.8 regression check: every condition passes, unless a delivered file was changed or
    /// deleted afterwards — then AC1 fails (deterministic, for the end-to-end tests).
    fn regression_answer(&self, prompt: &str) -> String {
        let sha = prompt.split("contract_sha256：").nth(1).and_then(|r| r.lines().next()).unwrap_or("").trim().to_string();
        let drifted = prompt.contains("（交付後被修改）") || prompt.contains("（交付後被刪除）");
        let mut ids: Vec<String> = Vec::new();
        for part in prompt.split("\"id\": \"").skip(1) {
            let id: String = part.chars().take_while(|c| *c != '"').collect();
            if id.starts_with("AC") && !ids.contains(&id) {
                ids.push(id);
            }
        }
        let verdicts: Vec<String> = ids
            .iter()
            .map(|id| {
                if id == "AC1" && drifted {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"fail\",\"evidence\":\"模擬：交付後的修改讓這條條件不再成立\"}}")
                } else {
                    format!("{{\"id\":\"{id}\",\"verdict\":\"pass\",\"evidence_kind\":\"doc\",\"evidence\":\"模擬回歸：對照目前程式碼確認\"}}")
                }
            })
            .collect();
        format!("（模擬 {}）回歸驗收如下。\n```review.result\n{{\"contract_sha256\":\"{sha}\",\"verdicts\":[{}]}}\n```", self.family.label(), verdicts.join(","))
    }

    fn answer(&self, prompt: &str) -> String {
        // V1 cross-review of a design draft: the mock reviewer has no objection.
        if prompt.contains("[agora-review]") {
            return r#"{"objections":[]}"#.into();
        }
        if let Some(id) = prompt.split("[agora-role=").nth(1).and_then(|s| s.split(']').next()) {
            let roles: Vec<serde_json::Value> = serde_json::from_str(crate::team::V1_ROLES).unwrap();
            if let Some(role) = roles.iter().find(|r| r["id"] == id) {
                let mut outputs = role["outputs"].clone();
                if let Some(spec) = prompt.lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                    .find(|r| r["id"] == id && r["outputs"].is_object()) {
                    outputs = spec["outputs"].clone();
                }
                for (name, value) in outputs.as_object_mut().unwrap() {
                    *value = format!("模擬 {name}：訂單取消逾時後先查原單狀態，已取消不可重複退款。待人工驗收。").into();
                }
                if outputs.get("Security Test").is_some() {
                    outputs["Security Test"] = "SQL injection：取消 API 的 order_id 一律參數化查詢，測試 tests/security/sql.test.ts 送 `1 OR 1=1` 應回 400。\nXSS：訂單備註輸出前 HTML 編碼並設 CSP，測試送 `<script>` 應原樣顯示為文字。\ncommand injection：匯出報表以參數陣列呼叫、不經 shell，測試送 `; rm -rf` 應被當成檔名拒絕。\n以上為計畫，尚未執行。".into();
                }
                if id == "sd" {
                    outputs["Design Scope"] = "需求依據：模擬 AC1 取消逾時不得重複退款，見取消介面與重送測試。\n不做：部分退款。\n待確認：正式流量與支付商查詢限制。".into();
                    outputs["Capacity"] = "估算依據：假設每日 86400 次取消、尖峰 5 倍，每次寫 1 筆讀 2 次。\n尖峰負載：5 次取消/s、10 次查詢/s，若每次查詢回傳 1 KB 約 10 KB/s。\n資料量：每筆 1 KB，30 天約 2.59 GB，未含索引。\n瓶頸：同一筆訂單並行寫入。".into();
                    outputs["Data Integrity"] = "不變量：每筆訂單最多一次全額退款。\n保護機制：交易內用訂單唯一鍵寫退款意圖，對支付商沿用同一冪等鍵。\n一致性：查主庫，外部狀態不明留 pending 對帳。".into();
                    outputs["Module Design"] = "AC1 · cancel.ts 寫入退款意圖，status.ts 依訂單查詢。\n```mermaid\nflowchart LR\n UI --> Cancel --> Ledger\n UI --> Status --> Ledger\n```".into();
                    outputs["API Spec"] = r#"權限：只允許訂單本人操作，以工作階段識別。
冪等：以訂單 ID 去重，重送回傳同一筆狀態。
限流：按使用者限制，超限回 429，依 Retry-After 延後查詢。
相容性：v1 只新增選填欄位；單筆資源不需分頁。示例 POST /v1/orders/42/cancel 無本文，202 後以 GET 查詢。
```yaml
openapi: 3.0.3
info: {title: Mock Orders, version: "1"}
paths:
  /v1/orders/{id}/cancel:
    parameters:
      - {in: path, name: id, required: true, schema: {type: integer, minimum: 1}}
    post:
      responses:
        '202': {description: Accepted}
        '403': {description: Forbidden}
        '429': {description: Rate limited}
    get:
      responses:
        '200':
          description: Current state
          content:
            application/json:
              schema: {type: string, enum: [pending, cancelled]}
              example: pending
        '403': {description: Forbidden}
        '429': {description: Rate limited}
```"#.into();
                    outputs["Component Design"] = "查單與退款分開，增加狀態同步成本。支付不可用時仍可讀 pending。\n```mermaid\nflowchart LR\n API --> Ledger\n Worker --> Ledger\n Worker --> Payment\n```".into();
                    outputs["Trade-offs"] = "最小方案：查原單，需多一次讀取。\n替代方案：人工對帳，較慢。\n選擇代價：優先查單以降低人力，需維護查詢介面。\n改選條件：支付端狀態長期不明轉人工。".into();
                    outputs["Verification"] = "驗收反例：AC1 計畫於 cancel.test.ts 模擬寫入後斷線再重送，檢查僅有一筆退款與一次扣款沖銷。\n觀測指標：按追蹤 ID 查延遲與 pending 時長，重複退款一筆即告警。\n過載處理：拒絕新增請求，保留查詢。\n回滾驗證：停退款工作，對帳後查重複筆數應為零。".into();
                    outputs["Class Diagram"] = "訂單與退款的關係\n```mermaid\nclassDiagram\n Order \"1\" --> \"0..1\" Refund\n```".into();
                    outputs["Sequence Diagram"] = "逾時處理：取消結果不明先查單。\n重試條件：僅 UI 查詢遇暫時斷線重試一次，隨機等待最多 200 ms。\n禁止重試：不重送退款，權限失敗立即停止。\n補償：仍不明轉人工對帳。\n```mermaid\nsequenceDiagram\n UI->>API: cancel\n alt accepted\n API-->>UI: pending\n else timeout\n UI->>API: check status\n API-->>UI: cancelled or pending\n end\n```".into();
                }
                let mut answer = serde_json::json!({
                    "outputs": outputs, "summary": "模擬：取消逾時後查單，避免重複退款。",
                    "diagram": "flowchart LR\n A[取消逾時] --> B[查訂單狀態] --> C[確認只退款一次]",
                    "question": "取消回應逾時後，如何確認結果？",
                    "options": ["查原單｜避免重複退款｜多一次查詢", "交人工對帳｜不重送｜較慢"],
                    "recommend": 1, "why": "原單狀態可查且不需要再次發起退款。", "blocked": false
                });
                if id == "arch" {
                    answer["stack"] = serde_json::json!({
                        "language":["TypeScript","JavaScript","用型別檢查狀態轉移"],
                        "framework":["Fastify","Express","用結構驗證請求"],
                        "storage":["PostgreSQL","SQLite","交易與唯一鍵保護退款"],
                        "http":["REST","GraphQL","查詢狀態可獨立重試"],
                        "testing":["Vitest","node:test","可模擬逾時與計時器"]
                    });
                }
                if id == "sd" {
                    answer["budget"] = serde_json::json!({
                        "operation":"查原單", "deadlineMs":2000, "timeoutMs":800, "backoffMs":[200]
                    });
                    answer["decisionKey"] = "orders.lookup.retry".into();
                    answer["question"] = "查單暫時斷線時要如何復原？".into();
                    answer["options"] = serde_json::json!(["UI 重查一次｜可自動恢復｜多一次讀取", "手動重查｜降低負載｜需額外操作"]);
                    answer["why"] = "唯讀重查一次，含退避仍在時間預算內。".into();
                } else if id == "plan" {
                    answer["decisionKey"] = "orders.scope".into();
                    answer["question"] = "先交付哪個切片？".into();
                    answer["options"] = serde_json::json!(["先單筆查詢｜能先驗收主流程｜暫無批次", "包含批次｜一次完成｜延後驗收"]);
                    answer["why"] = "先驗證單筆操作的正確性。".into();
                } else {
                    answer["decisionKey"] = "orders.cancel.timeout".into();
                }
                return answer.to_string();
            }
        }
        if prompt.contains(crate::inbox::MARKER) {
            // 稍後看: the category follows the prompt's 「現有分類」 when one is listed (reuse), else 測試.
            let reuse = prompt.split("現有分類：").nth(1).and_then(|r| r.split(['、', '。']).next()).filter(|c| !c.contains("還沒有")).unwrap_or("測試");
            return format!(
                "標題：模擬重點
分類：{reuse}
標籤：模擬, 稍後看
## 一句話
（模擬 {}）這是一篇模擬的重點整理。
## 重點
- 第一點
- 第二點
## 細節與數字
無
## 可以做的事
無
## 要不要看原文
不用。",
                self.family.label()
            );
        }
        if prompt.contains("【回歸驗收】") {
            return self.regression_answer(prompt);
        }
        if prompt.contains("【規格審查】") {
            return self.spec_review_answer(prompt);
        }
        if prompt.contains("【品質審查】") {
            return self.quality_review_answer(prompt);
        }
        if prompt.contains(crate::team::TEAM_MARKER) && prompt.rsplit("## 你這一輪的任務").next().is_some_and(|a| a.contains(crate::team::TEAM_MARKER)) {
            return self.team_answer(prompt);
        }
        let who = format!("模擬 {}", self.family.label());
        let topic: String = prompt
            .split("## 議題\n")
            .nth(1)
            .and_then(|s| s.lines().next())
            .unwrap_or("")
            .chars()
            .take(40)
            .collect();
        let interjected = prompt.contains("## 使用者插話");
        let mut s = match Self::role_of(prompt) {
            "情報編輯" => format!(
                "（{who}）\n\n## 今日三大重點\n- 第一則項目受到最多關注 [1]\n- 跨來源的話題 [2]【推論】\n- 新工具發布 [3]\n## 技術趨勢觀察\n- AI agent 工具鏈持續升溫 [1][2]\n## GitHub 熱門專案\n- 範例專案 — 示範用 [3]\n## 論壇熱議\n- 討論串 [2]\n## 建議深入閱讀\n- [1]\n## 名詞小辭典\n- MCP：讓模型呼叫外部工具的協定 [1]"
            ),
            "提案者" => format!(
                "（{who}）\n\n## 我理解的目標\n完成「{topic}」。\n## 方案\n用最小改動完成，{}。\n## 實作步驟\n1. 新增模組\n2. 補測試\n## 會動到的檔案\n- src/feature.rs\n## 風險與對策\n- 相容性：保留舊介面\n## 驗證方式\n- 執行測試\n## 成本估計\n小",
                if self.family == Family::Claude { "偏重可讀性" } else { "偏重效能" }
            ),
            "評論者" if prompt.contains("紅隊") => format!("（{who}）\n\n- 【中】驗收標準第 2 條無法自動驗證，建議改成可執行的測試\n- 【低】沒有說明失敗時如何回復"),
            "評論者" => format!(
                "（{who}）\n\n| 提案 | 正確性 | 簡潔度 | 風險 | 成本 | 可測試性 |\n|---|---|---|---|---|---|\n| Claude | 4 | 5 | 4 | 4 | 4 |\n| GPT | 4 | 4 | 4 | 3 | 5 |\n\n建議組合：Claude 的結構加上 GPT 的測試策略。"
            ),
            "總結者" if prompt.contains("可以直接交給工程師實作") || prompt.contains("修訂最終方案") => {
                // `[mock:named-tests]`: conditions that name test functions (the program checks them).
                let named = if prompt.contains("[mock:named-tests]") {
                    "1. 新功能有測試且通過（驗證：test_feature_works）\n2. 空輸入回傳錯誤（驗證：test_empty_input_rejected）\n3. 舊測試全部通過\n"
                } else {
                    "1. 新功能有測試且通過\n2. 舊測試全部通過\n"
                };
                format!(
                "（{who}）\n\n## 提案評分\n| 提案 | 總分 |\n|---|---|\n| Claude | 21 |\n| GPT | 20 |\n## 最終方案\n### 目標\n完成「{topic}」。\n### 採用的做法與理由\n採用 Claude 的結構與 GPT 的測試策略。\n### 實作步驟\n1. 新增模組\n2. 補上測試\n### 會動到的檔案\n- src/feature.rs\n### 風險與對策\n- 保留舊介面\n### 驗收標準
{named}### 建議的驗證指令\n`cargo test`\n### 不做的事\n- 不改公開 API\n記憶：{topic} 採用 Claude 的結構加上 GPT 的測試策略。\n整體證據等級：推論"
            )
            }
            "執行者" if prompt.contains("要求修訂") => format!(
                "（{who}）已依審查意見修正。\n\n## 修訂摘要\n- 【高】補上空輸入處理\n- 【低】命名已統一"
            ),
            "執行者" => format!(
                "（{who}）完成「{topic}」的初版。\n\n## 交付摘要\n- 新增核心流程\n- 修改 1 個檔案\n- 驗證方式：執行測試"
            ),
            "審查者" if prompt.contains("修訂摘要") => {
                format!("（{who}）修訂後的版本已處理先前問題。\n\n- 【低】可再補文件\n\nVERDICT: APPROVE")
            }
            "審查者" => format!("（{who}）發現問題：\n\n- 【高】沒有處理空輸入\n- 【低】命名不一致\n\nVERDICT: REVISE"),
            "與談人" => format!(
                "（{who}）\n\n## 立場\n針對「{topic}」，我建議先做最小可行版本。\n## 理由\n- 風險低\n## 我不確定的地方\n- 使用量規模【未知】"
            ),
            "總結者" => format!(
                "（{who}）\n\n## 共識\n- 先做最小可行版本\n## 分歧\n- 擴充時機\n## 建議做法\n先上線最小版本，再依使用量擴充。\n## 待驗證事項\n- 實際使用量\n記憶：先上線最小版本，再依使用量擴充。\n整體證據等級：推論"
            ),
            "正方" => format!("（{who}）\n\n## 主張\n採用方案 A。\n## 論證\n- 成本低【推論】"),
            "反方" => format!("（{who}）\n\n## 質疑\n方案 A 擴充性不足。\n## 替代方案\n方案 B。"),
            "裁判" => {
                let winner = if prompt.contains("[mock:split]") && self.family == Family::Gpt { "反方" } else { "正方" };
                format!(
                    "（{who}）\n\n## 裁決\n{winner}論證較完整。\n## 建議做法\n先採用 A，保留換成 B 的介面。\n## 待驗證事項\n- 負載測試\n勝方：{winner}\n整體證據等級：推論"
                )
            }
            "需求分析師" if prompt.contains("要求修訂") => format!(
                "（{who}）\n\n## 修訂說明\n- 依你的意見補上一條驗收標準。\n\n## 最終方案\n## 需求分析\n### 問題重述\n完成「{topic}」。\n### 需要你確認（沒回答就照預設）\n{}\n### 驗收標準\n1. 新功能有測試且通過（驗證：新功能的測試）\n2. 空輸入回傳錯誤訊息（驗證：空輸入的測試）\n3. 舊測試全部通過（驗證：完整測試）\n4. 依你的意見補上的條件（驗證：補上的測試）\n## 設計\n### 關鍵取捨\n| 決策 | 選擇 |\n## 任務分派\n### T1：實作核心功能\n- 負責：Claude\n- 檔案：src/feature.rs\n- 依賴：無\n- 對應驗收：1、2、4\n### T2：補上測試\n- 負責：Codex\n- 檔案：tests/feature.rs\n- 依賴：T1\n- 對應驗收：3\n## 驗證指令\n`cargo test`\n整體證據等級：推論",
                // Answering the first round's question opens the next level, once.
                if prompt.contains("使用者對「假設與待確認問題」的回答") && !prompt.contains("標題列用中文嗎？") {
                    "1. 標題列用中文嗎？（預設：對，用中文；選錯的影響：匯入時欄位對不上）"
                } else {
                    "無"
                }
            ),
            "需求分析師" => {
                let criteria = if prompt.contains("[mock:no-verification]") {
                    "1. 新功能有測試且通過\n2. 空輸入回傳錯誤訊息\n3. 舊測試全部通過\n"
                } else {
                    "1. 新功能有測試且通過（驗證：新功能的測試）\n2. 空輸入回傳錯誤訊息（驗證：空輸入的測試）\n3. 舊測試全部通過（驗證：完整測試）\n"
                };
                format!(
                "（{who}）\n\n## 需求分析\n### 問題重述\n完成「{topic}」。\n### 需求清單\n- 名詞：功能、輸入\n- 動詞：建立（會改變狀態）\n- 紅線：不能破壞既有功能\n### 功能需求\n1. 使用者可以使用新功能\n### 非功能需求\n無特別要求\n### 不做的事\n- 不改公開 API\n### 假設與待確認問題\n| 問題 | 我的假設 | 影響 |\n|---|---|---|\n| 規模 | 小 | 不需要快取 |\n### 需要你確認（沒回答就照預設）\n1. 匯出檔要包含標題列嗎？（預設：要；選錯的影響：匯入時要多處理一列）\n### 驗收標準\n{criteria}### 第一個風險\n空輸入沒有處理。\n整體證據等級：推論"
                )
            }
            "架構師" => format!(
                "（{who}）\n\n## 設計\n### 需求補充\n無\n### 實體與不變量\n- 功能：輸入不可為空（保護機制：入口驗證）\n### 介面與契約\n- `feature(input) -> Result`\n### 架構與資料流\n- 單一模組，為了解決需求的核心流程\n### 關鍵取捨\n| 決策 | 選擇 | 放棄 | 何時重新評估 |\n|---|---|---|---|\n| 儲存 | 記憶體 | 資料庫 | 需要持久化時 |\n### 刻意不做\n- 不加快取\n## 任務分派\n### T1：實作核心功能\n- 負責：Claude\n- 檔案：src/feature.rs\n- 依賴：無\n- 對應驗收：1、2\n### T2：補上測試\n- 負責：Codex\n- 檔案：tests/feature.rs\n- 依賴：T1\n- 對應驗收：3\n## 驗證指令\n`cargo test`\n整體證據等級：推論"
            ),
            "探測" => "OK".into(),
            _ => format!("（{who}）針對「{topic}」：建議先釐清目標，再分階段實作。"),
        };
        if interjected {
            s.push_str("\n\n（已納入使用者插話）");
        }
        if prompt.contains("[mock:echo-headers]") {
            let headers: Vec<&str> = prompt.lines().filter(|l| l.starts_with("### 第")).collect();
            s.push_str(&format!("\n\n看到的發言標題：{}", headers.join(" / ")));
        }
        s
    }
}

#[async_trait]
impl Provider for MockProvider {
    fn id(&self) -> &str {
        &self.id
    }
    fn family(&self) -> Family {
        self.family
    }
    fn display_name(&self) -> String {
        format!("模擬 {}（離線示範）", self.family.label())
    }
    fn is_mock(&self) -> bool {
        true
    }
    fn models(&self) -> Vec<ModelOption> {
        // Accepts every effort so the UI and validation can be exercised offline.
        let default_effort = self.efforts.contains(&Effort::Medium).then_some(Effort::Medium);
        vec![ModelOption { id: String::new(), label: "模擬模型".into(), efforts: self.efforts.clone(), default_effort }]
    }

    async fn health(&self) -> Health {
        Health {
            ok: true,
            summary: "離線示範模式（不呼叫任何 CLI、不使用額度）".into(),
            fix: None,
            version: Some(crate::VERSION.into()),
            account: Some("demo".into()),
            executable: None,
            checked_at: now_ms(),
        }
    }

    async fn poll_quota(&self) -> Option<QuotaSnapshot> {
        Some(self.quota())
    }

    async fn run(&self, req: TurnRequest, sink: Sink) -> TurnOutput {
        // A workbench demo already has its own 36-turn budget. Don't exhaust the
        // separate simulated account by reviewing all 11 drafts during a walkthrough.
        let n = if req.prompt.contains("[agora-workbench-demo]") {
            self.calls.load(Ordering::SeqCst)
        } else {
            self.calls.fetch_add(1, Ordering::SeqCst) + 1
        };
        if req.prompt.contains("[mock:fail]") {
            return TurnOutput::fail("模擬失敗");
        }
        // `[mock:down-claude]` / `[mock:down-gpt]`: that family's login has expired.
        if req.prompt.contains(&format!("[mock:down-{}]", if self.family == Family::Claude { "claude" } else { "gpt" })) {
            return TurnOutput { unavailable: true, ..TurnOutput::fail(format!("{} 未登入或登入已過期（模擬）", self.id)) };
        }
        let delay = if req.prompt.contains("[mock:slow]") { self.delay * 50 } else { self.delay };
        let text = self.answer(&req.prompt);
        // Lets tests exercise workspace isolation end to end: a "builder" that really edits.
        // Test hook: the work tree changes while a spec review reads it (version_changed).
        if req.prompt.contains("[mock:review-touch]") && req.prompt.contains("【規格審查】") {
            let _ = std::fs::write(req.cwd.join(format!("touched-{n}.txt")), "changed during review\n");
        }
        if req.access == crate::model::Access::Write && req.prompt.contains("[mock:write]") && req.prompt.contains("本輪身分：**執行者**") {
            let _ = std::fs::write(req.cwd.join("agora-mock.txt"), format!("written by {} ({n})\n", self.id));
            // `[mock:write-secret]`: the builder hard-codes a (fake) key — the pre-apply scan's case.
            if req.prompt.contains("[mock:write-secret]") {
                let key = format!("{}{}", "sk-ant-api03-", "Q".repeat(40));
                let _ = std::fs::write(req.cwd.join("config.py"), format!("API_KEY = \"{key}\"\n"));
            }
            // `[mock:weaken]`: the builder drops an assertion and skips a test (testguard's case).
            if req.prompt.contains("[mock:weaken]") {
                let _ = std::fs::create_dir_all(req.cwd.join("tests"));
                let _ = std::fs::write(req.cwd.join("tests").join("test_cart.py"), "@pytest.mark.skip(reason=\"flaky\")\ndef test_total():\n    pass\n");
            }
        }
        let _ = sink.send(ProviderEvent::Tool(ToolNote { name: "Read".into(), detail: "README.md".into() }));
        let chars: Vec<char> = text.chars().collect();
        let step = (chars.len() / 4).max(1);
        for chunk in chars.chunks(step) {
            tokio::select! {
                _ = req.cancel.cancelled() => {
                    return TurnOutput { error: Some("已取消".into()), ..Default::default() };
                }
                _ = tokio::time::sleep(delay) => {}
            }
            let _ = sink.send(ProviderEvent::Delta(chunk.iter().collect()));
        }
        let _ = sink.send(ProviderEvent::Quota(self.quota_after(n)));
        TurnOutput {
            ok: true,
            text,
            usage: Some(TokenUsage {
                input_tokens: (req.prompt.chars().count() / 2) as u64,
                output_tokens: (chars.len() / 2) as u64,
                cached_input_tokens: 0,
            }),
            ..Default::default()
        }
    }
}

impl MockProvider {
    fn quota(&self) -> QuotaSnapshot {
        self.quota_after(self.calls.load(Ordering::SeqCst))
    }

    fn quota_after(&self, calls: u64) -> QuotaSnapshot {
        let now = now_ms();
        let five = (8 + calls * 6).min(100) as f64;
        let week = (20 + calls * 2).min(100) as f64;
        QuotaSnapshot {
            provider: self.id.clone(),
            family: self.family,
            plan: Some("demo".into()),
            status: if five >= 80.0 { QuotaStatus::Warning } else { QuotaStatus::Ok },
            windows: vec![
                QuotaWindow { key: "five_hour".into(), label: "5 小時".into(), used_percent: five, resets_at: Some(now / 1000 + 3 * 3600), window_minutes: Some(300) },
                QuotaWindow { key: "weekly".into(), label: "每週".into(), used_percent: week, resets_at: Some(now / 1000 + 4 * 86400), window_minutes: Some(10080) },
            ],
            source: "模擬資料".into(),
            observed_at: now,
            complete: true,
        }
    }
}

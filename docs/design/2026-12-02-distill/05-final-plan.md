## 提案評分

| 提案 | 正確性 | 簡潔度 | 風險 | 成本 | 可測試性 | 理由 |
|---|---:|---:|---:|---:|---:|---|
| Claude 第 1 輪 | 4/5 | 5/5 | 4/5 | 5/5 | 5/5 | 【已確認】準確找到 reference 未注入及品質位置未查證；但 baseline verify 綁定 `Op::Fix` 的原設計不會在首次建置前觸發。 |
| GPT 第 1 輪 | 4/5 | 3/5 | 3/5 | 2/5 | 3/5 | 【已確認】抓到 Markdown fallback 產生空 `verification`；但 interaction receipt、多步驗證計畫與完整 trace 牽動核心資料模型，近期範圍過大。 |
| Claude 第 2 輪組合案 | 5/5 | 5/5 | 4/5 | 4/5 | 5/5 | 【推論】正確保留兩案最具體的缺口，並主動修正自己的 baseline verify 掛載錯誤。 |
| GPT 第 2 輪組合案 | 5/5 | 4/5 | 4/5 | 4/5 | 5/5 | 【推論】工作單最完整；但 dependency 與 baseline verify 仍需先解決阻擋政策和任務類型判定。 |

評分中的「風險、成本」分數越高，代表風險越低、成本越小。

## 最終方案

### 目標

在不更換 Agora 架構、不增加付費服務的前提下，補強三條可靠度鏈：

1. 審查方法實際可用，不再要求模型讀取未提供的 reference。
2. 驗收合約與品質發現能被程式查證，而非只依賴模型自述。
3. 使用者套用修改前，以確定性機制攔截高信度秘密資訊。

本批採取「先修已確認缺陷，再加入一個高價值安全閘門」的 MVP 範圍。

### 採用的做法與理由

採用：

- Claude #1：修復 `smell-baseline.md` 未注入問題。  
  【已確認】`harness/se/se-quality-review/SKILL.md:16` 要求讀取該檔案，但 `crates/agora-core/src/skills.rs:277-301` 只注入 skill body，且 receipt 明記 `references_omitted`。

- GPT AC1 的瘦身版：封存前拒絕空驗收合約及空 `verification`。  
  【已確認】`crates/agora-core/src/review.rs:172` 的 Markdown fallback 會建立空 `verification`。

- Claude #4：查證品質發現的 `location`。  
  【已確認】`parse_spec_review()` 接收 `EvidenceContext`，但 `parse_quality_review()` 目前只檢查 JSON 與 ID，見 `review.rs:405-430`、`engine/modes.rs:475-493`。

- GPT AC4 與 Claude #3 的組合：套用前做分級 secret scan。  
  【推論】高信度模式硬擋、低信度模式警告，比全部硬擋或全部警告更能兼顧安全與誤報。

捨棄或延後：

- 延後 baseline verify。  
  【已確認】原案綁定 `Op::Fix` 的條件有流程錯誤；【候選】目前也沒有可靠的「這是 bug-fix session」結構標記。先加入可能把新功能正常的綠燈誤判為異常。

- 本批不做 dependency gate。  
  【已確認】`pipeline.rs:161-162` 只解析依賴、目前按陣列順序執行；但【候選】尚無實際錯序事故證據，而且要先決定 forward dependency 應重排還是拒絕。

- 延後 interaction receipt、多步驗證計畫與全面 trace schema。  
  【推論】它們會波及合約、session serialization、UI 和相容性，超出此次最小可靠度修補。

- 不把 deterministic eval 當本批獨立功能。  
  【推論】本批直接替每個缺陷增加回歸測試，比先建一套新的評測層更直接。

### 實作步驟

- [ ] 1. 在 `skills.rs` 增加受控 reference 注入機制，只為明確需要的 quality-review skill 注入 `smell-baseline.md`。
- [ ] 2. 更新 skill receipt，使其能區分「已注入哪些 reference」與「仍省略哪些 reference」，不可只把 `references_omitted` 無條件改成 `false`。
- [ ] 3. 新增合約完整性檢查：合約不可為空，每條 AC 必須有唯一 ID、非空成果描述及非空驗證方式。
- [ ] 4. 將完整性檢查掛在使用者核准、封存合約並開始建置之前；舊 Markdown fallback 若缺驗證方式，回到核准頁要求補齊。
- [ ] 5. 為品質發現建立明確的 worktree-relative location parser，支援 `path` 與 `path:line`。
- [ ] 6. 讓 `parse_quality_review()` 接收工作區證據上下文；不存在、絕對或越界位置不得成為可採信的高嚴重度 finding。
- [ ] 7. 在 `git::apply()` 前掃描 staged diff 的新增行；將高信度 secret 與低信度疑似 secret 分級。
- [ ] 8. 高信度命中時停止套用並回傳遮罩後的檔名、行號與規則名稱；低信度命中只留下警告，不回顯完整內容。
- [ ] 9. 補齊單元及流程測試，確認每個新閘門都有成功、拒絕與邊界案例。
- [ ] 10. Review diff，確認沒有改動 provider、Agent 拓撲、驗證命令資料模型或使用者專案 hooks。

### 會動到的檔案

預計修改：

- `crates/agora-core/src/skills.rs`
- `crates/agora-core/src/review.rs`
- `crates/agora-core/src/engine/modes.rs`
- `crates/agora-core/src/git.rs`
- `crates/agora-core/src/engine/ops.rs`
- `harness/se/se-quality-review/SKILL.md`（僅在需要同步 reference 注入契約時）
- 現有 `crates/agora-core/tests/` 中對應的 approval、deliver 或 apply 測試

可能新增：

- 【候選】若相鄰程式沒有適合位置，可新增 `crates/agora-core/src/secret_scan.rs`；先檢查現有模組慣例，不預設一定新增。

不修改：

- provider／Claude／Codex CLI 介接
- worktree 隔離模型
- `VerifyRun` 與單一 `verify_command` 資料模型
- Web UI，除非現有錯誤呈現無法顯示核准或套用阻擋原因
- 使用者專案內的 Git hooks

### 風險與對策

1. Reference 增加 prompt 大小  
   【推論】只對 `se-quality-review` 注入單一已知 reference，保留大小限制並在 receipt 記錄 hash。

2. 舊 Markdown 合約被新完整性閘門拒絕  
   【已確認】舊 fallback 會產生空 verification。對策是不靜默補造內容，回到核准頁讓使用者或分析階段補齊。

3. `path:line` 與 Windows drive path 混淆  
   【推論】只接受 worktree-relative path；從最後一個冒號解析純數字行號，明確拒絕 drive-qualified 及絕對路徑。

4. 品質 finding 因位置格式錯誤而丟失真問題  
   【推論】保留 finding 文字供人閱讀，但將其標為不可查證；不能據此自動形成「高嚴重度已證實」結論。

5. Secret scanner 誤報  
   【推論】私鑰標頭及高特徵 token 才硬擋；`password=` 等模糊模式僅警告；測試納入 `.env.example` 與 placeholder。

6. Scanner 自己洩漏秘密  
   【推論】錯誤訊息只顯示規則、路徑、行號及遮罩摘要，不輸出原始命中值。

### 驗收標準

- **AC1 — Quality-review reference 可達**  
  驗證：呼叫 quality-review 的 skill 注入函式。  
  通過：輸出包含 `smell-baseline.md` 的識別內容；其他 phase 不會收到該 reference。

- **AC2 — Receipt 與實際注入一致**  
  驗證：檢查注入後的 receipt。  
  通過：receipt 可判定已注入的 reference 與仍省略的 reference，且 hash 與嵌入內容一致。

- **AC3 — 不完整合約不能開始建置**  
  驗證：分別提供空 contract、空 AC text、重複 ID、空 verification。  
  通過：全部在封存或建置前被拒絕，錯誤指出確切 AC；builder 沒有被呼叫。

- **AC4 — 完整合約維持既有流程**  
  驗證：提供每條 AC 都有唯一 ID、成果描述及 verification 的既有格式文件。  
  通過：合約成功封存並進入原有 build loop，contract hash 可正常產生。

- **AC5 — Quality location 能被程式查證**  
  驗證：測試存在的 `src/lib.rs`、存在的 `src/lib.rs:12`、不存在檔案、絕對路徑、`../` 越界與非數字行號。  
  通過：合法位置可採信；其餘產生明確 problem 或降級為不可查證。

- **AC6 — 無效位置不能自動阻擋交付**  
  驗證：送入 severity=`high` 但 location 無效的 finding。  
  通過：該 finding 仍可呈現給人，但不能單獨觸發「已證實的高嚴重度」阻擋結果。

- **AC7 — 高信度 secret 阻止套用**  
  驗證：worktree 新增測試用私鑰標頭或高特徵假 token，再呼叫 apply。  
  通過：原專案工作樹保持不變，worktree 不被移除，回傳遮罩後的阻擋原因。

- **AC8 — Placeholder 不被誤擋**  
  驗證：新增 `.env.example` 常見 placeholder，如 `YOUR_API_KEY`、`example-token`。  
  通過：不觸發高信度硬擋；若命中低信度規則，只產生警告。

- **AC9 — 掃描結果不洩漏原文**  
  驗證：檢查錯誤、事件及測試輸出。  
  通過：不存在完整測試 token 或私鑰內容，只出現規則名稱、路徑、行號及遮罩摘要。

- **AC10 — 原有核心流程無回歸**  
  驗證：執行 `agora-core` 既有完整測試。  
  通過：既有 worktree diff/apply、spec review、quality review、approval 與 skill receipt 測試全部通過。

### 建議的驗證指令

本輪是唯讀研究，以下指令尚未執行；實作後再跑：

```powershell
# Windows PowerShell
cargo fmt --all -- --check
cargo test -p agora-core skills
cargo test -p agora-core review
cargo test -p agora-core git
cargo test -p agora-core engine_modes
cargo test -p agora-core
cargo clippy -p agora-core --all-targets -- -D warnings
git status --short
git diff --check
```

【未驗證】`engine_modes` 是否正是 Cargo 接受的測試篩選名稱，實作者應先以 `cargo test -p agora-core -- --list` 核對；不要宣稱上述測試已通過。

### 不做的事

- 不導入 LangGraph、其他 Agent framework 或付費 API。
- 不增加常駐 Agent 或改變 Claude／Codex 分工。
- 不改成多步結構化驗證計畫。
- 不新增 interaction receipt 或瀏覽器執行器。
- 不建立全面 trace schema。
- 不把參考專案的 Claude Code／Git hooks原樣裝入使用者專案。
- 不在本批實作 baseline verify 或 dependency scheduler。
- 不讓掃描器自動刪除、改寫或提交任何使用者檔案。

記憶：先修不可達 reference、空驗證合約與未查證品質證據。

整體證據等級：已確認
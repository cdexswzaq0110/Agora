核對了兩個提案中引用的 Agora 原始碼主張後（`review.rs`、`skills.rs`、`verify.rs`、`engine/modes.rs`、`harness/se/se-quality-review/SKILL.md`），下面是評論。

## 逐一檢視：Claude 提案（第1輪）

**優點（已核實）**
- `parse_quality_review`（review.rs:405-430）確實只檢查 id 空白/重複，完全沒有 `evidence_paths`/`path_exists` 這類交叉驗證；而 `parse_spec_review`（review.rs:362-379）有。這個落差是**真的**，不是推論錯誤。
- smell-baseline 的問題也核實為真：`se-quality-review/SKILL.md:16` 明文要求讀 `references/smell-baseline.md`，但 `skills.rs::inject()`（277-301行）只送 `s.body`，且 `Bundle` 是 `#[folder = "../../harness/se/"]` 的 `rust_embed`（build-time 嵌入執行檔），使用者 worktree 磁碟上**根本沒有這份檔案**，模型用 Read 工具也讀不到。這是我找到的本輪最紮實的一條，兩個提案都點到了,但 Claude 的描述更精確。
- 不建議清單的理由站得住：worktree 隔離（git.rs）+ 人工套用確實排除了 force-push/污染主倉庫風險，搬 Claude Code hook 框架的建議是真的不對題。

**缺點／遺漏／風險（具體到步驟）**
- **項目2有邏輯漏洞，而且是我自己沒發現、剛才讀 `engine/modes.rs:198-292` 才看到的**：`build_loop` 的結構是「先建→verify→審查→(不過)修訂(Op::Fix)→再verify」。verify 在**第一輪建完之後**就已經跑了，Op::Fix 只會在第二輪以後才被選用。我的提案寫「當操作是 Op::Fix……且這是該 worktree 第一次 verify」——這個條件組合在現有程式流程下幾乎不會同時成立（Op::Fix 出現時必然已經跑過至少一次 verify）。真正該掛的點是 `last_build = self.turn(...)`（第213行）**之前**，不是綁在 `Op::Fix` 這個枚舉值上。這是我自己提案裡一個具體、可驗證的設計錯誤，不是吹毛求疵。
- 項目3（套用前密鑰掃描）只做警示、不擋，而我自己在「共同心法#2」寫的是「危險動作用機制擋，不是用措辭勸」——警示但可一鍵略過，某種程度上違反了自己蒸餾出的原則。原則與實作在這一項上不一致。
- 項目5（任務依賴順序校驗）全程沒有引用任何證據證明 Agora 現在真的會把依賴關係執行錯——是六項裡唯一一個連【推論】等級證據都沒給、純粹「順手加」的項目，優先度被我自己排在最後也印證了這點，可以直接砍掉放 backlog。
- 整體範圍偏保守：完全沒碰 `Criterion.verification` 在 markdown fallback 路徑下是空字串這個一樣真實存在的洞（review.rs:172, 479-482 可證實）。GPT 的 AC1 抓到了,我沒有。

## 逐一檢視：GPT 提案（第1輪）

**優點（已核實）**
- AC1 指出的 `Criterion { verification: String::new() }`（review.rs:172）屬實——markdown fallback 解析路徑確實不強制填驗證方式，而且目前程式完全沒有「核准前檢查每條 AC 是否都有驗證方式」這道閘門。這是比我（Claude）更早、更準確地抓到的一個真實結構性缺口。
- 檔案路徑點名能力強：我核對了 `verify.rs`、`event.rs`、`provider/stream.rs`、`tests/engine_modes.rs`，全部存在。這代表 GPT 對 Agora 檔案結構的掌握不是憑空編的。
- AC3 的技術判斷是對的：讀了 `verify.rs:36-60` 之後確認，目前 `run_verify` 真的是「一次一個 shell 指令、一個 round」，沒有多步驟結構,AC3 說的「單一驗證指令」限制是真實存在的架構約束，不是誤判。
- 有明確的「順序限制／寫入衝突」章節（AC2 依賴 AC3、三者都動 review.rs/model.rs/modes.rs 不可平行）——這是 Claude 提案完全沒討論到的實作排程風險,是個加分項。

**缺點／遺漏／風險**
- 範圍與成本不成比例：AC2（interaction 證據種類）和 AC3（結構化多步驟驗證計畫）都是對 `Contract`/`Criterion`/`VerifyRun` 核心資料結構的大改,且自己標「成本：大」。但支撐這兩項的證據只到【推論】——沒有任何一條具體指向「Agora 目前真的因為單一驗證指令或缺乏 interaction 證據而出過問題」的案例。相對於 AC1（有具體行號佐證的真 bug）,AC2/AC3 更像是「理想化的更完整系統」而非「修復已知缺陷」。對一個要求「只建議能在現有架構內完成」的任務,這兩項的 blast radius 已經逼近換架構的邊界。
- AC3 的相容性方案交代不清：「舊 verify_command 自動轉成單一步驟」提了一句,但完全沒提 `VerifyRun`（model.rs）現有欄位、`run_verify` 簽名、以及所有呼叫 `self.verify(c, round)` 的既有呼叫點（至少 `modes.rs:222` 這類）要怎麼平移,風險小節也沒有對應到位。
- AC5/AC6 的「成本：中」在 AC2/AC3 已經是「大」的情況下,整個六項加總的總成本自評是「大」,這對應到任務要求的「優先順序最多6項」精神上有點走偏——六項裡有一半是結構重構,缺乏像 Claude 提案那樣「可以獨立送審、互不阻塞」的切分（GPT自己也承認 AC1/AC2/AC3 不能平行,必須依序做完才能動下一個,實質上是把三個中大型重構綁成一條依賴鏈）。
- 「不建議做的」部分寫得偏模板化（例如「不建議導入 LangGraph」）,這三個參考專案裡沒有一個真的在暗示 Agora 該做這件事,属于稻草人式的不建議,沒有像 Claude 提案裡「worktree 隔離已排除風險」那樣具體對應到 Agora 的架構理由。

## 評分表

### 整體提案

| 提案 | 正確性 | 簡潔度 | 風險（低分=危險） | 成本 | 可測試性 |
|---|---|---|---|---|---|
| Claude（第1輪） | 4 | 5 | 4 | 5 | 5 |
| GPT（第1輪） | 4 | 3 | 3 | 2 | 3 |

說明：
- 正確性兩者相近——各自點出的核心缺口（smell-baseline 送不到 / verification 可為空）都核實為真,GPT 多抓到一個 Claude 沒抓到的真洞（AC1）,Claude 也有一個我剛發現的自身邏輯瑕疵（項目2的 Op::Fix 判斷），所以打平在4分。
- 簡潔度 Claude 明顯優勢：六項全部可獨立送審、互不阻塞；GPT 的 AC1→AC2→AC3 是強依賴鏈,違反「最多6項、依優先順序」的精神,等於只有4個真正獨立的改動。
- 風險：GPT 的 AC2/AC3 牽動核心資料結構（Contract/Criterion/VerifyRun）且相容性方案交代不清,出錯會波及既有測試與既有交付紀錄的可讀性,風險明顯更高。
- 成本：GPT 自評「大」且我核對後認為低估了 AC3 的波及面（`run_verify` 簽名牽動的呼叫點),Claude 多數項目是局部函式修改。
- 可測試性：Claude 每項都給了具體 `cargo test` 斷言與明確輸入輸出；GPT 也給了,但 AC2/AC3 的測試依賴尚未存在的資料結構,等於「先造出新東西才能測」,目前無法對照既有測試基準。

### 個別建議項目（兩案合計12項，挑有實質差異的逐條打分；1-5）

| 項目 | 正確性 | 簡潔度 | 風險 | 成本 | 可測試性 |
|---|---|---|---|---|---|
| Claude#1 修 smell-baseline 注入 | 5 | 5 | 5 | 5 | 5 |
| Claude#2 baseline verify | 3（設計有邏輯瑕疵，見上） | 4 | 4 | 4 | 4 |
| Claude#3 套用前密鑰掃描（僅警示） | 4 | 4 | 3（警示可被忽略，防護力弱於宣稱） | 4 | 4 |
| Claude#4 quality review location 檢查 | 5 | 5 | 5 | 5 | 5 |
| Claude#5 任務依賴順序校驗 | 2（無具體問題證據） | 4 | 4 | 5 | 3 |
| Claude#6 eval 新任務 | 4 | 4 | 4 | 3 | 3 |
| GPT AC1 工作單完整性閘門 | 5 | 4 | 3（會擋掉既有 markdown fallback 流程,需相容處理) | 3 | 4 |
| GPT AC2 interaction 證據種類 | 3（需求未經驗證) | 2 | 2（資料模型+UI大改） | 1 | 2 |
| GPT AC3 結構化多步驟驗證計畫 | 4（架構限制真實存在） | 2 | 2（牽動 verify.rs/model.rs 多處呼叫點） | 1 | 2 |
| GPT AC4 套用前密鑰掃描（硬擋） | 4 | 4 | 4（硬擋更安全但誤報代價高於警示） | 3 | 4 |
| GPT AC5 eval 回歸閘門 | 4 | 4 | 4 | 3 | 4 |
| GPT AC6 階段化 trace | 3 | 3 | 4 | 3 | 3 |

## 可以組合成更好的方案

兩案在「secrets 掃描」「smell-baseline/證據缺口」「eval 回歸閘門」三處**獨立蒸餾出同一個方向**,這種跨提案收斂本身就是訊號,值得優先採用。推薦組合：

1. **立即做（小、無依賴、兩案都同意方向）**
   - Claude#1（修 smell-baseline 注入）——最乾淨的真 bug 修復,先做。
   - Claude#4（quality review 補 location 檢查）——同上。
   - GPT AC1 的**瘦身版**：只要求「封存前，若任一 AC 的 `verification` 為空字串，擋在核准頁」,不做 GPT AC1 裡「任務覆蓋 AC」「列不做事項」等額外欄位需求（那些是加分但非急迫,先控制範圍）。這直接修掉 review.rs:172 的真洞,比 Claude#4 更早一步在源頭擋。
   - 這三項可以合併成一個 PR 主題「審查證據完整性」,因為都在 review.rs/skills.rs 局部函式內,彼此不衝突。

2. **次要做（中，取兩案折衷）**
   - 密鑰掃描：採 GPT 的「硬擋」決策,但用 Claude 提出的正則集合（已排除常見 placeholder,降低誤報）——即 **GPT AC4 的判斷 + Claude#3 的實作細節**。純警示（Claude原案）防護力不足,純硬擋但未排除 placeholder（GPT原案偏簡略）誤報率沒處理,兩者合併互補。
   - eval 回歸閘門：採 Claude#6 的「免費 smoke profile、MockProvider」具體做法 + GPT AC5 的「與 baseline 逐指標比較」設計,這兩項描述的其實是同一件事,直接合併成一項。
   - 修正後的 Claude#2（baseline verify）：保留「verify 原本就會紅才有意義」的核心價值,但觸發點改成**掛在 `build_loop` 第213行之前（任何建置開始前）**,而不是綁 `Op::Fix` 這個枚舉——這樣才真正符合「先確認原本會紅」的設計意圖。

3. **延後／需要先有事故證據才做**
   - GPT AC2（interaction 證據）、AC3（結構化驗證計畫）：這兩項改動核心資料結構、成本大、證據僅【推論】。建議先完成上述1、2項並讓 eval 回歸閘門跑一段時間,**如果**量出「UI 類 AC 的誤判率明顯高於其他類型」或「單一 verify_command 真的造成誤判（例如某個 AC 因為跑了不相關的測試而被誤判 pass/fail）」,才回頭做 AC2/AC3。沒有這個量化前提就直接做,是在為尚未證實的問題買一個大成本的保險。
   - GPT AC6（階段化 trace）：價值是可觀測性而非可靠度,可以晚做,不卡在關鍵路徑上。
   - Claude#5（任務依賴順序校驗）：沒有具體問題證據支撐,建議直接砍掉,不進 backlog（不是「延後」,是「這次不建議做」）。

## 誠實自評

我（Claude，本輪角色是評論者,但要對第1輪的 Claude 提案負責任地自評）剛才重讀 `engine/modes.rs:198-292` 後,發現自己第1輪提案的**項目2有一個具體的設計錯誤**：把觸發條件綁在 `Op::Fix` 這個枚舉值上,但 `Op::Fix` 只在 verify 已經跑過至少一輪之後才會被選用,導致「這是第一次 verify」這個條件在現有程式流程下幾乎不可能與 `Op::Fix` 同時成立。這表示如果真的照我原案實作,這段邏輯很可能是死代碼,不會按預期觸發。

相較之下,GPT 的 AC1 抓到了一個我完全沒碰到的真實缺口（`Criterion.verification` 在 markdown fallback 下為空字串,review.rs:172）,这一点上 GPT 的研究覆蓋面比我廣。但 GPT 的 AC2/AC3 又把範圍拉得太大,偏離了任務要求的「只建議能在現有架構內完成的小修改」。

整體而言：**我的提案在「可執行性、範圍控制、不互相阻塞」上比較強,但正確性不是全面領先——GPT 多抓到一個真洞,我自己也有一個需要修正的設計錯誤。**最佳方案不是整體採用其中一案,而是像上面「可組合」部分那樣各取所長：拿我的執行紀律 + GPT 的 AC1 證據完整性判斷 + 兩案共同收斂的 secrets/eval 方向,砍掉 GPT 的 AC2/AC3 大改和我的項目5。
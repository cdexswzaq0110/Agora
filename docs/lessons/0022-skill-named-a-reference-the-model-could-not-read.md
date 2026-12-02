# 0022 — skill 叫模型去讀 `references/…`，但那個檔案只在 Agora 的執行檔裡

- **Date**: 2026-12-02
- **Grade**: 已確認（程式與檔案對照；修正後由測試確認）

## 發生了什麼

用 Agora 的方案工作坊讓 Claude 和 Codex 對照三個參考專案檢查 Agora。Claude 發現 `se-quality-review/SKILL.md` 第 3 步寫：

> 使用 `references/smell-baseline.md` 校準常見 smell

但 `skills.rs::inject` 只把 SKILL.md 本體放進提示詞，參考資料一律標 `references_omitted`。`harness/se/` 是用 rust-embed 編進 Agora 執行檔的；使用者的工作區裡沒有這個檔案。所以品質審查者被要求讀一個物理上讀不到的檔案，而且沒有任何紀錄提醒這件事。

往下查，不只品質審查：5 個核心 skill 的本體都點名了自己的參考資料。

| skill | 點名的參考資料 |
|---|---|
| se-quality-review | `references/smell-baseline.md` |
| se-spec-review | `references/two-axis-review.md` |
| se-debug | `references/v1-debug.md` |
| se-minimal-implementation | `references/minimal-change.md` |
| se-feasibility | `references/v1-feasibility.md` |

## 證據

- `grep -o "references/[A-Za-z0-9_.-]*" harness/se/se-*/SKILL.md`
- 修正前的收據：`references_omitted: true`，而且沒有任何參考資料內容進入提示詞。

## 規則

- **方法裡提到的東西，執行環境就要真的提供**。skill 本體點名的 `references/<檔案>`，和本體一起注入：
  - 每份最多 2,500 字（`MAX_REFERENCE_CHARS`），超過標「已截斷」。
  - 只注入本體點名的，沒點名的照舊省略，保持漸進載入。
  - 收據記錄實際送了哪些（`references_injected`）；只有還有沒送的，`references_omitted` 才是 true。
- 測試：`a_reference_the_skill_names_is_sent_with_it`。
- 更一般的檢查：把 harness 交給另一個執行環境（CLI、容器、子行程）之前，先列出方法文件引用的每一個路徑，確認在那個環境讀得到。

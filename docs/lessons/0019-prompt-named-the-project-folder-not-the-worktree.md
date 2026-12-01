# 0019 — 提示詞寫的是程式庫資料夾，不是 worktree

- **Date**: 2026-12-01
- **Grade**: 已確認（修正 [lessons/0018](0018-read-only-codex-reviewer-had-no-windows-sandbox.md) 後的第二次真實執行）

## 發生了什麼

修好 0018 之後重跑同一題「小修改」：Codex 審查者這次真的能執行指令了，卻還是兩輪都判「核心功能未實作」，最後一輪寫：「修改只存在於執行者所用的 Agora worktree……不代表 `D:\agora-demo\codex-check2` 已具備功能」，結論是「修改位於錯誤工作樹」。

原因：`prompts::build` 每一輪都寫 `專案：<名稱>（工作目錄：<程式庫路徑>）`。隔離開啟時，CLI 實際是在 worktree 裡執行（`-C`／`current_dir` 都對），但提示詞指名的是原本的程式庫資料夾。Claude 照實際所在位置做事；Codex 照提示詞的路徑去讀原資料夾，那裡在按「套用」前當然沒有改動。

## 證據

- 第一輪審查：「目前位於 `main`、HEAD 為 `c3d85f3`，`git status` 均無變更」：這是原資料夾，不是 worktree（worktree 在分支 `agora/s-…`）。
- 第二輪審查執行了 `git worktree list`，看到改動在 worktree，仍判定「未交付至指定專案」。
- 同一個 worktree，隱藏驗收 7/7 通過，驗證指令兩次都通過。

## 規則

- `PromptContext.workdir` 一律傳實際執行的資料夾（`Runner::cwd()`）；`prompts::workdir_line` 在隔離時寫 worktree，並說明原資料夾在套用前不會有改動。測試：`workdir_line_names_the_worktree_when_isolated`。
- 提示詞裡的每一個路徑，都要和 CLI 實際的工作目錄一致；隔離功能要用「另一家模型當審查者」的真實執行驗證，不能只看實作者成功。

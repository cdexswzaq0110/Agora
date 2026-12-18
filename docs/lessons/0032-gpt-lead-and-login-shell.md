# 0032 · GPT 主責重跑 BrandRadar：login shell 吃掉 venv，共用 home 的舊套件掩蓋相容問題

2026-12-18 · 已確認（n=1）

同一題 BrandRadar 改用 GPT 主責（需求分析 Codex、架構 Claude、審查 Claude），從同一個 commit `11b8dbb` 開始，全程在 VS Code 擴充裡點擊操作，人只按了一次「核准並實作」。數字與原始資料在 `eval/results/brandradar-1218/`（`gpt-lead.md`）。

| | GPT 主責 | Claude 主責（0031） |
|---|---|---|
| 時間 | 12 分 25 秒（文件 4 分 5 秒＋核准 1 分 2 秒＋實作到驗收 7 分 18 秒） | 19 分 38 秒 |
| 模型呼叫 | 5 次（Codex 2、Claude 3） | 9 次 |
| 輸入／輸出 token | 1.71M（快取 88.5%）／52.9k | 3.13M／70.7k |
| 驗收 | 23/25 通過，2 條無法確認 → 證據等級「候選」 | 16/16 → 「推論」 |
| Windows 主機測試 | 70 passed | 37 passed |
| 乾淨容器（pytest 7.2.1） | **22 passed、48 errors** | 37 passed（`requirements.txt` 釘 pytest 8.3.4） |

## 發現 1：驗證指令在容器裡永遠找不到 `python`

三次驗證都是 `sh: 1: python: not found`（exit 127），兩條 AC 因此無法確認。

原因：0031 的修正把 session venv 放進容器的 `PATH`（`docker run -e PATH=…`），但驗證指令用 `sh -lc` 執行。Debian 的 `/etc/profile` 在 login shell 開頭把 `PATH` 重設成 `/usr/local/bin:/usr/bin:/bin:…`，venv 就不見了。執行者的回合不走 login shell，所以他們跑 `python -m pytest` 都成功（48、70 passed），只有 Agora 自己的驗證失敗。

0031 寫的實機測試沒抓到，因為測試自己組了 `sh -c` 參數，沒走正式的 `run_verify_in`。

修正：驗證改用 `sh -c`；實機測試改為呼叫 `run_verify_in`。修正前測試失敗（`verify sees the venv's python: [stderr] …`），修正後通過。

## 發現 2：0031 留下的 `~/.local` 套件掩蓋了相容問題

GPT 主責版本的測試有一個名叫 `setup` 的輔助函式（`tests/test_run.py:23`）。pytest 7 把模組層的 `setup` 當成 nose 風格的 setup 呼叫，48 個測試在收集時就出錯。主機的 pytest 9、容器 home 裡 0031 修訂者用 `pip --user` 裝的 pytest 8.3.4 都不會這樣。

session venv 用 `--system-site-packages` 建立，所以看得到 `~/.local`。執行者在容器裡看到「70 passed」，靠的是上一輪的污染。乾淨映像只有 pytest 7.2.1。

架構師在設計裡寫了「不加 `requirements.txt`，容器裡已有 pytest」，這句話沒錯，但版本沒釘。Claude 主責那份有 `requirements.txt` 釘 pytest 8.3.4，所以兩邊都過。

## 發現 3：盲審者偏好自己家族寫的程式

四份實作匿名後，交給 Claude Opus 5.5 與 gpt-6.3-astra 各審一次。兩邊用同一個資料夾、同一份提示，都是唯讀。

| /40 | Agora GPT 主責 | Claude 單一 | Agora Claude 主責 | Codex 單一 |
|---|---|---|---|---|
| Claude 盲審 | 33 | **34** | 30 | 19 |
| GPT 盲審 | 33 | 32 | **36** | 29.5 |
| 合計 /80 | 66 | 66 | 66 | 48.5 |

- 前三名合計打平。
- Claude 選 Claude 一手寫的那份，GPT 選 Codex 參與最多的那份（架構、2/3 片、修訂）。
- 同一類「改設定後歷史報表錯」的問題，GPT 列 high，Claude 列 low 或沒提。

0031 只用 GPT 盲審得出「Agora 第一」，那個結論要降級為「品質與最強的單一 agent 相當」。

## 規則

- 驗證的實機測試必須走正式的程式路徑，不能自己複製參數。
- 容器裡跑命令不要用 login shell，除非映像的 profile 會保留 `PATH`。
- 共用的 runner home 不能有使用者裝的套件，否則容器測試的結果和乾淨環境不一樣。清掉 `agora-runner-home` 的 `~/.local` 要使用者同意（0031 起仍待決定）。
- 依賴測試框架版本時，要在依賴檔裡釘版本，「環境裡已經有」不算。
- 比較不同做法的程式品質時，至少要有兩個不同家族的盲審者，只報合計或兩邊都列。單一家族的審查結論不能當作勝負。

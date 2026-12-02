# 19 · Docker 封裝與網路安全

> 狀態（2026-12-02）：網路安全加強已實作並有測試。**隔離執行**（實作與驗證在容器裡）已實作，並用真模型跑過。整套放進容器的 `Dockerfile`／`compose.yml` 仍是草稿。

## 一、網路安全：誰能連到 Agora

### 既有的防護（0.1 起，見 [08](08-security-model.md)）

| 層 | 做法 |
|---|---|
| 監聽位址 | 預設只聽 `127.0.0.1`；區網要在設定裡手動開 |
| 身分 | 本機（loopback、Host 是 localhost、沒有代理標頭）才算本機；其他裝置一律要配對 |
| 配對碼 | 6 位數、10 分鐘過期、用過就換、10 分鐘內錯 8 次就鎖定、固定時間比對 |
| CSRF | 會改變狀態的請求只收 `application/json`；`Origin` 要和 `Host` 完全一致；`Sec-Fetch-Site: cross-site` 一律拒絕 |
| DNS rebinding | 只有 Host 是 127.0.0.1 或 localhost 才算本機 |
| 權限分級 | 已配對裝置不能改配對、網路、CLI 路徑，也不能把檔案寫進專案 |
| 頁面 | CSP `script-src 'self'`、`frame-ancestors 'none'`；模型輸出先跳脫再轉 Markdown |

### 0.9.2 加強

| 威脅 | 對策 | 程式 | 測試 |
|---|---|---|---|
| 區網監聽 `0.0.0.0`，路由器轉埠或公網 IP 讓外人直接連進來 | **來源 IP 白名單**：只接受 loopback、私有網段（10/8、172.16/12、192.168/16）、Tailscale 的 100.64/10、link-local、IPv6 ULA。其他 IP 在檢查配對之前就回 403 | `auth::peer_allowed`、`lib.rs::guard` | `only_private_and_tailscale_peers_reach_the_lan_listener` |
| 手機遺失，cookie 一年內都有效 | 裝置 **30 天沒使用**就自動失效，要重新配對；設定頁也可以隨時撤銷 | `auth::device_for`、`DEVICE_IDLE_MS` | — |
| 回應被代理或磁碟快取（對話內容、設定） | `/api/*` 一律加 `Cache-Control: no-store`；另加 `X-Frame-Options: DENY` | `lib.rs::guard` | — |
| QR code 顯示舊 IP，手機連到錯的地方 | 偵測到網路改變就丟掉 IP 快取（快取從 30 秒縮短到 10 秒）；頁面每 15 秒、視窗重新聚焦時、網路恢復時檢查，位址改變就重畫 QR；另有「重新偵測網路」按鈕 | `auth::lan_candidates_fresh`、`cache_still_matches`、`web/js/settings.js::checkNetwork` | `a_new_network_address_invalidates_the_cached_list` |

### 建議的使用方式

- **出門在外**：用 Tailscale（`tailscale serve`，HTTPS）。不要把 Agora 的連接埠轉到公網。
- **在家**：區網連線只在需要時打開，用完就關掉。區網是 HTTP，同一個 Wi‑Fi 上的人看得到流量。
- 定期到「設定 → 手機連線」檢查已配對的裝置。

## 二、隔離執行：實作與驗證在 Docker 容器裡（已實作，建議用這個）

「介面留在本機、執行放進容器」：只有**會寫檔、會跑指令**的步驟進容器（實作者與修訂者的 CLI、驗證指令）。分析、設計、唯讀審查、diff、套用都留在本機，桌面版、手機、VS Code、Obsidian 都照舊。

### 為什麼只隔離這一步

worktree 已經把「改到哪些檔案」隔離了。還沒隔離的是實作者執行的指令（`npm install`、跑測試、裝套件）：在本機時它們以你的身分執行，讀得到 `~/.ssh`、瀏覽器資料、其他專案。放進容器後，它們只看得到這個專案的工作區。

### 容器的邊界（`container::Container::run_args`）

| 限制 | 設定 |
|---|---|
| 看得到的檔案 | 只有這個專案的工作區（掛在 `/work`），加上兩個 CLI 登入檔的**複本** |
| 環境變數 | 不帶入任何本機環境變數（付費 API key 本來就進不去） |
| 權限 | `--cap-drop ALL`、`--security-opt no-new-privileges`、非 root（uid 10001） |
| 資源 | `--memory 4g`、`--pids-limit 512` |
| 收尾 | `--rm`；停止或逾時時，`docker rm -f` 移除容器（`container::Cleanup`） |

- 容器本身就是邊界，所以實作者在容器裡不需要逐一確認權限：Claude 用 `bypassPermissions`，Codex 用 `danger-full-access`，只限容器裡面。
- **登入**：每次執行前，只把 `~/.claude/.credentials.json`、`~/.codex/auth.json` 複製到 `%APPDATA%\Agora\runner-home\`。CLI 在容器裡換了新 token，只有在本機檔案這段期間沒變時才寫回（`container::Logins::sync_back`）。`~/.claude`、`~/.codex` 的其他內容不會進容器。
- 計費防護照舊：Claude 的 `apiKeySource` 仍由串流檢查，Codex 的帳號類型仍在本機確認。
- 提示詞的工作目錄改寫成 `/work`，並說明「你在隔離的容器裡」，避免 lesson 0019 寫錯工作目錄的問題。
- **失敗時不退回本機**：Docker 沒開或執行環境沒建立時，那一則直接失敗並寫明原因，不會悄悄改在本機執行。
- 測試與建置快取（`__pycache__`、`.pytest_cache`、`node_modules`……）不會進 diff 和套用（`git::ARTIFACTS`；第一次容器實跑時，pytest 留下的 `.pyc` 差點被套用回去）。

### 執行環境（`docker/runner.Dockerfile`，映像 `agora-runner:1`）

`node:22-bookworm-slim`，加上 git、Python 3、pytest、Claude Code、Codex，使用者是 `agora`（非 root）。Agora 用 `docker build -t agora-runner:1 -` 建立，Dockerfile 從 stdin 送入，**不帶 build context**，所以你磁碟上的檔案不會進映像。

### 使用

1. 打開 Docker Desktop。
2. 設定 →「隔離執行（Docker）」→「建立執行環境」：第一次約 1–3 分鐘，映像約 1.8 GB。
3. 勾選「在 Docker 容器裡執行實作與驗證」。執行環境還沒就緒時，這個開關無法勾選。

### 證據（2026-12-02）

- 在限制條件下實際執行：
  - 容器裡的 Claude 用複製的訂閱登入回答（`apiKeySource: none`），也能用 Bash 在 `/work` 寫檔。
  - 容器裡的 Codex 能連到帳號；當時回報 5 小時額度已用完，所以沒有實際寫檔。
- 開發伺服器完整跑一次「小修改」，隔離執行開啟：
  - 實作者在容器裡修改。
  - `python3 -m pytest` 在容器裡跑，2 passed。
  - 審查在本機，Codex 額度用完，改派 Claude。
  - 結論 approved，證據等級「已確認」。
- 測試：`container::tests`（只掛載工作區與兩個登入資料夾、不帶環境變數、非 root、不帶 build context），以及 `git::tests` 確認快取不進 diff。

### 限制

- 映像只內建 Node 與 Python。其他語言（Rust、Go、Java……）的專案，驗證指令在容器裡會找不到工具，需要另外做一個衍生映像，或關掉隔離執行。
- 容器裡讀不到 git 歷史：worktree 的 `.git` 指向本機路徑。diff 由 Agora 在本機計算，不受影響。
- 容器裡用 `npm install` 裝的 `node_modules` 是 Linux 版本，回到本機執行可能要重裝。這些目錄不會被套用回你的專案。
- 唯讀的審查者仍在本機（它本來就不能寫）。

## 三、整套放進容器（草稿，給常駐伺服器用）

### 為什麼不容易

Agora 的工作方式，是在你的電腦上啟動 `claude`、`codex` 兩個 CLI，去改你的資料夾。放進容器要處理四件事：

| 問題 | 做法 |
|---|---|
| CLI 要登入訂閱帳號 | 在容器裡執行一次 `claude auth login`、`codex login`；登入資料存在具名 volume（`claude-auth`、`codex-auth`），重建映像也不會遺失。**永遠不傳 API key**，Agora 本來就會清除這些變數 |
| 要改的程式在主機上 | 把資料夾掛載到 `/workspace`。容器內的 uid 不同，Dockerfile 預先設定 git `safe.directory` |
| 在容器裡，沒有請求來自 loopback，原本的「本機信任」不成立 | 新增 **管理權杖** `AGORA_ADMIN_TOKEN`（至少 24 字元）。瀏覽器打開 `http://127.0.0.1:4717/#admin=<權杖>`，頁面會用它換成 HttpOnly cookie，並從網址列移除。錯誤嘗試和配對碼共用同一個鎖定機制 |
| 伺服器要聽 `0.0.0.0`，Docker 才能轉發連接埠 | `agora-server --bind 0.0.0.0`（或 `AGORA_BIND`）**沒有設定管理權杖就拒絕啟動**；compose 只把連接埠發布到主機的 `127.0.0.1` |

### 檔案

| 檔案 | 內容 |
|---|---|
| `Dockerfile` | 兩階段建置：`rust:1.85-bookworm` 只編 `agora-server`、`agora-mcp`；執行階段用 `debian:bookworm-slim`，裝 git、Node、Claude Code、Codex；非 root 使用者（uid 10001）；tini；health check 打 `/api/whoami` |
| `compose.yml` | 連接埠只發布到 `127.0.0.1:4717`；`cap_drop: ALL`、`no-new-privileges`、記憶體與行程數上限；四個 volume：資料、workspace、兩個 CLI 登入 |
| `.dockerignore` | 排除 `target/`、`.git/`、`web/local/`（個人擴充）、`.env`、金鑰 |
| `.gitignore` | 加上 `.env`、`/workspace/` |

### 使用（還沒驗證）

```powershell
python -c "import secrets; print('AGORA_ADMIN_TOKEN=' + secrets.token_urlsafe(32))" | Out-File -Encoding ascii .env
```

```powershell
docker compose up -d --build
```

```powershell
docker compose run --rm agora claude auth login
```

```powershell
docker compose run --rm agora codex login
```

最後在瀏覽器打開 `http://127.0.0.1:4717/#admin=<.env 裡的權杖>`。

### 還沒做、要驗證的

- [ ] 在 Linux 上編譯 `agora-server`。Windows 專屬的程式（PowerShell 取網卡、Windows 沙盒）有 `cfg(windows)` 保護，但還沒實際編譯過。
- [ ] 實際建置映像，並在容器裡登入兩個 CLI，跑一次「小修改」。
- [ ] 容器內 Codex 的沙盒：Linux 的 `workspace-write` 依賴 Landlock／seccomp，在預設的 Docker seccomp 下可能需要調整。
- [ ] 隔離工作區（git worktree）放在 `/data/worktrees`；套用時要寫回 `/workspace` 的掛載，需要確認權限。
- [ ] 桌面版的自動更新在容器裡關閉（`AGORA_NO_UPDATE=1`）。容器改用重建映像來更新。

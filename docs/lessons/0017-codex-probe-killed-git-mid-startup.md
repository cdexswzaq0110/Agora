# 0017 — 查額度的 `codex app-server` 會順手升級外掛市集，被我們砍在 git 啟動中途

- **Date**: 2026-11-30
- **Grade**: 已確認

## 發生了什麼

使用者的電腦不定時跳出「git.exe（或 git-remote-https.exe）- 應用程式錯誤：應用程式無法正確啟動 (0xc0000142)」。升級 Git for Windows（2.42 → 2.56.1）沒有用。

用每秒記錄 git 行程與上層程式的監看腳本，找到跳窗那一筆的來源：

`agora-desktop.exe` → `codex.exe app-server` → `git -c safe.bareRepository=explicit ls-remote https://github.com/DietrichGebert/ponytail.git HEAD` → `git-remote-https`

每 5 分鐘一次，正好是 `spawn_background` 的 `refresh_quotas`。原因有兩層：

1. **Codex app-server 一啟動就會在背景執行緒升級所有設定好的 Git 外掛市集**（`~/.codex/config.toml` 的 `[marketplaces.<名稱>]`，`source_type = "git"`）：先 `git ls-remote`，版本不同就 `git clone` 到暫存區再換上。只受 `features.plugins` 控制（codex-rs `core-plugins/src/manager.rs` 的 `maybe_start_plugin_startup_tasks_for_config`，rust-v0.147.0），沒有單獨的開關。
2. **`app_server_call` 拿到 `account/read`、`account/rateLimits/read` 的回應就 `taskkill /T /F` 整棵行程樹**，通常不到兩秒。這時 git 常常正在啟動，行程被砍或主控台在初始化途中消失，Windows 就把它報成 0xc0000142 並跳出系統錯誤視窗。升級也因此永遠做不完（`last_updated` 停在 11-15），下一輪又重來。

## 證據

- 修正前：監看記錄裡 `codex app-server → git ls-remote ponytail` 在 2026-11-30 出現 40 次以上，間隔 5 分鐘的倍數；系統事件記錄（System、事件 26）當天三次 0xc0000142：00:22:46（git-remote-https.exe）、07:09:19、12:06:31（git.exe），12:06:31 那個 `git remote-https` 行程一直卡到手動結束【已確認，實機】。
- 同一個 codex 0.147.0、同樣的 `initialize` → `account/read` → `account/rateLimits/read` 握手，回應後再撐 10 秒：
  - 不帶參數：14:55:36 起出現 `git ls-remote` 與兩次 `git clone …ponytail.git`（上層是這個 app-server）【已確認】；
  - 帶 `-c features.plugins=false`：沒有任何 git 行程，帳號（`chatgpt`／`plus`）與額度照常回傳【已確認】。
- `probe_app_server_skips_plugin_startup_tasks`：確認探測用的參數是 `-c features.plugins=false app-server`。
- 本機在程式修正上線前的處置：`~/.codex/config.toml` 的 `[marketplaces.ponytail]` 改成 `source_type = "local"`、指向複製出來的快照 `~/.codex/marketplaces-local/ponytail`（備份：`config.toml.bak-20261130-ponytail-git`）。之後同樣的握手不再啟動任何 git，`codex plugin list` 仍顯示 `ponytail@ponytail installed, enabled 5.3.3`；代價是 ponytail 不再自動更新【已確認】。

## 規則

- 只為了讀資料而啟動的 CLI 子行程（探測、查額度），要關掉它啟動時的背景工作（外掛同步、自動更新、遙測），只開要用的功能。用命令列的 `-c` 覆寫，**不要改使用者的設定檔**——使用者自己的 Codex 還要用那些外掛。
- 對子行程 `taskkill /T /F` 之前，要想到它可能正在生自己的子行程；砍在對方啟動中途，在 Windows 上會變成使用者看得到的錯誤視窗，而不是安靜地失敗。

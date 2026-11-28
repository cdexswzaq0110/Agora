# 0016 — 連接埠綁不上，不代表已經有另一個 Agora 在跑

- **Date**: 2026-11-28
- **Grade**: 已確認

## 發生了什麼

使用者回報「開啟 .exe 都沒辦法開啟」。工作管理員裡有 3 個 `agora-desktop`（14:16、14:16、14:53 各點了一次），每個都有視窗代碼、標題卻是空的；4717 沒有任何程式在監聽。

桌面程式的寫法是：綁 4717 失敗，就認定「已經有 Agora（桌面或無介面）在跑」，只開一個視窗去連 4717。但這次綁不上的原因是 **Windows 把 4717 保留起來了**：

- `netsh interface ipv4 show excludedportrange protocol=tcp` 列出 `4698 4797`。
- `netsh int ipv4 show dynamicport tcp` 顯示動態範圍是 1024 起、13977 個，Windows 預設是 49152 起。Hyper-V／WSL（`winnat`、`hns`）每次開機都從動態範圍裡保留幾段，所以有時能開、重開機後又不能開。

被保留的連接埠，任何程式都無法綁定（WSAEACCES，Rust 的 `ErrorKind::PermissionDenied`），上面也沒有任何東西在服務。視窗連過去只會是空的；而且沒有單一實例的限制，每點一次就多留一個沒用的程序。

## 證據

- 修正前：上述 3 個程序、4717 沒有監聽、排除範圍包含 4717【已確認，2026-11-28 實機】。
- 修正後（同一台、4717 仍被保留，用暫存資料夾執行）：stderr 印出「連接埠 4717 被 Windows 保留…，改用 47170」；`/api/whoami` 在 47170 回應；第二次開啟的程序立刻結束，只剩一個 `agora-desktop`，視窗標題是「Agora」【已確認】。
- `crates/agora-server/tests/desktop_bind.rs`：空埠照用；被非 Agora 佔用就改用備用埠並說明原因；全部失敗就回報原因；已有 Agora 就沿用；`PermissionDenied` 的訊息點名 Windows 保留【已確認，5 個測試】。

## 規則

- 「綁不上」只是一個觀察，不是「另一個實例在跑」的證據。要判斷有沒有另一個 Agora，**直接問它**：連過去打 `/api/whoami`。
- 綁不上、也沒有 Agora 回應時，改用備用埠（47170，在 Windows 預設與常見的低動態範圍之外；再不行就用任何空埠），並**用通知說明原因與影響**（Tailscale 的對應仍指向原本的埠）。
- 桌面程式要單一實例：再點一次 exe，只叫出原本的視窗，不能留下新的程序。
- 錯誤訊息要分辨「被佔用」與「被 Windows 保留」，並寫出確認用的指令；排解步驟見 [TROUBLESHOOTING](../TROUBLESHOOTING.md)。

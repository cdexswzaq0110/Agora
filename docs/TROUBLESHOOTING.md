# 疑難排解

## Agora 打不開，或視窗一片空白

**症狀**：點 `agora-desktop.exe` 沒有反應，或者視窗打開了卻什麼都沒有；工作管理員裡可能有好幾個 `agora-desktop`。

**最常見的原因：Windows 把 Agora 的連接埠保留起來了。** Hyper-V、WSL、Docker 會在每次開機時，從系統的「動態連接埠範圍」裡保留幾段連接埠。被保留的連接埠，任何程式都無法使用。Agora 預設用 4717；剛好被保留時，伺服器就起不來。所以有時候能開、重開機後又不能開。

確認方式（一般的 PowerShell 就可以）：

```powershell
netsh interface ipv4 show excludedportrange protocol=tcp
netsh int ipv4 show dynamicport tcp
```

第一個指令列出被保留的範圍。如果有一段包含 4717（例如 `4698 4797`），就是這個原因。第二個指令如果顯示起點是 1024 之類的低數字，代表動態範圍被改過；Windows 預設是從 49152 開始。

**Agora 自己會怎麼處理**（2026-11-28 起的版本）：

- 4717 不能用、而且上面沒有 Agora 在跑時，自動改用 47170（再不行就用任何空的連接埠），並跳通知說明原因。這次照常可用。
- 只會有一個 Agora：再點一次 exe，只會把原本的視窗叫出來。
- 例外：手機透過 Tailscale 的連線設定是指向 4717 的，改用其他連接埠期間會連不上。

**根治方式**（需要以系統管理員身分執行 PowerShell，執行後重新開機）。把動態連接埠範圍改回 Windows 的預設值：

```powershell
netsh int ipv4 set dynamic tcp start=49152 num=16384
netsh int ipv6 set dynamic tcp start=49152 num=16384
```

改回預設後，保留的範圍會落在 49152 以上，不會再碰到 4717。若當初是某個軟體刻意把範圍改低的，改回後那個軟體可能需要重新設定；不確定的話，先用上面的確認指令記下目前的值。

只想暫時解決、不改設定的話：以系統管理員身分執行 `net stop winnat`，再執行 `net start winnat`，然後重新打開 Agora。這會讓系統重新挑選保留範圍；下次開機仍可能再撞到。

## 區網（LAN）連線打不開

LAN 用的是 `lan_port`（預設 4718），一樣可能被 Windows 保留。錯誤訊息會寫出原因。可以照上面的方式根治，或在資料夾 `%APPDATA%\Agora\settings.json` 把 `lan_port` 改成例如 47180。

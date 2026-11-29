//! 自動更新（v0.7）：每次開啟 Agora 都是最新版。
//!
//! - 檢查時機：啟動後、再次開啟（點 exe 或系統匣「開啟 Agora」，距上次檢查超過 10 分鐘）、
//!   在系統匣常駐時每 6 小時，以及系統匣「檢查更新」。
//! - 來源：GitHub Releases 最新版的 `latest.json`（`scripts/release.py` 產生）。安裝檔要用
//!   內建的公鑰驗過簽章才會執行，所以換掉網址也裝不進未簽章的程式。
//! - 不中斷工作：有專案正在進行、技術情報正在整理、助理正在回答時先不重啟，等它們結束。
//!   等核准的專案不算——重啟後照樣可以核准。背景定期檢查只在視窗收進系統匣時才安裝，
//!   不會在你正在用的時候突然重開。
//! - 安裝：NSIS 被動模式（只顯示進度條），裝完自動重新開啟；重開後通知「已更新到 x.y.z」。
//! - 每一步寫進資料夾的 `update.log`，方便查「為什麼沒更新」。
//! - `AGORA_NO_UPDATE=1` 關閉；`AGORA_UPDATE_URL` 改用別的 `latest.json`（自架鏡像、測試）。
//!   開發版（debug build）預設不檢查，免得把 `cargo run` 的程式換成安裝版。

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use agora_core::Engine;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::UpdaterExt;

const PERIOD: Duration = Duration::from_secs(6 * 3600);
const REOPEN_GAP_SECS: u64 = 600;
const BUSY_POLL: Duration = Duration::from_secs(30);
const LOG_MAX_BYTES: u64 = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Startup,
    Reopened,
    Periodic,
    Manual,
}

impl Why {
    fn label(self) -> &'static str {
        match self {
            Why::Startup => "啟動",
            Why::Reopened => "再次開啟",
            Why::Periodic => "定期",
            Why::Manual => "手動",
        }
    }
}

pub struct AutoUpdate {
    engine: Option<Arc<Engine>>,
    root: PathBuf,
    checking: AtomicBool,
    last_check: AtomicU64,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Off with `AGORA_NO_UPDATE=1`; off in debug builds unless `AGORA_UPDATE_URL` points somewhere.
pub fn enabled() -> bool {
    if std::env::var_os("AGORA_NO_UPDATE").is_some_and(|v| v != "0" && !v.is_empty()) {
        return false;
    }
    !cfg!(debug_assertions) || std::env::var_os("AGORA_UPDATE_URL").is_some()
}

impl AutoUpdate {
    pub fn new(engine: Option<Arc<Engine>>, root: PathBuf) -> Self {
        Self { engine, root, checking: AtomicBool::new(false), last_check: AtomicU64::new(0) }
    }

    fn log(&self, line: &str) {
        let path = self.root.join("update.log");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_MAX_BYTES) {
            let _ = std::fs::rename(&path, self.root.join("update.old.log"));
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{} {line}", now_secs());
        }
    }

    /// After an update the installer reopens Agora: say which version is now running.
    fn announce_if_updated(&self, app: &AppHandle) {
        let current = app.package_info().version.to_string();
        let marker = self.root.join("last-version.txt");
        let previous = std::fs::read_to_string(&marker).ok().map(|s| s.trim().to_string());
        if previous.as_deref() != Some(current.as_str()) {
            let _ = std::fs::write(&marker, &current);
            if let Some(prev) = previous.filter(|p| !p.is_empty()) {
                self.log(&format!("已從 {prev} 更新到 {current}"));
                let _ = app.notification().builder().title(format!("Agora 已更新到 {current}")).body(format!("原本是 {prev}。這次的變更請看 GitHub Releases。")).show();
            }
        }
    }
}

fn notify(app: &AppHandle, title: impl Into<String>, body: impl Into<String>) {
    let _ = app.notification().builder().title(title.into()).body(body.into()).show();
}

fn main_window_visible(app: &AppHandle) -> bool {
    app.get_webview_window("main").and_then(|w| w.is_visible().ok()).unwrap_or(false)
}

/// Call once from setup: announces a finished update, then checks now and every 6 hours.
pub fn start(app: &AppHandle) {
    let Some(state) = app.try_state::<Arc<AutoUpdate>>() else { return };
    state.announce_if_updated(app);
    if !enabled() {
        state.log("自動更新已關閉（AGORA_NO_UPDATE 或開發版）");
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // Let the server come up and the window paint before touching the network.
        tokio::time::sleep(Duration::from_secs(5)).await;
        check(&app, Why::Startup);
        loop {
            tokio::time::sleep(PERIOD).await;
            check(&app, Why::Periodic);
        }
    });
}

/// Opening Agora again while it runs in the tray counts as "opening": check if it has been a while.
pub fn on_reopen(app: &AppHandle) {
    let Some(state) = app.try_state::<Arc<AutoUpdate>>() else { return };
    if enabled() && now_secs().saturating_sub(state.last_check.load(Ordering::SeqCst)) > REOPEN_GAP_SECS {
        check(app, Why::Reopened);
    }
}

pub fn check(app: &AppHandle, why: Why) {
    let Some(state) = app.try_state::<Arc<AutoUpdate>>().map(|s| s.inner().clone()) else { return };
    if why == Why::Manual && !enabled() {
        notify(app, "Agora 自動更新已關閉", "環境變數 AGORA_NO_UPDATE 關閉了更新，或這是開發版。");
        return;
    }
    if state.checking.swap(true, Ordering::SeqCst) {
        if why == Why::Manual {
            notify(app, "Agora 正在檢查更新", "請稍候，有新版會自動處理。");
        }
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        state.last_check.store(now_secs(), Ordering::SeqCst);
        if let Err(e) = run(&app, &state, why).await {
            state.log(&format!("[{}] 失敗：{e:#}", why.label()));
            if why == Why::Manual {
                notify(&app, "Agora 檢查更新失敗", format!("{e}"));
            }
        }
        state.checking.store(false, Ordering::SeqCst);
    });
}

async fn run(app: &AppHandle, state: &AutoUpdate, why: Why) -> anyhow::Result<()> {
    let updater = match std::env::var("AGORA_UPDATE_URL") {
        Ok(url) if !url.trim().is_empty() => app.updater_builder().endpoints(vec![url.trim().parse()?])?.build()?,
        _ => app.updater()?,
    };
    let current = app.package_info().version.to_string();
    let Some(update) = updater.check().await? else {
        state.log(&format!("[{}] 已是最新版 {current}", why.label()));
        if why == Why::Manual {
            notify(app, "Agora 已是最新版", format!("目前版本 {current}"));
        }
        return Ok(());
    };
    let version = update.version.clone();
    state.log(&format!("[{}] 有新版 {version}（目前 {current}），下載中", why.label()));
    if why == Why::Manual {
        notify(app, format!("Agora {version} 下載中"), "下載完會自動安裝並重新開啟。");
    }
    // The signature is checked against the embedded public key during download.
    let bytes = update.download(|_, _| {}, || {}).await?;
    state.log(&format!("[{}] {version} 下載完成並通過簽章驗證（{} bytes）", why.label(), bytes.len()));

    // Never interrupt work; a background check also waits until the window is in the tray.
    let mut told = false;
    loop {
        let busy = match &state.engine {
            Some(e) => e.busy().await,
            None => None,
        };
        let in_use = why == Why::Periodic && main_window_visible(app);
        match (busy, in_use) {
            (None, false) => break,
            (reason, _) => {
                if !told {
                    let wait = reason.unwrap_or("視窗正在使用");
                    state.log(&format!("[{}] {wait}，等結束再安裝 {version}", why.label()));
                    if why != Why::Periodic {
                        notify(app, format!("Agora {version} 已下載"), format!("{wait}，結束後會自動更新並重新開啟。"));
                    }
                    told = true;
                }
                tokio::time::sleep(BUSY_POLL).await;
            }
        }
    }
    state.log(&format!("[{}] 安裝 {version}，完成後自動重新開啟", why.label()));
    notify(app, format!("Agora 正在更新到 {version}"), "完成後會自動重新開啟，專案與紀錄都會保留。");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    // Runs the installer and exits this process; the installer reopens Agora when it is done.
    update.install(bytes)?;
    Ok(())
}

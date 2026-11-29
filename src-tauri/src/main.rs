//! Agora desktop (Tauri). The window is a thin shell around the embedded HTTP server, so the
//! desktop, a browser and a paired phone all run the same UI against the same engine.
//!
//! - Closing the main window hides it to the tray: paired phones and running sessions keep
//!   working. Quit from the tray menu.
//! - The always-on-top usage widget (tray → 用量小工具) shows the HP bars.
//! - A native notification fires when a session finishes while the window is not focused.
//!
//! - One instance only: opening the exe again brings the existing window back.
//! - Auto-update (v0.7, `update.rs`): every opening runs the latest release, without
//!   interrupting a running session.
//! - If the configured port cannot be bound and no Agora answers there (Windows reserves port
//!   ranges for Hyper-V / WSL at boot), the server moves to another port and says why.
//!
//! The pages are loaded from `http://127.0.0.1:<port>` with no Tauri IPC exposed to them.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod update;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use agora_core::{Engine, Event, Status, Store};
use agora_server::{bind_desktop, serve, spawn_background, AppState, DesktopBind, FALLBACK_PORT};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::broadcast::error::RecvError;

static HIDE_HINT_SHOWN: AtomicBool = AtomicBool::new(false);

/// The URL the window loads (known after setup binds the server).
struct Base(String);

fn base_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

fn open_main(app: &AppHandle, base: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    let Ok(url) = format!("{base}/?shell=desktop").parse() else { return };
    let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
        .title("Agora")
        .inner_size(1320.0, 880.0)
        .min_inner_size(400.0, 600.0)
        .build();
}

fn toggle_widget(app: &AppHandle, base: &str) {
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.close();
        return;
    }
    let Ok(url) = format!("{base}/widget").parse() else { return };
    let _ = WebviewWindowBuilder::new(app, "widget", WebviewUrl::External(url))
        .title("Agora 用量")
        .inner_size(340.0, 176.0)
        .min_inner_size(260.0, 120.0)
        .always_on_top(true)
        .skip_taskbar(true)
        .build();
}

fn open_in_browser(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn notify_on_finish(app: AppHandle, engine: Arc<Engine>) {
    let mut rx = engine.subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            let focused = || app.get_webview_window("main").and_then(|w| w.is_focused().ok()).unwrap_or(false);
            match rx.recv().await {
                Ok(Event::Status { title, status, error, .. }) if status != Status::Running => {
                    if focused() {
                        continue;
                    }
                    let body = match status {
                        Status::Done => format!("完成：{title}"),
                        Status::Failed => format!("失敗：{title}{}", error.map(|e| format!("（{e}）")).unwrap_or_default()),
                        Status::Cancelled => format!("已取消：{title}"),
                        Status::AwaitingApproval => format!("方案已整理好，等你核准：{title}"),
                        Status::Running => continue,
                    };
                    let _ = app.notification().builder().title("Agora").body(body).show();
                }
                Ok(Event::Digest { status, date, .. }) if status == "done" => {
                    let _ = app.notification().builder().title("Agora · 每日技術情報").body(format!("{date} 的技術情報已整理好")).show();
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            }
        }
    });
}

fn build_tray(app: &tauri::App, base: String) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "開啟 Agora", true, None::<&str>)?;
    let digest = MenuItem::with_id(app, "digest", "今日技術情報", true, None::<&str>)?;
    let widget = MenuItem::with_id(app, "widget", "用量小工具（置頂）", true, None::<&str>)?;
    let browser = MenuItem::with_id(app, "browser", "在瀏覽器開啟", true, None::<&str>)?;
    let version = app.package_info().version.to_string();
    let check = MenuItem::with_id(app, "update", format!("檢查更新（目前 {version}）"), true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "結束 Agora", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &digest, &widget, &browser, &check, &sep, &quit])?;
    let mut tray = TrayIconBuilder::with_id("agora").tooltip("Agora — 多模型協作平台").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    let menu_base = base.clone();
    tray.on_menu_event(move |app, event| match event.id.as_ref() {
        "open" => {
            open_main(app, &menu_base);
            update::on_reopen(app);
        }
        "digest" => {
            open_main(app, &menu_base);
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.eval("location.hash = '#/digest'");
            }
        }
        "widget" => toggle_widget(app, &menu_base),
        "browser" => open_in_browser(&format!("{menu_base}/")),
        "update" => update::check(app, update::Why::Manual),
        "quit" => app.exit(0),
        _ => {}
    })
    .on_tray_icon_event(move |tray, event| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
            open_main(tray.app_handle(), &base);
            update::on_reopen(tray.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        // Must be the first plugin: a second launch hands over to the running instance and exits
        // (before this, every click on the exe left another windowless process behind).
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(base) = app.try_state::<Base>() {
                open_main(app, &base.0);
            }
            update::on_reopen(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let root = Store::default_root();
            let store = Store::open(root.clone())?;
            let engine = Engine::new(store)?;
            let configured = engine.settings().port;
            // Only an Agora that serves its own engine has sessions a restart could interrupt.
            let mut serving: Option<Arc<Engine>> = None;
            // Bind synchronously so the window never races the server. A refused bind is not proof
            // that another Agora is serving — Windows may have reserved the port — so ask it first.
            let port = match bind_desktop(configured, &[FALLBACK_PORT, 0]) {
                DesktopBind::Own { listener, port, moved } => {
                    listener.set_nonblocking(true)?;
                    let state = AppState::new(engine.clone(), port);
                    tauri::async_runtime::spawn(async move {
                        spawn_background(state.engine.clone());
                        match tokio::net::TcpListener::from_std(listener) {
                            Ok(l) => {
                                if let Err(e) = serve(state, l).await {
                                    eprintln!("Agora 伺服器停止：{e:#}");
                                }
                            }
                            Err(e) => eprintln!("Agora 無法啟動伺服器：{e}"),
                        }
                    });
                    serving = Some(engine.clone());
                    notify_on_finish(app.handle().clone(), engine);
                    if let Some(why) = moved {
                        eprintln!("{why}，改用 {port}");
                        let _ = app
                            .notification()
                            .builder()
                            .title(format!("Agora 改用連接埠 {port}"))
                            .body(format!("{why}。這次照常可用；手機（Tailscale）的連線仍指向 {configured}，要恢復請看 Agora 的 docs/TROUBLESHOOTING.md。"))
                            .show();
                    }
                    port
                }
                DesktopBind::Existing { port } => port,
                DesktopBind::Failed { reason } => {
                    eprintln!("Agora 無法啟動伺服器：{reason}");
                    let _ = app
                        .notification()
                        .builder()
                        .title("Agora 無法啟動")
                        .body(format!("{reason}，備用的連接埠也都無法使用。請看 Agora 的 docs/TROUBLESHOOTING.md。"))
                        .show();
                    configured
                }
            };
            let base = base_url(port);
            app.manage(Base(base.clone()));
            open_main(app.handle(), &base);
            build_tray(app, base)?;
            app.manage(Arc::new(update::AutoUpdate::new(serving, root)));
            update::start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                if !HIDE_HINT_SHOWN.swap(true, Ordering::SeqCst) {
                    let _ = window
                        .app_handle()
                        .notification()
                        .builder()
                        .title("Agora 仍在系統匣執行")
                        .body("手機連線與進行中的專案不會中斷。要完全結束請在系統匣選「結束 Agora」。")
                        .show();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Agora 無法啟動");
}

//! Headless Agora: the same server the desktop app embeds, for running without a window
//! (e.g. on an always-on PC you reach from your phone).
//!
//! ```text
//! agora-server [--port 4717] [--lan] [--demo] [--data <dir>] [--bind <address>]
//! ```
//!
//! `--bind 0.0.0.0` is for containers (Docker publishes the port to the host): it needs
//! `AGORA_ADMIN_TOKEN`, because from inside a container no request is from loopback.

use agora_core::{Engine, Store};
use agora_server::{serve, spawn_background, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut port: Option<u16> = None;
    let mut lan = false;
    let mut data: Option<String> = None;
    let mut bind = std::env::var("AGORA_BIND").unwrap_or_else(|_| "127.0.0.1".into());
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|p| p.parse().ok()),
            "--lan" => lan = true,
            "--demo" => std::env::set_var("AGORA_DEMO", "1"),
            "--data" => data = args.next(),
            "--bind" => bind = args.next().unwrap_or_else(|| "127.0.0.1".into()),
            "-h" | "--help" => {
                println!("agora-server [--port 4717] [--lan] [--demo] [--data <dir>] [--bind <address>]");
                return Ok(());
            }
            other => anyhow::bail!("未知參數：{other}（--help 查看用法）"),
        }
    }
    let all_interfaces = bind.parse::<std::net::IpAddr>().map_err(|_| anyhow::anyhow!("--bind 需要 IP 位址：{bind}"))?;
    if !all_interfaces.is_loopback() && agora_server::auth::admin_token().is_none() {
        anyhow::bail!("--bind {bind} 會讓 Agora 接受其他機器的連線：請先設定 AGORA_ADMIN_TOKEN（至少 24 個字元）");
    }
    let store = Store::open(data.map(Into::into).unwrap_or_else(Store::default_root))?;
    let engine = Engine::new(store)?;
    if lan {
        engine.update_settings(|s| s.lan_enabled = true)?;
    }
    let port = port.unwrap_or(engine.settings().port);
    let listener = tokio::net::TcpListener::bind((all_interfaces, port)).await?;
    // A short-lived native agent can request an OS-assigned loopback port.
    let port = listener.local_addr()?.port();
    let state = AppState::new(engine.clone(), port);
    let (code, _) = state.pairing.current();
    println!("Agora {} — http://{bind}:{port}/", agora_core::VERSION);
    if !all_interfaces.is_loopback() {
        println!("管理：在瀏覽器打開 http://127.0.0.1:{port}/#admin=<AGORA_ADMIN_TOKEN>");
    }
    println!("資料夾：{}", engine.store().root().display());
    println!("手機配對碼：{code}（10 分鐘內有效，也可在網頁「設定」查看）");
    spawn_background(engine);
    serve(state, listener).await
}

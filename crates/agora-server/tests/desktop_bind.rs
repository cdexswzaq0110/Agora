//! The desktop app's port choice (2026-11-28: a port Windows reserved for Hyper-V / WSL refused
//! every bind, the app took that as "another Agora is running", and opened an empty window).

use agora_core::provider::{mock::MockProvider, Provider};
use agora_core::{random_hex, Engine, Family, Store};
use agora_server::{agora_answers, bind_desktop, port_problem, router, AppState, DesktopBind};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
}

#[test]
fn a_free_port_is_used_as_configured() {
    let port = free_port();
    match bind_desktop(port, &[0]) {
        DesktopBind::Own { port: got, moved, .. } => {
            assert_eq!(got, port);
            assert!(moved.is_none());
        }
        other => panic!("expected Own, got {other:?}"),
    }
}

#[test]
fn a_port_held_by_something_that_is_not_agora_moves_to_a_fallback_and_says_why() {
    // A listener that accepts but never answers HTTP: like a reserved port, it is not an Agora.
    let squatter = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = squatter.local_addr().unwrap().port();
    assert!(!agora_answers(port));
    match bind_desktop(port, &[port, 0]) {
        DesktopBind::Own { port: got, moved, .. } => {
            assert_ne!(got, port, "must not reuse the refused port");
            let why = moved.expect("the move must be explained");
            assert!(why.contains(&port.to_string()), "{why}");
        }
        other => panic!("expected a fallback, got {other:?}"),
    }
    drop(squatter);
}

#[test]
fn when_every_port_is_refused_it_fails_with_the_reason_instead_of_pretending() {
    let squatter = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = squatter.local_addr().unwrap().port();
    match bind_desktop(port, &[port]) {
        DesktopBind::Failed { reason } => assert!(reason.contains(&port.to_string()), "{reason}"),
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn the_reason_names_a_windows_reservation_for_access_denied() {
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(port_problem(&denied).contains("Windows 保留"));
    let in_use = std::io::Error::from(std::io::ErrorKind::AddrInUse);
    assert!(port_problem(&in_use).contains("佔用"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_running_agora_on_the_port_is_reused_not_duplicated() {
    let dir = std::env::temp_dir().join(format!("agora-bind-{}", random_hex(4)));
    let providers: Vec<Arc<dyn Provider>> = vec![Arc::new(MockProvider::new("mock-claude", Family::Claude))];
    let engine = Engine::with_providers(Store::open(dir).unwrap(), providers).unwrap();
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = router(AppState::new(engine, port));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await;
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    let result = tokio::task::spawn_blocking(move || (agora_answers(port), bind_desktop(port, &[0])))
        .await
        .unwrap();
    assert!(result.0, "the probe must recognise a real Agora");
    match result.1 {
        DesktopBind::Existing { port: got } => assert_eq!(got, port),
        other => panic!("expected Existing, got {other:?}"),
    }
}

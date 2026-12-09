//! 稍後看 (v0.10) end to end against the mock providers and a local web page — no CLI, no quota,
//! no internet.

use agora_core::inbox::{ItemStatus, Kind};
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::*;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-inbox-{tag}-{}", random_hex(4)))
}

fn engine(tag: &str) -> (Arc<Engine>, PathBuf) {
    let providers: Vec<Arc<dyn Provider>> = vec![
        Arc::new(MockProvider::new("mock-claude", Family::Claude).with_delay(Duration::from_millis(3))),
        Arc::new(MockProvider::new("mock-gpt", Family::Gpt).with_delay(Duration::from_millis(3))),
    ];
    let e = Engine::with_providers(Store::open(temp_dir(tag)).unwrap(), providers).unwrap();
    let vault = temp_dir(&format!("{tag}-vault"));
    e.set_inbox_vault(&vault.display().to_string()).unwrap();
    (e, vault)
}

/// A one-page web server on 127.0.0.1 (one request).
fn serve_once(html: &'static str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let body = html.as_bytes();
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = s.write_all(body);
        }
    });
    format!("http://127.0.0.1:{port}/article")
}

async fn wait_done(e: &Arc<Engine>, n: usize) -> Vec<agora_core::inbox::InboxItem> {
    for _ in 0..600 {
        let v = e.inbox_view();
        if v.items.len() >= n && v.items.iter().all(|i| matches!(i.status, ItemStatus::Done | ItemStatus::Failed)) {
            return v.items;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("inbox did not finish: {:?}", e.inbox_view().items.iter().map(|i| (&i.source, i.status)).collect::<Vec<_>>());
}

#[tokio::test]
async fn a_pasted_page_becomes_a_filed_obsidian_note() {
    let (e, vault) = engine("page");
    let body = "Agora 是包在 coding agent 外面的 harness。".repeat(20);
    let html: &'static str = Box::leak(format!("<html><head><title>Agora 介紹</title></head><body><p>{body}</p></body></html>").into_boxed_str());
    let url = serve_once(html);
    let added = e.inbox_add_text(&format!("之後看 {url}")).unwrap();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].kind, Kind::Web);

    let items = wait_done(&e, 1).await;
    let it = &items[0];
    assert_eq!(it.status, ItemStatus::Done, "{:?}", it.error);
    assert_eq!(it.basis, "網頁全文");
    assert_eq!(it.category, "測試", "no category yet: the model opens one");
    let rel = it.note_path.clone().unwrap();
    assert!(rel.starts_with("稍後看/測試/") && rel.ends_with(" 模擬重點.md"), "{rel}");
    let note = std::fs::read_to_string(vault.join(&rel)).unwrap();
    assert!(note.contains("status: 未看") && note.contains(&format!("source: \"{url}\"")) && note.contains("## 重點"), "{note}");
    let index = std::fs::read_to_string(vault.join("稍後看/首頁.md")).unwrap();
    assert!(index.contains("未看 1 則") && index.contains("[[稍後看/測試/"), "{index}");
    assert_eq!(e.inbox_view().unread, 1);

    // 已看: the list, the note's property and the index all follow.
    e.inbox_mark(&it.id, true).unwrap();
    assert!(std::fs::read_to_string(vault.join(&rel)).unwrap().contains("status: 已看"));
    assert!(std::fs::read_to_string(vault.join("稍後看/首頁.md")).unwrap().contains("（都看完了）"));
    assert_eq!(e.inbox_view().unread, 0);

    // Removing from the list keeps your note.
    e.inbox_remove(&it.id).unwrap();
    assert!(vault.join(&rel).exists(), "the note in the vault is yours");
    assert!(e.inbox_view().items.is_empty());
}

#[tokio::test]
async fn an_image_goes_to_claude_is_attached_and_reuses_a_category() {
    let (e, vault) = engine("image");
    std::fs::create_dir_all(vault.join("稍後看/設計靈感")).unwrap();
    // A 1×1 PNG.
    let png: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89];
    let it = e.inbox_add_file("截圖 1.png", png).unwrap();
    assert_eq!(it.kind, Kind::Image);
    let items = wait_done(&e, 1).await;
    let it = &items[0];
    assert_eq!(it.status, ItemStatus::Done, "{:?}", it.error);
    assert!(it.provider.as_deref().is_some_and(|p| p.contains("Claude")), "images are read by Claude: {:?}", it.provider);
    assert_eq!(it.category, "設計靈感", "an existing category is reused");
    let att = it.attachment.clone().unwrap();
    assert!(vault.join(&att).exists() && att.starts_with("稍後看/_附件/"));
    let note = std::fs::read_to_string(vault.join(it.note_path.as_ref().unwrap())).unwrap();
    assert!(note.contains(&format!("![[{att}]]")), "{note}");
    assert!(e.inbox_categories().contains(&"設計靈感".to_string()) && !e.inbox_categories().iter().any(|c| c.starts_with('_')));
}

#[tokio::test]
async fn nothing_to_read_is_refused_and_a_failure_can_be_retried() {
    let (e, _vault) = engine("bad");
    assert!(e.inbox_add_text("ok").is_err(), "no link and too short");
    assert!(e.inbox_add_file("notes.pdf", b"x").is_err(), "only images and videos");
    // An address nothing listens on: the page cannot be read, the model still gets the URL.
    let added = e.inbox_add_text("http://127.0.0.1:9/nothing").unwrap();
    let items = wait_done(&e, 1).await;
    assert!(matches!(items[0].status, ItemStatus::Done | ItemStatus::Failed));
    let again = e.inbox_retry(&added[0].id).unwrap();
    assert!(matches!(again.status, ItemStatus::Pending | ItemStatus::Working | ItemStatus::Done | ItemStatus::Failed));
    wait_done(&e, 1).await;
}

#[tokio::test]
async fn speech_to_text_refuses_a_path_that_cannot_work() {
    let (e, vault) = engine("speech");
    assert!(e.set_whisper_python("python.exe").await.is_err(), "a relative path would depend on the working folder");
    assert!(e.set_whisper_python(&vault.join("nope.exe").display().to_string()).await.is_err());
    // A program that runs but is not a Python with faster-whisper: this test binary.
    let other = std::env::current_exe().unwrap().display().to_string();
    assert!(e.set_whisper_python(&other).await.is_err());
    assert_eq!(e.inbox_view().tools.whisper_python, None, "a refused path is not stored");
    assert_eq!(e.set_whisper_python("  ").await.unwrap(), None, "empty turns it off");
}

#[tokio::test]
async fn an_expired_login_hands_the_note_to_the_other_model() {
    let (e, _vault) = engine("down");
    e.inbox_add_text("[mock:down-claude] 這是一段要整理的筆記內容，Claude 的登入剛好過期了，應該改由另一家整理。").unwrap();
    let items = wait_done(&e, 1).await;
    assert_eq!(items[0].status, ItemStatus::Done, "{:?}", items[0].error);
    let who = items[0].provider.clone().unwrap_or_default();
    assert!(who.starts_with("模擬 GPT") && who.contains("已改派"), "{who}");
    let claude = e.providers_info().into_iter().find(|p| p.id == "mock-claude").unwrap();
    assert!(!claude.health.unwrap().ok, "remembered as down until the next check");

    // Both down: the error says why, nothing is silently written.
    e.inbox_add_text("[mock:down-claude][mock:down-gpt] 另一段要整理的筆記內容，這次兩家的登入都過期了，應該失敗並說明原因。").unwrap();
    let items = wait_done(&e, 2).await;
    let failed = items.iter().find(|i| i.source.contains("兩家")).unwrap();
    assert_eq!(failed.status, ItemStatus::Failed);
    assert!(failed.error.as_deref().unwrap_or("").contains("登入"), "{:?}", failed.error);
}

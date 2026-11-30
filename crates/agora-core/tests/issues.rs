//! 議題 → 專案 (v0.9): write an idea down, let Claude and Codex discuss it, turn it into a 專案
//! (完整流程) that carries the discussion's conclusion; 全自動 skips the approval stop; with no
//! verification command the document's 「驗證指令」 is used.

use agora_core::engine::{NewIssue, PromoteIssue};
use agora_core::issues::IssueStatus;
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-issues-{tag}-{}", random_hex(4)))
}

fn engine(tag: &str) -> Arc<Engine> {
    let providers: Vec<Arc<dyn Provider>> = vec![
        Arc::new(MockProvider::new("mock-claude", Family::Claude).with_delay(Duration::from_millis(2))),
        Arc::new(MockProvider::new("mock-gpt", Family::Gpt).with_delay(Duration::from_millis(2))),
    ];
    Engine::with_providers(Store::open(temp_dir(tag)).unwrap(), providers).unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    assert!(std::process::Command::new("git").current_dir(dir).args(args).status().unwrap().success(), "git {args:?}");
}

fn git_repo(tag: &str) -> PathBuf {
    let d = temp_dir(tag);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("README.md"), "# demo\n").unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    git(&d, &["add", "-A"]);
    git(&d, &["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "init"]);
    d
}

async fn finished(e: &Engine, id: &str) -> SessionRecord {
    for _ in 0..2000 {
        let r = e.session(id).await.unwrap();
        if !r.status.is_live() {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("session {id} did not finish");
}

#[tokio::test]
async fn idea_discussion_project_without_stopping() {
    let e = engine("flow");
    let repo = git_repo("flow-repo");
    let p = e.create_project("kb", &repo.display().to_string()).unwrap();

    assert!(e.create_issue(NewIssue { project_id: Some(p.id.clone()), title: None, text: "   ".into() }).is_err());
    let i = e.create_issue(NewIssue { project_id: Some(p.id.clone()), title: None, text: "員工常找不到請假與報帳規定，想要一個能問答的工具".into() }).unwrap();
    assert_eq!(i.status, IssueStatus::Idea);
    assert!(!i.title.is_empty(), "a title from the first words");
    assert_eq!(e.issues(Some(&p.id)).len(), 1);

    // Claude and Codex discuss it (read-only roundtable with a synthesis).
    let d = e.discuss_issue(&i.id).await.unwrap();
    assert_eq!(d.spec.mode, Mode::Roundtable);
    assert_eq!(d.spec.participants.len(), 2);
    assert!(d.spec.prompt.contains("做完長什麼樣"));
    let d = finished(&e, &d.id).await;
    assert_eq!(d.status, Status::Done, "{:?}", d.error);
    assert_eq!(e.issue(&i.id).unwrap().status, IssueStatus::Discussing);

    // Turned into a 專案, 全自動: no approval stop, the conclusion travels with it, and with no
    // command given the document's 「驗證指令」 is used.
    let started = e.promote_issue(&i.id, PromoteIssue { verify_command: Some(String::new()), auto_approve: Some(true) }).await.unwrap();
    assert!(started.session.spec.deliver && started.session.spec.auto_approve);
    assert!(started.session.spec.prompt.contains("## 討論結論"), "{}", started.session.spec.prompt);
    assert!(started.notes.iter().any(|n| n.contains("全自動")));
    let r = finished(&e, &started.session.id).await;
    assert_ne!(r.status, Status::AwaitingApproval);
    assert!(r.notes.iter().any(|n| n.text.contains("自動核准")), "approved without waiting");
    assert!(r.notes.iter().any(|n| n.text.contains("改用文件「驗證指令」")), "{:?}", r.notes.iter().map(|n| &n.text).collect::<Vec<_>>());
    assert!(r.plan.as_ref().unwrap().verify_command.is_some());
    let i = e.issue(&i.id).unwrap();
    assert_eq!(i.status, IssueStatus::Promoted);
    assert_eq!(i.project_session.as_deref(), Some(r.id.as_str()));

    // Set aside, back, deleted (its sessions stay).
    assert_eq!(e.set_issue_status(&i.id, IssueStatus::Closed).unwrap().status, IssueStatus::Closed);
    assert!(e.set_issue_status(&i.id, IssueStatus::Promoted).is_err());
    e.delete_issue(&i.id).unwrap();
    assert!(e.issue(&i.id).is_err());
    assert!(e.session(&r.id).await.is_some());
}

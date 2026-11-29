//! 交付流程 (v0.7) end to end against the deterministic mock providers — no CLI, no quota.

use agora_core::engine::GateDecision;
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::quick::{Preset, QuickRequest};
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-deliver-{tag}-{}", random_hex(4)))
}

fn engine(tag: &str) -> Arc<Engine> {
    let providers: Vec<Arc<dyn Provider>> = vec![
        Arc::new(MockProvider::new("mock-claude", Family::Claude).with_delay(Duration::from_millis(3))),
        Arc::new(MockProvider::new("mock-gpt", Family::Gpt).with_delay(Duration::from_millis(3))),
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

fn deliver(repo: &Path, prompt: &str) -> QuickRequest {
    QuickRequest { path: Some(repo.display().to_string()), preset: Some(Preset::Deliver), prompt: prompt.into(), verify_command: Some("echo ok".into()), ..Default::default() }
}

async fn wait_until(e: &Engine, id: &str, done: impl Fn(&SessionRecord) -> bool) -> SessionRecord {
    for _ in 0..1200 {
        let r = e.session(id).await.unwrap();
        if done(&r) {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("session {id} did not reach the expected state");
}

async fn at_gate(e: &Engine, id: &str) -> SessionRecord {
    wait_until(e, id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await
}

#[tokio::test]
async fn analysis_design_approval_dispatch_and_acceptance() {
    let e = engine("full");
    let repo = git_repo("full-repo");
    let started = e.start_quick(deliver(&repo, "[mock:write] 加一個匯出 CSV 的功能")).await.unwrap();
    assert!(started.session.spec.deliver);

    // 1–2. Requirements by the lead, design and task split by the other family; then the gate.
    let r = at_gate(&e, &started.session.id).await;
    assert_eq!(r.status, Status::AwaitingApproval, "{:?}", r.error);
    let who: Vec<(Role, &str)> = r.turns.iter().map(|t| (t.role, t.provider.as_str())).collect();
    assert_eq!(who, vec![(Role::Analyst, "mock-claude"), (Role::Architect, "mock-gpt")]);
    assert!(r.turns.iter().all(|t| t.skills.iter().any(|s| s.id.starts_with("se-"))), "harness skills are injected and receipted");
    let plan = r.plan.clone().unwrap();
    assert!(plan.text.starts_with("## 需求分析") && plan.text.contains("### 驗收標準") && plan.text.contains("## 任務分派"));
    let board = r.pipeline.clone().unwrap();
    let owners: Vec<(&str, &str)> = board.tasks.iter().map(|t| (t.id.as_str(), t.provider.as_str())).collect();
    assert_eq!(owners, vec![("T1", "mock-claude"), ("T2", "mock-gpt")], "tasks are dispatched as the architect assigned");
    assert!(board.tasks.iter().all(|t| t.status == "pending"));
    assert!(r.workspace.is_none(), "nothing is written before you approve");

    // 3. Approve: the contract is sealed, the document lands in the worktree, tasks run in order.
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    let plan = r.plan.clone().unwrap();
    assert_eq!(plan.contract.as_ref().unwrap().criteria.len(), 3, "AC1…AC3 sealed from the requirements");

    let builds: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Builder).map(|t| t.provider.as_str()).collect();
    assert_eq!(&builds[..2], &["mock-claude", "mock-gpt"], "T1 by Claude, T2 by Codex");
    assert!(builds.len() >= 3, "the acceptance review asked for one fix (mock fails AC1 on the first review): {builds:?}");
    assert_eq!(builds[2], "mock-claude", "fixes go to the lead");
    let board = r.pipeline.clone().unwrap();
    assert!(board.tasks.iter().all(|t| t.status == "done" && t.verify_ok == Some(true)), "{:?}", board.tasks);
    let doc = &board.docs[0];
    assert!(doc.ends_with("需求分析與設計.md"));

    // 4. Acceptance: program-judged spec review over the sealed contract, then quality review.
    assert!(r.reviews.iter().any(|x| x.stage == ReviewStage::Spec) && r.reviews.iter().any(|x| x.stage == ReviewStage::Quality));
    let reviewers: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Reviewer).map(|t| t.provider.as_str()).collect();
    assert!(!reviewers.is_empty() && reviewers.iter().all(|p| *p == "mock-gpt"), "{reviewers:?}");
    let v = r.verdict.clone().unwrap();
    assert_eq!(v.outcome, "approved", "{v:?}");
    assert_eq!(v.grade, EvidenceGrade::Confirmed, "verify passed + every condition passed on the same version");

    // The change and the document are in the worktree diff; the folder is untouched until applied.
    let diff = e.workspace_diff(&r.id).await.unwrap();
    assert!(diff.files.iter().any(|f| f.path.ends_with("agora-mock.txt")), "{:?}", diff.files);
    assert!(diff.files.iter().any(|f| f.path.ends_with("需求分析與設計.md")), "{:?}", diff.files);
    assert!(!repo.join("agora-mock.txt").exists());
}

#[tokio::test]
async fn revise_the_document_then_keep_it_without_building() {
    let e = engine("revise");
    let repo = git_repo("revise-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] 做一個登入頁")).await.unwrap();
    let r = at_gate(&e, &s.session.id).await;
    e.decide(&r.id, GateDecision::Revise { feedback: "驗收標準要加上錯誤處理".into(), comments: vec![], plan_revision: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| r.plan.as_ref().is_some_and(|p| p.revision == 1) && r.status == Status::AwaitingApproval).await;
    let plan = r.plan.clone().unwrap();
    assert!(plan.text.starts_with("## 需求分析"), "the revision keeps the document's structure: {}", plan.text);
    assert!(plan.text.contains("依你的意見補上的條件"));
    assert_eq!(r.turns.last().unwrap().role, Role::Analyst, "the lead revises");
    assert_eq!(r.pipeline.as_ref().unwrap().tasks.len(), 2);

    e.decide(&r.id, GateDecision::Reject { reason: Some("先不做".into()) }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.verdict.unwrap().outcome, "planned");
    assert!(r.workspace.is_none(), "nothing was built");
}

#[tokio::test]
async fn edited_document_reassigns_tasks() {
    let e = engine("edit");
    let repo = git_repo("edit-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] 加一個 API")).await.unwrap();
    let r = at_gate(&e, &s.session.id).await;
    // You rewrite the task split at the gate: one task, for Codex.
    let text = r.plan.unwrap().text;
    let cut = text.find("## 任務分派").unwrap();
    let edited = format!("{}## 任務分派\n### T1：全部由 Codex 完成\n- 負責：Codex\n- 對應驗收：1、2、3\n", &text[..cut]);
    e.decide(&r.id, GateDecision::Approve { plan: Some(edited), verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    let board = r.pipeline.unwrap();
    assert_eq!(board.tasks.len(), 1);
    assert_eq!(board.tasks[0].provider, "mock-gpt");
    let reviewers: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Reviewer).map(|t| t.provider.as_str()).collect();
    assert!(reviewers.iter().all(|p| *p == "mock-claude"), "Codex built everything, so Claude accepts: {reviewers:?}");
}

/// The desktop's auto-update restarts Agora only when nothing would be interrupted: a session
/// that is building counts, one parked at the approval gate does not (it survives a restart).
#[tokio::test]
async fn busy_only_while_work_would_be_interrupted() {
    let e = engine("busy");
    let repo = git_repo("busy-repo");
    assert_eq!(e.busy().await, None, "a fresh engine has nothing to interrupt");

    let started = e.start_quick(deliver(&repo, "[mock:write] 加一個匯出 CSV 的功能")).await.unwrap();
    assert_eq!(e.busy().await, Some("有專案正在進行"), "analysis is running");
    let r = at_gate(&e, &started.session.id).await;
    assert_eq!(r.status, Status::AwaitingApproval, "{:?}", r.error);
    assert_eq!(e.busy().await, None, "waiting for approval survives a restart");

    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    // The runner picks the decision up asynchronously; once it reports running, it is busy.
    let mut saw_building = false;
    for _ in 0..400 {
        let s = e.session(&r.id).await.unwrap().status;
        if s == Status::Running {
            saw_building = e.busy().await == Some("有專案正在進行");
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(saw_building, "building after approval counts as busy");
    wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    for _ in 0..200 {
        if e.busy().await.is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("still busy after the session finished");
}

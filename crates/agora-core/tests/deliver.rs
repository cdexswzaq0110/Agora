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
    assert_eq!(builds[2], "mock-claude", "fixes go to the family that is not reviewing (Codex reviews here)");
    let board = r.pipeline.clone().unwrap();
    assert!(board.tasks.iter().all(|t| t.status == "done" && t.verify_ok == Some(true)), "{:?}", board.tasks);
    let doc = &board.docs[0];
    assert!(doc.ends_with("需求分析與設計.md"));

    // 4. Acceptance: program-judged spec review over the sealed contract, then quality review.
    assert!(r.reviews.iter().any(|x| x.stage == ReviewStage::Spec) && r.reviews.iter().any(|x| x.stage == ReviewStage::Quality));
    let reviewers: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Reviewer).map(|t| t.provider.as_str()).collect();
    assert!(!reviewers.is_empty() && reviewers.iter().all(|p| *p == "mock-gpt"), "{reviewers:?}");
    assert!(builds[2..].iter().all(|b| !reviewers.contains(b)), "no fix is reviewed by its own family: {builds:?} / {reviewers:?}");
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

/// grill-me's rounds on the existing gate: an answer settles its question and opens the next
/// level; every question has a default, so approving without answering is always enough.
#[tokio::test]
async fn an_answer_opens_the_next_round_and_the_rounds_are_bounded() {
    let e = engine("rounds");
    let repo = git_repo("rounds-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] 加一個匯出 CSV 的功能")).await.unwrap();
    let asked = |r: &SessionRecord| {
        let text = r.plan.as_ref().unwrap().text.clone();
        let body = text.split("### 需要你確認（沒回答就照預設）\n").nth(1).expect("the section is always there").to_string();
        body.lines().take_while(|l| !l.starts_with('#')).map(str::to_string).collect::<Vec<_>>()
    };
    let answer = |q: &str, a: &str| GateDecision::Revise {
        feedback: format!("使用者對「假設與待確認問題」的回答（以這些為準更新需求、驗收標準與任務；其他沿用）：\n- {q} → {a}"),
        comments: vec![],
        plan_revision: None,
    };

    let r = at_gate(&e, &s.session.id).await;
    assert!(r.notes.iter().any(|n| n.text.contains("最多 16 次")), "the rounds reuse the two document revisions, no extra calls: {:?}", r.notes);
    let round1 = asked(&r);
    assert!(round1.len() == 1 && round1[0].contains("要包含標題列嗎？（預設："), "{round1:?}");

    e.decide(&r.id, answer("匯出檔要包含標題列嗎？", "要")).await.unwrap();
    let r = wait_until(&e, &r.id, |r| r.plan.as_ref().is_some_and(|p| p.revision == 1) && r.status == Status::AwaitingApproval).await;
    let round2 = asked(&r);
    assert!(round2.len() == 1 && round2[0].contains("標題列用中文嗎？（預設："), "the settled question is gone, the next level is asked: {round2:?}");

    assert!(r.notes.iter().any(|n| n.text.contains("少了這幾節") && n.text.contains("不做的事")), "the mock's revision drops sections; you are told: {:?}", r.notes);

    e.decide(&r.id, answer("標題列用中文嗎？", "對")).await.unwrap();
    let r = wait_until(&e, &r.id, |r| r.plan.as_ref().is_some_and(|p| p.revision == 2) && r.status == Status::AwaitingApproval).await;
    assert_eq!(asked(&r), ["無"], "the frontier is empty");
    let analysts: Vec<Vec<&str>> = r.turns.iter().filter(|t| t.role == Role::Analyst).map(|t| t.skills.iter().map(|s| s.id.as_str()).collect()).collect();
    assert_eq!(analysts, vec![vec!["grill-me", "se-product-contract"]; 3]);

    // The cap: a further round is refused with a note, and the gate stays open for approval.
    e.decide(&r.id, answer("再問一輪", "好")).await.unwrap();
    let r = wait_until(&e, &r.id, |r| r.status == Status::AwaitingApproval && r.notes.iter().any(|n| n.text.contains("已達方案修訂上限"))).await;
    assert_eq!(r.turns.iter().filter(|t| t.role == Role::Analyst).count(), 3);
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert!(r.turns.len() <= 16);
}

/// Nobody is interrogated where nobody answers: 全自動 runs on the defaults without a stop, and a
/// 小修改 has no analyst at all.
#[tokio::test]
async fn automatic_and_small_changes_are_never_held_up_by_questions() {
    let e = engine("no-grill");
    let repo = git_repo("no-grill-repo");
    let mut auto = deliver(&repo, "[mock:write] 加一個匯出 CSV 的功能");
    auto.auto_approve = Some(true);
    let s = e.start_quick(auto).await.unwrap();
    let r = wait_until(&e, &s.session.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert_eq!(r.turns.iter().filter(|t| t.role == Role::Analyst).count(), 1);

    let mut fast = deliver(&repo, "[mock:write] 修一個錯字");
    fast.preset = Some(Preset::Fast);
    let s = e.start_quick(fast).await.unwrap();
    let r = wait_until(&e, &s.session.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert!(r.turns.iter().all(|t| t.role != Role::Analyst && t.skills.iter().all(|s| s.id != "grill-me")));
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

/// A contract with a condition nobody can verify goes back to the analyst once, automatically;
/// you then approve the fixed version and every sealed condition says how it is checked.
#[tokio::test]
async fn a_contract_without_verification_methods_is_sent_back_once_then_sealed() {
    let e = engine("gaps");
    let repo = git_repo("gaps-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] [mock:no-verification] 加一個匯出 CSV 的功能")).await.unwrap();
    let r = at_gate(&e, &s.session.id).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    // The gaps were sent back: the analyst revised, and the gate is open again for you.
    let r = wait_until(&e, &r.id, |r| r.plan.as_ref().is_some_and(|p| p.revision == 1) && r.status == Status::AwaitingApproval).await;
    assert!(r.notes.iter().any(|n| n.text.contains("驗收合約不完整") && n.text.contains("AC1、AC2、AC3 沒有寫驗證方式")), "{:?}", r.notes);
    assert!(!r.plan.as_ref().unwrap().approved, "nothing is sealed before you approve the fixed version");
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    let c = r.plan.unwrap().contract.unwrap();
    assert!(c.criteria.iter().all(|x| !x.verification.is_empty()), "{:?}", c.criteria);
    let analysts = r.turns.iter().filter(|t| t.role == Role::Analyst).count();
    assert_eq!(analysts, 2, "one analysis and exactly one automatic revision");
}

/// 接續: answers typed on the result page go back to the team in the same worktree, against
/// the same contract; the earlier session hands the worktree off and can no longer apply it.
#[tokio::test]
async fn answers_on_the_result_page_continue_in_the_same_worktree() {
    let e = engine("continue");
    let repo = git_repo("continue-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] [mock:review-unverified] 加一個匯出 CSV 的功能")).await.unwrap();
    let r = at_gate(&e, &s.session.id).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let first = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(first.verdict.as_ref().unwrap().outcome, "acceptance_unverified", "{:?}", first.verdict);
    let ws = first.workspace.clone().unwrap();

    assert!(e.continue_deliver(&first.id, "  ").await.is_err(), "an empty answer is refused");
    let next = e.continue_deliver(&first.id, "AC1：要修，空輸入要回錯誤訊息").await.unwrap();
    assert_eq!(next.spec.continue_from.as_ref().unwrap().session_id, first.id);
    let done = wait_until(&e, &next.id, |r| !r.status.is_live()).await;
    assert_eq!(done.status, Status::Done, "{:?}", done.error);

    // Same document and contract, same worktree; no new analysis or approval.
    assert_eq!(done.plan.as_ref().unwrap().contract.as_ref().unwrap().sha256, first.plan.as_ref().unwrap().contract.as_ref().unwrap().sha256);
    assert_eq!(done.workspace.as_ref().unwrap().path, ws.path);
    assert!(done.turns.iter().all(|t| t.role != Role::Analyst && t.role != Role::Architect));
    assert_eq!(done.turns[0].role, Role::Builder, "your answers are the first fix");
    assert!(done.reviews.iter().any(|x| x.stage == ReviewStage::Spec), "acceptance runs again");
    assert!(done.verdict.is_some());

    let old = e.session(&first.id).await.unwrap();
    assert_eq!(old.workspace.unwrap().state, WorkspaceState::HandedOff);
    assert!(e.continue_deliver(&first.id, "再一次").await.is_err(), "handed off once");
    assert!(e.workspace_diff(&first.id).await.is_err());
    assert!(e.workspace_diff(&done.id).await.is_ok());
}

/// 「算通過」 on the result page is your decision: the continuation records those conditions as
/// passed (evidence: your confirmation) instead of letting the reviewer fail them again.
#[tokio::test]
async fn conditions_you_confirm_are_not_judged_again() {
    let e = engine("waive");
    let repo = git_repo("waive-repo");
    let s = e.start_quick(deliver(&repo, "[mock:write] [mock:review-unverified] 加一個匯出 CSV 的功能")).await.unwrap();
    let r = at_gate(&e, &s.session.id).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let first = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(first.verdict.as_ref().unwrap().outcome, "acceptance_unverified");

    let next = e.continue_deliver_waiving(&first.id, "AC1：使用者確認算通過，不用改。", &["AC1".into(), "AC99".into()]).await.unwrap();
    assert_eq!(next.spec.continue_from.as_ref().unwrap().waived, vec!["AC1".to_string()], "unknown ids are dropped");
    let done = wait_until(&e, &next.id, |r| !r.status.is_live()).await;
    assert_eq!(done.verdict.as_ref().unwrap().outcome, "approved", "{:?}", done.verdict);
    let spec = done.reviews.iter().find(|x| x.stage == ReviewStage::Spec).unwrap();
    let ac1 = spec.verdicts.iter().find(|v| v.id == "AC1").unwrap();
    assert_eq!(ac1.evidence, "使用者在結果頁確認算通過");
    assert!(done.notes.iter().any(|n| n.text.contains("你確認算通過：AC1")));
}

/// A new 專案 in a folder that does not exist yet: the folder is created, becomes its own 程式庫,
/// gets a snapshot commit, and the work happens in an isolated worktree — never in the 沙盒.
#[tokio::test]
async fn a_new_folder_becomes_its_own_isolated_project() {
    let e = engine("newdir");
    let parent = temp_dir("newdir-parent");
    std::fs::create_dir_all(&parent).unwrap();
    let dir = parent.join("my-app");
    let mut req = deliver(&dir, "[mock:write] 做一個待辦清單");
    req.create_folder = Some(true);
    let started = e.start_quick(req).await.unwrap();
    assert!(dir.is_dir());
    assert!(started.notes.iter().any(|n| n.contains("已建立新資料夾")), "{:?}", started.notes);
    assert_eq!(started.project.name, "my-app");

    let r = at_gate(&e, &started.session.id).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert_eq!(r.workspace.as_ref().unwrap().kind, WorkspaceKind::Worktree, "{:?}", r.notes);
    assert!(!dir.join("agora-mock.txt").exists(), "the folder is untouched until applied");

    // Without the flag a missing folder is still an error, and a deep typo never creates a chain.
    assert!(e.start_quick(deliver(&parent.join("nope"), "x")).await.is_err());
    let mut deep = deliver(&parent.join("a").join("b"), "x");
    deep.create_folder = Some(true);
    assert!(e.start_quick(deep).await.is_err());
    assert!(!parent.join("a").exists());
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

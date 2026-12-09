//! v0.6 auditable review end to end (mock providers, real git worktrees): the contract sealed
//! at approval, typed spec verdicts, quality review only after every condition passed, format
//! retries, unverified conditions, version fingerprints and the call budget.
//! Acceptance criteria 3–6 of docs/design/2026-11-17-v0.6/05-final-plan.md.

use agora_core::engine::GateDecision;
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-review-{tag}-{}", random_hex(4)))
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

async fn wait_until(e: &Engine, id: &str, done: impl Fn(&SessionRecord) -> bool) -> SessionRecord {
    for _ in 0..6000 {
        let r = e.session(id).await.unwrap();
        if done(&r) {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("session {id} did not reach the expected state");
}

/// Start a workshop in `project`, approve its plan, return the finished record.
async fn run(e: &Arc<Engine>, project: &str, prompt: &str, verify: Option<&str>) -> SessionRecord {
    let mut s = SessionSpec::new(project, Mode::Workshop, vec![Participant::new("mock-claude"), Participant::new("mock-gpt")], prompt);
    s.verify_command = verify.map(String::from);
    let rec = e.start(s).await.unwrap();
    let r = wait_until(e, &rec.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    assert_eq!(r.status, Status::AwaitingApproval, "{:?}", r.error);
    e.decide(&rec.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(e, &rec.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    r
}

fn stages(r: &SessionRecord) -> Vec<(ReviewStage, ReviewOutcome)> {
    r.reviews.iter().map(|x| (x.stage, x.outcome)).collect()
}

fn repo_project(e: &Engine, tag: &str) -> String {
    let repo = git_repo(tag);
    e.create_project("repo", &repo.display().to_string()).unwrap().id
}

#[tokio::test]
async fn contract_is_sealed_and_quality_runs_only_after_every_condition_passed() {
    let e = engine("happy");
    let pid = repo_project(&e, "happy-repo");
    let r = run(&e, &pid, "[mock:write] 加一個匯出功能", Some("echo ok")).await;

    let contract = r.plan.as_ref().unwrap().contract.clone().expect("sealed at approval");
    assert_eq!(contract.criteria.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), vec!["AC1", "AC2"]);
    assert!(r.reviews.iter().all(|x| x.contract_sha256 == contract.sha256));

    // Build 1: AC1 fails → revise (no quality review); build 2: all pass → one quality review.
    assert_eq!(
        stages(&r),
        vec![(ReviewStage::Spec, ReviewOutcome::Accepted), (ReviewStage::Spec, ReviewOutcome::Accepted), (ReviewStage::Quality, ReviewOutcome::Accepted)]
    );
    assert_eq!(r.reviews[0].verdicts.iter().find(|v| v.id == "AC1").unwrap().verdict, review::AcVerdict::Fail);
    assert!(r.reviews.iter().all(|x| x.fp_before.is_some() && x.fp_before == x.fp_after), "fingerprints recorded and equal");
    // Listing the changes stages new files (`git add -A`); the version must not look different.
    assert!(r.reviews.iter().all(|x| x.fp_verify == x.fp_before), "verify and review saw the same version: {:?}", r.reviews.iter().map(|x| (&x.fp_verify, &x.fp_before)).collect::<Vec<_>>());

    let v = r.verdict.clone().unwrap();
    assert_eq!(v.outcome, "approved");
    assert_eq!(v.grade, EvidenceGrade::Confirmed, "verify passed, same version, mock reviewer proven read-only");
    // AC1 failed on build 1 and was fixed on build 2: the memory suggestion is that lesson.
    let hint = v.memory_hint.clone().unwrap_or_default();
    assert!(hint.starts_with("教訓：") && hint.contains("第 1 次實作沒過") && hint.contains("第 2 次修好"), "{hint}");
    assert!(v.open_issues.iter().any(|i| i.starts_with("Q1【低】")), "{:?}", v.open_issues);
    // Reviewers saw no transcript: the spec prompt is self-contained.
    let reviewer_turns: Vec<&Turn> = r.turns.iter().filter(|t| t.role == Role::Reviewer).collect();
    assert_eq!(reviewer_turns.len(), 3);

    // Red-team #11: skills per workshop call, from a table written here (not `skills_for`).
    let ids = |t: &Turn| t.skills.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    let builders: Vec<&Turn> = r.turns.iter().filter(|t| t.role == Role::Builder).collect();
    assert_eq!(ids(builders[0]), vec!["se-minimal-implementation"]);
    assert_eq!(ids(builders[1]), vec!["se-minimal-implementation", "se-debug"]);
    assert_eq!(ids(reviewer_turns[0]), vec!["se-spec-review"]);
    assert_eq!(ids(reviewer_turns[2]), vec!["se-quality-review"]);
    for t in r.turns.iter().filter(|t| matches!(t.role, Role::Planner | Role::Synthesizer)) {
        assert_eq!(ids(t), vec!["se-work-order"], "turn {}", t.index);
    }
    assert!(r.turns.iter().filter(|t| t.role == Role::Critic).all(|t| t.skills.is_empty()));
}

#[tokio::test]
async fn an_unusable_answer_is_retried_once_then_handed_to_you() {
    let e = engine("garbage");
    let pid = repo_project(&e, "garbage-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-garbage] 加功能", Some("echo ok")).await;
    assert_eq!(stages(&r), vec![(ReviewStage::Spec, ReviewOutcome::Rejected), (ReviewStage::Spec, ReviewOutcome::Rejected)]);
    assert!(r.reviews[0].problems.iter().any(|p| p.contains("不是有效的 JSON")));
    let v = r.verdict.unwrap();
    assert_eq!(v.outcome, "review_unusable");
    assert_ne!(v.grade, EvidenceGrade::Confirmed);
}

/// 2026-12-02: one uncheckable pass used to throw the whole answer away (and the fail in it),
/// twice, and the project ended as "review unusable". Now the retry's uncheckable pass becomes
/// cannot_verify, the fail still sends the work back, and the end is handed to you with the
/// reason.
#[tokio::test]
async fn an_uncheckable_pass_is_salvaged_and_the_fail_still_counts() {
    let e = engine("badpath");
    let pid = repo_project(&e, "badpath-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-badpath] 加功能", Some("echo ok")).await;
    assert_eq!(
        stages(&r),
        vec![(ReviewStage::Spec, ReviewOutcome::Rejected), (ReviewStage::Spec, ReviewOutcome::Accepted), (ReviewStage::Spec, ReviewOutcome::Rejected), (ReviewStage::Spec, ReviewOutcome::Accepted)]
    );
    // The salvaged first review still failed AC1, so a revision ran.
    assert!(r.reviews[1].verdicts.iter().any(|v| v.id == "AC1" && v.verdict == agora_core::review::AcVerdict::Fail));
    assert!(r.reviews[1].verdicts.iter().any(|v| v.id == "AC2" && v.verdict == agora_core::review::AcVerdict::CannotVerify));
    assert!(r.notes.iter().any(|n| n.text.contains("其餘判定照常採用")));
    let v = r.verdict.unwrap();
    assert_eq!(v.outcome, "acceptance_unverified");
    assert!(v.open_issues[0].contains("AC2") && v.open_issues[0].contains("no/such/file.rs"), "{:?}", v.open_issues);
}

#[tokio::test]
async fn unverifiable_conditions_stop_for_the_human_without_a_quality_review() {
    let e = engine("unverified");
    let pid = repo_project(&e, "unverified-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-unverified] [mock:review-pass] 加功能", Some("echo ok")).await;
    assert_eq!(stages(&r), vec![(ReviewStage::Spec, ReviewOutcome::Accepted)]);
    let v = r.verdict.unwrap();
    assert_eq!(v.outcome, "acceptance_unverified");
    assert!(v.open_issues[0].contains("AC1") && v.open_issues[0].contains("需要實機"));
    assert!(v.open_issues[0].contains("建議：模擬：補一個不需要實機的整合測試"), "every open condition comes with a fix: {:?}", v.open_issues);
    let row = r.reviews[0].verdicts.iter().find(|x| x.id == "AC1").unwrap();
    assert_eq!(row.fix, "模擬：補一個不需要實機的整合測試", "the fix is kept for the result page");
}

/// A high finding the program cannot locate in the worktree is shown, downgraded to medium,
/// and does not send the work back on its own.
#[tokio::test]
async fn a_high_finding_with_no_real_location_does_not_send_the_work_back() {
    let e = engine("badloc");
    let pid = repo_project(&e, "badloc-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-pass] [mock:quality-badloc] 加功能", Some("echo ok")).await;
    assert_eq!(stages(&r).iter().map(|(s, _)| *s).collect::<Vec<_>>(), vec![ReviewStage::Spec, ReviewStage::Quality], "no revision");
    let q3 = r.reviews[1].findings.iter().find(|f| f.id == "Q3").unwrap();
    assert_eq!(q3.severity, agora_core::review::Severity::Medium);
    assert!(q3.text.contains("查不到"));
    assert!(r.notes.iter().any(|n| n.text.contains("已降為中")), "{:?}", r.notes);
    assert_eq!(r.verdict.unwrap().outcome, "approved");
}

#[tokio::test]
async fn a_high_quality_finding_sends_the_work_back() {
    let e = engine("high");
    let pid = repo_project(&e, "high-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-pass] [mock:quality-high] 加功能", Some("echo ok")).await;
    assert_eq!(
        stages(&r).iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        vec![ReviewStage::Spec, ReviewStage::Quality, ReviewStage::Spec, ReviewStage::Quality]
    );
    let fix = r.turns.iter().filter(|t| t.role == Role::Builder).nth(1).expect("a second build");
    assert!(fix.text.contains("修訂"));
    assert_eq!(r.verdict.unwrap().outcome, "approved");
}

#[tokio::test]
async fn a_change_during_review_voids_that_review() {
    let e = engine("touch");
    let pid = repo_project(&e, "touch-repo");
    let r = run(&e, &pid, "[mock:write] [mock:review-touch] [mock:review-pass] 加功能", Some("echo ok")).await;
    assert_eq!(r.reviews[0].outcome, ReviewOutcome::VersionChanged);
    assert_ne!(r.reviews[0].fp_before, r.reviews[0].fp_after);
    assert_eq!(r.verdict.unwrap().outcome, "review_unusable", "both attempts saw the tree change");
}

async fn run_spec(e: &Arc<Engine>, s: SessionSpec) -> SessionRecord {
    let rec = e.start(s).await.unwrap();
    let r = wait_until(e, &rec.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    assert_eq!(r.status, Status::AwaitingApproval, "{:?}", r.error);
    e.decide(&rec.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(e, &rec.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    r
}

/// A plain folder gets a snapshot commit before the first write (0021), so it is isolated and
/// the version is known: the same contract as a git repo.
#[tokio::test]
async fn a_plain_folder_is_snapshotted_so_the_version_is_known() {
    let e = engine("nogit");
    let dir = temp_dir("nogit-dir");
    std::fs::create_dir_all(&dir).unwrap();
    let pid = e.create_project("plain", &dir.display().to_string()).unwrap().id;
    let r = run(&e, &pid, "[mock:review-pass] 加功能", Some("echo ok")).await;
    assert!(r.notes.iter().any(|n| n.text.contains("初始快照")), "{:?}", r.notes);
    assert_eq!(r.workspace.as_ref().unwrap().kind, WorkspaceKind::Worktree);
    assert!(r.reviews.iter().all(|x| x.fp_before.is_some()));
    let v = r.verdict.unwrap();
    assert_eq!(v.outcome, "approved");
    assert_eq!(v.grade, EvidenceGrade::Confirmed);
}

/// With isolation turned off a plain folder stays plain: the version is unknown and the
/// grade tops out at inferred.
#[tokio::test]
async fn without_git_the_version_is_unknown_and_the_grade_tops_out_at_inferred() {
    let e = engine("nogit-off");
    let dir = temp_dir("nogit-off-dir");
    std::fs::create_dir_all(&dir).unwrap();
    let pid = e.create_project("plain", &dir.display().to_string()).unwrap().id;
    let mut s = SessionSpec::new(&pid, Mode::Workshop, vec![Participant::new("mock-claude"), Participant::new("mock-gpt")], "[mock:review-pass] 加功能");
    s.verify_command = Some("echo ok".into());
    s.isolate = false;
    let r = run_spec(&e, s).await;
    assert!(!dir.join(".git").exists(), "nothing is created when isolation is off");
    assert!(r.reviews.iter().all(|x| x.fp_before.is_none()));
    let v = r.verdict.unwrap();
    assert_eq!(v.outcome, "approved");
    assert_eq!(v.grade, EvidenceGrade::Inferred);
    assert!(r.notes.iter().any(|n| n.text.contains("沒有 git")));
}

#[tokio::test]
async fn the_call_budget_covers_the_worst_case_and_never_passes_the_hard_cap() {
    let e = engine("budget");
    let pid = repo_project(&e, "budget-repo");
    let mut s = SessionSpec::new(&pid, Mode::Workshop, vec![Participant::new("mock-claude"), Participant::new("mock-gpt"), Participant::new("mock-claude"), Participant::new("mock-gpt")], "[mock:write] 加功能");
    s.rounds = Some(3);
    s.red_team = true;
    let rec = e.start(s).await.unwrap();
    let budget_note = rec.notes.iter().find(|n| n.text.contains("最多")).unwrap().text.clone();
    let budget: u32 = budget_note.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap();
    assert!(budget <= 24, "{budget_note}");
    assert!(rec.notes.iter().any(|n| n.text.contains("修訂次數從 3 降為")), "{:?}", rec.notes);
    // The worst path (every review rejected twice) still fits: let it run to the end.
    let r = wait_until(&e, &rec.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &rec.id, |r| !r.status.is_live()).await;
    assert!(r.turns.len() as u32 <= budget, "{} turns > budget {budget}", r.turns.len());
}

/// The pre-apply scan stops on a real-looking key in the added lines; the folder stays as it
/// was until you confirm, and the confirmation is recorded.
#[tokio::test]
async fn a_hard_coded_key_stops_apply_until_you_confirm() {
    let e = engine("secret");
    let repo = git_repo("secret-repo");
    let pid = e.create_project("repo", &repo.display().to_string()).unwrap().id;
    let r = run(&e, &pid, "[mock:write] [mock:write-secret] [mock:review-pass] 加設定", Some("echo ok")).await;
    let err = e.apply_workspace(&r.id).await.unwrap_err().to_string();
    assert!(err.starts_with(agora_core::engine::SECRET_BLOCK), "{err}");
    assert!(err.contains("config.py:1") && err.contains("Anthropic API key"), "{err}");
    assert!(!err.contains("QQQQQQQQ"), "the key itself is never repeated: {err}");
    assert!(!repo.join("config.py").exists(), "nothing applied");
    assert_eq!(e.session(&r.id).await.unwrap().workspace.unwrap().state, WorkspaceState::Active, "still there to inspect or discard");

    let applied = e.apply_workspace_checked(&r.id, true).await.unwrap();
    assert!(repo.join("config.py").exists());
    assert!(applied.notes.iter().any(|n| n.text.contains("你確認後套用了含疑似金鑰的變更")), "{:?}", applied.notes);
}

/// A condition that names a test is checked by the program, not on the reviewer's word: one
/// named test ran and passed, the other does not exist anywhere in the work tree.
#[tokio::test]
async fn named_tests_are_checked_by_the_program() {
    let e = engine("named");
    let pid = repo_project(&e, "named-repo");
    let r = run(&e, &pid, "[mock:write] [mock:named-tests] [mock:review-pass] 加功能", Some("echo test tests::test_feature_works ... ok")).await;
    let spec = r.reviews.iter().find(|x| x.stage == ReviewStage::Spec).unwrap();
    let ac = |id: &str| spec.verdicts.iter().find(|x| x.id == id).unwrap().clone();
    assert_eq!(ac("AC1").verdict, agora_core::review::AcVerdict::Pass);
    assert!(ac("AC1").program_check.starts_with("程式確認：test_feature_works"), "{}", ac("AC1").program_check);
    assert_eq!(ac("AC2").verdict, agora_core::review::AcVerdict::CannotVerify, "the reviewer said pass, but the test is not there");
    assert!(ac("AC2").program_check.contains("test_empty_input_rejected"));
    assert_eq!(ac("AC3").program_check, "", "prose is left to the reviewer");
    assert_eq!(r.verdict.unwrap().outcome, "acceptance_unverified");
}


/// A builder that weakens a test is caught from the diff by code, and the reviewer is told.
#[tokio::test]
async fn a_weakened_test_is_found_in_the_diff_and_shown_to_the_reviewer() {
    let e = engine("weaken");
    let repo = git_repo("weaken-repo");
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::write(repo.join("tests").join("test_cart.py"), "def test_total():\n    assert total() == 3\n    assert total() > 0\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "tests"]);
    let pid = e.create_project("repo", &repo.display().to_string()).unwrap().id;
    let r = run(&e, &pid, "[mock:write] [mock:weaken] [mock:review-pass] 加功能", Some("echo ok")).await;
    let note = r.notes.iter().find(|n| n.text.contains("可能把測試改弱")).unwrap_or_else(|| panic!("{:?}", r.notes));
    assert!(note.text.contains("tests/test_cart.py") && note.text.contains("少了 2 個斷言") && note.text.contains("跳過"), "{}", note.text);
}

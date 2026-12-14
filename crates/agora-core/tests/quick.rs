//! 一鍵預設 (v0.7) end to end against the deterministic mock providers — no CLI, no quota.

use agora_core::engine::GateDecision;
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::quick::{Preset, QuickRequest};
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-quick-{tag}-{}", random_hex(4)))
}

fn engine_with(tag: &str, ids: &[(&str, Family)]) -> Arc<Engine> {
    let providers: Vec<Arc<dyn Provider>> =
        ids.iter().map(|(id, f)| Arc::new(MockProvider::new(id, *f).with_delay(Duration::from_millis(3))) as Arc<dyn Provider>).collect();
    Engine::with_providers(Store::open(temp_dir(tag)).unwrap(), providers).unwrap()
}

fn engine(tag: &str) -> Arc<Engine> {
    engine_with(tag, &[("mock-claude", Family::Claude), ("mock-gpt", Family::Gpt)])
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git").current_dir(dir).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

fn git_repo(tag: &str, extra: &[(&str, &str)]) -> PathBuf {
    let d = temp_dir(tag);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("README.md"), "# demo\n").unwrap();
    for (name, body) in extra {
        std::fs::write(d.join(name), body).unwrap();
    }
    git(&d, &["init", "-q", "-b", "main"]);
    git(&d, &["add", "-A"]);
    git(&d, &["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "init"]);
    d
}

fn req(path: &Path, preset: Preset, prompt: &str, verify: Option<&str>) -> QuickRequest {
    QuickRequest {
        path: Some(path.display().to_string()),
        preset: Some(preset),
        prompt: prompt.into(),
        verify_command: verify.map(str::to_string),
        ..Default::default()
    }
}

async fn wait_until(e: &Engine, id: &str, done: impl Fn(&SessionRecord) -> bool) -> SessionRecord {
    for _ in 0..800 {
        let r = e.session(id).await.unwrap();
        if done(&r) {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("session {id} did not reach the expected state");
}

#[tokio::test]
async fn fast_builds_verifies_and_cross_reviews_without_a_gate() {
    let e = engine("fast");
    let repo = git_repo("fast-repo", &[]);
    let started = e.start_quick(req(&repo, Preset::Fast, "[mock:write] 修好登入的 bug", Some("echo ok"))).await.unwrap();
    assert_eq!(started.preset, Preset::Fast);
    assert_eq!(started.verify_source, "given");
    assert_eq!(started.project.path, repo.display().to_string(), "the folder became a 程式庫");

    let r = wait_until(&e, &started.session.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert_eq!(r.spec.mode, Mode::Relay);
    let builders: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Builder).map(|t| t.provider.as_str()).collect();
    let reviewers: Vec<&str> = r.turns.iter().filter(|t| t.role == Role::Reviewer).map(|t| t.provider.as_str()).collect();
    assert!(builders.iter().all(|p| *p == "mock-claude"), "{builders:?}");
    assert!(reviewers.iter().all(|p| *p == "mock-gpt"), "the other family reviews: {reviewers:?}");
    assert!(r.turns.len() <= 4, "at most one revision");
    assert_eq!(r.verdict.as_ref().unwrap().grade, EvidenceGrade::Confirmed, "verify passed + approved");

    // Written in a worktree; the folder is untouched until you apply.
    assert_eq!(r.workspace.as_ref().unwrap().kind, WorkspaceKind::Worktree);
    assert!(!repo.join("agora-mock.txt").exists());
    let diff = e.workspace_diff(&r.id).await.unwrap();
    assert!(diff.files.iter().any(|f| f.path.ends_with("agora-mock.txt")), "{:?}", diff.files);
    e.apply_workspace(&r.id).await.unwrap();
    assert!(repo.join("agora-mock.txt").exists());
}

#[tokio::test]
async fn full_stops_for_approval_with_one_planner_then_builds() {
    let e = engine("full");
    let repo = git_repo("full-repo", &[]);
    let started = e.start_quick(req(&repo, Preset::Full, "[mock:write] 加一個匯出功能", Some("echo ok"))).await.unwrap();

    let r = wait_until(&e, &started.session.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    assert_eq!(r.status, Status::AwaitingApproval, "{:?}", r.error);
    let roles: Vec<Role> = r.turns.iter().map(|t| t.role).collect();
    assert_eq!(roles, vec![Role::Planner, Role::Critic, Role::Synthesizer], "three planning calls, no second planner");
    assert!(r.plan.as_ref().unwrap().text.contains("驗收標準"));
    assert!(r.workspace.is_none(), "nothing is written before you approve");

    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    assert!(r.turns.iter().filter(|t| t.role == Role::Builder).all(|t| t.provider == "mock-claude"));
    assert!(r.turns.iter().filter(|t| t.role == Role::Reviewer).all(|t| t.provider == "mock-gpt"));
    assert!(r.verdict.is_some());
    assert!(e.workspace_diff(&r.id).await.unwrap().files.iter().any(|f| f.path.ends_with("agora-mock.txt")));
}

#[tokio::test]
async fn full_with_auto_approve_runs_through_without_stopping() {
    let e = engine("full-auto");
    let repo = git_repo("full-auto-repo", &[]);
    let mut q = req(&repo, Preset::Full, "[mock:write] 加一個匯出功能", Some("echo ok"));
    q.auto_approve = Some(true);
    let started = e.start_quick(q).await.unwrap();
    assert!(started.notes.iter().any(|n| n.contains("全自動")), "{:?}", started.notes);
    let r = wait_until(&e, &started.session.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    assert_eq!(r.status, Status::Done, "never waits at the gate: {:?}", r.error);
    assert!(r.turns.iter().any(|t| t.role == Role::Builder));
    // Fast has no gate; asking for auto approval there changes nothing.
    let mut q = req(&repo, Preset::Fast, "[mock:write] 小修改", Some("echo ok"));
    q.auto_approve = Some(true);
    assert!(!e.start_quick(q).await.unwrap().notes.iter().any(|n| n.contains("全自動")));
}

#[tokio::test]
async fn verify_command_is_detected_absent_given_or_blank() {
    let e = engine("verify");
    let repo = git_repo("verify-repo", &[("package.json", r#"{"scripts":{"test":"vitest run"}}"#)]);

    // Full stops at the gate before anything runs, so detection is checked without npm.
    let detected = e.start_quick(req(&repo, Preset::Full, "加功能", None)).await.unwrap();
    assert_eq!(detected.verify_source, "detected");
    assert_eq!(detected.verify_command.as_deref(), Some("npm test"));
    assert_eq!(detected.session.spec.verify_command.as_deref(), Some("npm test"));
    assert!(detected.verify_reason.unwrap().contains("vitest"));
    e.cancel(&detected.session.id).await;

    let blank = e.start_quick(req(&repo, Preset::Full, "加功能", Some(""))).await.unwrap();
    assert_eq!(blank.verify_source, "none");
    assert_eq!(blank.session.spec.verify_command, None);
    e.cancel(&blank.session.id).await;

    let bare = git_repo("verify-bare", &[]);
    let none = e.start_quick(req(&bare, Preset::Full, "加功能", None)).await.unwrap();
    assert_eq!(none.verify_source, "none");
    assert!(none.notes.iter().any(|n| n.contains("推論")), "{:?}", none.notes);
    e.cancel(&none.session.id).await;
}

#[tokio::test]
async fn a_folder_maps_to_one_project() {
    let e = engine("paths");
    let repo = git_repo("paths-repo", &[]);
    let a = e.project_for_path(&repo.display().to_string()).unwrap();
    let with_slash = format!("{}{}", repo.display(), std::path::MAIN_SEPARATOR);
    let b = e.project_for_path(&with_slash).unwrap();
    assert_eq!(a.id, b.id, "same folder, same 程式庫");
    assert_eq!(a.name, repo.file_name().unwrap().to_string_lossy());
    if cfg!(windows) {
        let upper = repo.display().to_string().to_uppercase();
        assert_eq!(e.project_for_path(&upper).unwrap().id, a.id, "Windows paths are case-insensitive");
    }
    let other = git_repo("paths-other", &[]);
    assert_ne!(e.project_for_path(&other.display().to_string()).unwrap().id, a.id);
    assert!(e.project_for_path(&temp_dir("missing").display().to_string()).is_err());

    let preview = e.quick_preview(None, Some(&repo.display().to_string())).unwrap();
    assert_eq!(preview.project_id.as_deref(), Some(a.id.as_str()));
    assert_eq!((preview.builder.as_str(), preview.reviewer.as_str()), ("mock-claude", "mock-gpt"));
    assert_eq!(preview.presets.len(), 3);
}

#[tokio::test]
async fn one_family_reviews_itself_and_says_so() {
    let e = engine_with("solo-family", &[("mock-claude", Family::Claude)]);
    let (b, r, notes) = e.quick_cast(None, None).unwrap();
    assert_eq!((b.provider.as_str(), r.provider.as_str()), ("mock-claude", "mock-claude"));
    assert!(notes.iter().any(|n| n.contains("同一家")), "{notes:?}");
    assert!(e.quick_cast(Some("nope"), None).is_err());
}

#[tokio::test]
async fn bad_requests_are_refused() {
    let e = engine("bad");
    let repo = git_repo("bad-repo", &[]);
    let mut no_preset = req(&repo, Preset::Fast, "x", None);
    no_preset.preset = None;
    assert!(e.start_quick(no_preset).await.is_err());
    let mut nowhere = req(&repo, Preset::Fast, "x", None);
    nowhere.path = None;
    assert!(e.start_quick(nowhere).await.is_err());
    assert!(e.start_quick(req(&repo, Preset::Fast, "   ", None)).await.is_err(), "empty task");
}

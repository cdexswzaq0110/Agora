//! Deleting from Agora (v0.8.2): sessions, 專案團隊 workflows, 程式庫 — records only, never a
//! file in your folders; refused while something runs.

use agora_core::engine::{GateDecision, NewWorkflow};
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::quick::{Preset, QuickRequest};
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-delete-{tag}-{}", random_hex(4)))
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
    for _ in 0..1500 {
        let r = e.session(id).await.unwrap();
        if done(&r) {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    panic!("session {id} did not reach the expected state");
}

#[tokio::test]
async fn sessions_go_with_their_unapplied_worktree_and_never_while_running() {
    let e = engine("sessions");
    let repo = git_repo("sessions-repo");
    let q = |prompt: &str| QuickRequest { path: Some(repo.display().to_string()), preset: Some(Preset::Fast), prompt: prompt.into(), verify_command: Some("echo ok".into()), ..Default::default() };

    // Running → refused.
    let slow = e.start_quick(q("[mock:write] [mock:slow] 慢慢做")).await.unwrap().session;
    let err = e.delete_session(&slow.id).await.unwrap_err().to_string();
    assert!(err.contains("先按「停止」"), "{err}");
    e.cancel(&slow.id).await;
    wait_until(&e, &slow.id, |r| !r.status.is_live()).await;

    // Finished with an unapplied worktree → the worktree is discarded with the record.
    let r = e.start_quick(q("[mock:write] 改一個地方")).await.unwrap().session;
    let r = wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    let wt = PathBuf::from(r.workspace.as_ref().unwrap().root.clone().unwrap());
    assert!(wt.exists());
    let d = e.delete_session(&r.id).await.unwrap();
    assert_eq!((d.sessions, d.worktrees), (1, 1));
    assert!(e.session(&r.id).await.is_none());
    assert!(!wt.exists(), "the unapplied worktree is gone");
    let branches = String::from_utf8(std::process::Command::new("git").current_dir(&repo).args(["branch", "--list", "agora/*"]).output().unwrap().stdout).unwrap();
    assert!(!branches.contains(&r.id), "its branch too: {branches}");

    // An applied one: the files stay in the folder.
    let r = e.start_quick(q("[mock:write] 再改一次")).await.unwrap().session;
    wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    e.apply_workspace(&r.id).await.unwrap();
    e.delete_session(&r.id).await.unwrap();
    assert!(repo.join("agora-mock.txt").exists(), "applied files are never touched");
    assert!(e.delete_session("s-nope").await.is_err());
    assert!(e.delete_session("../etc").await.is_err());
}

#[tokio::test]
async fn workflows_and_projects() {
    let e = engine("projects");
    let repo = git_repo("projects-repo");
    let p = e.create_project("kb", &repo.display().to_string()).unwrap();

    // A 專案團隊 workflow with one decided stage.
    let w = e.create_workflow(NewWorkflow { project_id: p.id.clone(), title: Some("知識庫".into()), idea: "做一個知識庫問答".into(), depth: Default::default(), kind: Default::default(), claude: Some("mock-claude".into()), gpt: Some("mock-gpt".into()) }).await.unwrap();
    let s = e.start_stage(&w.workflow.id, team::StageKind::Discovery, false).await.unwrap();
    let s = wait_until(&e, &s.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    e.decide(&s.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let s = wait_until(&e, &s.id, |r| !r.status.is_live()).await;
    assert!(s.verdict.as_ref().unwrap().headline.starts_with("「構想收斂」已核准（第 1／5 階段）"), "{:?}", s.verdict);
    assert!(e.delete_session(&s.id).await.unwrap_err().to_string().contains("工作流頁"), "a stage goes with its workflow");

    // A delivery in the same 程式庫.
    let r = e.start_quick(QuickRequest { project_id: Some(p.id.clone()), preset: Some(Preset::Fast), prompt: "[mock:write] 小改".into(), verify_command: Some("echo ok".into()), ..Default::default() }).await.unwrap().session;
    wait_until(&e, &r.id, |r| !r.status.is_live()).await;
    e.apply_workspace(&r.id).await.unwrap();

    let d = e.delete_workflow(&w.workflow.id).await.unwrap();
    assert_eq!((d.workflows, d.sessions), (1, 1));
    assert!(e.session(&s.id).await.is_none());

    let before = e.projects().len();
    let d = e.delete_project(&p.id).await.unwrap();
    assert_eq!((d.sessions, d.deliveries), (1, 1));
    assert_eq!(e.projects().len(), before - 1);
    assert!(e.session(&r.id).await.is_none());
    assert!(repo.join("agora-mock.txt").exists() && repo.join("docs/agora/INDEX.md").exists(), "the folder is untouched");

    // Added back: the delivery record returns from docs/agora/.
    let p2 = e.create_project("kb", &repo.display().to_string()).unwrap();
    let v = e.maintenance(&p2.id).await.unwrap();
    assert_eq!(v.imported, 1);

    // The last 程式庫 can go; the sandbox comes back.
    for p in e.projects() {
        e.delete_project(&p.id).await.unwrap();
    }
    assert_eq!(e.store().projects().len(), 1);
}

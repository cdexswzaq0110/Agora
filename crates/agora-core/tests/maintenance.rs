//! 維護 (v0.8) end to end against the deterministic mock providers — no CLI, no quota:
//! deliver → apply → delivery record in the repo → regression check → drift → regression
//! failure on the backlog → hand it to Agora with the delivery's context → the fix is applied
//! and recorded in the same feature line.

use agora_core::engine::{ChangeRequest, GateDecision, NewItem};
use agora_core::maintenance::{ChangeKind, ItemSource, ItemStatus};
use agora_core::provider::mock::MockProvider;
use agora_core::provider::Provider;
use agora_core::quick::{Preset, QuickRequest};
use agora_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("agora-maint-{tag}-{}", random_hex(4)))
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

async fn finished(e: &Engine, id: &str) -> SessionRecord {
    wait_until(e, id, |r| !r.status.is_live()).await
}

#[tokio::test]
async fn deliver_apply_recheck_drift_and_fix() {
    let e = engine("full");
    let repo = git_repo("full-repo");

    // 1. A delivery: 完整流程, approved, built, accepted, then applied.
    let started = e
        .start_quick(QuickRequest { path: Some(repo.display().to_string()), preset: Some(Preset::Deliver), prompt: "[mock:write] 加一個匯出 CSV 的功能".into(), verify_command: Some("echo ok".into()), ..Default::default() })
        .await
        .unwrap();
    let r = wait_until(&e, &started.session.id, |r| r.status == Status::AwaitingApproval || !r.status.is_live()).await;
    e.decide(&r.id, GateDecision::Approve { plan: None, verify_command: None }).await.unwrap();
    let r = finished(&e, &r.id).await;
    assert_eq!(r.status, Status::Done, "{:?}", r.error);
    let applied = e.apply_workspace(&r.id).await.unwrap();
    assert!(applied.notes.iter().any(|n| n.text.contains("已建立交付紀錄")), "{:?}", applied.notes.last());
    let project_id = r.spec.project_id.clone();
    // You review and commit it (Agora never commits — ADR-0004).
    git(&repo, &["add", "-A"]);
    git(&repo, &["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "CSV export"]);

    // 2. The record: in the store and in the repo, with traceability and fingerprints.
    let view = e.maintenance(&project_id).await.unwrap();
    assert_eq!(view.deliveries.len(), 1);
    let d = view.deliveries[0].clone();
    assert_eq!(d.kind, ChangeKind::Initial);
    assert_eq!(d.lineage, d.id);
    assert_eq!(d.criteria.len(), 3, "AC1…AC3 from the sealed contract");
    assert!(d.criteria.iter().all(|c| c.last.as_ref().is_some_and(|l| l.verdict == "pass" && l.source == "acceptance")), "{:?}", d.criteria);
    let ac1 = &d.criteria[0];
    assert_eq!(ac1.tasks, vec!["T1"], "task T1 covers 1、2");
    assert!(ac1.files.contains(&"src/feature.rs".to_string()), "{:?}", ac1.files);
    let mock = d.files.iter().find(|f| f.path == "agora-mock.txt").expect("the applied file is recorded");
    assert!(mock.hash.as_deref().is_some_and(|h| h.len() == 40), "git blob hash after the apply");
    assert!(d.files.iter().all(|f| !f.path.starts_with("docs/agora/")), "Agora's own documents are not code");
    assert!(d.base_commit.is_some() && d.doc.as_deref().is_some_and(|p| p.ends_with("需求分析與設計.md")));
    let in_repo = repo.join("docs/agora").join(&r.id).join("delivery.json");
    let from_repo: agora_core::maintenance::Delivery = serde_json::from_str(&std::fs::read_to_string(&in_repo).unwrap()).unwrap();
    assert_eq!(from_repo.id, d.id);
    let index = std::fs::read_to_string(repo.join("docs/agora/INDEX.md")).unwrap();
    assert!(index.contains("初次交付") && index.contains("3/3 通過"), "{index}");
    assert_eq!(view.health.criteria, 3);
    assert_eq!(view.health.pass, 3);
    assert!(view.drift.is_empty(), "nothing changed since the delivery: {:?}", view.drift);
    assert!(view.items.iter().all(|i| i.source == ItemSource::ReviewIssue), "only the review's open issues: {:?}", view.items);

    // 3. Impact: which conditions a file is tied to.
    let hits = e.impact(&project_id, "src/feature.rs").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].criteria, vec!["AC1", "AC2"]);

    // 4. A regression check with nothing changed: every condition still holds.
    let check = e.start_recheck(&d.id).await.unwrap();
    assert_eq!(check.spec.access, Access::ReadOnly);
    assert!(check.workspace.is_none());
    let check = finished(&e, &check.id).await;
    assert_eq!(check.status, Status::Done, "{:?}", check.error);
    assert!(check.verdict.as_ref().unwrap().headline.starts_with("回歸驗收：3/3 條通過"), "{:?}", check.verdict);
    let d1 = e.delivery_view(&d.id).await.unwrap().delivery;
    assert_eq!(d1.checks.len(), 1);
    assert!(d1.criteria.iter().all(|c| c.last.as_ref().unwrap().source == "recheck"));

    // 5. Someone edits a delivered file by hand: drift, and the next check fails AC1.
    std::fs::write(repo.join("agora-mock.txt"), "edited after the delivery\n").unwrap();
    let view = e.maintenance(&project_id).await.unwrap();
    assert_eq!(view.drift.len(), 1);
    assert_eq!(view.drift[0].path, "agora-mock.txt");
    assert_eq!(view.drift[0].state, "modified");
    let check = finished(&e, &e.start_recheck(&d.id).await.unwrap().id).await;
    assert!(check.verdict.as_ref().unwrap().headline.starts_with("回歸驗收：2/3 條通過"), "{:?}", check.verdict);
    let view = e.maintenance(&project_id).await.unwrap();
    assert_eq!(view.health.fail, 1);
    let regression = view.items.iter().find(|i| i.source == ItemSource::Regression).expect("a regression item").clone();
    assert_eq!(regression.kind, ChangeKind::Corrective);
    assert_eq!(regression.criteria, vec!["AC1"]);
    assert!(regression.files.contains(&"src/feature.rs".to_string()));

    // 6. Hand it to Agora: 快速修改 with the delivery's context; the item is in progress.
    // (The hand edit was committed, so the isolated worktree starts from it.)
    git(&repo, &["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-am", "hand edit"]);
    let fix = e.start_item(&regression.id, None).await.unwrap();
    assert!(!fix.notes.iter().any(|n| n.contains("還沒 commit")), "{:?}", fix.notes);
    assert_eq!(fix.preset, Preset::Fast, "a defect goes to 快速修改");
    let link = fix.session.spec.maintenance.clone().unwrap();
    assert_eq!(link.delivery_id.as_deref(), Some(d.id.as_str()));
    assert_eq!(link.item_id.as_deref(), Some(regression.id.as_str()));
    assert!(fix.session.spec.prompt.contains("## 維護背景") && fix.session.spec.prompt.contains("AC1：") && fix.session.spec.prompt.contains("先寫一個能重現問題"), "{}", fix.session.spec.prompt);
    assert!(e.start_item(&regression.id, None).await.is_err(), "one session per item");
    let fixed = finished(&e, &fix.session.id).await;
    assert_eq!(fixed.status, Status::Done, "{:?}", fixed.error);
    e.apply_workspace(&fixed.id).await.unwrap();

    // 7. The fix is a delivery in the same line; the item is done.
    let view = e.maintenance(&project_id).await.unwrap();
    assert_eq!(view.deliveries.len(), 2);
    let fix_d = view.deliveries.iter().find(|x| x.session_id == fixed.id).unwrap();
    assert_eq!(fix_d.kind, ChangeKind::Corrective);
    assert_eq!(fix_d.parent.as_deref(), Some(d.id.as_str()));
    assert_eq!(fix_d.lineage, d.id);
    assert!(fix_d.criteria.is_empty(), "快速修改 has no contract: the line keeps AC1…AC3");
    let item = view.items.iter().find(|i| i.id == regression.id).unwrap();
    assert_eq!(item.status, ItemStatus::Done, "{item:?}");
    let detail = e.delivery_view(&fix_d.id).await.unwrap();
    assert_eq!(detail.lineage.len(), 2);
    assert_eq!(detail.contract_owner.as_deref(), Some(d.id.as_str()));
    let index = std::fs::read_to_string(repo.join("docs/agora/INDEX.md")).unwrap();
    assert!(index.contains("└ ") && index.contains("修正"), "{index}");
}

#[tokio::test]
async fn reported_items_changes_and_guards() {
    let e = engine("items");
    let repo = git_repo("items-repo");
    let started = e
        .start_quick(QuickRequest { path: Some(repo.display().to_string()), preset: Some(Preset::Fast), prompt: "[mock:write] 修一個小地方".into(), verify_command: Some("echo ok".into()), ..Default::default() })
        .await
        .unwrap();
    let r = finished(&e, &started.session.id).await;
    e.apply_workspace(&r.id).await.unwrap();
    let project_id = r.spec.project_id.clone();
    let d = e.maintenance(&project_id).await.unwrap().deliveries[0].clone();
    assert!(d.criteria.is_empty(), "快速修改 records the files and verification, no conditions");

    // You report a problem; dismiss it; reopen it.
    let it = e
        .report_item(&project_id, NewItem { title: "匯出的 CSV 少了表頭".into(), detail: "重現：匯出任一清單".into(), kind: None, delivery_id: Some(d.id.clone()), criteria: vec![], files: vec!["src\\export.rs".into()] })
        .unwrap();
    assert_eq!(it.kind, ChangeKind::Corrective);
    assert_eq!(it.files, vec!["src/export.rs"]);
    assert!(e.report_item(&project_id, NewItem { title: "  ".into(), detail: String::new(), kind: None, delivery_id: None, criteria: vec![], files: vec![] }).is_err());
    assert_eq!(e.set_item_status(&it.id, maintenance::ItemStatus::Dismissed).unwrap().status, ItemStatus::Dismissed);
    assert_eq!(e.set_item_status(&it.id, maintenance::ItemStatus::Open).unwrap().status, ItemStatus::Open);
    assert!(e.set_item_status(&it.id, maintenance::ItemStatus::InProgress).is_err(), "in progress is set by starting work");

    // Extending a delivery goes through 完整流程 with the "only the difference" rule.
    let ext = e.start_change(&d.id, ChangeRequest { kind: ChangeKind::Perfective, prompt: "加上匯出 Excel".into(), preset: None }).await.unwrap();
    assert_eq!(ext.preset, Preset::Deliver);
    assert!(ext.notes.iter().any(|n| n.contains("還沒 commit") && n.contains("agora-mock.txt")), "the applied change is not committed: {:?}", ext.notes);
    assert!(ext.session.spec.prompt.contains("需求分析只寫和原交付的**差異**") && ext.session.spec.prompt.contains("加上匯出 Excel"));
    e.cancel(&ext.session.id).await;
    assert!(e.start_change(&d.id, ChangeRequest { kind: ChangeKind::Initial, prompt: "x".into(), preset: None }).await.is_err());

    // A regression check needs conditions or a command; 快速修改 recorded the command.
    let check = finished(&e, &e.start_recheck(&d.id).await.unwrap().id).await;
    assert_eq!(check.verdict.as_ref().unwrap().outcome, "verified", "{:?}", check.verdict);

    // The public session API cannot forge maintenance or recheck sessions.
    let mut spec = SessionSpec::new(&project_id, Mode::Solo, vec![Participant { provider: "mock-claude".into(), model: None, effort: None }], "x");
    spec.recheck = Some(d.id.clone());
    assert!(e.start(spec).await.is_err());

    // A cancelled maintenance session puts its item back on the list.
    let fix = e.start_item(&it.id, None).await.unwrap();
    e.cancel(&fix.session.id).await;
    finished(&e, &fix.session.id).await;
    let view = e.maintenance(&project_id).await.unwrap();
    let back = view.items.iter().find(|x| x.id == it.id).unwrap();
    assert_eq!(back.status, ItemStatus::Open, "{back:?}");
    assert!(back.note.as_deref().is_some_and(|n| n.contains("沒有套用")));
}

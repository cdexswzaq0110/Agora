//! 維護 (v0.8, ADR-0008): delivery records on apply, the backlog, maintenance sessions with
//! the delivery's context, regression checks, drift and impact. Data and pure rules live in
//! `maintenance.rs`; this file does the I/O (store, repo files, git) and starts sessions.

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::quick_ops::QuickStarted;
use super::Engine;
use crate::event::Event;
use crate::git;
use crate::grade::EvidenceGrade;
use crate::maintenance::{self as m, ChangeKind, Delivery, DriftFile, ImpactHit, ItemSource, ItemStatus, MaintenanceLink, WorkItem};
use crate::model::*;
use crate::quick::{Preset, QuickRequest};
use crate::review::AcResult;

/// Health of a project's feature lines: each line's current conditions and their last result.
#[derive(Clone, Debug, Default, Serialize)]
pub struct RepoHealth {
    pub lines: u32,
    pub criteria: u32,
    pub pass: u32,
    pub fail: u32,
    pub unverified: u32,
    pub last_check_at: Option<u64>,
    pub open_items: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct MaintenanceView {
    pub project: Project,
    pub is_repo: bool,
    pub head: Option<String>,
    pub branch: Option<String>,
    /// Newest first.
    pub deliveries: Vec<Delivery>,
    /// Open and in progress first, then the 30 most recently closed.
    pub items: Vec<WorkItem>,
    pub health: RepoHealth,
    pub drift: Vec<DriftFile>,
    /// Deliveries found in the repo's `docs/agora/` and imported this time.
    pub imported: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeliveryView {
    pub delivery: Delivery,
    pub project: Project,
    /// The whole feature line, oldest first.
    pub lineage: Vec<Delivery>,
    /// The delivery whose conditions are the line's current contract.
    pub contract_owner: Option<String>,
    pub items: Vec<WorkItem>,
    pub drift: Vec<DriftFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewItem {
    pub title: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub kind: Option<ChangeKind>,
    #[serde(default)]
    pub delivery_id: Option<String>,
    #[serde(default)]
    pub criteria: Vec<String>,
    #[serde(default)]
    pub files: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChangeRequest {
    pub kind: ChangeKind,
    pub prompt: String,
    #[serde(default)]
    pub preset: Option<Preset>,
}

fn default_preset(kind: ChangeKind) -> Preset {
    match kind {
        ChangeKind::Corrective => Preset::Fast,
        _ => Preset::Deliver,
    }
}

impl Engine {
    fn project_dir(&self, project_id: &str) -> Result<(Project, PathBuf)> {
        let p = self.project(project_id).ok_or_else(|| anyhow!("找不到程式庫"))?;
        let dir = PathBuf::from(&p.path);
        Ok((p, dir))
    }

    // ------------------------------------------------------------------ recording

    /// Called by `apply_workspace` right after the change landed in the project: record the
    /// delivery, its backlog items, and the in-repo `delivery.json` / `INDEX.md`.
    pub(crate) async fn record_delivery(&self, r: &SessionRecord, changed: Vec<String>, base: &str) -> Result<Delivery> {
        let (project, dir) = self.project_dir(&r.spec.project_id)?;
        let top = git::toplevel(&dir).await?;
        let hashes = git::hash_files(&top, &changed).await;
        let files = changed.iter().map(|p| m::DeliveredFile { path: p.clone(), hash: hashes.get(p).cloned().flatten() }).collect();
        let parent = r.spec.maintenance.as_ref().and_then(|l| l.delivery_id.as_deref()).and_then(|id| self.store.load_delivery(id));
        let now = now_ms();
        let d = m::delivery_from_session(r, files, Some(base.to_string()), parent.as_ref(), now);
        self.store.save_delivery(&d)?;

        let mut items = self.store.work_items(&project.id);
        let verify_failed = r.verify_runs.last().is_some_and(|v| !v.ok);
        for it in m::items_from_delivery(&d, verify_failed, now) {
            if !items.iter().any(|x| x.key == it.key) {
                items.push(it);
            }
        }
        if let Some(item_id) = r.spec.maintenance.as_ref().and_then(|l| l.item_id.as_deref()) {
            if let Some(it) = items.iter_mut().find(|x| x.id == item_id) {
                it.status = ItemStatus::Done;
                it.note = Some(format!("已交付：{}（{}）", d.title, d.id));
                it.session_id = Some(r.id.clone());
                it.updated_at = now;
            }
        }
        self.store.save_work_items(&project.id, &items)?;
        self.write_repo_records(&project, &d)?;
        self.emit(Event::Maintenance { project_id: project.id.clone() });
        Ok(d)
    }

    /// `docs/agora/<session id>/delivery.json` and `docs/agora/INDEX.md` in the project folder
    /// (uncommitted, like every change Agora makes — ADR-0004).
    fn write_repo_records(&self, project: &Project, d: &Delivery) -> Result<()> {
        let root = Path::new(&project.path).join("docs").join("agora");
        let dir = root.join(&d.session_id);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("delivery.json"), serde_json::to_vec_pretty(d)?)?;
        std::fs::write(root.join("INDEX.md"), m::render_index(&project.name, &self.store.deliveries(&project.id)))?;
        Ok(())
    }

    /// Deliveries written by another clone or machine (`docs/agora/*/delivery.json`) that this
    /// Agora has not seen: the repository is the source of truth, the data folder a cache.
    fn import_repo_deliveries(&self, project: &Project) -> u32 {
        let root = Path::new(&project.path).join("docs").join("agora");
        let Ok(rd) = std::fs::read_dir(&root) else { return 0 };
        let mut n = 0;
        for e in rd.flatten() {
            let Ok(raw) = std::fs::read_to_string(e.path().join("delivery.json")) else { continue };
            let Ok(mut d) = serde_json::from_str::<Delivery>(&raw) else { continue };
            if !m::valid_delivery_id(&d.id) || self.store.load_delivery(&d.id).is_some() {
                continue;
            }
            d.project_id = project.id.clone();
            if self.store.save_delivery(&d).is_ok() {
                n += 1;
            }
        }
        n
    }

    // ------------------------------------------------------------------ reading

    async fn drift_of(&self, project: &Project, deliveries: &[Delivery]) -> Vec<DriftFile> {
        let dir = Path::new(&project.path);
        let Ok(top) = git::toplevel(dir).await else { return vec![] };
        let mut paths: Vec<String> = deliveries.iter().flat_map(|d| d.files.iter().map(|f| f.path.clone())).collect();
        paths.sort();
        paths.dedup();
        paths.truncate(2000);
        let now = git::hash_files(&top, &paths).await;
        m::drift(deliveries, &|p: &str| now.get(p).cloned().flatten())
    }

    /// An item marked in progress whose session ended without being applied goes back to open.
    fn settle_items(&self, project_id: &str) -> Vec<WorkItem> {
        let mut items = self.store.work_items(project_id);
        let mut changed = false;
        for it in items.iter_mut().filter(|it| it.status == ItemStatus::InProgress) {
            let Some(s) = it.session_id.as_deref().and_then(|id| self.store.load_session(id)) else { continue };
            let applied = s.workspace.as_ref().is_some_and(|w| w.state == WorkspaceState::Applied);
            // Finished and waiting for you to apply it; a cancelled or failed run is not.
            let pending = s.status == Status::Done && s.workspace.as_ref().is_some_and(|w| w.state == WorkspaceState::Active);
            if !s.status.is_live() && !applied && !pending {
                it.status = ItemStatus::Open;
                let why = match s.status {
                    Status::Done => "已結束",
                    Status::Failed => "失敗",
                    Status::Cancelled => "已取消",
                    Status::Running | Status::AwaitingApproval => "進行中",
                };
                it.note = Some(format!("上次的專案沒有套用（{why}）"));
                it.updated_at = now_ms();
                changed = true;
            }
        }
        if changed {
            let _ = self.store.save_work_items(project_id, &items);
        }
        items
    }

    fn sort_items(mut items: Vec<WorkItem>) -> Vec<WorkItem> {
        let rank = |s: ItemStatus| match s {
            ItemStatus::Open => 0,
            ItemStatus::InProgress => 1,
            _ => 2,
        };
        let kind_rank = |k: ChangeKind| match k {
            ChangeKind::Corrective => 0,
            ChangeKind::Adaptive => 1,
            ChangeKind::Perfective => 2,
            _ => 3,
        };
        items.sort_by(|a, b| rank(a.status).cmp(&rank(b.status)).then(kind_rank(a.kind).cmp(&kind_rank(b.kind))).then(b.updated_at.cmp(&a.updated_at)));
        let open = items.iter().filter(|i| rank(i.status) < 2).count();
        items.truncate(open + 30);
        items
    }

    fn repo_health(deliveries: &[Delivery], items: &[WorkItem]) -> RepoHealth {
        let mut h = RepoHealth { open_items: items.iter().filter(|i| matches!(i.status, ItemStatus::Open | ItemStatus::InProgress)).count() as u32, ..Default::default() };
        let mut lines: Vec<&str> = deliveries.iter().map(|d| d.lineage.as_str()).collect();
        lines.sort();
        lines.dedup();
        h.lines = lines.len() as u32;
        for line in lines {
            let members: Vec<Delivery> = deliveries.iter().filter(|d| d.lineage == line).cloned().collect();
            let Some(owner) = m::contract_owner(&members) else { continue };
            for c in &owner.criteria {
                h.criteria += 1;
                match c.last.as_ref().map(|l| l.verdict.as_str()) {
                    Some("pass") => h.pass += 1,
                    Some("fail") => h.fail += 1,
                    _ => h.unverified += 1,
                }
            }
            for d in &members {
                if let Some(c) = d.checks.last() {
                    h.last_check_at = Some(h.last_check_at.map_or(c.at, |t| t.max(c.at)));
                }
            }
        }
        h
    }

    pub async fn maintenance(&self, project_id: &str) -> Result<MaintenanceView> {
        let (project, dir) = self.project_dir(project_id)?;
        let is_repo = git::is_repo(&dir).await;
        let imported = self.import_repo_deliveries(&project);
        let deliveries = self.store.deliveries(&project.id);
        let items = self.settle_items(&project.id);
        let health = Self::repo_health(&deliveries, &items);
        let drift = if is_repo { self.drift_of(&project, &deliveries).await } else { vec![] };
        let (head, branch) = if is_repo { git::head(&dir).await } else { (None, None) };
        let mut newest = deliveries;
        newest.reverse();
        Ok(MaintenanceView { project, is_repo, head, branch, deliveries: newest, items: Self::sort_items(items), health, drift, imported })
    }

    pub async fn delivery_view(&self, id: &str) -> Result<DeliveryView> {
        let d = self.store.load_delivery(id).ok_or_else(|| anyhow!("找不到交付紀錄"))?;
        let (project, _) = self.project_dir(&d.project_id)?;
        let all = self.store.deliveries(&project.id);
        let lineage: Vec<Delivery> = all.iter().filter(|x| x.lineage == d.lineage).cloned().collect();
        let contract_owner = m::contract_owner(&lineage).map(|x| x.id.clone());
        let ids: Vec<&str> = lineage.iter().map(|x| x.id.as_str()).collect();
        let items = self.settle_items(&project.id).into_iter().filter(|i| i.delivery_id.as_deref().is_some_and(|x| ids.contains(&x))).collect();
        let drift = self.drift_of(&project, &all).await.into_iter().filter(|f| ids.contains(&f.delivery_id.as_str())).collect();
        Ok(DeliveryView { delivery: d, project, lineage, contract_owner, items: Self::sort_items(items), drift })
    }

    pub fn impact(&self, project_id: &str, path: &str) -> Result<Vec<ImpactHit>> {
        let (project, _) = self.project_dir(project_id)?;
        if m::norm_path(path).is_empty() {
            bail!("請輸入檔案或資料夾路徑");
        }
        let mut ds = self.store.deliveries(&project.id);
        ds.reverse();
        Ok(m::impact(&ds, path))
    }

    // ------------------------------------------------------------------ backlog

    fn find_item(&self, id: &str) -> Result<(String, Vec<WorkItem>, usize)> {
        if !m::valid_item_id(id) {
            bail!("無效的待辦 id");
        }
        for p in self.store.projects() {
            let items = self.store.work_items(&p.id);
            if let Some(i) = items.iter().position(|x| x.id == id) {
                return Ok((p.id, items, i));
            }
        }
        bail!("找不到這個維護待辦")
    }

    pub fn report_item(&self, project_id: &str, n: NewItem) -> Result<WorkItem> {
        let (project, _) = self.project_dir(project_id)?;
        let title = n.title.trim();
        if title.is_empty() {
            bail!("請寫下問題的標題");
        }
        if title.chars().count() > 200 || n.detail.chars().count() > 8000 {
            bail!("標題最多 200 字、說明最多 8000 字");
        }
        if let Some(d) = n.delivery_id.as_deref() {
            let d = self.store.load_delivery(d).ok_or_else(|| anyhow!("找不到交付紀錄"))?;
            if d.project_id != project.id {
                bail!("這筆交付不屬於這個程式庫");
            }
        }
        let now = now_ms();
        let it = WorkItem {
            id: new_id("m"),
            project_id: project.id.clone(),
            delivery_id: n.delivery_id,
            kind: n.kind.unwrap_or(ChangeKind::Corrective),
            source: ItemSource::User,
            title: title.to_string(),
            detail: n.detail.trim().to_string(),
            criteria: n.criteria.into_iter().filter(|c| m::ac_ids(c).len() == 1).take(20).collect(),
            files: n.files.iter().map(|f| m::norm_path(f)).filter(|f| !f.is_empty()).take(40).collect(),
            status: ItemStatus::Open,
            session_id: None,
            note: None,
            key: String::new(),
            created_at: now,
            updated_at: now,
        };
        let mut items = self.store.work_items(&project.id);
        items.push(it.clone());
        self.store.save_work_items(&project.id, &items)?;
        self.emit(Event::Maintenance { project_id: project.id });
        Ok(it)
    }

    /// Dismiss an item, or put it back on the list.
    pub fn set_item_status(&self, id: &str, status: ItemStatus) -> Result<WorkItem> {
        if !matches!(status, ItemStatus::Open | ItemStatus::Dismissed | ItemStatus::Done) {
            bail!("只能改成待處理、已完成或不處理");
        }
        let (project_id, mut items, i) = self.find_item(id)?;
        items[i].status = status;
        items[i].updated_at = now_ms();
        if status != ItemStatus::Open {
            items[i].note = Some(if status == ItemStatus::Done { "你標記為已完成".into() } else { "你標記為不處理".into() });
        }
        let it = items[i].clone();
        self.store.save_work_items(&project_id, &items)?;
        self.emit(Event::Maintenance { project_id });
        Ok(it)
    }

    // ------------------------------------------------------------------ starting work

    async fn start_maintenance(self: &Arc<Self>, project_id: &str, delivery: Option<&Delivery>, kind: ChangeKind, work: &str, item: Option<&WorkItem>, preset: Option<Preset>) -> Result<QuickStarted> {
        let owner = match delivery {
            Some(d) => {
                let lineage: Vec<Delivery> = self.store.deliveries(&d.project_id).into_iter().filter(|x| x.lineage == d.lineage).collect();
                m::contract_owner(&lineage).cloned()
            }
            None => None,
        };
        let prompt = m::context_prompt(delivery, owner.as_ref(), kind, work, item);
        let headline = item.map(|i| i.title.clone()).unwrap_or_else(|| crate::prompts::headline(work, 40));
        let req = QuickRequest {
            project_id: Some(project_id.to_string()),
            path: None,
            create_folder: None,
            preset: Some(preset.unwrap_or_else(|| default_preset(kind))),
            prompt,
            // The delivery's own command (absent → detect from the project's files).
            verify_command: delivery.and_then(|d| d.verify_command.clone()),
            builder: None,
            reviewer: None,
            isolate: Some(true),
            title: Some(format!("{}：{}", kind.label(), headline)),
            maintenance: Some(MaintenanceLink { delivery_id: delivery.map(|d| d.id.clone()), item_id: item.map(|i| i.id.clone()), kind }),
            auto_approve: None,
        };
        let uncommitted = match delivery {
            Some(d) => self.uncommitted(d).await,
            None => vec![],
        };
        let mut started = self.start_quick(req).await?;
        if !uncommitted.is_empty() {
            started.notes.push(format!(
                "這筆交付的變更還沒 commit（{} 等 {} 個檔案）：隔離工作區從 HEAD 開始，看不到它們。建議先 commit 再開始維護。",
                uncommitted[0],
                uncommitted.len()
            ));
        }
        Ok(started)
    }

    /// Delivered files that differ from HEAD (the delivery, or later edits, not committed yet).
    async fn uncommitted(&self, d: &Delivery) -> Vec<String> {
        let Ok((_, dir)) = self.project_dir(&d.project_id) else { return vec![] };
        let Ok(top) = git::toplevel(&dir).await else { return vec![] };
        let paths: Vec<&str> = d.files.iter().map(|f| f.path.as_str()).take(200).collect();
        if paths.is_empty() {
            return vec![];
        }
        // Tracked files that differ from HEAD, then new files never committed. (Plain paths,
        // one per line: `git status --porcelain` columns do not survive the output trim.)
        let mut out = vec![];
        for base in [&["diff", "--name-only", "HEAD", "--"][..], &["ls-files", "--others", "--exclude-standard", "--"][..]] {
            let mut args: Vec<&str> = base.to_vec();
            args.extend(paths.iter().copied());
            if let Ok(s) = git::git(&top, &args).await {
                out.extend(s.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Hand a backlog item to Agora: 修正 → 快速修改, the rest → 完整流程 (unless `preset`).
    pub async fn start_item(self: &Arc<Self>, id: &str, preset: Option<Preset>) -> Result<QuickStarted> {
        let (project_id, items, i) = self.find_item(id)?;
        let it = items[i].clone();
        if matches!(it.status, ItemStatus::InProgress) {
            bail!("這個待辦已經有專案在處理");
        }
        let delivery = it.delivery_id.as_deref().and_then(|d| self.store.load_delivery(d));
        let started = self.start_maintenance(&project_id, delivery.as_ref(), it.kind, "", Some(&it), preset).await?;
        // Re-read: the list may have changed while the session started.
        let (_, mut items, i) = self.find_item(id)?;
        items[i].status = ItemStatus::InProgress;
        items[i].session_id = Some(started.session.id.clone());
        items[i].note = None;
        items[i].updated_at = now_ms();
        self.store.save_work_items(&project_id, &items)?;
        self.emit(Event::Maintenance { project_id });
        Ok(started)
    }

    /// Extend, adapt, refactor or fix a delivery from a free-text request.
    pub async fn start_change(self: &Arc<Self>, delivery_id: &str, req: ChangeRequest) -> Result<QuickStarted> {
        if req.kind == ChangeKind::Initial {
            bail!("請選擇修正、調適、改善或預防");
        }
        if req.prompt.trim().is_empty() {
            bail!("請寫下要做的事");
        }
        let d = self.store.load_delivery(delivery_id).ok_or_else(|| anyhow!("找不到交付紀錄"))?;
        self.start_maintenance(&d.project_id.clone(), Some(&d), req.kind, &req.prompt, None, req.preset).await
    }

    /// 回歸驗收: a read-only reviewer judges the feature line's current conditions against the
    /// code as it is now, after the verification command ran (`recheck()` in modes.rs).
    pub async fn start_recheck(self: &Arc<Self>, delivery_id: &str) -> Result<SessionRecord> {
        let d = self.store.load_delivery(delivery_id).ok_or_else(|| anyhow!("找不到交付紀錄"))?;
        let lineage: Vec<Delivery> = self.store.deliveries(&d.project_id).into_iter().filter(|x| x.lineage == d.lineage).collect();
        let owner = m::contract_owner(&lineage).cloned().unwrap_or(d);
        if owner.criteria.is_empty() && owner.verify_command.is_none() {
            bail!("這筆交付沒有驗收條件也沒有驗證指令，沒有東西可以回歸驗收");
        }
        if self.store.sessions().iter().any(|s| s.status.is_live() && s.spec.recheck.as_deref() == Some(owner.id.as_str())) {
            bail!("這筆交付已經有回歸驗收在進行");
        }
        let (_, reviewer, _) = self.quick_cast(None, None)?;
        let mut spec = SessionSpec::new(&owner.project_id, Mode::Solo, vec![reviewer], &format!("回歸驗收：對照「{}」的驗收條件檢查目前的程式碼。", owner.title));
        spec.title = Some(format!("回歸驗收：{}", owner.title));
        spec.recheck = Some(owner.id.clone());
        spec.verify_command = owner.verify_command.clone();
        spec.access = Access::ReadOnly;
        spec.isolate = false;
        self.start_session(spec).await
    }

    /// Files of this delivery's line changed since they were delivered, for the reviewer.
    pub(crate) async fn drift_note(&self, d: &Delivery) -> String {
        let Ok((project, _)) = self.project_dir(&d.project_id) else { return "（找不到程式庫）".into() };
        let all = self.store.deliveries(&project.id);
        let ids: Vec<String> = all.iter().filter(|x| x.lineage == d.lineage).map(|x| x.id.clone()).collect();
        let drift: Vec<DriftFile> = self.drift_of(&project, &all).await.into_iter().filter(|f| ids.contains(&f.delivery_id)).collect();
        let files: Vec<String> = d.files.iter().map(|f| f.path.clone()).take(60).collect();
        let mut s = String::new();
        if drift.is_empty() {
            s.push_str("（沒有偵測到交付後的修改）\n");
        } else {
            for f in drift.iter().take(60) {
                s.push_str(&format!("{}（交付後被{}）\n", f.path, if f.state == "deleted" { "刪除" } else { "修改" }));
            }
        }
        if !files.is_empty() {
            s.push_str(&format!("\n交付時改過的檔案：\n{}\n", files.join("\n")));
        }
        s
    }

    /// Write a regression check's results back: the conditions' last results, the check log,
    /// new items for failures, closed items for conditions that pass again.
    pub(crate) async fn record_recheck(&self, delivery_id: &str, session_id: &str, verdicts: Option<&[AcResult]>, verify_ok: Option<bool>, grade: EvidenceGrade) -> Result<m::CheckRun> {
        let mut d = self.store.load_delivery(delivery_id).ok_or_else(|| anyhow!("找不到交付紀錄"))?;
        let now = now_ms();
        let run = m::apply_recheck(&mut d, session_id, verdicts, verify_ok, grade, now);
        self.store.save_delivery(&d)?;
        let (project, _) = self.project_dir(&d.project_id)?;
        let mut items = self.store.work_items(&project.id);
        let new = m::reconcile_after_recheck(&d, &mut items, now);
        items.extend(new);
        self.store.save_work_items(&project.id, &items)?;
        // The repo copy follows (best effort: the folder may be read-only or gone).
        let _ = self.write_repo_records(&project, &d);
        self.emit(Event::Maintenance { project_id: project.id });
        Ok(run)
    }
}

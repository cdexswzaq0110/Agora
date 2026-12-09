//! 交付之後的維護（v0.8，ADR-0008）：交付紀錄、維護待辦、回歸驗收、影響分析。
//!
//! 按「套用」時，一個專案變成一筆**交付紀錄**（`Delivery`）：落在哪個 base commit、改了哪些
//! 檔案（含內容指紋）、驗收條件（AC）各自對應哪些任務與檔案、最近一次的判定與證據。紀錄同時
//! 寫進程式庫的 `docs/agora/<專案 id>/delivery.json` 與 `docs/agora/INDEX.md`（docs-as-code：
//! 可 review、可 diff，換工具也不會消失）。
//!
//! 維護動作沿用既有流程：修正走「快速修改」、延伸功能與重構走「完整流程」，開工時自動帶入原交付
//! 的需求、AC 與相關檔案（`context_prompt`）；回歸驗收是唯讀的單人審查，沿用 v0.6 的程式判定
//! （`parse_spec_review`），結果寫回 AC 的「最近結果」。
//!
//! 這個檔案只有資料與純函式；讀寫檔案、git 與開工在 `engine/maint_ops.rs`。

use serde::{Deserialize, Serialize};

use crate::grade::EvidenceGrade;
use crate::model::*;
use crate::review::{AcResult, AcVerdict, Contract, Criterion};

/// Maintenance categories after ISO/IEC 14764, plus the first delivery.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// The first delivery of a feature line.
    #[default]
    Initial,
    /// 修正：a defect.
    Corrective,
    /// 調適：the environment changed (dependencies, platform, API).
    Adaptive,
    /// 改善：new or changed behaviour.
    Perfective,
    /// 預防：refactoring, tests, technical debt — behaviour must not change.
    Preventive,
}

impl ChangeKind {
    pub fn label(self) -> &'static str {
        match self {
            ChangeKind::Initial => "初次交付",
            ChangeKind::Corrective => "修正",
            ChangeKind::Adaptive => "調適",
            ChangeKind::Perfective => "改善",
            ChangeKind::Preventive => "預防",
        }
    }
}

/// What a maintenance session is changing; set only by the maintenance endpoints.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MaintenanceLink {
    /// The delivery being changed; `None` for an item you reported without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    pub kind: ChangeKind,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CriterionCheck {
    /// `pass` | `fail` | `cannot_verify` | `none` (never judged).
    pub verdict: String,
    #[serde(default)]
    pub evidence: String,
    pub at: u64,
    pub session_id: String,
    /// `acceptance` (when delivered) or `recheck` (a later regression check).
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeliveredCriterion {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub verification: String,
    /// Files that implement or prove this condition (task files and cited evidence paths).
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub tasks: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<CriterionCheck>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeliveredTask {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub files: Vec<String>,
}

/// A changed file, path relative to the repository root, with its git blob hash right after
/// the change was applied (`None` when the change deleted it).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeliveredFile {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckRun {
    pub session_id: String,
    pub at: u64,
    pub pass: u32,
    pub fail: u32,
    pub unverified: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_ok: Option<bool>,
    pub grade: EvidenceGrade,
    /// The review could not be used: no per-condition results this time.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unusable: bool,
}

pub const MAX_CHECKS: usize = 20;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Delivery {
    pub id: String,
    pub project_id: String,
    pub session_id: String,
    pub title: String,
    pub kind: ChangeKind,
    /// Root delivery of this feature line (itself for an initial delivery).
    pub lineage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub created_at: u64,
    /// The commit the isolated worktree started from; the change itself is not committed by
    /// Agora (ADR-0004).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_command: Option<String>,
    /// Requirements and design document, relative to the project folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    #[serde(default)]
    pub headline: String,
    pub grade: EvidenceGrade,
    #[serde(default)]
    pub criteria: Vec<DeliveredCriterion>,
    #[serde(default)]
    pub tasks: Vec<DeliveredTask>,
    #[serde(default)]
    pub files: Vec<DeliveredFile>,
    #[serde(default)]
    pub open_issues: Vec<String>,
    #[serde(default)]
    pub checks: Vec<CheckRun>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ItemSource {
    /// A condition failed at acceptance.
    AcFailed,
    /// A condition has no evidence (cannot_verify, or never judged).
    AcUnverified,
    /// An open issue from the acceptance review.
    ReviewIssue,
    /// The verification command failed at delivery.
    VerifyFailed,
    /// A regression check failed a condition that had passed.
    Regression,
    /// You reported it.
    User,
}

impl ItemSource {
    pub fn label(self) -> &'static str {
        match self {
            ItemSource::AcFailed => "驗收未通過",
            ItemSource::AcUnverified => "沒有驗證證據",
            ItemSource::ReviewIssue => "審查意見",
            ItemSource::VerifyFailed => "驗證指令失敗",
            ItemSource::Regression => "回歸失敗",
            ItemSource::User => "你回報的",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ItemStatus {
    #[default]
    Open,
    InProgress,
    Done,
    Dismissed,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WorkItem {
    pub id: String,
    pub project_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_id: Option<String>,
    pub kind: ChangeKind,
    pub source: ItemSource,
    pub title: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub criteria: Vec<String>,
    #[serde(default)]
    pub files: Vec<String>,
    pub status: ItemStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// De-duplication key for generated items (`<delivery>:<AC>:<source>`); empty for yours.
    #[serde(default)]
    pub key: String,
    pub created_at: u64,
    pub updated_at: u64,
}

pub fn delivery_id_for(session_id: &str) -> String {
    format!("d-{}", session_id.trim_start_matches("s-"))
}

/// `d-` + hex, like every other Agora id (safe as a file name).
pub fn valid_delivery_id(id: &str) -> bool {
    id.strip_prefix("d-").is_some_and(|h| !h.is_empty() && h.len() <= 40 && h.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn valid_item_id(id: &str) -> bool {
    id.strip_prefix("m-").is_some_and(|h| !h.is_empty() && h.len() <= 40 && h.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Forward slashes, no `./`, no surrounding quotes or backticks.
pub fn norm_path(p: &str) -> String {
    let p = p.trim().trim_matches(|c| c == '`' || c == '"' || c == '\'').replace('\\', "/");
    p.trim_start_matches("./").trim_end_matches('/').to_string()
}

/// Paths named in a task's free-text 「檔案」 field.
pub fn split_paths(s: &str) -> Vec<String> {
    let mut out: Vec<String> = s
        .split(|c: char| c == ',' || c == '、' || c == '，' || c == ';' || c == '；' || c.is_whitespace())
        .map(norm_path)
        .filter(|p| !p.is_empty() && (p.contains('/') || p.contains('.')) && !p.starts_with("http"))
        .filter(|p| p.chars().any(|c| c.is_ascii_alphanumeric()))
        .collect();
    out.dedup();
    out
}

/// `AC1`, `AC12` mentioned anywhere in the text, in order, without duplicates.
pub fn ac_ids(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 2 < b.len() + 1 {
        if i + 2 <= b.len() && &b[i..i + 2] == b"AC" && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let digits: String = s[i + 2..].chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && digits.len() <= 3 {
                let id = format!("AC{digits}");
                if !out.contains(&id) {
                    out.push(id);
                }
                i += 2 + digits.len();
                continue;
            }
        }
        i += 1;
    }
    out
}

/// The conditions a task covers: `AC1、AC2`, or bare numbers (`1、2`) as the 任務分派 often says.
pub fn task_acs(s: &str) -> Vec<String> {
    let ids = ac_ids(s);
    if !ids.is_empty() {
        return ids;
    }
    let mut out = vec![];
    for n in s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty() && x.len() <= 2) {
        let id = format!("AC{}", n.trim_start_matches('0'));
        if id != "AC" && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

fn verdict_str(v: AcVerdict) -> &'static str {
    match v {
        AcVerdict::Pass => "pass",
        AcVerdict::Fail => "fail",
        AcVerdict::CannotVerify => "cannot_verify",
    }
}

fn evidence_of(r: &AcResult) -> String {
    let mut parts = vec![];
    if let Some(p) = &r.path {
        parts.push(p.clone());
    }
    if let Some(n) = r.verify_round {
        parts.push(format!("驗證第 {n} 輪"));
    }
    if !r.evidence.trim().is_empty() {
        parts.push(r.evidence.trim().to_string());
    }
    if !r.reason.trim().is_empty() {
        parts.push(r.reason.trim().to_string());
    }
    parts.join(" · ")
}

/// The per-condition verdicts of the last accepted spec review.
pub fn last_acceptance(r: &SessionRecord) -> Option<&ReviewRecord> {
    r.reviews.iter().rev().find(|x| x.stage == ReviewStage::Spec && x.outcome == ReviewOutcome::Accepted)
}

/// Is `file` the queried path, inside the queried folder, or the same path written relative
/// to a subfolder?
pub fn path_matches(file: &str, query: &str) -> bool {
    let (f, q) = (norm_path(file), norm_path(query));
    if f.is_empty() || q.is_empty() {
        return false;
    }
    f == q || f.starts_with(&format!("{q}/")) || f.ends_with(&format!("/{q}")) || q.ends_with(&format!("/{f}"))
}

/// Build the delivery record of a finished session whose changes were just applied.
/// `files` are the applied paths (repo-relative) with their hashes after the apply.
pub fn delivery_from_session(r: &SessionRecord, files: Vec<DeliveredFile>, base_commit: Option<String>, parent: Option<&Delivery>, now: u64) -> Delivery {
    let id = delivery_id_for(&r.id);
    let link = r.spec.maintenance.as_ref();
    let tasks: Vec<DeliveredTask> = r
        .pipeline
        .as_ref()
        .map(|p| p.tasks.iter().map(|t| DeliveredTask { id: t.id.clone(), title: t.title.clone(), owner: t.owner.clone(), files: split_paths(&t.files) }).collect())
        .unwrap_or_default();
    let acceptance = last_acceptance(r);
    let contract = r.plan.as_ref().and_then(|p| p.contract.as_ref());
    let criteria = contract
        .map(|c| {
            c.criteria
                .iter()
                .map(|cr| {
                    let mut files: Vec<String> = vec![];
                    let mut task_ids = vec![];
                    if let Some(p) = &r.pipeline {
                        for t in p.tasks.iter().filter(|t| task_acs(&t.acceptance).contains(&cr.id)) {
                            task_ids.push(t.id.clone());
                            files.extend(split_paths(&t.files));
                        }
                    }
                    let result = acceptance.and_then(|a| a.verdicts.iter().find(|v| v.id == cr.id));
                    if let Some(p) = result.and_then(|v| v.path.as_deref()) {
                        files.push(norm_path(p));
                    }
                    files.sort();
                    files.dedup();
                    DeliveredCriterion {
                        id: cr.id.clone(),
                        text: cr.text.clone(),
                        verification: cr.verification.clone(),
                        files,
                        tasks: task_ids,
                        last: Some(match result {
                            Some(v) => CriterionCheck { verdict: verdict_str(v.verdict).into(), evidence: evidence_of(v), at: acceptance.map_or(now, |a| a.at), session_id: r.id.clone(), source: "acceptance".into() },
                            None => CriterionCheck { verdict: "none".into(), evidence: "交付時沒有被採用的審查結果".into(), at: now, session_id: r.id.clone(), source: "acceptance".into() },
                        }),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let doc = r.spec.deliver.then(|| crate::pipeline::doc_path(&r.id));
    let (kind, lineage, parent_id) = match (link, parent) {
        (Some(l), Some(p)) => (l.kind, p.lineage.clone(), Some(p.id.clone())),
        // The delivery it changed is gone (or there was none): start a new line, keep the kind.
        (Some(l), None) => (l.kind, id.clone(), None),
        _ => (ChangeKind::Initial, id.clone(), None),
    };
    let verdict = r.verdict.as_ref();
    Delivery {
        id,
        project_id: r.spec.project_id.clone(),
        session_id: r.id.clone(),
        title: r.title.clone(),
        kind,
        lineage,
        parent: parent_id,
        created_at: now,
        base_commit,
        verify_command: r.spec.verify_command.clone(),
        doc,
        headline: verdict.map(|v| v.headline.clone()).unwrap_or_default(),
        grade: verdict.map_or(EvidenceGrade::Unknown, |v| v.grade),
        criteria,
        tasks,
        files: files.into_iter().filter(|f| !f.path.starts_with("docs/agora/") && !f.path.contains("/docs/agora/")).collect(),
        open_issues: verdict.map(|v| v.open_issues.clone()).unwrap_or_default(),
        checks: vec![],
    }
}

fn clip(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        s
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}

#[allow(clippy::too_many_arguments)]
fn item(d: &Delivery, kind: ChangeKind, source: ItemSource, title: String, detail: String, criteria: Vec<String>, files: Vec<String>, key: String, now: u64) -> WorkItem {
    WorkItem {
        id: new_id("m"),
        project_id: d.project_id.clone(),
        delivery_id: Some(d.id.clone()),
        kind,
        source,
        title,
        detail,
        criteria,
        files,
        status: ItemStatus::Open,
        session_id: None,
        note: None,
        key,
        created_at: now,
        updated_at: now,
    }
}

/// Backlog items a fresh delivery leaves behind: failed or unproven conditions, open review
/// issues, a failed verification. Nothing is invented — every item cites its source.
pub fn items_from_delivery(d: &Delivery, verify_failed: bool, now: u64) -> Vec<WorkItem> {
    let mut out = vec![];
    for c in &d.criteria {
        match c.last.as_ref().map(|l| l.verdict.as_str()) {
            Some("fail") => out.push(item(d, ChangeKind::Corrective, ItemSource::AcFailed, format!("{} 未通過：{}", c.id, clip(&c.text, 60)), c.last.as_ref().map(|l| l.evidence.clone()).unwrap_or_default(), vec![c.id.clone()], c.files.clone(), format!("{}:{}:ac_failed", d.id, c.id), now)),
            Some("pass") => {}
            _ => out.push(item(d, ChangeKind::Preventive, ItemSource::AcUnverified, format!("{} 沒有驗證證據：{}", c.id, clip(&c.text, 60)), "補一個能證明這條條件的測試或驗證步驟。".into(), vec![c.id.clone()], c.files.clone(), format!("{}:{}:ac_unverified", d.id, c.id), now)),
        }
    }
    for (i, issue) in d.open_issues.iter().enumerate().take(10) {
        out.push(item(d, ChangeKind::Preventive, ItemSource::ReviewIssue, clip(issue, 80), issue.clone(), vec![], vec![], format!("{}:issue:{}", d.id, i + 1), now));
    }
    if verify_failed {
        out.push(item(d, ChangeKind::Corrective, ItemSource::VerifyFailed, format!("交付時驗證指令失敗：{}", d.verify_command.clone().unwrap_or_default()), String::new(), vec![], vec![], format!("{}:verify", d.id), now));
    }
    out
}

/// The acceptance contract a regression check judges: the delivery's conditions, re-sealed.
pub fn contract_of(d: &Delivery) -> Contract {
    let criteria: Vec<Criterion> = d.criteria.iter().map(|c| Criterion { id: c.id.clone(), text: c.text.clone(), verification: c.verification.clone() }).collect();
    let sha256 = crate::review::sha256_hex(serde_json::to_string(&criteria).unwrap_or_default().as_bytes());
    Contract { sha256, criteria, source: "delivery".into(), notes: vec![] }
}

/// Record a regression check on the delivery. `verdicts` is `None` when the review was unusable.
pub fn apply_recheck(d: &mut Delivery, session_id: &str, verdicts: Option<&[AcResult]>, verify_ok: Option<bool>, grade: EvidenceGrade, now: u64) -> CheckRun {
    let (mut pass, mut fail, mut unverified) = (0, 0, 0);
    if let Some(vs) = verdicts {
        for c in d.criteria.iter_mut() {
            let Some(v) = vs.iter().find(|v| v.id == c.id) else { continue };
            match v.verdict {
                AcVerdict::Pass => pass += 1,
                AcVerdict::Fail => fail += 1,
                AcVerdict::CannotVerify => unverified += 1,
            }
            c.last = Some(CriterionCheck { verdict: verdict_str(v.verdict).into(), evidence: evidence_of(v), at: now, session_id: session_id.into(), source: "recheck".into() });
        }
    }
    let run = CheckRun { session_id: session_id.into(), at: now, pass, fail, unverified, verify_ok, grade, unusable: verdicts.is_none() };
    d.checks.push(run.clone());
    if d.checks.len() > MAX_CHECKS {
        let extra = d.checks.len() - MAX_CHECKS;
        d.checks.drain(..extra);
    }
    run
}

/// After a regression check: new items for failed conditions; items about conditions that
/// now pass are closed (with a note). Returns (new items, ids of items closed).
pub fn reconcile_after_recheck(d: &Delivery, items: &mut [WorkItem], now: u64) -> Vec<WorkItem> {
    let mut new = vec![];
    for c in &d.criteria {
        let Some(last) = c.last.as_ref().filter(|l| l.source == "recheck") else { continue };
        let about = |it: &WorkItem| it.delivery_id.as_deref() == Some(d.id.as_str()) && it.criteria.iter().any(|x| x == &c.id) && matches!(it.status, ItemStatus::Open | ItemStatus::InProgress);
        match last.verdict.as_str() {
            "fail" => {
                let key = format!("{}:{}:regression", d.id, c.id);
                if !items.iter().any(|it| it.key == key && matches!(it.status, ItemStatus::Open | ItemStatus::InProgress)) {
                    new.push(item(d, ChangeKind::Corrective, ItemSource::Regression, format!("回歸失敗 {}：{}", c.id, clip(&c.text, 60)), last.evidence.clone(), vec![c.id.clone()], c.files.clone(), key, now));
                }
            }
            "pass" => {
                for it in items.iter_mut().filter(|it| about(it) && it.source != ItemSource::User && it.source != ItemSource::ReviewIssue) {
                    it.status = ItemStatus::Done;
                    it.note = Some(format!("回歸驗收通過（{}）", last.session_id));
                    it.updated_at = now;
                }
            }
            _ => {}
        }
    }
    new
}

/// The delivery whose conditions are the feature line's current contract: the newest one in
/// the lineage that has conditions (a fix without a contract keeps the earlier ones).
pub fn contract_owner(lineage: &[Delivery]) -> Option<&Delivery> {
    lineage.iter().filter(|d| !d.criteria.is_empty()).max_by_key(|d| d.created_at)
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct DriftFile {
    pub path: String,
    pub delivery_id: String,
    /// `modified` | `deleted` | `restored` (deleted by the delivery, back now).
    pub state: String,
}

/// Compare each delivered file's current hash with the hash the newest delivery left.
/// `current(path)` is the hash now (`None` = missing).
pub fn drift(deliveries: &[Delivery], current: &dyn Fn(&str) -> Option<String>) -> Vec<DriftFile> {
    let mut newest: std::collections::BTreeMap<String, (&Delivery, Option<String>)> = Default::default();
    for d in deliveries {
        for f in &d.files {
            let e = newest.entry(f.path.clone()).or_insert((d, f.hash.clone()));
            if d.created_at > e.0.created_at {
                *e = (d, f.hash.clone());
            }
        }
    }
    newest
        .into_iter()
        .filter_map(|(path, (d, expected))| {
            let now = current(&path);
            let state = match (&expected, &now) {
                (Some(a), Some(b)) if a == b => return None,
                (None, None) => return None,
                (Some(_), None) => "deleted",
                (None, Some(_)) => "restored",
                _ => "modified",
            };
            Some(DriftFile { path, delivery_id: d.id.clone(), state: state.into() })
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ImpactHit {
    pub delivery_id: String,
    pub title: String,
    pub kind: ChangeKind,
    pub criteria: Vec<String>,
    /// The same conditions with their text and last result (v0.8.1, for the VS Code panel).
    pub conditions: Vec<ImpactCondition>,
    pub tasks: Vec<String>,
    /// The delivery changed this file itself.
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ImpactCondition {
    pub id: String,
    pub text: String,
    /// `pass` | `fail` | `cannot_verify` | `none`.
    pub verdict: String,
}

/// Which deliveries and conditions a file (or folder) is tied to — what to re-verify before
/// changing it.
pub fn impact(deliveries: &[Delivery], query: &str) -> Vec<ImpactHit> {
    let mut out: Vec<ImpactHit> = deliveries
        .iter()
        .filter_map(|d| {
            let hit: Vec<&DeliveredCriterion> = d.criteria.iter().filter(|c| c.files.iter().any(|f| path_matches(f, query))).collect();
            let criteria: Vec<String> = hit.iter().map(|c| c.id.clone()).collect();
            let conditions = hit
                .iter()
                .map(|c| ImpactCondition { id: c.id.clone(), text: c.text.clone(), verdict: c.last.as_ref().map_or("none".to_string(), |l| l.verdict.clone()) })
                .collect();
            let tasks: Vec<String> = d.tasks.iter().filter(|t| t.files.iter().any(|f| path_matches(f, query))).map(|t| t.id.clone()).collect();
            let changed = d.files.iter().any(|f| path_matches(&f.path, query));
            (changed || !criteria.is_empty() || !tasks.is_empty()).then(|| ImpactHit { delivery_id: d.id.clone(), title: d.title.clone(), kind: d.kind, criteria, conditions, tasks, changed })
        })
        .collect();
    out.sort_by(|a, b| b.criteria.len().cmp(&a.criteria.len()));
    out
}

const CONTEXT_MAX: usize = 9000;

/// The brief a maintenance session starts from: the delivery being changed, its conditions and
/// files, the work to do, and the rules for this kind of change.
pub fn context_prompt(d: Option<&Delivery>, owner: Option<&Delivery>, kind: ChangeKind, work: &str, item: Option<&WorkItem>) -> String {
    let mut s = match d {
        Some(d) => delivery_background(d, owner.unwrap_or(d), kind),
        None => String::new(),
    };
    s.push_str(&work_and_rules(kind, work, item));
    s
}

fn delivery_background(d: &Delivery, contract: &Delivery, kind: ChangeKind) -> String {
    let mut s = format!(
        "## 維護背景（Agora 自動帶入的資料，供你參考）\n這是對既有交付「{}」（{}，{}）的**{}**。\n",
        d.title,
        d.id,
        crate::engine::format_date(d.created_at),
        kind.label()
    );
    if let Some(doc) = &contract.doc {
        s.push_str(&format!("- 原本的需求與設計文件：`{doc}`（開工前先讀）\n"));
    }
    if let Some(c) = &d.base_commit {
        s.push_str(&format!("- 交付時的基準 commit：{}\n", &c[..c.len().min(12)]));
    }
    if let Some(v) = &d.verify_command {
        s.push_str(&format!("- 驗證指令：`{v}`\n"));
    }
    if !contract.criteria.is_empty() {
        s.push_str("\n### 目前的驗收條件（除非這次的工作就是要改它，否則必須仍然成立）\n");
        for c in &contract.criteria {
            let last = c.last.as_ref().map_or("—".to_string(), |l| match l.verdict.as_str() {
                "pass" => "最近通過".into(),
                "fail" => "最近未通過".into(),
                _ => "沒有證據".into(),
            });
            s.push_str(&format!("- {}：{}（{}{}{}）\n", c.id, clip(&c.text, 160), last, if c.verification.is_empty() { String::new() } else { format!("；驗證：{}", clip(&c.verification, 80)) }, if c.files.is_empty() { String::new() } else { format!("；檔案：{}", c.files.iter().take(6).cloned().collect::<Vec<_>>().join("、")) }));
        }
    }
    let files: Vec<&str> = d.files.iter().map(|f| f.path.as_str()).take(40).collect();
    if !files.is_empty() {
        s.push_str(&format!("\n### 這次交付改過的檔案\n{}\n", files.join("\n")));
    }
    if !d.open_issues.is_empty() {
        s.push_str(&format!("\n### 交付時留下的問題\n{}\n", d.open_issues.iter().take(8).map(|x| format!("- {}", clip(x, 160))).collect::<Vec<_>>().join("\n")));
    }
    if s.chars().count() > CONTEXT_MAX {
        s = format!("{}…（背景太長已截斷，請直接讀上面的文件與檔案）\n", s.chars().take(CONTEXT_MAX).collect::<String>());
    }
    s
}

fn work_and_rules(kind: ChangeKind, work: &str, item: Option<&WorkItem>) -> String {
    let mut s = String::from("\n## 這次的工作\n");
    if let Some(it) = item {
        s.push_str(&format!("【{}・{}】{}\n", it.kind.label(), it.source.label(), it.title));
        if !it.detail.trim().is_empty() {
            s.push_str(&format!("{}\n", it.detail.trim()));
        }
        if !it.criteria.is_empty() {
            s.push_str(&format!("相關條件：{}\n", it.criteria.join("、")));
        }
        if !it.files.is_empty() {
            s.push_str(&format!("相關檔案：{}\n", it.files.join("、")));
        }
    }
    if !work.trim().is_empty() {
        s.push_str(&format!("{}\n", work.trim()));
    }
    s.push_str("\n## 維護規則\n");
    s.push_str(match kind {
        ChangeKind::Corrective => "- 這是**修正**：先寫一個能重現問題、目前會失敗的測試（做不到就寫出最小重現步驟），再修正。\n- 只改必要的程式；修正後上面的驗收條件必須全部仍然成立，並跑驗證指令。\n- 交付摘要要說明**根因**與為什麼這樣修。\n",
        ChangeKind::Adaptive => "- 這是**調適**（環境、相依套件或外部介面改變）：行為以上面的驗收條件為準，不改功能。\n- 驗收標準：把仍然適用的舊條件逐條列入（重新編號），再加上這次環境改變需要的條件。\n",
        ChangeKind::Perfective => "- 這是**延伸功能**：需求分析只寫和原交付的**差異**，不要重寫整份需求。\n- 驗收標準：先列新的條件，再把仍然適用的舊條件逐條列入（重新編號）；不要破壞既有行為。\n",
        ChangeKind::Preventive => "- 這是**重構／還技術債**：外部行為**不能改變**，不新增功能。\n- 驗收標準：就是上面所有舊條件（重新編號逐條列入），外加「行為不變」的證明方式（例如既有測試全部通過）。\n",
        ChangeKind::Initial => "",
    });
    s
}

/// `docs/agora/INDEX.md`: every delivery of the project, grouped by feature line.
pub fn render_index(project: &str, deliveries: &[Delivery]) -> String {
    let mut ds: Vec<&Delivery> = deliveries.iter().collect();
    ds.sort_by_key(|d| d.created_at);
    let mut roots: Vec<&Delivery> = ds.iter().copied().filter(|d| d.lineage == d.id).collect();
    roots.sort_by_key(|d| d.created_at);
    let mut s = format!("# {project} 的交付紀錄\n\n由 Agora 在每次「套用」時更新。每一筆交付的完整紀錄在 `docs/agora/<專案 id>/delivery.json`。\n\n| 交付 | 類型 | 日期 | 基準 commit | 驗收條件 | 證據等級 | 文件 |\n|---|---|---|---|---|---|---|\n");
    let row = |d: &Delivery, child: bool| {
        let pass = d.criteria.iter().filter(|c| c.last.as_ref().is_some_and(|l| l.verdict == "pass")).count();
        let doc = d.doc.as_deref().map_or(String::new(), |doc| format!("、[需求與設計]({})", doc.trim_start_matches("docs/agora/")));
        format!(
            "| {}{} | {} | {} | {} | {} | {} | [delivery.json]({}/delivery.json){doc} |\n",
            if child { "└ " } else { "" },
            d.title.replace('|', "／"),
            d.kind.label(),
            crate::engine::format_date(d.created_at),
            d.base_commit.as_deref().map_or("—".to_string(), |c| format!("`{}`", &c[..c.len().min(7)])),
            if d.criteria.is_empty() { "—".to_string() } else { format!("{pass}/{} 通過", d.criteria.len()) },
            d.grade.label(),
            d.session_id,
        )
    };
    let mut seen = std::collections::HashSet::new();
    for r in &roots {
        s.push_str(&row(r, false));
        seen.insert(r.id.clone());
        for c in ds.iter().filter(|d| d.lineage == r.id && d.id != r.id) {
            s.push_str(&row(c, true));
            seen.insert(c.id.clone());
        }
    }
    // Changes whose root is not here (e.g. the root came from another clone).
    for d in ds.iter().filter(|d| !seen.contains(&d.id)) {
        s.push_str(&row(d, true));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_paths() {
        assert_eq!(ac_ids("AC1、AC2, 以及 AC10；不是 XAC3 也不是 AC"), vec!["AC1", "AC2", "AC10"]);
        assert_eq!(task_acs("1、2"), vec!["AC1", "AC2"]);
        assert_eq!(task_acs("AC3（以及 4）"), vec!["AC3"]);
        assert_eq!(split_paths("`src/a.rs`、src\\b.rs, README.md；（無）"), vec!["src/a.rs", "src/b.rs", "README.md"]);
        assert!(path_matches("src/acl.rs", "src/acl.rs"));
        assert!(path_matches("src/acl.rs", "src"));
        assert!(path_matches("crates/x/src/acl.rs", "src/acl.rs"));
        assert!(!path_matches("src/acl.rs", "src/ac"));
        assert!(valid_delivery_id(&delivery_id_for("s-1a2b")));
        assert!(!valid_delivery_id("d-../x"));
    }

    fn delivery(id: &str, at: u64, files: &[(&str, Option<&str>)]) -> Delivery {
        Delivery {
            id: id.into(),
            project_id: "p".into(),
            session_id: id.replace("d-", "s-"),
            title: id.into(),
            kind: ChangeKind::Initial,
            lineage: id.into(),
            parent: None,
            created_at: at,
            base_commit: None,
            verify_command: None,
            doc: None,
            headline: String::new(),
            grade: EvidenceGrade::Confirmed,
            criteria: vec![DeliveredCriterion { id: "AC1".into(), text: "回答附引用".into(), verification: String::new(), files: vec!["src/answer.rs".into()], tasks: vec!["T1".into()], last: None }],
            tasks: vec![],
            files: files.iter().map(|(p, h)| DeliveredFile { path: (*p).into(), hash: h.map(String::from) }).collect(),
            open_issues: vec![],
            checks: vec![],
        }
    }

    #[test]
    fn drift_uses_the_newest_delivery_of_each_file() {
        let a = delivery("d-a", 1, &[("src/answer.rs", Some("h1")), ("src/old.rs", Some("o1"))]);
        let b = delivery("d-b", 2, &[("src/answer.rs", Some("h2"))]);
        let now = |p: &str| match p {
            "src/answer.rs" => Some("h2".to_string()),
            "src/old.rs" => Some("o9".to_string()),
            _ => None,
        };
        let d = drift(&[a, b], &now);
        assert_eq!(d, vec![DriftFile { path: "src/old.rs".into(), delivery_id: "d-a".into(), state: "modified".into() }]);
    }

    #[test]
    fn recheck_records_results_and_reconciles_items() {
        let mut d = delivery("d-a", 1, &[]);
        let mut items = items_from_delivery(&d, false, 5);
        assert_eq!(items.len(), 1, "never judged → one 'no evidence' item");
        assert_eq!(items[0].source, ItemSource::AcUnverified);
        let fail = AcResult { id: "AC1".into(), verdict: AcVerdict::Fail, evidence_kind: String::new(), evidence: "壞了".into(), path: None, verify_round: None, reason: String::new(), fix: String::new(), program_check: String::new() };
        let run = apply_recheck(&mut d, "s-r1", Some(std::slice::from_ref(&fail)), Some(false), EvidenceGrade::Unverified, 10);
        assert_eq!((run.pass, run.fail), (0, 1));
        let new = reconcile_after_recheck(&d, &mut items, 10);
        assert_eq!(new.len(), 1);
        assert_eq!(new[0].source, ItemSource::Regression);
        items.extend(new);
        assert!(reconcile_after_recheck(&d, &mut items, 11).is_empty(), "no duplicate while one is open");
        let pass = AcResult { verdict: AcVerdict::Pass, ..fail };
        apply_recheck(&mut d, "s-r2", Some(std::slice::from_ref(&pass)), Some(true), EvidenceGrade::Confirmed, 20);
        reconcile_after_recheck(&d, &mut items, 20);
        assert!(items.iter().all(|i| i.status == ItemStatus::Done), "passing again closes the generated items");
        assert_eq!(d.checks.len(), 2);
    }

    #[test]
    fn impact_and_context() {
        let d = delivery("d-a", 1, &[("src/answer.rs", Some("h"))]);
        let hits = impact(std::slice::from_ref(&d), "src/answer.rs");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].criteria, vec!["AC1"]);
        assert_eq!(hits[0].conditions, vec![ImpactCondition { id: "AC1".into(), text: "回答附引用".into(), verdict: "none".into() }]);
        assert!(impact(std::slice::from_ref(&d), "src/other.rs").is_empty());
        let p = context_prompt(Some(&d), None, ChangeKind::Corrective, "引用重複出現兩次", None);
        assert!(p.contains("AC1：回答附引用") && p.contains("先寫一個能重現問題") && p.contains("引用重複出現兩次"));
        let idx = render_index("沙盒", &[d]);
        assert!(idx.contains("| d-a | 初次交付 |"));
    }
}

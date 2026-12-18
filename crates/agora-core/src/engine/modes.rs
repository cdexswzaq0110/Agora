//! The five collaboration modes, written in terms of the runner primitives.
//!
//! - 單人 solo, 協做 relay, 討論 roundtable, 辯論 debate (v0.1)
//! - 方案工作坊 workshop (v0.2): proposals → critiques → synthesis (→ red team → revision) →
//!   human approval gate → build in an isolated worktree → verify → review against the plan's
//!   acceptance criteria. The relay mode and the workshop's build phase share one bounded
//!   build/verify/review loop.
//! - 專案團隊 (v0.5): a plan-only workshop with `spec.stage` runs `team_stage()` instead —
//!   role producers → integrator → the same approval gate (see team.rs).

use anyhow::{bail, Result};
use std::sync::Arc;

use super::runner::Runner;
use super::{GateDecision, MAX_PLAN_REVISIONS};
use crate::compact;
use crate::grade::EvidenceGrade;
use crate::model::*;
use crate::pipeline;
use crate::prompts::{self, ReviewDecision, Winner};
use crate::skills::{self, Op};
use crate::team;

pub(crate) fn rounds_for(spec: &SessionSpec) -> u32 {
    match spec.mode {
        Mode::Solo => 1,
        Mode::Relay | Mode::Workshop => spec.rounds.unwrap_or(1).min(3),
        Mode::Roundtable | Mode::Debate => spec.rounds.unwrap_or(2).clamp(1, 4),
    }
}

pub(crate) fn list_items(section: Option<&str>) -> Vec<String> {
    section
        .map(|s| {
            s.lines()
                .map(|l| l.trim().trim_start_matches(|c: char| "-*•0123456789.) ".contains(c)).trim().trim_matches('`').to_string())
                .filter(|l| !l.is_empty())
                .filter(|l| !(l.starts_with("勝方") || l.contains("證據等級") || l.to_ascii_uppercase().starts_with("VERDICT")))
                .take(10)
                .collect()
        })
        .unwrap_or_default()
}

/// Which loop flavour: plain relay, or implementing an approved workshop plan.
#[derive(Clone, Copy, PartialEq)]
enum BuildKind {
    Relay,
    Plan,
}

impl Runner {
    // ------------------------------------------------------------------ 單人

    // ------------------------------------------------------------------ 回歸驗收 (v0.8)

    /// Judge a delivery's conditions against the code as it is now: run the verification
    /// command, then one read-only spec review (and its one format retry) with the v0.6
    /// program-checked format. Never writes; the results go back to the delivery record.
    pub(super) async fn recheck(self: &Arc<Self>) -> Result<()> {
        let id = self.spec.recheck.clone().unwrap_or_default();
        let d = self.engine.store().load_delivery(&id).ok_or_else(|| anyhow::anyhow!("找不到交付紀錄 {id}"))?;
        let contract = crate::maintenance::contract_of(&d);
        {
            // Shown like an approved plan, so the session page lists the conditions.
            let text = format!(
                "## 回歸驗收：{}\n\n### 驗收標準\n{}",
                d.title,
                d.criteria.iter().enumerate().map(|(i, c)| format!("{}. {}：{}", i + 1, c.id, c.text)).collect::<Vec<_>>().join("\n")
            );
            let mut r = self.ctl.record.lock().await;
            r.plan = Some(Plan {
                text,
                approved: true,
                verify_command: self.spec.verify_command.clone(),
                decided_at: Some(now_ms()),
                contract: (!contract.criteria.is_empty()).then(|| contract.clone()),
                ..Default::default()
            });
        }
        self.persist().await;
        let verify = match self.spec.verify_command.clone() {
            Some(cmd) => Some(self.verify(&cmd, 1).await?),
            None => None,
        };
        let verify_ok = verify.as_ref().map(|v| v.ok);
        if contract.criteria.is_empty() {
            let ok = verify_ok == Some(true);
            let grade = if ok { EvidenceGrade::Confirmed } else { EvidenceGrade::Unverified };
            self.set_verdict(Verdict {
                outcome: if ok { "verified" } else { "verify_failed" }.into(),
                headline: if ok { "回歸驗收：沒有驗收條件，驗證指令通過".into() } else { "回歸驗收：驗證指令失敗".into() },
                grade,
                summary: "這筆交付沒有驗收條件，只跑了驗證指令。".into(),
                open_issues: vec![],
                memory_hint: None,
            })
            .await;
            self.engine.record_recheck(&id, &self.session_id, None, verify_ok, grade).await?;
            return Ok(());
        }
        let fp_verify = crate::git::fingerprint(&self.cwd()).await.ok().flatten();
        let changed = self.engine.drift_note(&d).await;
        let ask = prompts::ask_regression_review(&contract, verify.as_ref(), &changed);
        let reviewer = self.spec.participants[0].clone();
        let Some(rec) = self.review_attempts(ReviewStage::Spec, 1, &reviewer, &ask, &contract, fp_verify, false).await? else {
            self.review_unusable(&contract).await?;
            self.engine.record_recheck(&id, &self.session_id, None, verify_ok, EvidenceGrade::Unverified).await?;
            return Ok(());
        };
        let n = contract.criteria.len();
        let pass = rec.verdicts.iter().filter(|v| v.verdict == crate::review::AcVerdict::Pass).count();
        let failed: Vec<String> = rec
            .verdicts
            .iter()
            .filter(|v| v.verdict != crate::review::AcVerdict::Pass)
            .map(|v| {
                let text = contract.criteria.iter().find(|c| c.id == v.id).map(|c| c.text.clone()).unwrap_or_default();
                let why = if v.verdict == crate::review::AcVerdict::Fail { "未通過" } else { "無法確認" };
                format!("{}【{why}】{}{}", v.id, prompts::headline(&text, 60), if v.evidence.is_empty() && v.reason.is_empty() { String::new() } else { format!("：{}", prompts::headline(if v.evidence.is_empty() { &v.reason } else { &v.evidence }, 80)) })
            })
            .collect();
        let proven = self.engine.reviewer_proven(&reviewer.provider);
        let all = failed.is_empty() && verify_ok != Some(false);
        let grade = match (all, verify_ok, proven) {
            (true, Some(true), true) => EvidenceGrade::Confirmed,
            (true, _, _) => EvidenceGrade::Inferred,
            _ => EvidenceGrade::Unverified,
        };
        self.set_verdict(Verdict {
            outcome: if all { "approved" } else { "open_issues" }.into(),
            headline: format!(
                "回歸驗收：{pass}/{n} 條通過{}",
                match verify_ok {
                    Some(true) => "，驗證指令通過",
                    Some(false) => "，驗證指令失敗",
                    None => "（沒有驗證指令）",
                }
            ),
            grade,
            summary: if all { "目前的程式碼仍符合這筆交付的所有驗收條件。".into() } else { "有條件不再成立：已加入程式庫的維護待辦。".into() },
            open_issues: failed,
            memory_hint: None,
        })
        .await;
        self.engine.record_recheck(&id, &self.session_id, Some(&rec.verdicts), verify_ok, grade).await?;
        Ok(())
    }

    pub(super) async fn solo(self: &Arc<Self>) -> Result<()> {
        if self.spec.access == Access::Write {
            self.ensure_workspace().await;
        }
        let p = &self.spec.participants[0];
        let t = self.turn(self.plan(p, Role::Solo, self.r(1), prompts::ask_solo(), self.spec.access), self.visible_now().await).await?;
        if !t.ok {
            bail!("模型發言失敗：{}", t.error.unwrap_or_default());
        }
        let headline = prompts::headline(&t.text, 120);
        let verdict = match &self.spec.verify_command {
            Some(cmd) => {
                let v = self.verify(cmd, t.round).await?;
                Verdict {
                    outcome: if v.ok { "verified" } else { "verify_failed" }.into(),
                    headline: if v.ok { "驗證通過".into() } else { "驗證失敗".into() },
                    grade: if v.ok { EvidenceGrade::Confirmed } else { EvidenceGrade::Unverified },
                    summary: headline,
                    open_issues: if v.ok { vec![] } else { vec![format!("`{}` 失敗（exit {:?}）", v.command, v.exit_code)] },
                    memory_hint: None,
                }
            }
            None => Verdict {
                outcome: "answered".into(),
                headline,
                grade: EvidenceGrade::Unverified,
                summary: "單一模型的回答，未經另一個模型審查，也未經測試驗證。".into(),
                open_issues: vec![],
                memory_hint: None,
            },
        };
        self.set_verdict(verdict).await;
        Ok(())
    }

    // ------------------------------------------------------------------ 協做

    pub(super) async fn relay(self: &Arc<Self>) -> Result<()> {
        if self.spec.access == Access::Write {
            self.ensure_workspace().await;
        }
        let builder = self.spec.participants[0].clone();
        let reviewer = self.spec.participants.get(1).cloned().unwrap_or_else(|| builder.clone());
        self.build_loop(BuildKind::Relay, &builder, &reviewer, self.spec.verify_command.clone(), self.spec.access).await
    }

    /// Build → (verify) → review, revising up to `rounds_for` times. At the bound, ship the
    /// current version and list what is still open — never loop further.
    async fn build_loop(
        self: &Arc<Self>,
        kind: BuildKind,
        builder: &Participant,
        reviewer: &Participant,
        verify_cmd: Option<String>,
        access: Access,
    ) -> Result<()> {
        let max_revisions = rounds_for(&self.spec);
        let first_ask = match kind {
            BuildKind::Relay => prompts::ask_builder_initial(),
            BuildKind::Plan => prompts::ask_build_from_plan(),
        };
        self.set_phase("實作").await;
        let mut round = self.next_round().await;
        let mut last_build = self.turn(self.plan(builder, Role::Builder, round, first_ask, access).with_skills(if kind == BuildKind::Plan { skills::skills_for(None, Op::Build) } else { vec![] }), self.visible_now().await).await?;
        if !last_build.ok {
            bail!("執行者發言失敗：{}", last_build.error.unwrap_or_default());
        }
        let mut revisions = 0;
        loop {
            let verify = match &verify_cmd {
                Some(c) => {
                    self.set_phase("驗證").await;
                    Some(self.verify(c, round).await?)
                }
                None => None,
            };
            self.set_phase("審查").await;
            let ask = match kind {
                BuildKind::Relay => prompts::ask_reviewer(verify.as_ref()),
                BuildKind::Plan => prompts::ask_review_against_plan(verify.as_ref()),
            };
            let review = self.turn(self.plan(reviewer, Role::Reviewer, round, ask, Access::ReadOnly).with_skills(if kind == BuildKind::Plan { skills::skills_for(None, Op::SpecReview) } else { vec![] }), self.visible_now().await).await?;
            if !review.ok {
                bail!("審查者發言失敗：{}", review.error.unwrap_or_default());
            }
            let decision = prompts::parse_review(&review.text);
            let verify_ok = verify.as_ref().map(|v| v.ok);
            let summary = prompts::section(&last_build.text, "修訂摘要")
                .or_else(|| prompts::section(&last_build.text, "交付摘要"))
                .unwrap_or_else(|| prompts::headline(&last_build.text, 200));
            let against = if kind == BuildKind::Plan { "依核准方案的驗收標準" } else { "" };
            if decision == Some(ReviewDecision::Approve) && verify_ok != Some(false) {
                self.set_verdict(Verdict {
                    outcome: "approved".into(),
                    headline: format!(
                        "{against}審查通過{}",
                        match verify_ok {
                            Some(true) => "，驗證指令也通過",
                            _ => "（沒有設定驗證指令，屬於推論）",
                        }
                    ),
                    grade: if verify_ok == Some(true) { EvidenceGrade::Confirmed } else { EvidenceGrade::Inferred },
                    summary,
                    open_issues: prompts::extract_issues(&review.text),
                    memory_hint: None,
                })
                .await;
                return Ok(());
            }
            if decision.is_none() {
                self.note(NoteLevel::Warn, "審查者沒有給出 VERDICT 行，視為需要修訂。".into()).await;
            }
            if revisions >= max_revisions {
                let mut issues = prompts::extract_issues(&review.text);
                if kind == BuildKind::Plan {
                    issues.extend(review.text.lines().filter(|l| l.contains('❌')).map(|l| compact::truncate_chars(l.trim(), 160)).take(6));
                }
                if verify_ok == Some(false) {
                    issues.insert(0, "驗證指令仍然失敗".into());
                }
                self.note(NoteLevel::Guard, format!("已達修訂上限（{max_revisions} 次）——依設計交付目前版本，未解決的問題列在結論中。")).await;
                self.set_verdict(Verdict {
                    outcome: if verify_ok == Some(false) { "verify_failed" } else { "open_issues" }.into(),
                    headline: "已達修訂上限，仍有未解決的問題".into(),
                    grade: if verify_ok == Some(false) { EvidenceGrade::Unverified } else { EvidenceGrade::Candidate },
                    summary,
                    open_issues: issues,
                    memory_hint: None,
                })
                .await;
                return Ok(());
            }
            revisions += 1;
            self.set_phase("修訂實作").await;
            round = self.next_round().await;
            let mut revision = builder.clone();
            // The V1 builder is always the lead's tier-2 model; its one revision runs at high effort.
            if crate::team::is_v1_harness(self.spec.template.as_deref()) && revision.model.is_some() && revision.effort.is_none() {
                let supported = self.engine.provider(&revision.provider)
                    .map(|p| crate::provider::supported_efforts(&p.models(), revision.model.as_deref()))
                    .unwrap_or_default();
                if supported.contains(&Effort::High) {
                    revision.effort = Some(Effort::High);
                    self.note(NoteLevel::Info, format!("驗證或審查未通過，改用 {} high 修訂一次。", revision.model.as_deref().unwrap_or_default())).await;
                }
            }
            last_build = self
                .turn(self.plan(&revision, Role::Builder, round, prompts::ask_builder_revise(verify.as_ref()), access).with_skills(if kind == BuildKind::Plan { skills::skills_for(None, Op::Fix) } else { vec![] }), self.visible_now().await)
                .await?;
            if !last_build.ok {
                bail!("執行者修訂失敗：{}", last_build.error.unwrap_or_default());
            }
        }
    }

    // ------------------------------------------------------------------ v0.6 build + two-stage review

    /// After approval (v0.6): build → fingerprint → verify → spec review (minimal context, one
    /// format retry) → quality review only when every condition passed → revise or deliver.
    /// Every review attempt is persisted as it happens (red-team #2). Without a contract the v0.5
    /// text review runs instead and says so.
    async fn plan_build_loop(self: &Arc<Self>, builder: &Participant, reviewer: &Participant, verify_cmd: Option<String>, prebuilt: Option<Turn>) -> Result<()> {
        self.plan_build_loop_from(builder, reviewer, verify_cmd, prebuilt, None).await
    }

    /// `first_fix`: 接續 starts with your answers as the fix instead of a fresh build.
    async fn plan_build_loop_from(self: &Arc<Self>, builder: &Participant, reviewer: &Participant, verify_cmd: Option<String>, prebuilt: Option<Turn>, first_fix: Option<String>) -> Result<()> {
        let Some(contract) = self.current_plan().await.contract.clone() else {
            if prebuilt.is_some() {
                self.note(NoteLevel::Warn, "文件裡切不出驗收標準：改用文字審查，執行者會再依文件整體檢查一次。".into()).await;
            }
            return self.build_loop(BuildKind::Plan, builder, reviewer, verify_cmd, Access::Write).await;
        };
        let mut prebuilt = prebuilt;
        let max_revisions = rounds_for(&self.spec);
        let fam = |p: &Participant| self.engine.provider(&p.provider).map(|x| x.family());
        let same_family = fam(builder) == fam(reviewer);
        let proven = self.engine.reviewer_proven(&reviewer.provider);
        let mut revisions = 0;
        let mut feedback: Option<String> = first_fix;
        let mut build_no = 0;
        loop {
            build_no += 1;
            // 交付流程: the task builders already produced build 1; acceptance starts at verify.
            let (round, b) = match prebuilt.take() {
                Some(t) => (self.next_round().await, t),
                None => {
                    self.set_phase(if revisions == 0 && feedback.is_none() { "實作" } else { "修訂實作" }).await;
                    let round = self.next_round().await;
                    let last_verify = { self.ctl.record.lock().await.verify_runs.last().cloned() };
                    let ask = match &feedback {
                        None => prompts::ask_build_from_plan(),
                        Some(f) => prompts::ask_builder_fix(f, last_verify.as_ref()),
                    };
                    let b = self.turn(self.plan(builder, Role::Builder, round, ask, Access::Write).with_skills(skills::skills_for(None, if feedback.is_some() { Op::Fix } else { Op::Build })), self.visible_now().await).await?;
                    if !b.ok {
                        bail!("執行者發言失敗：{}", b.error.unwrap_or_default());
                    }
                    (round, b)
                }
            };
            let fp_verify = crate::git::fingerprint(&self.cwd()).await.ok().flatten();
            let verify = match &verify_cmd {
                Some(c) => {
                    self.set_phase("驗證").await;
                    Some(self.verify(c, round).await?)
                }
                None => None,
            };
            let changed = self.changed_files().await;

            self.set_phase("規格審查").await;
            let waived: Vec<String> = self.spec.continue_from.as_ref().map(|c| c.waived.clone()).unwrap_or_default();
            let mut spec_ask = prompts::ask_spec_review(&contract, build_no, verify.as_ref(), &changed);
            // Tests made weaker, found in the diff by code: the reviewer must look at each one.
            let weakened = self.weakened_tests().await;
            if !weakened.is_empty() {
                self.note(NoteLevel::Guard, format!("程式發現這次改動可能把測試改弱：{}。已交給規格審查者判斷是否合理。", weakened.join("；"))).await;
                spec_ask.push_str(&prompts::weakened_tests_note(&weakened));
            }
            if !waived.is_empty() {
                spec_ask.push_str(&format!("\n\n使用者已確認 {} 算通過：這幾條直接判 pass，evidence_kind 用 doc，evidence 寫「使用者確認」，不必再查。", waived.join("、")));
            }
            let Some(mut spec) = self.review_attempts(ReviewStage::Spec, round, reviewer, &spec_ask, &contract, fp_verify.clone(), same_family).await? else {
                return self.review_unusable(&contract).await;
            };
            // 接續: what you confirmed is passed by your decision, whatever the reviewer wrote.
            for v in spec.verdicts.iter_mut().filter(|v| waived.contains(&v.id)) {
                v.verdict = crate::review::AcVerdict::Pass;
                v.evidence_kind = "doc".into();
                v.evidence = "使用者在結果頁確認算通過".into();
                v.reason.clear();
                v.fix.clear();
            }
            if !waived.is_empty() {
                // The stored review (what the 驗收合約 panel shows) says the same.
                {
                    let mut rec = self.ctl.record.lock().await;
                    if let Some(stored) = rec.reviews.iter_mut().rev().find(|x| x.stage == ReviewStage::Spec && x.round == round) {
                        stored.verdicts = spec.verdicts.clone();
                    }
                }
                self.persist().await;
            }
            let mut outcome = crate::review::spec_outcome(&spec.verdicts);
            if outcome == crate::review::SpecOutcome::AllPass && verify.as_ref().is_some_and(|v| !v.ok) {
                outcome = crate::review::SpecOutcome::Failed(vec![]); // conditions pass on paper, the check does not
            }
            match outcome {
                crate::review::SpecOutcome::AllPass => {
                    self.set_phase("品質審查").await;
                    let q_ask = prompts::ask_quality_review(build_no, verify.as_ref(), &changed);
                    let Some(q) = self.review_attempts(ReviewStage::Quality, round, reviewer, &q_ask, &contract, fp_verify.clone(), same_family).await? else {
                        return self.review_unusable(&contract).await;
                    };
                    let high: Vec<&crate::review::QualityFinding> = q.findings.iter().filter(|f| f.severity == crate::review::Severity::High).collect();
                    if high.is_empty() {
                        return self.review_approved(&contract, &spec, &q, &b, verify.as_ref(), fp_verify, proven).await;
                    }
                    feedback = Some(high.iter().map(|f| format!("{}【高】{}（{}）", f.id, f.text, f.location)).collect::<Vec<_>>().join("\n"));
                }
                crate::review::SpecOutcome::Failed(ids) => {
                    let mut lines: Vec<String> = ids
                        .iter()
                        .map(|id| {
                            let text = contract.criteria.iter().find(|c| &c.id == id).map(|c| c.text.as_str()).unwrap_or("");
                            let row = spec.verdicts.iter().find(|r| &r.id == id);
                            let why = row.map(|r| if r.evidence.is_empty() { r.reason.clone() } else { r.evidence.clone() }).unwrap_or_default();
                            let fix = row.map(|r| r.fix_or_reason()).unwrap_or_default();
                            format!("{id}：{text}\n  審查者：{why}\n  建議修法：{fix}")
                        })
                        .collect();
                    if verify.as_ref().is_some_and(|v| !v.ok) {
                        lines.insert(0, "驗證指令失敗".into());
                    }
                    feedback = Some(lines.join("\n"));
                }
                crate::review::SpecOutcome::Unverified(ids) => {
                    let issues = ids
                        .iter()
                        .map(|id| {
                            let row = spec.verdicts.iter().find(|r| &r.id == id);
                            format!("{id}：{} → 建議：{}", row.map(|r| r.reason.clone()).unwrap_or_default(), row.map(|r| r.fix_or_reason()).unwrap_or_default())
                        })
                        .collect();
                    self.set_verdict(Verdict {
                        outcome: "acceptance_unverified".into(),
                        headline: format!("有 {} 條驗收條件無法確認，需要你判斷", ids.len()),
                        grade: EvidenceGrade::Candidate,
                        summary: self.delivery_summary(&b),
                        open_issues: issues,
                        memory_hint: None,
                    })
                    .await;
                    return Ok(());
                }
            }
            if revisions >= max_revisions {
                self.note(NoteLevel::Guard, format!("已達修訂上限（{max_revisions} 次）——依設計交付目前版本，未通過的條件列在結論中。")).await;
                self.set_verdict(Verdict {
                    outcome: if verify.as_ref().is_some_and(|v| !v.ok) { "verify_failed" } else { "open_issues" }.into(),
                    headline: "已達修訂上限，仍有驗收條件或品質問題未通過".into(),
                    grade: if verify.as_ref().is_some_and(|v| !v.ok) { EvidenceGrade::Unverified } else { EvidenceGrade::Candidate },
                    summary: self.delivery_summary(&b),
                    open_issues: open_with_fixes(feedback.as_deref().unwrap_or_default()),
                    memory_hint: None,
                })
                .await;
                return Ok(());
            }
            revisions += 1;
        }
    }

    /// Up to two answers for one review stage; each one fingerprinted, validated and recorded.
    #[allow(clippy::too_many_arguments)]
    async fn review_attempts(
        self: &Arc<Self>,
        stage: ReviewStage,
        round: u32,
        reviewer: &Participant,
        ask: &str,
        contract: &crate::review::Contract,
        fp_verify: Option<String>,
        same_family: bool,
    ) -> Result<Option<ReviewRecord>> {
        let wt = self.cwd();
        let mut rejected: Vec<String> = vec![];
        // Conditions the rejected answer found failing: the retry must face them, not drop them
        // (2026-12-02: the retry silently turned three fails into passes).
        let mut rejected_fails: Vec<String> = vec![];
        for attempt in 1..=2u32 {
            let fp_before = crate::git::fingerprint(&wt).await.ok().flatten();
            // The retry says exactly what was rejected (v0.8.2: a real run repeated the same
            // mistake twice when told only "format problem").
            let ask = if attempt == 1 {
                ask.to_string()
            } else {
                let rounds: Vec<u32> = self.ctl.record.lock().await.verify_runs.iter().map(|v| v.round).collect();
                prompts::ask_review_retry(ask, &rejected, &rounds, &rejected_fails)
            };
            // Minimal context: no transcript (red-team #7) — the reviewer reads the work itself.
            let t = self.turn(self.plan(reviewer, Role::Reviewer, round, ask, Access::ReadOnly).with_skills(skills::skills_for(None, if stage == ReviewStage::Spec { Op::SpecReview } else { Op::QualityReview })), 0).await?;
            let fp_after = crate::git::fingerprint(&wt).await.ok().flatten();
            let verify_rounds: Vec<u32> = self.ctl.record.lock().await.verify_runs.iter().map(|v| v.round).collect();
            let exists = |p: &str| wt.join(p).exists();
            let mut salvaged: Option<String> = None;
            let (outcome, problems, mut verdicts, findings) = if !t.ok {
                (ReviewOutcome::Failed, vec![t.error.clone().unwrap_or_default()], vec![], vec![])
            } else if fp_before != fp_after {
                (ReviewOutcome::VersionChanged, vec!["審查期間工作區有變動，這次審查不採計".into()], vec![], vec![])
            } else if stage == ReviewStage::Spec {
                let ev = crate::review::EvidenceContext { verify_rounds: &verify_rounds, path_exists: &exists };
                let parsed = crate::review::parse_spec_review(&t.text, contract, &ev);
                if parsed.problems.is_empty() {
                    (ReviewOutcome::Accepted, vec![], parsed.verdicts, vec![])
                } else if let Some(s) = (attempt == 2).then(|| parsed.clone().salvage()).flatten() {
                    salvaged = Some(format!("規格審查第 2 次回覆仍有證據查不到：{}；其餘判定照常採用。", s.problems.join("；")));
                    (ReviewOutcome::Accepted, s.problems, s.verdicts, vec![])
                } else {
                    rejected_fails = crate::review::fails_for_retry(&parsed.verdicts);
                    (ReviewOutcome::Rejected, parsed.problems, parsed.verdicts, vec![])
                }
            } else {
                let parsed = crate::review::check_quality_locations(crate::review::parse_quality_review(&t.text), &exists);
                if !parsed.downgraded.is_empty() {
                    salvaged = Some(format!("品質審查有 {} 個高嚴重度發現的位置在工作區查不到（{}），已降為中，不單獨觸發修訂。", parsed.downgraded.len(), parsed.downgraded.join("、")));
                }
                let o = if parsed.problems.is_empty() { ReviewOutcome::Accepted } else { ReviewOutcome::Rejected };
                (o, parsed.problems, vec![], parsed.findings)
            };
            // A condition that names a test: the program looks for that test itself.
            if stage == ReviewStage::Spec && outcome == ReviewOutcome::Accepted {
                let latest = self.ctl.record.lock().await.verify_runs.last().cloned();
                let root = wt.clone();
                let in_code = move |name: &str| tree_contains(&root, name);
                let changed = crate::review::apply_test_checks(&mut verdicts, contract, latest.as_ref().map(|v| (v.round, v.ok, v.output_tail.as_str())), &in_code);
                if !changed.is_empty() {
                    self.note(NoteLevel::Guard, format!("程式核對驗收條件寫的測試：{}", changed.join("；"))).await;
                }
            }
            let rec = ReviewRecord {
                round,
                stage,
                attempt,
                turn: Some(t.index),
                contract_sha256: contract.sha256.clone(),
                fp_verify: fp_verify.clone(),
                fp_before,
                fp_after,
                outcome,
                problems: problems.clone(),
                verdicts,
                findings,
                same_family,
                at: now_ms(),
            };
            self.ctl.record.lock().await.reviews.push(rec.clone());
            self.persist().await;
            if let Some(n) = salvaged {
                self.note(NoteLevel::Warn, n).await;
            }
            if outcome == ReviewOutcome::Accepted {
                return Ok(Some(rec));
            }
            let what = if stage == ReviewStage::Spec { "規格審查" } else { "品質審查" };
            self.note(NoteLevel::Warn, format!("{what}第 {attempt} 次回覆不採用：{}", problems.join("；"))).await;
            rejected = problems;
        }
        Ok(None)
    }

    /// `testguard::weakened` over this work's diff since the base; empty without a worktree.
    async fn weakened_tests(&self) -> Vec<String> {
        let ws = self.ctl.record.lock().await.workspace.clone();
        let Some((root, base)) = ws.and_then(|w| Some((w.root.or(Some(w.path))?, w.base?))) else {
            return vec![];
        };
        match crate::git::staged_patch(std::path::Path::new(&root), &base).await {
            Ok(p) => crate::testguard::weakened(&p),
            Err(_) => vec![],
        }
    }

    async fn changed_files(&self) -> String {
        let ws = self.ctl.record.lock().await.workspace.clone();
        let Some((root, base)) = ws.and_then(|w| Some((w.root.or(Some(w.path))?, w.base?))) else {
            return "（沒有隔離工作區的基準，請直接查看工作區）".into();
        };
        match crate::git::diff(std::path::Path::new(&root), &base).await {
            Ok(d) if d.files.is_empty() => "（沒有變更）".into(),
            Ok(d) => d.files.iter().take(60).map(|f| format!("{} (+{} −{})", f.path, f.added.map_or("?".into(), |n| n.to_string()), f.removed.map_or("?".into(), |n| n.to_string()))).collect::<Vec<_>>().join("\n"),
            Err(e) => format!("（無法計算變更：{e:#}）"),
        }
    }

    fn delivery_summary(&self, build: &Turn) -> String {
        prompts::section(&build.text, "修訂摘要")
            .or_else(|| prompts::section(&build.text, "交付摘要"))
            .unwrap_or_else(|| prompts::headline(&build.text, 200))
    }

    #[allow(clippy::too_many_arguments)]
    async fn review_approved(
        &self,
        contract: &crate::review::Contract,
        spec: &ReviewRecord,
        quality: &ReviewRecord,
        build: &Turn,
        verify: Option<&VerifyRun>,
        fp_verify: Option<String>,
        proven: bool,
    ) -> Result<()> {
        let same_version = fp_verify.is_some() && fp_verify == spec.fp_before;
        if fp_verify.is_some() && !same_version {
            self.note(NoteLevel::Warn, "驗證之後工作區又有變動：審查看到的不是驗證的那一版。".into()).await;
        }
        if fp_verify.is_none() {
            self.note(NoteLevel::Warn, "沒有 git：無法確認審查與驗證是同一個版本，結論上限為推論。".into()).await;
        }
        if !proven {
            self.note(NoteLevel::Warn, "審查者的唯讀還沒有被證明（設定 → 證明審查者唯讀），結論上限為推論。".into()).await;
        }
        let verify_ok = verify.map(|v| v.ok);
        let confirmed = verify_ok == Some(true) && same_version && proven;
        let headline = format!(
            "依核准方案的驗收標準審查通過（{} 條全部通過{}）",
            contract.criteria.len(),
            match verify_ok {
                Some(true) => "，驗證指令也通過",
                _ => "；沒有驗證指令，屬於推論",
            }
        );
        let open_issues = quality
            .findings
            .iter()
            .map(|f| format!("{}【{}】{}{}", f.id, if f.severity == crate::review::Severity::Medium { "中" } else { "低" }, f.text, if f.location.is_empty() { String::new() } else { format!("（{}）", f.location) }))
            .collect();
        self.set_verdict(Verdict {
            outcome: "approved".into(),
            headline,
            grade: if confirmed { EvidenceGrade::Confirmed } else { EvidenceGrade::Inferred },
            summary: self.delivery_summary(build),
            open_issues,
            memory_hint: None,
        })
        .await;
        Ok(())
    }

    async fn review_unusable(&self, contract: &crate::review::Contract) -> Result<()> {
        let problems: Vec<String> = {
            let r = self.ctl.record.lock().await;
            r.reviews.iter().rev().take(2).flat_map(|x| x.problems.clone()).take(8).collect()
        };
        self.set_verdict(Verdict {
            outcome: "review_unusable".into(),
            headline: "審查回覆兩次都無法採用，需要你檢查".into(),
            grade: EvidenceGrade::Unverified,
            summary: format!("驗收合約 {} 條；審查者的回覆不符合格式或在審查期間工作區有變動。", contract.criteria.len()),
            open_issues: problems,
            memory_hint: None,
        })
        .await;
        Ok(())
    }

    // ------------------------------------------------------------------ 討論

    pub(super) async fn roundtable(self: &Arc<Self>) -> Result<()> {
        let rounds = rounds_for(&self.spec);
        for r in 1..=rounds {
            let plans = self.spec.participants.iter().map(|p| self.plan(p, Role::Panelist, self.r(r), prompts::ask_panelist(r), Access::ReadOnly)).collect();
            let turns = self.parallel(plans).await?;
            if turns.iter().all(|t| !t.ok) {
                bail!("第 {r} 輪所有與談人都失敗");
            }
        }
        let synth = self.spec.judge.clone().unwrap_or_else(|| self.spec.participants[0].clone());
        let s = self
            .turn(self.plan(&synth, Role::Synthesizer, self.r(rounds + 1), prompts::ask_synthesizer(), Access::ReadOnly), self.visible_now().await)
            .await?;
        if !s.ok {
            bail!("總結失敗：{}", s.error.unwrap_or_default());
        }
        let parsed = prompts::parse_grade(&s.text);
        if parsed == Some(EvidenceGrade::Confirmed) {
            self.note(NoteLevel::Info, "總結者自評「已確認」，但討論本身沒有直接觀察或測試，等級上限為「推論」。".into()).await;
        }
        let advice = prompts::section(&s.text, "建議");
        self.set_verdict(Verdict {
            outcome: "synthesized".into(),
            headline: advice.as_deref().map(|a| prompts::headline(a, 120)).unwrap_or_else(|| prompts::headline(&s.text, 120)),
            grade: parsed.unwrap_or(EvidenceGrade::Candidate).min(EvidenceGrade::Inferred),
            summary: advice.unwrap_or_else(|| compact::truncate_chars(&s.text, 600)),
            open_issues: list_items(prompts::section(&s.text, "待驗證").as_deref()),
            memory_hint: None,
        })
        .await;
        Ok(())
    }

    // ------------------------------------------------------------------ 辯論

    pub(super) async fn debate(self: &Arc<Self>) -> Result<()> {
        let pro = self.spec.participants[0].clone();
        let con = self.spec.participants.get(1).cloned().unwrap_or_else(|| pro.clone());
        let rounds = rounds_for(&self.spec);
        for r in 1..=rounds {
            let turns = self
                .parallel(vec![
                    self.plan(&pro, Role::Proponent, self.r(r), prompts::ask_proponent(r), Access::ReadOnly),
                    self.plan(&con, Role::Opponent, self.r(r), prompts::ask_opponent(r), Access::ReadOnly),
                ])
                .await?;
            if turns.iter().all(|t| !t.ok) {
                bail!("第 {r} 輪正反方都失敗");
            }
        }
        let judges: Vec<Participant> = match &self.spec.judge {
            Some(j) => vec![j.clone()],
            None => {
                let mut v = vec![pro.clone()];
                if con.provider != pro.provider {
                    v.push(con.clone());
                }
                v
            }
        };
        let cross = judges.len() > 1;
        let plans = judges.iter().map(|j| self.plan(j, Role::Judge, self.r(rounds + 1), prompts::ask_judge(cross), Access::ReadOnly)).collect();
        let rulings: Vec<Turn> = self.parallel(plans).await?.into_iter().filter(|t| t.ok).collect();
        if rulings.is_empty() {
            bail!("裁判發言失敗");
        }
        let winners: Vec<Option<Winner>> = rulings.iter().map(|t| prompts::parse_winner(&t.text)).collect();
        let grades: Vec<EvidenceGrade> = rulings.iter().filter_map(|t| prompts::parse_grade(&t.text)).collect();
        let first = &rulings[0];
        let advice = prompts::section(&first.text, "建議");
        let open_issues = list_items(prompts::section(&first.text, "待驗證").as_deref());
        let agreed = winners.iter().all(|w| w.is_some() && *w == winners[0]);
        let verdict = if agreed {
            let w = winners[0].unwrap();
            Verdict {
                outcome: "judged".into(),
                headline: format!("勝方：{}{}", w.label(), if cross { "（交叉裁判一致）" } else { "" }),
                grade: grades.iter().copied().min().unwrap_or(EvidenceGrade::Candidate).min(EvidenceGrade::Inferred),
                summary: advice.unwrap_or_else(|| compact::truncate_chars(&first.text, 600)),
                open_issues,
                memory_hint: None,
            }
        } else {
            let detail: Vec<String> = rulings
                .iter()
                .zip(&winners)
                .map(|(t, w)| format!("{} 判 {}", t.family.label(), w.map_or("（未表態）", |w| w.label())))
                .collect();
            Verdict {
                outcome: "split".into(),
                headline: format!("裁判意見分歧：{}", detail.join("、")),
                grade: EvidenceGrade::Candidate,
                summary: advice.unwrap_or_else(|| compact::truncate_chars(&first.text, 600)),
                open_issues,
                memory_hint: None,
            }
        };
        self.set_verdict(verdict).await;
        Ok(())
    }

    // ------------------------------------------------------------------ 方案工作坊

    fn synthesizer(&self) -> Participant {
        self.spec.judge.clone().unwrap_or_else(|| self.spec.participants[0].clone())
    }

    /// The planner whose provider differs from `other`, else the second planner, else `other`.
    fn counterpart(&self, other: &Participant) -> Participant {
        self.spec
            .participants
            .iter()
            .find(|p| p.provider != other.provider)
            .or_else(|| self.spec.participants.get(1))
            .cloned()
            .unwrap_or_else(|| other.clone())
    }

    pub(super) async fn workshop(self: &Arc<Self>) -> Result<()> {
        if let Some(st) = self.spec.stage.clone() {
            return self.team_stage(&st).await;
        }
        if self.spec.deliver {
            return self.deliver().await;
        }
        let synth = self.synthesizer();
        let resumed = self.resume.lock().unwrap().take();
        if resumed.is_none() {
            // 1. Independent proposals.
            self.set_phase("提案").await;
            let r1 = self.next_round().await;
            let plans = self.spec.participants.iter().map(|p| self.plan(p, Role::Planner, r1, prompts::ask_planner(), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Plan))).collect();
            let proposals = self.parallel(plans).await?;
            if proposals.iter().all(|t| !t.ok) {
                bail!("所有提案者都失敗");
            }

            // 2. Cross-critique.
            self.set_phase("互評").await;
            let r2 = self.next_round().await;
            let plans = self.spec.participants.iter().map(|p| self.plan(p, Role::Critic, r2, prompts::ask_critic(), Access::ReadOnly)).collect();
            let critiques = self.parallel(plans).await?;
            if critiques.iter().all(|t| !t.ok) {
                self.note(NoteLevel::Warn, "互評全部失敗，直接以提案進行整合。".into()).await;
            }

            // 3. Synthesis.
            self.set_phase("整合").await;
            let r3 = self.next_round().await;
            let s = self.turn(self.plan(&synth, Role::Synthesizer, r3, prompts::ask_plan_synthesis(), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Plan)), self.visible_now().await).await?;
            if !s.ok {
                bail!("整合方案失敗：{}", s.error.unwrap_or_default());
            }
            let mut plan_text = prompts::extract_plan(&s.text);

            // 3b. Red team + one revision.
            if self.spec.red_team {
                self.set_phase("紅隊審視").await;
                let red = self.counterpart(&synth);
                let r4 = self.next_round().await;
                let rt = self.turn(self.plan(&red, Role::Critic, r4, prompts::ask_red_team(), Access::ReadOnly), self.visible_now().await).await?;
                if rt.ok {
                    self.set_phase("修訂方案").await;
                    let r5 = self.next_round().await;
                    let s2 = self
                        .turn(self.plan(&synth, Role::Synthesizer, r5, prompts::ask_plan_revise("紅隊的意見"), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Plan)), self.visible_now().await)
                        .await?;
                    if s2.ok {
                        plan_text = prompts::extract_plan(&s2.text);
                    }
                }
            }
            self.set_plan(Plan { text: plan_text, verify_command: self.spec.verify_command.clone(), ..Default::default() }).await;
        }

        // 4. Human approval gate.
        if !self.approval_loop(&synth, resumed).await? {
            return Ok(());
        }

        // 5–7. Build in an isolated worktree, verify, review against acceptance criteria.
        self.ensure_workspace().await;
        let builder = self.spec.builder.clone().unwrap_or_else(|| self.spec.participants[0].clone());
        let reviewer = self.spec.reviewer.clone().unwrap_or_else(|| self.counterpart(&builder));
        let verify_cmd = self.current_plan().await.verify_command.or_else(|| self.spec.verify_command.clone());
        if verify_cmd.is_none() {
            self.note(NoteLevel::Warn, "沒有設定驗證指令：審查通過最多只能算「推論」。".into()).await;
        }
        self.plan_build_loop(&builder, &reviewer, verify_cmd, None).await
    }

    // ------------------------------------------------------------------ 交付流程 (v0.7)

    /// 交付流程: requirements analyst (lead) → architect (the other family) designs and assigns
    /// tasks → **your approval** (the acceptance criteria are sealed here) → one builder turn per
    /// task, as assigned, in one worktree, each followed by the project's check → acceptance by
    /// the v0.6 loop (verify → spec review → quality review → bounded fixes by the lead).
    pub(super) async fn deliver(self: &Arc<Self>) -> Result<()> {
        let lead = self.spec.participants[0].clone();
        let other = self.spec.participants.get(1).cloned().unwrap_or_else(|| lead.clone());
        if let Some(c) = self.spec.continue_from.clone() {
            return self.deliver_continued(&lead, &other, c).await;
        }
        let resumed = self.resume.lock().unwrap().take();
        if resumed.is_none() {
            self.set_phase("需求分析").await;
            let r1 = self.next_round().await;
            let req = self
                .turn(self.plan(&lead, Role::Analyst, r1, format!("{}{}", pipeline::ask_requirements(), pipeline::runtime_note(self.settings.container_runner)), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Analyze)), self.visible_now().await)
                .await?;
            if !req.ok {
                bail!("需求分析失敗：{}", req.error.unwrap_or_default());
            }
            self.set_phase("設計與任務分派").await;
            let r2 = self.next_round().await;
            let design = self
                .turn(self.plan(&other, Role::Architect, r2, format!("{}{}", pipeline::ask_design(&self.builder_names(&lead, &other)), pipeline::runtime_note(self.settings.container_runner)), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Design)), self.visible_now().await)
                .await?;
            if !design.ok {
                self.note(NoteLevel::Warn, "架構師發言失敗：文件只有需求分析，執行者會依需求分析直接實作。".into()).await;
            }
            let text = pipeline::compose(&req.text, design.ok.then_some(design.text.as_str()));
            let tasks = self.assign(pipeline::parse_tasks(&text), &lead, &other);
            // Shown in the approval box from the start (it was empty until 核准 before).
            let verify_command = match self.spec.verify_command.clone() {
                Some(v) => Some(v),
                None => {
                    let doc = pipeline::doc_verify_command(&text);
                    if let Some(cmd) = &doc {
                        self.note(NoteLevel::Info, format!("沒有指定驗證指令：改用文件「驗證指令」寫的 `{cmd}`（核准前可以修改）。")).await;
                    }
                    doc
                }
            };
            self.set_plan(Plan { text, verify_command, ..Default::default() }).await;
            self.set_pipeline(Pipeline { tasks, docs: vec![] }).await;
        }

        // ★ The document goes to you; approving seals AC1…ACn (approval_loop).
        if !self.approval_loop(&lead, resumed).await? {
            return Ok(());
        }

        self.ensure_workspace().await;
        let plan = self.current_plan().await;
        // The approved text may have been edited or revised: the board comes from it.
        let mut board = Pipeline { tasks: self.assign(pipeline::parse_tasks(&plan.text), &lead, &other), docs: vec![] };
        let rel = pipeline::doc_path(&self.session_id);
        let title = self.ctl.record.lock().await.title.clone();
        let file = self.cwd().join(&rel);
        let written = file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&file, format!("# {title}\n\n{}\n", plan.text.trim())));
        match written {
            Ok(()) => {
                board.docs.push(rel.clone());
                self.note(NoteLevel::Info, format!("核准的文件已寫入工作區：{rel}")).await;
            }
            Err(e) => self.note(NoteLevel::Warn, format!("無法寫入文件 {rel}：{e}")).await,
        }
        self.set_pipeline(board.clone()).await;
        let verify_cmd = plan.verify_command.clone().or_else(|| self.spec.verify_command.clone());
        if verify_cmd.is_none() {
            self.note(NoteLevel::Warn, "沒有設定驗證指令：審查通過最多只能算「推論」。".into()).await;
        }

        let mut last_ok: Option<Turn> = None;
        for i in 0..board.tasks.len() {
            let task = board.tasks[i].clone();
            let worker = self.worker_for(&task, &lead, &other);
            board.tasks[i].status = "running".into();
            self.set_pipeline(board.clone()).await;
            self.set_phase(&format!("實作 {}", task.id)).await;
            let round = self.next_round().await;
            let t = self
                .turn(self.plan(&worker, Role::Builder, round, pipeline::ask_build_task(&task, &board.tasks), Access::Write).with_skills(skills::skills_for(None, Op::Build)), self.visible_now().await)
                .await?;
            let verify = match (&verify_cmd, t.ok) {
                (Some(c), true) => {
                    self.set_phase("驗證").await;
                    Some(self.verify(c, round).await?)
                }
                _ => None,
            };
            board.tasks[i].status = if t.ok { "done" } else { "failed" }.into();
            board.tasks[i].verify_ok = verify.as_ref().map(|v| v.ok);
            board.tasks[i].turn = Some(t.index);
            let level = if t.ok { NoteLevel::Info } else { NoteLevel::Warn };
            self.note(level, pipeline::task_note(&task, family_name(self.family_of(&worker)), t.ok, verify.as_ref())).await;
            self.set_pipeline(board.clone()).await;
            if t.ok {
                last_ok = Some(t);
            }
        }
        let Some(last) = last_ok else {
            bail!("所有任務的執行者都失敗");
        };
        let reviewer = self.acceptance_reviewer(&board, &lead, &other);
        // Fixes go to the family that is not reviewing (2026-12-02: the lead fixed and the lead
        // reviewed, so every revision was self-reviewed).
        let fixer = if reviewer.provider == lead.provider { other.clone() } else { lead.clone() };
        self.note(
            NoteLevel::Info,
            format!("驗收：由 {} 依封存的驗收標準逐條審查；需要修訂時由 {} 修正。", family_name(self.family_of(&reviewer)), family_name(self.family_of(&fixer))),
        )
        .await;
        self.plan_build_loop(&fixer, &reviewer, verify_cmd, Some(last)).await
    }

    /// 接續: the document, contract, board and worktree came from the earlier session
    /// (`start_session`); your answers are the first fix, then acceptance runs again.
    async fn deliver_continued(self: &Arc<Self>, lead: &Participant, other: &Participant, c: Continuation) -> Result<()> {
        self.ensure_workspace().await;
        let plan = self.current_plan().await;
        let board = self.ctl.record.lock().await.pipeline.clone().unwrap_or(Pipeline { tasks: vec![], docs: vec![] });
        let verify_cmd = plan.verify_command.clone().or_else(|| self.spec.verify_command.clone());
        let reviewer = self.acceptance_reviewer(&board, lead, other);
        let fixer = if reviewer.provider == lead.provider { other.clone() } else { lead.clone() };
        self.note(
            NoteLevel::Info,
            format!("接續：{} 先依你的回答修改，{} 再依同一份驗收合約逐條審查。", family_name(self.family_of(&fixer)), family_name(self.family_of(&reviewer))),
        )
        .await;
        if !c.waived.is_empty() {
            self.note(NoteLevel::Info, format!("你確認算通過：{}（記為通過，證據是你的確認，不再審查）。", c.waived.join("、"))).await;
        }
        let fix = format!("使用者看過上一次的結果後回答（以這些為準；說「算通過」的條件不要再改）：\n{}", c.feedback.trim());
        self.plan_build_loop_from(&fixer, &reviewer, verify_cmd, None, Some(fix)).await
    }

    fn family_of(&self, p: &Participant) -> Family {
        self.engine.provider(&p.provider).map(|x| x.family()).unwrap_or(Family::Claude)
    }

    /// Who the architect may assign, by the names the document uses.
    fn builder_names(&self, lead: &Participant, other: &Participant) -> String {
        let (a, b) = (family_name(self.family_of(lead)), family_name(self.family_of(other)));
        if a == b {
            a.to_string()
        } else {
            format!("{a}、{b}")
        }
    }

    /// Resolve each task's named owner (Claude / Codex) to one of the two participants.
    fn assign(&self, mut tasks: Vec<PipelineTask>, lead: &Participant, other: &Participant) -> Vec<PipelineTask> {
        for t in tasks.iter_mut() {
            t.provider = self.worker_for(t, lead, other).provider;
        }
        tasks
    }

    fn worker_for(&self, task: &PipelineTask, lead: &Participant, other: &Participant) -> Participant {
        let want = match task.owner.as_str() {
            "Claude" => Some(Family::Claude),
            "Codex" => Some(Family::Gpt),
            _ => None,
        };
        match want {
            Some(f) if self.family_of(other) == f && self.family_of(lead) != f => other.clone(),
            _ => lead.clone(),
        }
    }

    /// The participant that built fewer tasks reviews (the other family on a tie).
    fn acceptance_reviewer(&self, board: &Pipeline, lead: &Participant, other: &Participant) -> Participant {
        if lead.provider == other.provider {
            return other.clone();
        }
        let built = |p: &Participant| board.tasks.iter().filter(|t| t.provider == p.provider && t.status == "done").count();
        if built(other) > built(lead) {
            lead.clone()
        } else {
            other.clone()
        }
    }

    // ------------------------------------------------------------------ 專案團隊

    /// One team stage (v0.5, red-team #6): producers in parallel → integrator (review and
    /// write the document) → the workshop's approval gate. With a single producer and no
    /// integrator, the producer's output is the document. Revisions go to the stage owner.
    async fn team_stage(self: &Arc<Self>, st: &team::StageSpec) -> Result<()> {
        let owner = st.owner().participant.clone();
        let resumed = self.resume.lock().unwrap().take();
        if resumed.is_none() {
            self.set_phase("團隊產出").await;
            let r1 = self.next_round().await;
            let has_integrator = st.integrator.is_some();
            let plans = st
                .producers
                .iter()
                .map(|c| self.team_plan(&c.participant, Role::Planner, r1, team::ask_producer(st.kind, c, has_integrator), &c.roles).with_skills(skills::skills_for(Some((st.kind, has_integrator)), Op::Produce)))
                .collect();
            let outputs = self.parallel(plans).await?;
            if outputs.iter().all(|t| !t.ok) {
                bail!("這個階段的團隊成員全部失敗");
            }
            let doc_turn = match &st.integrator {
                Some(int) => {
                    self.set_phase("審查與整合").await;
                    let r2 = self.next_round().await;
                    let ask = team::ask_integrator(st.kind, int, &st.producers);
                    let t = self.turn(self.team_plan(&int.participant, Role::Synthesizer, r2, ask, &int.roles).with_skills(skills::skills_for(Some((st.kind, true)), Op::Integrate)), self.visible_now().await).await?;
                    if !t.ok {
                        bail!("審查與整合失敗：{}", t.error.unwrap_or_default());
                    }
                    t
                }
                None => outputs.into_iter().next().filter(|t| t.ok).ok_or_else(|| anyhow::anyhow!("團隊成員發言失敗"))?,
            };
            self.set_plan(Plan { text: team::extract_stage_doc(&doc_turn.text), ..Default::default() }).await;
        }
        self.approval_loop(&owner, resumed).await?;
        Ok(())
    }

    /// Returns `true` to proceed to the build, `false` when the session ends with the plan.
    async fn approval_loop(self: &Arc<Self>, synth: &Participant, mut pending: Option<GateDecision>) -> Result<bool> {
        // 交付流程: one automatic request to the analyst when the contract has gaps.
        let mut gaps_sent_back = false;
        loop {
            let decision = match pending.take() {
                Some(d) => d,
                None if self.spec.auto_approve => GateDecision::Approve { plan: None, verify_command: None },
                None => self.await_gate().await?,
            };
            let mut plan = self.current_plan().await;
            match decision {
                GateDecision::Approve { plan: edited, verify_command } => {
                    if let Some(t) = edited.map(|t| t.trim().to_string()).filter(|t| !t.is_empty() && *t != plan.text.trim()) {
                        plan.text = t;
                        plan.edited = true;
                    }
                    if let Some(v) = verify_command.map(|v| v.trim().to_string()) {
                        plan.verify_command = (!v.is_empty()).then_some(v);
                    }
                    // v0.9: nothing given (a new folder detects nothing) → the command the
                    // architect wrote under 「## 驗證指令」, said in the log.
                    if plan.verify_command.is_none() && self.spec.verify_command.is_none() && !self.spec.plan_only {
                        if let Some(cmd) = crate::pipeline::doc_verify_command(&plan.text) {
                            self.note(NoteLevel::Info, format!("沒有指定驗證指令：改用文件「驗證指令」寫的 `{cmd}`。")).await;
                            plan.verify_command = Some(cmd);
                        }
                    }
                    // 交付流程 (2026-12-02): every condition needs a way to be verified. Gaps go back
                    // to the analyst once, automatically; then you approve the fixed version. Never
                    // stuck: if gaps remain (or no revision is left), it continues and says so.
                    if self.spec.deliver && !self.spec.plan_only && self.spec.stage.is_none() {
                        let gaps = crate::review::contract_gaps(crate::review::parse_contract(&plan.text).as_ref());
                        if !gaps.is_empty() {
                            if !gaps_sent_back && plan.revision < MAX_PLAN_REVISIONS {
                                gaps_sent_back = true;
                                self.set_plan(plan.clone()).await;
                                self.note(NoteLevel::Info, format!("驗收合約不完整（{}）：先請分析師補齊，補好再請你核准。", gaps.join("；"))).await;
                                pending = Some(GateDecision::Revise {
                                    feedback: format!(
                                        "驗收合約不完整：{}。請只補齊驗收標準：每一條結尾寫「（驗證：怎麼判定，例如哪個測試或可觀察的行為）」，其他內容不要改。",
                                        gaps.join("；")
                                    ),
                                    comments: vec![],
                                    plan_revision: None,
                                });
                                continue;
                            }
                            self.note(NoteLevel::Warn, format!("驗收合約仍不完整（{}）：照樣開始，審查時這幾條要特別附證據。", gaps.join("；"))).await;
                        }
                    }
                    plan.approved = true;
                    plan.decided_at = Some(now_ms());
                    // v0.6: seal the acceptance contract from exactly the approved text.
                    if !self.spec.plan_only && self.spec.stage.is_none() {
                        plan.contract = crate::review::parse_contract(&plan.text);
                        match &plan.contract {
                            None => self.note(NoteLevel::Warn, "方案裡切不出驗收條件：實作後改用文字審查，結論最高為推論。".into()).await,
                            Some(c) => {
                                self.note(NoteLevel::Info, format!("驗收合約：{} 條（{}），封存 {}。", c.criteria.len(), c.source, &c.sha256[..12])).await;
                                for n in &c.notes {
                                    self.note(NoteLevel::Warn, format!("驗收合約：{n}")).await;
                                }
                            }
                        }
                    }
                    let rev = plan.revision + 1;
                    let edited = plan.edited;
                    self.set_plan(plan.clone()).await;
                    self.note(
                        NoteLevel::Info,
                        format!(
                            "方案已核准（第 {rev} 版{}{}）。",
                            if edited { "，經你修改" } else { "" },
                            if self.spec.auto_approve { "，自動核准" } else { "" }
                        ),
                    )
                    .await;
                    if self.spec.plan_only {
                        // Say what happened and what comes next, not just "no build" (v0.8.2).
                        let headline = match &self.spec.stage {
                            Some(st) => format!(
                                "「{}」已核准（第 {}／{} 階段）——這一階段只產出文件；回到工作流開始下一階段",
                                st.kind.label(),
                                st.kind.index() + 1,
                                crate::team::StageKind::ALL.len()
                            ),
                            None => "方案已核准（這個專案設定為只產出方案；要實作請到「專案」頁按「交給 Agent 團隊」）".to_string(),
                        };
                        self.plan_verdict(&plan, &headline).await;
                        return Ok(false);
                    }
                    return Ok(true);
                }
                GateDecision::Revise { feedback, comments, .. } => {
                    let request = prompts::revision_request(&feedback, &comments, &plan.blocks);
                    if request.trim().is_empty() {
                        continue;
                    }
                    let feedback = {
                        let mut f = feedback.trim().to_string();
                        for c in &comments {
                            let heading = plan.blocks.iter().find(|b| b.id == c.block_id).map(|b| b.heading.clone()).unwrap_or_else(|| c.heading.clone());
                            if !f.is_empty() {
                                f.push('\n');
                            }
                            f.push_str(&format!("「{heading}」：{}", c.text.trim()));
                        }
                        f
                    };
                    if plan.revision >= MAX_PLAN_REVISIONS {
                        self.note(NoteLevel::Guard, format!("已達方案修訂上限（{MAX_PLAN_REVISIONS} 次）：請直接修改文字後核准，或結束。")).await;
                        continue;
                    }
                    plan.feedback.push(feedback.clone());
                    self.set_plan(plan.clone()).await;
                    self.set_phase("修訂方案").await;
                    let r = self.next_round().await;
                    let turn_plan = match &self.spec.stage {
                        Some(st) => self.team_plan(synth, Role::Synthesizer, r, team::ask_revise(st, &request), &st.owner().roles).with_skills(skills::skills_for(Some((st.kind, st.integrator.is_some())), Op::Revise)),
                        None if self.spec.deliver => self.plan(synth, Role::Analyst, r, pipeline::ask_revise(&request, &plan.text), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Analyze)),
                        None => self.plan(synth, Role::Synthesizer, r, prompts::ask_plan_revise(&request), Access::ReadOnly).with_skills(skills::skills_for(None, Op::Plan)),
                    };
                    let s = self.turn(turn_plan, self.visible_now().await).await?;
                    if s.ok {
                        let before = std::mem::take(&mut plan.text);
                        plan.text = match &self.spec.stage {
                            Some(_) => team::extract_stage_doc(&s.text),
                            None => prompts::extract_plan(&s.text),
                        };
                        if self.spec.deliver {
                            let dropped = pipeline::dropped_sections(&before, &plan.text);
                            if !dropped.is_empty() {
                                self.note(NoteLevel::Warn, format!("修訂後的文件少了這幾節：{}。核准前請確認；需要的話從上一版的發言補回來。", dropped.join("、"))).await;
                            }
                        }
                        plan.revision += 1;
                        self.set_plan(plan).await;
                    } else {
                        self.note(NoteLevel::Warn, "修訂方案失敗，保留上一版。".into()).await;
                    }
                }
                GateDecision::Reject { reason } => {
                    if let Some(r) = reason.filter(|r| !r.trim().is_empty()) {
                        self.note(NoteLevel::Info, format!("你決定不實作：{r}")).await;
                    }
                    self.plan_verdict(&plan, "方案保留，未實作").await;
                    return Ok(false);
                }
            }
        }
    }

    async fn plan_verdict(&self, plan: &Plan, headline: &str) {
        let synth_grade = {
            let r = self.ctl.record.lock().await;
            r.turns.iter().rev().find(|t| t.role == Role::Synthesizer && t.ok).and_then(|t| prompts::parse_grade(&t.text))
        };
        self.set_verdict(Verdict {
            outcome: "planned".into(),
            headline: headline.into(),
            grade: synth_grade.unwrap_or(EvidenceGrade::Candidate).min(EvidenceGrade::Inferred),
            summary: compact::truncate_chars(&plan.text, 1500),
            open_issues: list_items(prompts::section(&plan.text, "驗收標準").as_deref()),
            memory_hint: None,
        })
        .await;
    }
}

fn family_name(f: Family) -> &'static str {
    match f {
        Family::Claude => "Claude",
        Family::Gpt => "Codex",
    }
}

/// The last revision request as verdict lines: each failing condition with its suggested fix
/// on the same line, so the result page never shows a cross without a way forward.
fn open_with_fixes(feedback: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for line in feedback.lines() {
        if let Some(fix) = line.trim_start().strip_prefix("建議修法：").filter(|_| line.starts_with("  ")) {
            if let Some(last) = out.last_mut() {
                last.push_str(&format!(" → 建議：{fix}"));
            }
        } else if !line.starts_with("  ") {
            out.push(line.to_string());
        }
    }
    out.truncate(10);
    out
}

#[cfg(test)]
mod fix_tests {
    #[test]
    fn open_issues_carry_the_suggested_fix_on_the_same_line() {
        let fb = "驗證指令失敗
AC1：空輸入
  審查者：沒處理
  建議修法：入口檢查空輸入
AC2：匯出
  審查者：缺欄位";
        assert_eq!(
            super::open_with_fixes(fb),
            vec!["驗證指令失敗".to_string(), "AC1：空輸入 → 建議：入口檢查空輸入".into(), "AC2：匯出".into()]
        );
    }
}

/// Does any text file of the work tree contain `needle` (a test name)? Skips dependency and
/// build folders; stops after 20 000 files or 2 MB per file.
fn tree_contains(root: &std::path::Path, needle: &str) -> bool {
    const SKIP: &[&str] = &[".git", "node_modules", "target", ".venv", "venv", "__pycache__", "dist", "build", ".next"];
    let mut stack = vec![root.to_path_buf()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            match e.file_type() {
                Ok(t) if t.is_dir() => {
                    if !SKIP.contains(&name.as_str()) {
                        stack.push(p);
                    }
                }
                Ok(t) if t.is_file() => {
                    seen += 1;
                    if seen > 20_000 {
                        return false;
                    }
                    if e.metadata().is_ok_and(|m| m.len() <= 2_000_000) && std::fs::read(&p).is_ok_and(|b| b.windows(needle.len()).any(|w| w == needle.as_bytes())) {
                        return true;
                    }
                }
                _ => {}
            }
        }
    }
    false
}


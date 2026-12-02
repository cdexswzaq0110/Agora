//! 議題 (v0.9): write an idea down, have Claude and Codex discuss it, turn it into a 專案.

use anyhow::{anyhow, bail, Result};
use serde::Deserialize;
use std::sync::Arc;

use super::quick_ops::QuickStarted;
use super::Engine;
use crate::issues::{self, Issue, IssueStatus};
use crate::model::*;
use crate::quick::{Preset, QuickRequest};

#[derive(Clone, Debug, Deserialize)]
pub struct NewIssue {
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PromoteIssue {
    #[serde(default)]
    pub verify_command: Option<String>,
    #[serde(default)]
    pub auto_approve: Option<bool>,
}

impl Engine {
    fn load_issue(&self, id: &str) -> Result<Issue> {
        if !issues::valid_issue_id(id) {
            bail!("無效的議題 id");
        }
        self.store.load_issue(id).ok_or_else(|| anyhow!("找不到議題"))
    }

    pub fn create_issue(&self, n: NewIssue) -> Result<Issue> {
        let text = n.text.trim();
        if text.is_empty() {
            bail!("請寫下想法");
        }
        if text.chars().count() > issues::MAX_TEXT {
            bail!("想法最多 {} 字", issues::MAX_TEXT);
        }
        let project_id = match n.project_id {
            Some(p) => self.project(&p).ok_or_else(|| anyhow!("找不到程式庫"))?.id,
            None => self.projects().first().ok_or_else(|| anyhow!("還沒有程式庫"))?.id.clone(),
        };
        let title = n.title.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| crate::prompts::headline(text, 40));
        if title.chars().count() > issues::MAX_TITLE {
            bail!("標題最多 {} 字", issues::MAX_TITLE);
        }
        let now = now_ms();
        let issue = Issue { id: new_id("i"), project_id, title, text: text.to_string(), status: IssueStatus::Idea, discussions: vec![], project_session: None, created_at: now, updated_at: now };
        self.store.save_issue(&issue)?;
        Ok(issue)
    }

    /// Newest first; `project_id` narrows to one 程式庫.
    pub fn issues(&self, project_id: Option<&str>) -> Vec<Issue> {
        self.store.issues().into_iter().filter(|i| project_id.is_none_or(|p| i.project_id == p)).collect()
    }

    pub fn issue(&self, id: &str) -> Result<Issue> {
        self.load_issue(id)
    }

    pub fn set_issue_status(&self, id: &str, status: IssueStatus) -> Result<Issue> {
        let mut i = self.load_issue(id)?;
        if !matches!(status, IssueStatus::Idea | IssueStatus::Closed) {
            bail!("只能改成「想法」或「先擱置」");
        }
        i.status = status;
        i.updated_at = now_ms();
        self.store.save_issue(&i)?;
        Ok(i)
    }

    /// Only the record goes; its discussion and project sessions stay.
    pub fn delete_issue(&self, id: &str) -> Result<()> {
        self.load_issue(id)?;
        self.store.delete_issue(id)
    }

    /// Claude and Codex discuss the idea (a read-only roundtable: proposals, responses, a synthesis).
    pub async fn discuss_issue(self: &Arc<Self>, id: &str) -> Result<SessionRecord> {
        let mut i = self.load_issue(id)?;
        let (a, b, _) = self.quick_cast(None, None)?;
        let mut spec = SessionSpec::new(&i.project_id, Mode::Roundtable, vec![a, b], &issues::discussion_prompt(&i));
        spec.title = Some(format!("討論：{}", i.title));
        spec.rounds = Some(2);
        let s = self.start(spec).await?;
        i.discussions.push(s.id.clone());
        if i.status == IssueStatus::Idea {
            i.status = IssueStatus::Discussing;
        }
        i.updated_at = now_ms();
        self.store.save_issue(&i)?;
        Ok(s)
    }

    /// Turn the idea into a 專案: 完整流程 with the idea and the latest discussion's conclusion.
    pub async fn promote_issue(self: &Arc<Self>, id: &str, p: PromoteIssue) -> Result<QuickStarted> {
        let mut i = self.load_issue(id)?;
        let conclusion = i
            .discussions
            .iter()
            .rev()
            .filter_map(|sid| self.store.load_session(sid))
            .find(|s| s.status == Status::Done)
            .and_then(|s| s.turns.iter().rev().find(|t| t.role == Role::Synthesizer && t.ok).map(|t| t.text.clone()).or_else(|| s.verdict.map(|v| v.summary)));
        let req = QuickRequest {
            project_id: Some(i.project_id.clone()),
            path: None,
            create_folder: None,
            preset: Some(Preset::Deliver),
            prompt: issues::project_prompt(&i, conclusion.as_deref()),
            verify_command: p.verify_command,
            builder: None,
            reviewer: None,
            isolate: Some(true),
            title: Some(i.title.clone()),
            auto_approve: p.auto_approve,
            maintenance: None,
        };
        let started = self.start_quick(req).await?;
        i.status = IssueStatus::Promoted;
        i.project_session = Some(started.session.id.clone());
        i.updated_at = now_ms();
        self.store.save_issue(&i)?;
        Ok(started)
    }
}

//! Deleting things from Agora (v0.8.2): a session record, a 專案團隊 workflow, a 程式庫.
//! Only Agora's own records are removed — never a file in your folders. An isolated worktree
//! that was never applied is discarded with its session (it lives in Agora's data folder).

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use std::path::PathBuf;

use super::Engine;
use crate::git;
use crate::model::*;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Deleted {
    pub sessions: u32,
    pub workflows: u32,
    pub deliveries: u32,
    /// Isolated worktrees that were never applied, discarded with their sessions.
    pub worktrees: u32,
}

impl Engine {
    async fn is_running(&self, id: &str) -> bool {
        self.running.lock().await.contains_key(id)
    }

    /// Discard a session's worktree if it was never applied (or discarded) — best effort.
    async fn drop_worktree(&self, r: &SessionRecord) -> bool {
        let Some(ws) = r.workspace.as_ref() else { return false };
        if ws.kind != WorkspaceKind::Worktree || ws.state != WorkspaceState::Active {
            return false;
        }
        let (Some(root), Some(branch)) = (ws.root.clone(), ws.branch.clone()) else { return false };
        let Some(project) = self.project(&r.spec.project_id) else { return false };
        git::remove(&PathBuf::from(&project.path), &PathBuf::from(root), &branch).await.is_ok()
    }

    /// Delete one session record. A running session must be stopped first; a 專案團隊 stage
    /// is deleted with its workflow.
    pub async fn delete_session(&self, id: &str) -> Result<Deleted> {
        let r = self.store.load_session(id).ok_or_else(|| anyhow!("找不到專案"))?;
        if self.is_running(id).await {
            bail!("專案還在進行（或停在核准關卡）；先按「停止」再刪除");
        }
        if let Some(st) = &r.spec.stage {
            if self.store.load_workflow(&st.workflow_id).is_some() {
                bail!("這是專案團隊工作流的一個階段：請到工作流頁刪除整個工作流");
            }
        }
        let worktrees = u32::from(self.drop_worktree(&r).await);
        self.store.delete_session(id)?;
        Ok(Deleted { sessions: 1, worktrees, ..Default::default() })
    }

    /// Delete a 專案團隊 workflow and its stage sessions (tasks handed to a workshop are
    /// ordinary sessions and stay).
    pub async fn delete_workflow(&self, id: &str) -> Result<Deleted> {
        let w = self.store.load_workflow(id).ok_or_else(|| anyhow!("找不到工作流"))?;
        let stage_ids: Vec<String> = w.stages.iter().filter_map(|s| s.session_id.clone()).collect();
        for sid in &stage_ids {
            if self.is_running(sid).await {
                bail!("工作流有階段正在進行；先到那個階段按「停止」再刪除");
            }
        }
        let mut out = Deleted { workflows: 1, ..Default::default() };
        for sid in &stage_ids {
            if self.store.load_session(sid).is_some() {
                self.store.delete_session(sid)?;
                out.sessions += 1;
            }
        }
        self.store.delete_workflow(id)?;
        Ok(out)
    }

    /// Remove a 程式庫 from Agora with everything Agora recorded about it (sessions, workflows,
    /// delivery records, backlog). The folder and every file in it stay as they are — including
    /// `docs/agora/`, so the delivery records come back if you add the folder again.
    pub async fn delete_project(&self, id: &str) -> Result<Deleted> {
        let project = self.project(id).ok_or_else(|| anyhow!("找不到程式庫"))?;
        let sessions: Vec<SessionRecord> = self.store.sessions().into_iter().filter(|s| s.spec.project_id == project.id).collect();
        for s in &sessions {
            if self.is_running(&s.id).await {
                bail!("這個程式庫還有專案正在進行（「{}」）；先停止再移除", s.title);
            }
        }
        let mut out = Deleted::default();
        for s in &sessions {
            if self.drop_worktree(s).await {
                out.worktrees += 1;
            }
            self.store.delete_session(&s.id)?;
            out.sessions += 1;
        }
        for w in self.store.workflows().into_iter().filter(|w| w.project_id == project.id) {
            self.store.delete_workflow(&w.id)?;
            out.workflows += 1;
        }
        for d in self.store.deliveries(&project.id) {
            self.store.delete_delivery(&d.id)?;
            out.deliveries += 1;
        }
        self.store.delete_work_items(&project.id)?;
        for i in self.store.issues().into_iter().filter(|i| i.project_id == project.id) {
            self.store.delete_issue(&i.id)?;
        }
        let rest: Vec<Project> = self.store.projects().into_iter().filter(|p| p.id != project.id).collect();
        self.store.save_projects(&rest)?;
        // Never leave Agora without a 程式庫: the sandbox comes back when the last one goes.
        self.store.ensure_default_project()?;
        Ok(out)
    }
}

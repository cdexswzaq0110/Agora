//! 一鍵預設 (v0.7) on the engine: resolve the folder to a 程式庫, pick who builds and who
//! reviews, guess the verification command, then start an ordinary session through
//! `Engine::start` — the same validation, budget, quota guard and worktree as any session.

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;

use super::Engine;
use crate::model::*;
use crate::quick::{self, Preset, QuickRequest, VerifySuggestion};

/// A new project's folder: created when missing, but only one level deep (its parent must
/// exist), so a typo does not leave a chain of stray folders. Returns whether it was created.
fn create_project_folder(dir: &Path) -> Result<bool> {
    if dir.is_dir() {
        return Ok(false);
    }
    if dir.is_relative() {
        bail!("請填完整路徑（例如 C:\\Users\\你\\my-app）：{}", dir.display());
    }
    match dir.parent() {
        Some(parent) if parent.is_dir() => {
            std::fs::create_dir(dir).map_err(|e| anyhow!("無法建立資料夾 {}：{e}", dir.display()))?;
            Ok(true)
        }
        _ => bail!("上一層資料夾不存在：{}", dir.display()),
    }
}

/// What a client shows before starting: where, who, and which command proves it works.
#[derive(Clone, Debug, Serialize)]
pub struct QuickPreview {
    pub project_id: Option<String>,
    pub path: String,
    pub verify: Option<VerifySuggestion>,
    pub builder: String,
    pub reviewer: String,
    pub presets: Vec<PresetInfo>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PresetInfo {
    pub id: Preset,
    pub label: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct QuickStarted {
    pub session: SessionRecord,
    pub project: Project,
    pub preset: Preset,
    /// The command the session runs, and where it came from (`detected` / `given` / `none`).
    pub verify_command: Option<String>,
    pub verify_source: &'static str,
    pub verify_reason: Option<String>,
    pub notes: Vec<String>,
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        let c = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let s = c.display().to_string().trim_end_matches(['\\', '/']).to_string();
        if cfg!(windows) {
            s.to_lowercase()
        } else {
            s
        }
    };
    norm(a) == norm(b)
}

impl Engine {
    /// Demo mode: the setting, or `AGORA_DEMO=1` (`agora-server --demo`).
    pub fn demo_mode(&self) -> bool {
        self.settings().demo_mode || std::env::var("AGORA_DEMO").is_ok_and(|v| v == "1")
    }

    /// The 程式庫 for a folder: an existing one with the same (canonical) path, else a new one
    /// named after the folder.
    pub fn project_for_path(&self, path: &str) -> Result<Project> {
        let path = path.trim();
        let dir = Path::new(path);
        if !dir.is_dir() {
            bail!("找不到資料夾：{path}");
        }
        if let Some(p) = self.projects().into_iter().find(|p| same_dir(Path::new(&p.path), dir)) {
            return Ok(p);
        }
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.is_empty()).unwrap_or_else(|| path.to_string());
        self.create_project(&name, path)
    }

    /// A ready provider of `family`: real CLIs first (mocks first in demo mode). A provider
    /// whose health check failed is skipped; one not checked yet counts as ready.
    fn pick_family(&self, family: Family) -> Option<String> {
        let prefer_mock = self.demo_mode();
        let ready: Vec<_> = self
            .providers()
            .into_iter()
            .filter(|p| p.family() == family && self.health_of(p.id()).map_or(true, |h| h.ok))
            .collect();
        ready.iter().find(|p| p.is_mock() == prefer_mock).or_else(|| ready.first()).map(|p| p.id().to_string())
    }

    /// Who builds and who reviews. Default: Claude builds, the GPT family reviews; when one
    /// family has no ready provider, the other does both jobs (and the session says so).
    pub fn quick_cast(&self, builder: Option<&str>, reviewer: Option<&str>) -> Result<(Participant, Participant, Vec<String>)> {
        let mut notes = Vec::new();
        let given = |id: Option<&str>| -> Result<Option<String>> {
            match id.map(str::trim).filter(|s| !s.is_empty()) {
                None => Ok(None),
                Some(id) if self.provider(id).is_some() => Ok(Some(id.to_string())),
                Some(id) => bail!("找不到模型提供者：{id}"),
            }
        };
        let b = match given(builder)? {
            Some(id) => id,
            None => self
                .pick_family(Family::Claude)
                .or_else(|| self.pick_family(Family::Gpt))
                .ok_or_else(|| anyhow!("沒有可用的模型：請先在設定確認 Claude Code 或 Codex 已登入"))?,
        };
        let b_family = self.provider(&b).map(|p| p.family()).unwrap_or(Family::Claude);
        let other = if b_family == Family::Claude { Family::Gpt } else { Family::Claude };
        let r = match given(reviewer)? {
            Some(id) => id,
            None => self.pick_family(other).unwrap_or_else(|| {
                notes.push(format!("找不到可用的 {} 模型，改由同一家模型審查。", other.label()));
                b.clone()
            }),
        };
        Ok((Participant::new(&b), Participant::new(&r), notes))
    }

    fn quick_project(&self, project_id: Option<&str>, path: Option<&str>) -> Result<Project> {
        match (project_id.map(str::trim).filter(|s| !s.is_empty()), path.map(str::trim).filter(|s| !s.is_empty())) {
            (Some(id), _) => self.project(id).ok_or_else(|| anyhow!("找不到程式庫")),
            (None, Some(p)) => self.project_for_path(p),
            (None, None) => bail!("請指定程式庫或資料夾"),
        }
    }

    /// Everything a client needs to render the quick form — nothing is created.
    pub fn quick_preview(&self, project_id: Option<&str>, path: Option<&str>) -> Result<QuickPreview> {
        let (pid, dir) = match (project_id.map(str::trim).filter(|s| !s.is_empty()), path.map(str::trim).filter(|s| !s.is_empty())) {
            (Some(id), _) => {
                let p = self.project(id).ok_or_else(|| anyhow!("找不到程式庫"))?;
                (Some(p.id), p.path)
            }
            (None, Some(p)) => {
                if !Path::new(p).is_dir() {
                    bail!("找不到資料夾：{p}");
                }
                let existing = self.projects().into_iter().find(|x| same_dir(Path::new(&x.path), Path::new(p))).map(|x| x.id);
                (existing, p.to_string())
            }
            (None, None) => bail!("請指定程式庫或資料夾"),
        };
        let (b, r, notes) = self.quick_cast(None, None)?;
        Ok(QuickPreview {
            project_id: pid,
            verify: quick::suggest_verify(Path::new(&dir)),
            path: dir,
            builder: b.provider,
            reviewer: r.provider,
            presets: Preset::all().into_iter().map(|p| PresetInfo { id: p, label: p.label(), description: p.describe() }).collect(),
            notes,
        })
    }

    /// Start a preset. The returned session is an ordinary one: follow it with the usual
    /// events, `decide` (完整交付's gate), `diff`, `apply` and `discard` endpoints.
    pub async fn start_quick(self: &Arc<Self>, req: QuickRequest) -> Result<QuickStarted> {
        let preset = req.preset.ok_or_else(|| anyhow!("請選擇「小修改」或「交給 Agent 團隊」"))?;
        let created = match (req.create_folder, req.project_id.as_deref().map(str::trim).filter(|s| !s.is_empty()), req.path.as_deref().map(str::trim)) {
            (Some(true), None, Some(p)) if !p.is_empty() => create_project_folder(Path::new(p))?,
            _ => false,
        };
        let project = self.quick_project(req.project_id.as_deref(), req.path.as_deref())?;
        let (builder, reviewer, mut notes) = self.quick_cast(req.builder.as_deref(), req.reviewer.as_deref())?;
        if created {
            notes.insert(0, format!("已建立新資料夾 {}，並加入成程式庫「{}」。", project.path, project.name));
        }
        let (verify_command, verify_source, verify_reason) = match req.verify_command.as_deref().map(str::trim) {
            Some("") => (None, "none", None),
            Some(c) => (Some(c.to_string()), "given", None),
            None => match quick::suggest_verify(Path::new(&project.path)) {
                Some(s) => (Some(s.command), "detected", Some(s.reason)),
                None => {
                    notes.push("找不到這個專案的測試指令：結論最高只能是「推論」。".into());
                    (None, "none", None)
                }
            },
        };
        let mut spec = quick::spec_for(preset, &project.id, &req.prompt, builder, reviewer, verify_command.clone(), req.isolate.unwrap_or(true));
        spec.title = req.title.clone();
        spec.maintenance = req.maintenance.clone();
        // Unattended runs (the end-to-end eval) need it for 完整交付 too, or it waits at the gate.
        if req.auto_approve == Some(true) && matches!(preset, Preset::Deliver | Preset::Full) {
            spec.auto_approve = true;
            notes.push(if preset == Preset::Deliver { "全自動：需求分析與設計完成後不停下來等你核准，直接實作。" } else { "全自動：方案完成後不停下來等你核准，直接實作。" }.into());
        }
        // Maintenance sessions are started by the engine itself (`start_maintenance`).
        let session = if spec.maintenance.is_some() { self.start_session(spec).await? } else { self.start(spec).await? };
        Ok(QuickStarted { session, project, preset, verify_command, verify_source, verify_reason, notes })
    }
}

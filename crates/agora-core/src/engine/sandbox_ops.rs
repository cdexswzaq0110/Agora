//! 隔離執行 on the engine (v0.10): is Docker up, is the runner image built, build it, switch it on.
//! The container itself is used by the runner (`Runner::container`) and `verify::run_verify_in`.

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

use super::Engine;
use crate::container::{self, RUNNER_DOCKERFILE, RUNNER_IMAGE};

#[derive(Clone, Debug, Serialize)]
pub struct RunnerStatus {
    pub enabled: bool,
    pub image: String,
    pub docker: bool,
    pub image_ready: bool,
    pub building: bool,
    /// The end of the last build's output.
    pub log: String,
    /// What is wrong, in words (`None` when ready).
    pub problem: Option<String>,
    /// The runner's own logins (never yours): ready when the image exists.
    pub logins: Option<container::Logins>,
}

impl Engine {
    pub async fn runner_status(&self) -> RunnerStatus {
        let check = container::check(RUNNER_IMAGE).await;
        let problem = check.as_ref().err().map(|e| format!("{e:#}"));
        // Read before any await: a std mutex guard must not live across one (Send).
        let log = self.runner_log.lock().unwrap().clone();
        let logins = if check.is_ok() { Some(self.runner_logins_fresh().await) } else { None };
        RunnerStatus {
            enabled: self.settings().container_runner,
            image: RUNNER_IMAGE.into(),
            docker: problem.as_deref().is_none_or(|p| !p.contains("Docker")),
            image_ready: check.is_ok(),
            building: self.runner_building.load(Ordering::SeqCst),
            log,
            logins,
            problem,
        }
    }

    /// The runner's login state, cached for five minutes (each check starts a container).
    pub async fn runner_logins(&self) -> container::Logins {
        let cached = self.runner_login_cache.lock().unwrap().clone();
        if let Some((at, l)) = cached {
            if at.elapsed() < Duration::from_secs(300) {
                return l;
            }
        }
        self.runner_logins_fresh().await
    }

    async fn runner_logins_fresh(&self) -> container::Logins {
        let l = container::logins(RUNNER_IMAGE).await;
        *self.runner_login_cache.lock().unwrap() = Some((std::time::Instant::now(), l.clone()));
        l
    }

    /// Log a CLI in inside the runner (its own home volume): opens a terminal window where you
    /// follow the CLI's instructions. Your own login on this machine is not touched.
    pub fn runner_login(&self, cli: &str) -> Result<()> {
        let docker = container::docker().ok_or_else(|| anyhow!("找不到 docker"))?;
        let args = container::login_command(RUNNER_IMAGE, cli)?;
        *self.runner_login_cache.lock().unwrap() = None;
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let mut c = std::process::Command::new("cmd");
            // `start` takes the first quoted argument as the window title: quote it literally.
            c.arg("/C").arg("start").raw_arg("\"Agora 登入執行環境\"").arg(docker).args(&args);
            c.spawn().map_err(|e| anyhow!("無法開啟終端機：{e}"))?;
        }
        #[cfg(not(windows))]
        {
            let _ = (docker, args);
            bail!("請在終端機執行：docker {}", container::login_command(RUNNER_IMAGE, cli)?.join(" "));
        }
        Ok(())
    }

    /// At startup: remove containers a closed Agora left running, and dependency volumes of
    /// sessions whose worktree is gone. Says what it removed.
    pub async fn runner_housekeeping(&self) -> (usize, usize) {
        let containers = container::remove_leftovers().await;
        let active: std::collections::HashSet<String> = self
            .store
            .sessions()
            .into_iter()
            .filter(|s| s.workspace.as_ref().is_some_and(|w| w.state == crate::model::WorkspaceState::Active))
            .map(|s| container::deps_volume(&s.id).trim_start_matches(container::DEPS_PREFIX).to_string())
            .collect();
        let volumes = container::remove_deps_volumes(|id| active.contains(id)).await;
        (containers, volumes)
    }

    /// Turn 隔離執行 on or off. On requires a ready image, so a project never fails mid-way for it.
    pub async fn set_container_runner(&self, on: bool) -> Result<()> {
        if on {
            container::check(RUNNER_IMAGE).await?;
            let l = self.runner_logins_fresh().await;
            if !l.claude && !l.codex {
                bail!("執行環境裡還沒有登入任何 CLI：先按「登入 Claude」或「登入 Codex」（用的是執行環境自己的登入，不會動到你本機的）");
            }
        }
        self.update_settings(|s| s.container_runner = on)?;
        Ok(())
    }

    /// `docker build -t agora-runner:1 -` with the Dockerfile on stdin (no build context: nothing
    /// from your disk goes into the image). Runs in the background; poll `runner_status`.
    pub fn runner_build(self: &Arc<Self>) -> Result<()> {
        let docker = container::docker().ok_or_else(|| anyhow!("找不到 docker：請安裝並打開 Docker Desktop"))?;
        if self.runner_building.swap(true, Ordering::SeqCst) {
            bail!("執行環境正在建立中");
        }
        *self.runner_log.lock().unwrap() = "開始建立…".into();
        let e = self.clone();
        tokio::spawn(async move {
            let result: Result<String> = async {
                let mut c = tokio::process::Command::new(docker);
                c.args(["build", "--progress", "plain", "-t", RUNNER_IMAGE, "-"])
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .kill_on_drop(true);
                crate::provider::proc::no_window(&mut c);
                let mut child = c.spawn()?;
                if let Some(mut stdin) = child.stdin.take() {
                    stdin.write_all(RUNNER_DOCKERFILE.as_bytes()).await?;
                    stdin.shutdown().await?;
                }
                let out = tokio::time::timeout(Duration::from_secs(30 * 60), child.wait_with_output()).await.map_err(|_| anyhow!("建立逾時（30 分鐘）"))??;
                let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
                let tail: String = text.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
                if out.status.success() {
                    Ok(format!("已建立 {RUNNER_IMAGE}\n{tail}"))
                } else {
                    Err(anyhow!("建立失敗：\n{tail}"))
                }
            }
            .await;
            *e.runner_log.lock().unwrap() = match result {
                Ok(s) => s,
                Err(err) => format!("{err:#}"),
            };
            e.runner_building.store(false, Ordering::SeqCst);
        });
        Ok(())
    }
}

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
}

impl Engine {
    pub async fn runner_status(&self) -> RunnerStatus {
        let check = container::check(RUNNER_IMAGE).await;
        let problem = check.as_ref().err().map(|e| format!("{e:#}"));
        RunnerStatus {
            enabled: self.settings().container_runner,
            image: RUNNER_IMAGE.into(),
            docker: problem.as_deref().is_none_or(|p| !p.contains("Docker")),
            image_ready: check.is_ok(),
            building: self.runner_building.load(Ordering::SeqCst),
            log: self.runner_log.lock().unwrap().clone(),
            problem,
        }
    }

    /// Turn 隔離執行 on or off. On requires a ready image, so a project never fails mid-way for it.
    pub async fn set_container_runner(&self, on: bool) -> Result<()> {
        if on {
            container::check(RUNNER_IMAGE).await?;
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

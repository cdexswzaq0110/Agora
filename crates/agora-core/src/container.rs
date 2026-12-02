//! 隔離執行 (v0.10): run the steps that write files and run commands — the builder's CLI turn and
//! the verify command — inside a Docker container that sees only this session's worktree.
//!
//! The rest of Agora (UI, analysis, design, read-only reviews, diff, apply) stays on the host.
//! Inside the container the agent may run tests freely: the container is the boundary — no other
//! folder, no `~/.ssh`, no host environment variables, no Linux capabilities, non-root, memory and
//! process limits. Your CLI logins are copied into a dedicated folder per run (never the rest of
//! `~/.claude` or `~/.codex`) and a refreshed token is copied back only when the host file did not
//! change meanwhile.

use anyhow::{anyhow, bail, Result};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Bump when `docker/runner.Dockerfile` changes; the tag tells an old image from a new one.
pub const RUNNER_IMAGE: &str = "agora-runner:1";
pub const RUNNER_DOCKERFILE: &str = include_str!("../../../docker/runner.Dockerfile");
/// Mount point of the worktree inside the container.
pub const WORK: &str = "/work";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub image: String,
    /// Host folder mounted at `/work` (the worktree root).
    pub mount: PathBuf,
    /// Working directory inside the container (`/work` or `/work/<sub>`).
    pub workdir: String,
    /// Host folder with this run's copies of the CLI logins (`claude/`, `codex/`).
    pub home: PathBuf,
    /// Container name, so a stopped or timed-out run can be removed.
    pub name: String,
}

pub fn docker() -> Option<PathBuf> {
    crate::provider::resolve::find_in_path(&["docker.exe", "docker"])
}

impl Container {
    /// `cwd` must be `mount` or a folder inside it.
    pub fn new(image: &str, mount: &Path, cwd: &Path, home: PathBuf) -> Self {
        let sub = cwd.strip_prefix(mount).ok().map(|p| p.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")).unwrap_or_default();
        let workdir = if sub.is_empty() { WORK.to_string() } else { format!("{WORK}/{sub}") };
        Container { image: image.to_string(), mount: mount.to_path_buf(), workdir, home, name: format!("agora-{}", crate::model::random_hex(6)) }
    }

    /// `docker run …` arguments that start `program args…` inside the container. `stdin`: keep
    /// stdin open (the CLIs read the prompt from it).
    pub fn run_args(&self, program: &str, args: &[String], stdin: bool) -> Vec<String> {
        let mut a: Vec<String> = vec!["run".into(), "--rm".into()];
        if stdin {
            a.push("-i".into());
        }
        a.extend(
            [
                "--init",
                "--name",
                &self.name,
                "--cap-drop",
                "ALL",
                "--security-opt",
                "no-new-privileges",
                "--memory",
                "4g",
                "--pids-limit",
                "512",
                "--mount",
                &format!("type=bind,source={},target={WORK}", self.mount.display()),
                "--mount",
                &format!("type=bind,source={},target=/home/agora/.claude", self.home.join("claude").display()),
                "--mount",
                &format!("type=bind,source={},target=/home/agora/.codex", self.home.join("codex").display()),
                "-e",
                "HOME=/home/agora",
                "-w",
                &self.workdir,
                &self.image,
                program,
            ]
            .map(String::from),
        );
        a.extend(args.iter().cloned());
        a
    }

    /// Removes the container when dropped (a stopped or timed-out run leaves it otherwise:
    /// killing the `docker` client does not stop the container).
    pub fn cleanup(&self) -> Cleanup {
        Cleanup { name: self.name.clone() }
    }
}

pub struct Cleanup {
    name: String,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Some(d) = docker() {
            let mut c = std::process::Command::new(d);
            c.args(["rm", "-f", &self.name]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                c.creation_flags(0x0800_0000);
            }
            let _ = c.spawn();
        }
    }
}

// ------------------------------------------------------------------ CLI logins

fn host_home() -> PathBuf {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// `(host file, file inside the run's home)`: only the two login files, nothing else.
fn login_files(home: &Path) -> [(PathBuf, PathBuf); 2] {
    let h = host_home();
    [(h.join(".claude").join(".credentials.json"), home.join("claude").join(".credentials.json")), (h.join(".codex").join("auth.json"), home.join("codex").join("auth.json"))]
}

/// What the host files looked like when copied in (to decide later whether to copy back).
pub struct Logins {
    pairs: Vec<(PathBuf, PathBuf, Option<SystemTime>, Vec<u8>)>,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Copy the CLI logins into `home` for one run.
pub fn prepare_logins(home: &Path) -> Result<Logins> {
    std::fs::create_dir_all(home.join("claude"))?;
    std::fs::create_dir_all(home.join("codex"))?;
    let mut pairs = Vec::new();
    for (host, inner) in login_files(home) {
        match std::fs::read(&host) {
            Ok(bytes) => {
                std::fs::write(&inner, &bytes)?;
                pairs.push((host.clone(), inner, mtime(&host), bytes));
            }
            Err(_) => {
                let _ = std::fs::remove_file(&inner);
            }
        }
    }
    Ok(Logins { pairs })
}

impl Logins {
    /// A CLI that refreshed its token inside the container wrote a newer file: copy it back, but
    /// only when the host file is still what was copied in (never overwrite a newer host login).
    pub fn sync_back(&self) {
        for (host, inner, host_mtime, copied) in &self.pairs {
            let Ok(now_inner) = std::fs::read(inner) else { continue };
            let host_unchanged = mtime(host) == *host_mtime && std::fs::read(host).ok().as_ref() == Some(copied);
            if now_inner != *copied && host_unchanged && !now_inner.is_empty() {
                let _ = std::fs::write(host, &now_inner);
            }
        }
    }
}

// ------------------------------------------------------------------ availability

/// Docker answers, and the runner image exists. `Err` says what to do in words.
pub async fn check(image: &str) -> Result<()> {
    let d = docker().ok_or_else(|| anyhow!("找不到 docker：請安裝並打開 Docker Desktop"))?;
    let run = |args: Vec<&str>| {
        let d = d.clone();
        let args: Vec<String> = args.into_iter().map(String::from).collect();
        async move {
            let mut c = tokio::process::Command::new(d);
            c.args(&args).stdin(std::process::Stdio::null()).kill_on_drop(true);
            crate::provider::proc::no_window(&mut c);
            tokio::time::timeout(std::time::Duration::from_secs(15), c.output()).await
        }
    };
    match run(vec!["info", "--format", "{{.ServerVersion}}"]).await {
        Ok(Ok(o)) if o.status.success() => {}
        _ => bail!("Docker 沒有在執行：請打開 Docker Desktop"),
    }
    match run(vec!["image", "inspect", "--format", "{{.Id}}", image]).await {
        Ok(Ok(o)) if o.status.success() => Ok(()),
        _ => bail!("還沒有建立執行環境 {image}：到「設定 → 隔離執行」按「建立執行環境」"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_sees_only_the_worktree_and_two_login_folders() {
        let mount = PathBuf::from(r"C:\Agora\worktrees\s-1");
        let c = Container::new(RUNNER_IMAGE, &mount, &mount.join("app"), PathBuf::from(r"C:\Agora\runner-home"));
        assert_eq!(c.workdir, "/work/app");
        let a = c.run_args("claude", &["-p".into()], true);
        let s = a.join(" ");
        assert!(s.starts_with("run --rm -i --init --name agora-"), "{s}");
        for must in ["--cap-drop ALL", "--security-opt no-new-privileges", "--memory 4g", "--pids-limit 512", "-w /work/app", "agora-runner:1 claude -p"] {
            assert!(s.contains(must), "{must} in {s}");
        }
        let mounts: Vec<&String> = a.iter().filter(|x| x.starts_with("type=bind")).collect();
        assert_eq!(mounts.len(), 3, "worktree + two login folders, nothing else: {mounts:?}");
        assert!(mounts[0].ends_with("target=/work") && mounts[0].contains(r"C:\Agora\worktrees\s-1"));
        assert!(!s.contains("-e ANTHROPIC") && !s.contains("--env-file"), "no host environment is passed");
        assert_eq!(Container::new(RUNNER_IMAGE, &mount, &mount, PathBuf::new()).workdir, "/work");
        assert!(!c.run_args("sh", &[], false).contains(&"-i".to_string()));
    }

    #[test]
    fn the_dockerfile_is_non_root_and_has_both_agents() {
        assert!(RUNNER_DOCKERFILE.contains("USER agora"));
        assert!(RUNNER_DOCKERFILE.contains("@anthropic-ai/claude-code") && RUNNER_DOCKERFILE.contains("@openai/codex"));
        assert!(!RUNNER_DOCKERFILE.contains("COPY "), "no build context: nothing from disk goes into the image");
    }
}

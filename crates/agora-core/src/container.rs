//! 隔離執行 (v0.10): run the steps that write files and run commands — the builder's CLI turn and
//! the verify command — inside a Docker container, so nothing they do can damage this machine.
//!
//! The rest of Agora (UI, analysis, design, read-only reviews, diff, apply) stays on the host.
//! What protects the host (docs/tech/19-docker-and-security.md):
//!
//! - **Files**: only the session's worktree is mounted (`/work`). Its `.git` is read-only, so a
//!   `git reset --hard` inside cannot touch your repository.
//! - **Dependencies**: `node_modules` and `.venv` are Docker volumes over the worktree, so a Linux
//!   `npm install` / `pip install` never writes into your folder; download caches live in the
//!   runner's own home volume.
//! - **Logins**: the container has its own login (`agora-runner-home` volume, logged in once from
//!   設定). Your `~/.claude` and `~/.codex` are never mounted, read or written — a token refresh
//!   inside cannot log out the CLIs on this machine.
//! - **Process**: no host environment variables, no Linux capabilities, non-root, memory sized
//!   from Docker's total, process limit; one container at a time; every container is labelled and
//!   leftovers are removed at startup.

use anyhow::{anyhow, bail, Result};
use std::path::{Path, PathBuf};

/// Bump when `docker/runner.Dockerfile` changes; the tag tells an old image from a new one.
pub const RUNNER_IMAGE: &str = "agora-runner:1";
pub const RUNNER_DOCKERFILE: &str = include_str!("../../../docker/runner.Dockerfile");
/// Mount point of the worktree inside the container.
pub const WORK: &str = "/work";
/// The runner's own home (logins, npm/pip caches). Never your home folder.
pub const HOME_VOLUME: &str = "agora-runner-home";
/// Every container Agora starts carries this label, so leftovers can be found and removed.
pub const LABEL: &str = "org.agora.run=1";
/// Per-session dependency volumes start with this.
pub const DEPS_PREFIX: &str = "agora-deps-";
const MEMORY_CAP_BYTES: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub image: String,
    /// Host folder mounted at `/work` (the worktree root, or the project in direct mode).
    pub mount: PathBuf,
    /// Working directory inside the container (`/work` or `/work/<sub>`).
    pub workdir: String,
    /// Volumes over `node_modules` / `.venv` for this session (`agora-deps-<session>-…`).
    pub deps: String,
    /// `--memory` value (e.g. `4g`, or less on a smaller Docker Desktop).
    pub memory: String,
    /// Container name, so a stopped or timed-out run can be removed.
    pub name: String,
}

pub fn docker() -> Option<PathBuf> {
    crate::provider::resolve::find_in_path(&["docker.exe", "docker"])
}

/// A `--mount` value: docker parses it as CSV, so a path with a comma or a quote is quoted.
fn mount_arg(kind: &str, source: &str, target: &str, readonly: bool) -> String {
    let src = format!("source={source}");
    let src = if src.contains(',') || src.contains('"') { format!("\"{}\"", src.replace('"', "\"\"")) } else { src };
    format!("type={kind},{src},target={target}{}", if readonly { ",readonly" } else { "" })
}

/// Half of Docker's memory, at most 4 GB, at least 1 GB.
pub fn memory_for(docker_total_bytes: Option<u64>) -> String {
    let bytes = docker_total_bytes.map(|t| (t / 2).min(MEMORY_CAP_BYTES)).unwrap_or(MEMORY_CAP_BYTES).max(1024 * 1024 * 1024);
    format!("{}m", bytes / (1024 * 1024))
}

/// Dependency volume names for a session (ASCII, docker-safe).
pub fn deps_volume(session_id: &str) -> String {
    let safe: String = session_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    format!("{DEPS_PREFIX}{safe}")
}

impl Container {
    /// `cwd` must be `mount` or a folder inside it.
    pub fn new(image: &str, mount: &Path, cwd: &Path, session_id: &str, memory: String) -> Self {
        let sub = cwd.strip_prefix(mount).ok().map(|p| p.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")).unwrap_or_default();
        let workdir = if sub.is_empty() { WORK.to_string() } else { format!("{WORK}/{sub}") };
        Container { image: image.to_string(), mount: mount.to_path_buf(), workdir, deps: deps_volume(session_id), memory, name: format!("agora-{}", crate::model::random_hex(6)) }
    }

    /// `docker run …` arguments that start `program args…` inside the container. `stdin`: keep
    /// stdin open (the CLIs read the prompt from it).
    pub fn run_args(&self, program: &str, args: &[String], stdin: bool) -> Vec<String> {
        let mut a: Vec<String> = vec!["run".into(), "--rm".into()];
        if stdin {
            a.push("-i".into());
        }
        let mut s = |x: &str| a.push(x.to_string());
        for x in ["--init", "--label", LABEL, "--name", &self.name, "--cap-drop", "ALL", "--security-opt", "no-new-privileges", "--memory", &self.memory, "--pids-limit", "512"] {
            s(x);
        }
        a.push("--mount".into());
        a.push(mount_arg("bind", &self.mount.display().to_string(), WORK, false));
        // The repository's metadata is read-only: nothing inside can rewrite history or refs.
        if self.mount.join(".git").exists() {
            a.push("--mount".into());
            a.push(mount_arg("bind", &self.mount.join(".git").display().to_string(), &format!("{WORK}/.git"), true));
        }
        // Linux installs go into volumes, never into your folder.
        for (suffix, dir) in [("node", "node_modules"), ("venv", ".venv")] {
            a.push("--mount".into());
            a.push(mount_arg("volume", &format!("{}-{suffix}", self.deps), &format!("{}/{dir}", self.workdir), false));
        }
        a.push("--mount".into());
        a.push(mount_arg("volume", HOME_VOLUME, "/home/agora", false));
        // The session's own Python venv (made by `prepare_deps`) comes first on PATH: `python`,
        // `pip install` and `python -m pytest` all use it, so an install by a builder is there
        // for the verify run too (2026-12-18: the builder installed httpx into `.venv` and
        // verify ran the system `python3` without it).
        let venv = format!("{}/.venv", self.workdir);
        let path = format!("PATH={venv}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
        let virtual_env = format!("VIRTUAL_ENV={venv}");
        for x in ["-e", "HOME=/home/agora", "-e", &virtual_env, "-e", &path, "-w", &self.workdir, &self.image, program] {
            a.push(x.to_string());
        }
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

fn quiet(cmd: &mut std::process::Command) {
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Some(d) = docker() {
            let mut c = std::process::Command::new(d);
            c.args(["rm", "-f", &self.name]);
            quiet(&mut c);
            let _ = c.spawn();
        }
    }
}

async fn docker_out(args: &[&str], secs: u64) -> Option<std::process::Output> {
    let d = docker()?;
    let mut c = tokio::process::Command::new(d);
    c.args(args).stdin(std::process::Stdio::null()).kill_on_drop(true);
    crate::provider::proc::no_window(&mut c);
    tokio::time::timeout(std::time::Duration::from_secs(secs), c.output()).await.ok()?.ok()
}

/// Remove every Agora container still around (a run interrupted by closing Agora). Called at
/// startup, when no run of this Agora can be in progress. Returns how many were removed.
pub async fn remove_leftovers() -> usize {
    let Some(out) = docker_out(&["ps", "-aq", "--filter", &format!("label={LABEL}")], 15).await else { return 0 };
    let ids: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if ids.is_empty() {
        return 0;
    }
    let mut args = vec!["rm", "-f"];
    args.extend(ids.iter().map(String::as_str));
    let _ = docker_out(&args, 60).await;
    ids.len()
}

/// Remove dependency volumes of sessions whose worktree is gone (applied, discarded, deleted).
pub async fn remove_deps_volumes(keep: impl Fn(&str) -> bool) -> usize {
    let Some(out) = docker_out(&["volume", "ls", "-q", "--filter", &format!("name={DEPS_PREFIX}")], 15).await else { return 0 };
    let stale: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|n| n.starts_with(DEPS_PREFIX))
        .filter(|n| {
            let id = n.trim_start_matches(DEPS_PREFIX).trim_end_matches("-node").trim_end_matches("-venv");
            !keep(id)
        })
        .map(String::from)
        .collect();
    if stale.is_empty() {
        return 0;
    }
    let mut args = vec!["volume", "rm", "-f"];
    args.extend(stale.iter().map(String::as_str));
    let _ = docker_out(&args, 60).await;
    stale.len()
}

/// New Docker volumes belong to root; the runner user (uid 10001) must own the session's
/// dependency volumes before it can install into them. A short root container that sees only
/// those two empty volumes (no host folder) does it.
pub async fn prepare_deps(c: &Container) -> Result<()> {
    let node = mount_arg("volume", &format!("{}-node", c.deps), "/v/node", false);
    let venv = mount_arg("volume", &format!("{}-venv", c.deps), "/v/venv", false);
    let out = docker_out(&["run", "--rm", "--label", LABEL, "--user", "0", "--mount", &node, "--mount", &venv, &c.image, "chown", "10001:10001", "/v/node", "/v/venv"], 60)
        .await
        .ok_or_else(|| anyhow!("無法準備依賴 volume"))?;
    if !out.status.success() {
        bail!("無法準備依賴 volume：{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    // A venv at the path it is mounted at in every turn (its scripts carry that path), seeing
    // the image's pytest. Made once per session; an existing one is kept.
    let at = format!("{}/.venv", c.workdir);
    let venv_here = mount_arg("volume", &format!("{}-venv", c.deps), &at, false);
    let script = format!("test -x {at}/bin/python || python3 -m venv --system-site-packages {at}");
    let out = docker_out(&["run", "--rm", "--label", LABEL, "--user", "10001:10001", "-e", "HOME=/tmp", "--mount", &venv_here, &c.image, "sh", "-c", &script], 120)
        .await
        .ok_or_else(|| anyhow!("無法建立 Python venv"))?;
    if !out.status.success() {
        bail!("無法建立 Python venv：{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

/// The two dependency volumes of one session (after 套用 or 丟棄).
pub async fn remove_session_deps(session_id: &str) {
    let v = deps_volume(session_id);
    let _ = docker_out(&["volume", "rm", "-f", &format!("{v}-node"), &format!("{v}-venv")], 30).await;
}

// ------------------------------------------------------------------ the runner's own login

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Logins {
    /// `claude auth status` inside says logged in with a subscription.
    pub claude: bool,
    /// `codex login status` inside says ChatGPT (not an API key).
    pub codex: bool,
    /// What the CLIs said, for the settings page.
    pub detail: String,
}

/// Login state inside the runner home volume. An API-key login does not count (billing guard).
pub async fn logins(image: &str) -> Logins {
    let home = mount_arg("volume", HOME_VOLUME, "/home/agora", false);
    let script = "claude auth status 2>&1; echo '---'; codex login status 2>&1";
    let Some(out) = docker_out(&["run", "--rm", "--label", LABEL, "--cap-drop", "ALL", "--mount", &home, "-e", "HOME=/home/agora", image, "sh", "-lc", script], 60).await else {
        return Logins { detail: "無法啟動執行環境".into(), ..Default::default() };
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (c, x) = text.split_once("---").unwrap_or((&text, ""));
    // A subscription login only: `"authMethod": "claude.ai"` (an API-key or console login does not count).
    let claude = c.contains("\"loggedIn\": true") && c.contains("\"authMethod\": \"claude.ai\"");
    let codex = x.contains("ChatGPT");
    Logins { claude, codex, detail: text.trim().chars().take(600).collect() }
}

/// The command that logs a CLI in inside the runner home, in a terminal you can type in.
pub fn login_command(image: &str, cli: &str) -> Result<Vec<String>> {
    let program: &[&str] = match cli {
        "claude" => &["claude", "auth", "login", "--claudeai"],
        "codex" => &["codex", "login", "--device-auth"],
        _ => bail!("只能登入 claude 或 codex"),
    };
    let mut a: Vec<String> = ["run", "-it", "--rm", "--label", LABEL, "--cap-drop", "ALL", "--security-opt", "no-new-privileges", "--mount"].map(String::from).to_vec();
    a.push(mount_arg("volume", HOME_VOLUME, "/home/agora", false));
    a.extend(["-e", "HOME=/home/agora", image].map(String::from));
    a.extend(program.iter().map(|s| s.to_string()));
    Ok(a)
}

// ------------------------------------------------------------------ availability

/// Docker answers and the runner image exists: `Ok(total memory of Docker, if known)`.
/// `Err` says what to do in words.
pub async fn check(image: &str) -> Result<Option<u64>> {
    docker().ok_or_else(|| anyhow!("找不到 docker：請安裝並打開 Docker Desktop"))?;
    let info = docker_out(&["info", "--format", "{{.MemTotal}}"], 15).await;
    let total = match info {
        Some(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok(),
        _ => bail!("Docker 沒有在執行：請打開 Docker Desktop"),
    };
    match docker_out(&["image", "inspect", "--format", "{{.Id}}", image], 15).await {
        Some(o) if o.status.success() => Ok(total),
        _ => bail!("還沒有建立執行環境 {image}：到「設定 → 隔離執行」按「建立執行環境」"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(mount: &Path) -> Container {
        Container::new(RUNNER_IMAGE, mount, &mount.join("app"), "s-1a2b", memory_for(Some(8 * 1024 * 1024 * 1024)))
    }

    #[test]
    fn the_container_sees_the_worktree_and_its_own_volumes_only() {
        let mount = PathBuf::from(r"C:\Agora\worktrees\s-1");
        let c = sample(&mount);
        assert_eq!(c.workdir, "/work/app");
        let a = c.run_args("claude", &["-p".into()], true);
        let s = a.join(" ");
        assert!(s.starts_with("run --rm -i --init --label org.agora.run=1 --name agora-"), "{s}");
        for must in ["--cap-drop ALL", "--security-opt no-new-privileges", "--memory 4096m", "--pids-limit 512", "-w /work/app", "agora-runner:1 claude -p"] {
            assert!(s.contains(must), "{must} in {s}");
        }
        let binds: Vec<&String> = a.iter().filter(|x| x.starts_with("type=bind")).collect();
        assert_eq!(binds.len(), 1, "only the worktree is bound from the host (no .git here): {binds:?}");
        assert!(binds[0].ends_with("target=/work"));
        assert!(s.contains("type=volume,source=agora-deps-s-1a2b-node,target=/work/app/node_modules"), "Linux installs go to a volume");
        assert!(s.contains("type=volume,source=agora-deps-s-1a2b-venv,target=/work/app/.venv"));
        assert!(s.contains("type=volume,source=agora-runner-home,target=/home/agora"), "its own login, not yours");
        assert!(s.contains("-e VIRTUAL_ENV=/work/app/.venv -e PATH=/work/app/.venv/bin:"), "the session venv first on PATH: {s}");
        assert!(!s.contains(".claude") && !s.contains(".codex") && !s.contains("--env-file"), "your logins and environment never go in");
        assert!(!c.run_args("sh", &[], false).contains(&"-i".to_string()));
    }

    #[test]
    fn a_repository_folder_has_its_git_mounted_read_only() {
        let dir = std::env::temp_dir().join(format!("agora-ct-{}", crate::model::random_hex(4)));
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let c = Container::new(RUNNER_IMAGE, &dir, &dir, "s-x", "2048m".into());
        let s = c.run_args("sh", &[], false).join(" ");
        assert!(s.contains("target=/work/.git,readonly"), "{s}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paths_with_commas_are_quoted_and_memory_follows_docker() {
        assert_eq!(mount_arg("bind", r"C:\a b\中文", "/work", false), r"type=bind,source=C:\a b\中文,target=/work");
        assert_eq!(mount_arg("bind", r"C:\a,b", "/work", true), r#"type=bind,"source=C:\a,b",target=/work,readonly"#);
        assert_eq!(memory_for(Some(8 * 1024 * 1024 * 1024)), "4096m");
        assert_eq!(memory_for(Some(4 * 1024 * 1024 * 1024)), "2048m", "half of a smaller Docker");
        assert_eq!(memory_for(Some(1024 * 1024 * 1024)), "1024m", "never below 1 GB");
        assert_eq!(deps_volume("s-1a2b/../x"), "agora-deps-s-1a2bx");
    }

    #[test]
    fn logins_happen_in_the_runner_home_never_with_an_api_key() {
        let a = login_command(RUNNER_IMAGE, "codex").unwrap().join(" ");
        assert!(a.contains("-it") && a.contains("source=agora-runner-home") && a.ends_with("codex login --device-auth"));
        assert!(login_command(RUNNER_IMAGE, "claude").unwrap().join(" ").ends_with("claude auth login --claudeai"));
        assert!(login_command(RUNNER_IMAGE, "bash").is_err());
    }

    /// Against a real Docker (`cargo test -p agora-core -- --ignored real_docker`): what a run does
    /// inside cannot damage the host folder beyond the files it is meant to change.
    #[tokio::test]
    #[ignore]
    async fn real_docker_cannot_damage_the_host() {
        let total = check(RUNNER_IMAGE).await.expect("Docker and the runner image");
        let dir = std::env::temp_dir().join(format!("agora 測試,{}", crate::model::random_hex(3)));
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::create_dir_all(dir.join("node_modules")).unwrap();
        std::fs::write(dir.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(dir.join("node_modules").join("host.txt"), "windows build\n").unwrap();
        let c = Container::new(RUNNER_IMAGE, &dir, &dir, &format!("s-test-{}", crate::model::random_hex(3)), memory_for(total));
        prepare_deps(&c).await.unwrap();
        let script = "set +e; echo new > made.txt; mkdir -p node_modules/pkg && echo linux > node_modules/pkg/x && echo deps-ok; \
                      echo hacked > .git/HEAD 2>/dev/null || echo git-ro; ls node_modules; id -u; \
                      env | grep -c -i api_key";
        let out = docker_out(&c.run_args("sh", &["-c".into(), script.into()], false).iter().map(String::as_str).collect::<Vec<_>>(), 120).await.unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(dir.join("made.txt").exists(), "the run may change the folder's files: {text}");
        assert!(text.contains("deps-ok") && !text.contains("host.txt"), "installs land in a volume that hides the host's node_modules: {text}");
        assert!(!dir.join("node_modules").join("pkg").exists(), "a Linux install never reaches the host folder");
        assert_eq!(std::fs::read_to_string(dir.join("node_modules").join("host.txt")).unwrap(), "windows build\n", "the host's own dependencies are untouched");
        assert!(text.contains("git-ro"), "{text}");
        assert_eq!(std::fs::read_to_string(dir.join(".git").join("HEAD")).unwrap(), "ref: refs/heads/main\n", ".git is read-only");
        assert!(text.contains("10001"), "not root: {text}");
        // The runner home has its own login once you sign in there (2026-12-09), so a credentials
        // file inside is expected; that yours is never mounted is checked on the arguments in
        // `the_container_sees_the_worktree_and_its_own_volumes_only`.
        assert!(text.trim_end().ends_with('0'), "no API key variables inside: {text}");
        remove_session_deps(c.deps.trim_start_matches(DEPS_PREFIX)).await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Against a real Docker: `python`, `pip` and `python -m pytest` use the session's venv, so
    /// what a builder installs is there for the verify run, and nothing lands in the shared
    /// login home (2026-12-18 BrandRadar run: `pip install --user` went into agora-runner-home).
    #[tokio::test]
    #[ignore]
    async fn real_docker_python_uses_the_session_venv() {
        let total = check(RUNNER_IMAGE).await.expect("Docker and the runner image");
        let dir = std::env::temp_dir().join(format!("agora-venv-{}", crate::model::random_hex(3)));
        std::fs::create_dir_all(&dir).unwrap();
        let c = Container::new(RUNNER_IMAGE, &dir, &dir, &format!("s-test-{}", crate::model::random_hex(3)), memory_for(total));
        prepare_deps(&c).await.unwrap();
        prepare_deps(&c).await.unwrap(); // a second turn keeps the venv
        let script = "set +e; command -v python; python -c 'import sys; print(sys.prefix)'; python -m pytest --version 2>&1 | head -1; \
                      command -v pip; python -m pip install --quiet --no-index /nonexistent 2>/dev/null; python -m site --user-site";
        let out = docker_out(&c.run_args("sh", &["-c".into(), script.into()], false).iter().map(String::as_str).collect::<Vec<_>>(), 120).await.unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(text.contains("/work/.venv/bin/python\n"), "python is the venv's: {text}");
        assert!(text.contains("/work/.venv\n"), "sys.prefix is the venv: {text}");
        assert!(text.contains("pytest"), "the image's pytest is visible: {text}");
        assert!(text.contains("/work/.venv/bin/pip"), "pip installs into the venv: {text}");
        // The verify command goes through the real path, not a copy of its arguments: a login
        // shell there once reset PATH and every verify said `python: not found` (lesson 0032).
        let cancel = tokio_util::sync::CancellationToken::new();
        let v = crate::verify::run_verify_in("python -c 'import sys; print(sys.prefix)'", &dir, 1, std::time::Duration::from_secs(120), &cancel, Some(&c)).await;
        assert!(v.ok && v.output_tail.contains("/work/.venv"), "verify sees the venv's python: {}", v.output_tail);
        remove_session_deps(c.deps.trim_start_matches(DEPS_PREFIX)).await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Against a real Docker: a container a closed Agora left running is removed at startup, and
    /// only labelled ones.
    #[tokio::test]
    #[ignore]
    async fn real_docker_leftovers_are_removed() {
        check(RUNNER_IMAGE).await.expect("Docker and the runner image");
        let ours = format!("agora-leftover-{}", crate::model::random_hex(3));
        let theirs = format!("someone-else-{}", crate::model::random_hex(3));
        docker_out(&["run", "-d", "--rm", "--label", LABEL, "--name", &ours, RUNNER_IMAGE, "sleep", "300"], 60).await.unwrap();
        docker_out(&["run", "-d", "--rm", "--name", &theirs, RUNNER_IMAGE, "sleep", "300"], 60).await.unwrap();
        assert!(remove_leftovers().await >= 1);
        let running = |name: String| async move {
            let o = docker_out(&["ps", "-q", "--filter", &format!("name={name}")], 15).await.unwrap();
            !String::from_utf8_lossy(&o.stdout).trim().is_empty()
        };
        assert!(!running(ours).await, "the labelled leftover is gone");
        assert!(running(theirs.clone()).await, "a container that is not Agora's is never touched");
        let _ = docker_out(&["rm", "-f", &theirs], 30).await;
    }

    #[test]
    fn the_dockerfile_is_non_root_and_has_both_agents() {
        assert!(RUNNER_DOCKERFILE.contains("USER agora"));
        assert!(RUNNER_DOCKERFILE.contains("@anthropic-ai/claude-code") && RUNNER_DOCKERFILE.contains("@openai/codex"));
        assert!(!RUNNER_DOCKERFILE.contains("COPY "), "no build context: nothing from disk goes into the image");
    }
}

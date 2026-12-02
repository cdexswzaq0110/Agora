//! Git worktree isolation (工作區隔離) for sessions that may write files.
//!
//! A write session in a git repo gets its own worktree on branch `agora/<session>` created from
//! `HEAD`, under the Agora data directory. The CLI agents edit there; the user's working tree
//! is untouched until they press "套用到程式庫".
//!
//! Agora never commits in the worktree: the diff is `git add -A` + `git diff --cached <base>`.
//! That means no author identity is needed and the project's commit hooks never run on
//! Agora's behalf. "Apply" pipes that diff into `git apply --3way` at the repo top level, so
//! the result lands as ordinary uncommitted changes the user reviews and commits.

use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::provider::proc::no_window;

/// Patch text kept for the UI; larger diffs are truncated (the stat list stays complete).
pub const MAX_PATCH_BYTES: usize = 400_000;

fn git_cmd(cwd: &Path) -> Command {
    let mut c = Command::new("git");
    // Non-ASCII paths (e.g. Chinese file names) verbatim instead of "\351\234…"-escaped, so
    // numstat paths match the files on disk (the diff list, VS Code's diff, review evidence).
    c.args(["-c", "core.quotePath=false"]);
    c.current_dir(cwd)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    no_window(&mut c);
    c
}

/// Run git and return stdout (bytes, lossless) or an error carrying stderr.
pub async fn git_bytes(cwd: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let mut c = git_cmd(cwd);
    c.args(args);
    let out = tokio::time::timeout(Duration::from_secs(120), c.output())
        .await
        .map_err(|_| anyhow!("git {} 逾時", args.join(" ")))?
        .with_context(|| "無法執行 git（是否已安裝並在 PATH 中？）")?;
    if !out.status.success() {
        bail!("git {} 失敗：{}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(out.stdout)
}

pub async fn git(cwd: &Path, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8_lossy(&git_bytes(cwd, args).await?).trim().to_string())
}

/// Build and test caches a run leaves behind are never part of a change, even when the project
/// has no `.gitignore` for them (2026-12-02: a container run's pytest left three `__pycache__/*.pyc`
/// in the diff, which 「套用」 would have copied into the project).
pub const ARTIFACTS: &[&str] = &["__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache", "node_modules", ".tox", ".nyc_output", ".parcel-cache", ".turbo"];

/// `git add -A`, without [`ARTIFACTS`].
pub async fn stage_all(dir: &Path) -> Result<()> {
    let excludes: Vec<String> = ARTIFACTS.iter().map(|a| format!(":(exclude,glob)**/{a}/**")).collect();
    let mut args: Vec<&str> = vec!["add", "-A", "--", "."];
    args.extend(excludes.iter().map(String::as_str));
    git(dir, &args).await.map(|_| ())
}

pub async fn is_repo(path: &Path) -> bool {
    git(path, &["rev-parse", "--is-inside-work-tree"]).await.is_ok_and(|s| s == "true")
}

pub async fn toplevel(path: &Path) -> Result<PathBuf> {
    Ok(PathBuf::from(git(path, &["rev-parse", "--show-toplevel"]).await?))
}

/// Paths staged against `base` in a worktree (after `apply` ran `git add -A`), repo-relative.
pub async fn changed_paths(wt_root: &Path, base: &str) -> Result<Vec<String>> {
    let raw = git_bytes(wt_root, &["diff", "--cached", "--name-only", "-z", base]).await?;
    Ok(String::from_utf8_lossy(&raw).split('\0').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect())
}

/// Git blob hashes of repo-relative paths as they are on disk now (`None` = missing).
pub async fn hash_files(top: &Path, paths: &[String]) -> std::collections::HashMap<String, Option<String>> {
    let mut out: std::collections::HashMap<String, Option<String>> = paths.iter().map(|p| (p.clone(), None)).collect();
    let present: Vec<&String> = paths.iter().filter(|p| top.join(p.as_str()).is_file()).collect();
    for chunk in present.chunks(80) {
        let mut args = vec!["hash-object", "--"];
        args.extend(chunk.iter().map(|s| s.as_str()));
        if let Ok(text) = git(top, &args).await {
            for (p, h) in chunk.iter().zip(text.lines()) {
                out.insert((*p).clone(), Some(h.trim().to_string()));
            }
        }
    }
    out
}

/// `HEAD` (full hash) and the current branch, when the folder is a repo with a commit.
pub async fn head(path: &Path) -> (Option<String>, Option<String>) {
    let commit = git(path, &["rev-parse", "HEAD"]).await.ok();
    let branch = git(path, &["rev-parse", "--abbrev-ref", "HEAD"]).await.ok().filter(|b| b != "HEAD");
    (commit, branch)
}

#[derive(Clone, Debug)]
pub struct Worktree {
    /// Worktree root.
    pub root: PathBuf,
    /// Where the agents should work (root + the project's prefix inside the repo).
    pub workdir: PathBuf,
    pub branch: String,
    pub base: String,
}

/// Create `<wt_root>` as a worktree of the repo containing `project`, on a new branch.
pub async fn create_worktree(project: &Path, wt_root: &Path, branch: &str) -> Result<Worktree> {
    let base = git(project, &["rev-parse", "HEAD"]).await.context("這個 repo 還沒有任何 commit，無法建立隔離工作區")?;
    let prefix = git(project, &["rev-parse", "--show-prefix"]).await.unwrap_or_default();
    if let Some(parent) = wt_root.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let wt = wt_root.display().to_string();
    git(project, &["worktree", "add", "-b", branch, &wt, &base]).await?;
    let workdir = if prefix.is_empty() { wt_root.to_path_buf() } else { wt_root.join(prefix.trim_end_matches('/')) };
    Ok(Worktree { root: wt_root.to_path_buf(), workdir, branch: branch.to_string(), base })
}

/// Folders that are almost always build output or dependencies: kept out of the baseline commit
/// through `.git/info/exclude` (inside `.git`, so no file of the user's changes) when the folder
/// has no `.gitignore` of its own. `.env` too, so secrets never land in a commit.
const BASELINE_EXCLUDE: &str = "node_modules/\n.venv/\nvenv/\n__pycache__/\n.pytest_cache/\ndist/\nbuild/\ntarget/\n.next/\n.env\n.env.*\n";

/// Make `project` isolatable: a folder that is not a git work tree gets `git init`, and a repo
/// without any commit gets one, holding the folder as it is now ("初始快照"). Agora commits as
/// itself (no user identity needed) and skips hooks. Returns whether anything was created.
/// On failure, a `.git` this call created is removed again, so the folder is left as it was.
pub async fn ensure_baseline(project: &Path) -> Result<bool> {
    let created_repo = !is_repo(project).await;
    if !created_repo && git(project, &["rev-parse", "--verify", "HEAD"]).await.is_ok() {
        return Ok(false);
    }
    let run = async {
        if created_repo {
            git(project, &["init", "-q"]).await?;
            if !project.join(".gitignore").exists() {
                let info = project.join(".git").join("info");
                std::fs::create_dir_all(&info)?;
                let path = info.join("exclude");
                let mut text = std::fs::read_to_string(&path).unwrap_or_default();
                text.push_str(BASELINE_EXCLUDE);
                std::fs::write(&path, text)?;
            }
        }
        stage_all(project).await?;
        git(
            project,
            &["-c", "user.name=Agora", "-c", "user.email=agora@localhost", "-c", "commit.gpgsign=false", "commit", "-q", "--no-verify", "--allow-empty", "-m", "Agora：初始快照"],
        )
        .await?;
        anyhow::Ok(())
    };
    match run.await {
        Ok(()) => Ok(true),
        Err(e) => {
            if created_repo {
                let _ = std::fs::remove_dir_all(project.join(".git"));
            }
            Err(e)
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DiffFile {
    pub path: String,
    /// `None` for binary files.
    pub added: Option<u64>,
    pub removed: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DiffSummary {
    pub files: Vec<DiffFile>,
    pub added: u64,
    pub removed: u64,
    pub patch: String,
    pub truncated: bool,
}

pub fn parse_numstat(s: &str) -> Vec<DiffFile> {
    s.lines()
        .filter_map(|l| {
            let mut it = l.splitn(3, '\t');
            let a = it.next()?;
            let r = it.next()?;
            let p = it.next()?;
            Some(DiffFile { path: p.to_string(), added: a.parse().ok(), removed: r.parse().ok() })
        })
        .collect()
}

/// Everything changed in the worktree (including new files) relative to `base`.
pub async fn diff(wt_root: &Path, base: &str) -> Result<DiffSummary> {
    stage_all(wt_root).await?;
    let numstat = git(wt_root, &["diff", "--cached", "--numstat", base]).await?;
    let files = parse_numstat(&numstat);
    let patch_bytes = git_bytes(wt_root, &["diff", "--cached", base]).await?;
    let truncated = patch_bytes.len() > MAX_PATCH_BYTES;
    let patch = String::from_utf8_lossy(&patch_bytes[..patch_bytes.len().min(MAX_PATCH_BYTES)]).to_string();
    Ok(DiffSummary {
        added: files.iter().filter_map(|f| f.added).sum(),
        removed: files.iter().filter_map(|f| f.removed).sum(),
        files,
        patch,
        truncated,
    })
}

/// Apply the worktree's changes to the original repo's working tree (`git apply --3way`).
pub async fn apply(project: &Path, wt_root: &Path, base: &str) -> Result<usize> {
    stage_all(wt_root).await?;
    let patch = git_bytes(wt_root, &["diff", "--cached", "--binary", base]).await?;
    if patch.is_empty() {
        return Ok(0);
    }
    let top = toplevel(project).await?;
    let mut c = git_cmd(&top);
    c.args(["apply", "--3way", "--whitespace=nowarn", "-"]).stdin(Stdio::piped());
    let mut child = c.spawn().context("無法執行 git apply")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(&patch).await?;
        stdin.shutdown().await?;
    }
    let out = child.wait_with_output().await?;
    if !out.status.success() {
        bail!(
            "套用失敗（可能和你工作目錄裡未 commit 的修改衝突）：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(parse_numstat(&git(wt_root, &["diff", "--cached", "--numstat", base]).await?).len())
}

/// The text diff a worktree would apply (staged against `base`; binary files are summarized by
/// git, never decoded). For the pre-apply secret scan.
pub async fn staged_patch(wt_root: &Path, base: &str) -> Result<String> {
    stage_all(wt_root).await?;
    Ok(String::from_utf8_lossy(&git_bytes(wt_root, &["diff", "--cached", "--no-color", "-U0", base]).await?).into_owned())
}

/// Remove the worktree and its branch. Idempotent: missing pieces are not errors.
pub async fn remove(project: &Path, wt_root: &Path, branch: &str) -> Result<()> {
    let wt = wt_root.display().to_string();
    let _ = git(project, &["worktree", "remove", "--force", &wt]).await;
    let _ = git(project, &["worktree", "prune"]).await;
    let _ = git(project, &["branch", "-D", branch]).await;
    if wt_root.exists() {
        let _ = std::fs::remove_dir_all(wt_root);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numstat_parses_text_and_binary() {
        let f = parse_numstat("3\t1\tsrc/a.rs\n-\t-\timg.png\n");
        assert_eq!(f[0], DiffFile { path: "src/a.rs".into(), added: Some(3), removed: Some(1) });
        assert_eq!(f[1].added, None);
    }

    async fn init_repo(dir: &Path) {
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub/hello.txt"), "hello\n").unwrap();
        for args in [
            vec!["init", "-q", "-b", "main"],
            vec!["add", "-A"],
            vec!["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "init"],
        ] {
            git(dir, &args).await.unwrap();
        }
    }

    #[tokio::test]
    async fn worktree_roundtrip_diff_apply_remove() {
        let base_dir = std::env::temp_dir().join(format!("agora-git-{}", crate::model::random_hex(4)));
        let repo = base_dir.join("repo");
        init_repo(&repo).await;
        let project = repo.join("sub");
        assert!(is_repo(&project).await);

        let wt_root = base_dir.join("wt");
        let wt = create_worktree(&project, &wt_root, "agora/test").await.unwrap();
        assert!(wt.workdir.ends_with("sub"), "agents work in the project's subdirectory: {:?}", wt.workdir);

        // Simulate an agent: edit a file and add a new one inside the worktree.
        std::fs::write(wt.workdir.join("hello.txt"), "hello\nworld\n").unwrap();
        std::fs::write(wt.workdir.join("new.txt"), "fresh\n").unwrap();
        // The user's working tree is untouched.
        assert_eq!(std::fs::read_to_string(project.join("hello.txt")).unwrap(), "hello\n");

        let d = diff(&wt.root, &wt.base).await.unwrap();
        assert_eq!(d.files.len(), 2, "{:?}", d.files);
        assert_eq!(d.added, 2);
        assert!(d.patch.contains("+world"));

        // A test run's caches are not part of the change.
        std::fs::create_dir_all(wt.workdir.join("__pycache__")).unwrap();
        std::fs::write(wt.workdir.join("__pycache__").join("hello.cpython-311.pyc"), b"\x00cache").unwrap();
        std::fs::create_dir_all(wt.workdir.join("node_modules").join("x")).unwrap();
        std::fs::write(wt.workdir.join("node_modules").join("x").join("i.js"), "dep").unwrap();
        let d2 = diff(&wt.root, &wt.base).await.unwrap();
        assert_eq!(d2.files.len(), 2, "caches excluded: {:?}", d2.files);

        let n = apply(&project, &wt.root, &wt.base).await.unwrap();
        assert_eq!(n, 2);
        assert!(!project.join("__pycache__").exists() && !project.join("node_modules").exists(), "never applied");
        assert_eq!(std::fs::read_to_string(project.join("hello.txt")).unwrap().replace("\r\n", "\n"), "hello\nworld\n");
        assert!(project.join("new.txt").exists());

        remove(&project, &wt.root, &wt.branch).await.unwrap();
        assert!(!wt_root.exists());
        assert!(git(&repo, &["rev-parse", "--verify", "agora/test"]).await.is_err(), "branch deleted");
        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[tokio::test]
    async fn a_plain_folder_gets_a_baseline_and_can_be_isolated() {
        let base_dir = std::env::temp_dir().join(format!("agora-git-{}", crate::model::random_hex(4)));
        let project = base_dir.join("plain");
        std::fs::create_dir_all(project.join("node_modules/x")).unwrap();
        std::fs::write(project.join("app.js"), "one\n").unwrap();
        std::fs::write(project.join("node_modules/x/i.js"), "dep\n").unwrap();
        std::fs::write(project.join(".env"), "KEY=secret\n").unwrap();
        assert!(!is_repo(&project).await);

        assert!(ensure_baseline(&project).await.unwrap(), "init + snapshot");
        assert!(!ensure_baseline(&project).await.unwrap(), "second call changes nothing");
        let tracked = git(&project, &["ls-files"]).await.unwrap();
        assert_eq!(tracked, "app.js", "dependencies and .env stay out of the snapshot: {tracked}");
        assert!(!project.join(".gitignore").exists(), "no file of the user's is added");

        let wt = create_worktree(&project, &base_dir.join("wt"), "agora/t").await.unwrap();
        std::fs::write(wt.workdir.join("app.js"), "two\n").unwrap();
        assert_eq!(std::fs::read_to_string(project.join("app.js")).unwrap(), "one\n", "the folder is untouched");
        assert_eq!(apply(&project, &wt.root, &wt.base).await.unwrap(), 1);
        assert_eq!(std::fs::read_to_string(project.join("app.js")).unwrap().replace("\r\n", "\n"), "two\n");
        let _ = std::fs::remove_dir_all(&base_dir);
    }
}

/// v0.6 work fingerprint (after review-bridge's version samples; red-team #9): HEAD, then every
/// path whose working-tree content differs from HEAD — staged or not — and every untracked file
/// git does not ignore, each by path and current content (streamed), plus submodule status. It
/// does not depend on the index: `git::diff` stages with `git add -A`, and the same content must
/// give the same fingerprint before and after. Ignored files and the environment are **not**
/// covered. Read-only: `--no-optional-locks` never refreshes the index.
/// `Ok(None)` = not a git work tree (the version is unknown).
pub async fn fingerprint(dir: &Path) -> Result<Option<String>> {
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncReadExt;
    if !is_repo(dir).await {
        return Ok(None);
    }
    let mut h = Sha256::new();
    let head = git(dir, &["--no-optional-locks", "rev-parse", "HEAD"]).await.ok();
    h.update(b"head\0");
    h.update(head.as_deref().unwrap_or("unborn").as_bytes());

    // Paths that differ from HEAD (working tree vs HEAD, so staging is irrelevant), and untracked.
    let changed = match head {
        Some(_) => git_bytes(dir, &["--no-optional-locks", "-c", "core.quotepath=off", "diff", "--name-only", "-z", "HEAD"]).await?,
        None => git_bytes(dir, &["--no-optional-locks", "ls-files", "-z"]).await?,
    };
    let untracked = git_bytes(dir, &["--no-optional-locks", "ls-files", "--others", "--exclude-standard", "-z"]).await?;
    let mut paths: Vec<String> = changed
        .split(|b| *b == 0)
        .chain(untracked.split(|b| *b == 0))
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    let mut buf = vec![0u8; 64 * 1024];
    for rel in paths {
        h.update(b"\0path\0");
        h.update(rel.as_bytes());
        let mut f = match tokio::fs::File::open(dir.join(&rel)).await {
            Ok(f) => f,
            Err(_) => {
                h.update(b"\0deleted");
                continue;
            }
        };
        let mut fh = Sha256::new();
        loop {
            let n = f.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            fh.update(&buf[..n]);
        }
        h.update(fh.finalize());
    }

    // Submodules (empty when there are none).
    let subs = git(dir, &["--no-optional-locks", "submodule", "status", "--recursive"]).await.unwrap_or_default();
    h.update(b"\0submodules\0");
    h.update(subs.as_bytes());
    Ok(Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect()))
}

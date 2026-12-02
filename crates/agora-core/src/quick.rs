//! 一鍵預設 (v0.7): two ready-made ways to hand a coding task to the agents without picking a
//! mode, a cast and a dozen options first.
//!
//! - **快速修改** (`fast`): the relay loop — one model builds in an isolated worktree, the
//!   project's tests run, the other model family reviews, at most one revision. No gate: the
//!   agents decide how to do it; you decide afterwards whether to apply the diff.
//! - **完整交付** (`full`): a single-planner workshop — plan with acceptance criteria → **your
//!   approval** → build → verify → review against the criteria (ADR 0003's gate stays).
//!
//! Everything here is a pure function (presets, verify-command detection) so it is testable
//! without a CLI; `engine::quick_ops` wires it to providers and projects.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::model::{Access, Mode, Participant, SessionSpec};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    /// 快速修改 — build → verify → cross-review, ≤ 1 revision, no approval gate.
    Fast,
    /// 完整流程 — requirements analysis → design and task split → approval → builders per
    /// task → verify → acceptance review (`pipeline.rs`).
    Deliver,
    /// 完整交付 — plan with acceptance criteria → approval → build → verify → criteria review.
    Full,
}

impl Preset {
    pub fn label(self) -> &'static str {
        match self {
            Preset::Fast => "小修改",
            Preset::Deliver => "交給 Agent 團隊",
            Preset::Full => "完整交付",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Preset::Fast => "執行者直接實作 → 跑專案測試 → 另一家模型審查，最多修訂一次；不停下來等你，完成後你決定要不要套用。",
            Preset::Full => "先產出附驗收條件的方案，等你核准後才實作 → 跑專案測試 → 依驗收條件逐條審查。",
            Preset::Deliver => "Claude 寫需求分析 → Codex 做設計並把任務分派給 Claude／Codex → 你核准文件 → 執行者依任務實作 → 跑測試 → 依驗收標準逐條驗收，有問題就修。",
        }
    }

    pub fn all() -> [Preset; 3] {
        [Preset::Deliver, Preset::Fast, Preset::Full]
    }
}

/// A request to start a preset. Exactly one of `project_id` / `path` locates the code.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct QuickRequest {
    #[serde(default)]
    pub project_id: Option<String>,
    /// A folder; the matching 程式庫 is reused, or created with the folder's name.
    #[serde(default)]
    pub path: Option<String>,
    /// With `path`: create the folder when it does not exist yet (its parent must exist).
    #[serde(default)]
    pub create_folder: Option<bool>,
    pub preset: Option<Preset>,
    pub prompt: String,
    /// Absent or null → detect from the project's files; `""` → run no verification.
    #[serde(default)]
    pub verify_command: Option<String>,
    /// Provider ids; absent → Claude builds, the GPT family reviews (mocks in demo mode).
    #[serde(default)]
    pub builder: Option<String>,
    #[serde(default)]
    pub reviewer: Option<String>,
    /// Write in an isolated git worktree (default) or directly in the folder.
    #[serde(default)]
    pub isolate: Option<bool>,
    #[serde(default)]
    pub title: Option<String>,
    /// 專案 (v0.9): `true` runs 完整流程 without stopping for your approval of the document.
    #[serde(default)]
    pub auto_approve: Option<bool>,
    /// 維護 (v0.8): set by the maintenance endpoints only, never read from a request body.
    #[serde(skip)]
    pub maintenance: Option<crate::maintenance::MaintenanceLink>,
}

/// A verification command guessed from the project's own files, and why.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct VerifySuggestion {
    pub command: String,
    pub reason: String,
}

/// npm writes this placeholder into every fresh package.json; it always fails.
const NPM_PLACEHOLDER: &str = "no test specified";

/// Guess the project's test command from marker files. Deterministic, no process is run;
/// the first matching ecosystem wins (Rust, Node, Python, Go). `None` when nothing fits —
/// the session then runs without verification and says so.
pub fn suggest_verify(dir: &Path) -> Option<VerifySuggestion> {
    let has = |f: &str| dir.join(f).is_file();
    let s = |command: &str, reason: &str| Some(VerifySuggestion { command: command.into(), reason: reason.into() });

    if has("Cargo.toml") {
        return s("cargo test", "偵測到 Cargo.toml");
    }
    if has("package.json") {
        let test = std::fs::read_to_string(dir.join("package.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.get("scripts")?.get("test")?.as_str().map(str::to_string));
        if let Some(t) = test.filter(|t| !t.trim().is_empty() && !t.contains(NPM_PLACEHOLDER)) {
            let runner = if has("pnpm-lock.yaml") {
                "pnpm"
            } else if has("yarn.lock") {
                "yarn"
            } else {
                "npm"
            };
            return Some(VerifySuggestion { command: format!("{runner} test"), reason: format!("package.json 的 scripts.test：{t}") });
        }
    }
    let python = has("pytest.ini") || has("pyproject.toml") || has("setup.cfg") || has("tox.ini") || has_python_tests(dir);
    if python {
        return if has("uv.lock") { s("uv run pytest", "偵測到 Python 專案與 uv.lock") } else { s("python -m pytest", "偵測到 Python 專案") };
    }
    if has("go.mod") {
        return s("go test ./...", "偵測到 go.mod");
    }
    None
}

/// `tests/` (or the root) holds `test_*.py` / `*_test.py`.
fn has_python_tests(dir: &Path) -> bool {
    let is_test = |n: &str| n.ends_with(".py") && (n.starts_with("test_") || n.ends_with("_test.py"));
    [dir.to_path_buf(), dir.join("tests")].iter().any(|d| {
        std::fs::read_dir(d).ok().is_some_and(|rd| rd.flatten().any(|e| e.file_name().to_str().is_some_and(is_test)))
    })
}

/// Build the session for a preset. Validation (providers exist, budget, worktree) still runs
/// in `Engine::start`, exactly as for a hand-made spec.
pub fn spec_for(
    preset: Preset,
    project_id: &str,
    prompt: &str,
    builder: Participant,
    reviewer: Participant,
    verify_command: Option<String>,
    isolate: bool,
) -> SessionSpec {
    let mut spec = match preset {
        Preset::Fast => SessionSpec::new(project_id, Mode::Relay, vec![builder, reviewer], prompt),
        Preset::Deliver => {
            let mut s = SessionSpec::new(project_id, Mode::Workshop, vec![builder.clone(), reviewer.clone()], prompt);
            s.deliver = true;
            s.builder = Some(builder);
            s.reviewer = Some(reviewer);
            s
        }
        Preset::Full => {
            let mut s = SessionSpec::new(project_id, Mode::Workshop, vec![builder.clone()], prompt);
            s.builder = Some(builder);
            s.reviewer = Some(reviewer);
            s
        }
    };
    spec.access = Access::Write;
    spec.rounds = Some(1);
    spec.verify_command = verify_command.filter(|c| !c.trim().is_empty());
    spec.isolate = isolate;
    // Full keeps the human gate (ADR 0003); fast has no gate at all (relay).
    spec.auto_approve = false;
    spec.red_team = false;
    spec.plan_only = false;
    spec
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::random_hex;
    use std::path::PathBuf;

    fn dir(files: &[(&str, &str)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("agora-quick-{}", random_hex(4)));
        for (name, body) in files {
            let p = d.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        }
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn cmd(files: &[(&str, &str)]) -> Option<String> {
        suggest_verify(&dir(files)).map(|s| s.command)
    }

    #[test]
    fn detects_each_ecosystem() {
        assert_eq!(cmd(&[("Cargo.toml", "[package]")]).as_deref(), Some("cargo test"));
        assert_eq!(cmd(&[("package.json", r#"{"scripts":{"test":"vitest run"}}"#)]).as_deref(), Some("npm test"));
        assert_eq!(cmd(&[("package.json", r#"{"scripts":{"test":"jest"}}"#), ("pnpm-lock.yaml", "")]).as_deref(), Some("pnpm test"));
        assert_eq!(cmd(&[("package.json", r#"{"scripts":{"test":"jest"}}"#), ("yarn.lock", "")]).as_deref(), Some("yarn test"));
        assert_eq!(cmd(&[("pyproject.toml", "[project]")]).as_deref(), Some("python -m pytest"));
        assert_eq!(cmd(&[("pyproject.toml", "[project]"), ("uv.lock", "")]).as_deref(), Some("uv run pytest"));
        assert_eq!(cmd(&[("tests/test_api.py", "def test_x(): pass")]).as_deref(), Some("python -m pytest"));
        assert_eq!(cmd(&[("go.mod", "module x")]).as_deref(), Some("go test ./..."));
    }

    #[test]
    fn rust_wins_over_node_and_npm_placeholder_is_ignored() {
        assert_eq!(cmd(&[("Cargo.toml", ""), ("package.json", r#"{"scripts":{"test":"jest"}}"#)]).as_deref(), Some("cargo test"));
        let placeholder = r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#;
        assert_eq!(cmd(&[("package.json", placeholder)]), None);
        assert_eq!(cmd(&[("package.json", r#"{"name":"x"}"#)]), None);
        assert_eq!(cmd(&[("package.json", "not json")]), None);
        assert_eq!(cmd(&[("README.md", "# x")]), None);
    }

    #[test]
    fn suggestion_says_why() {
        let s = suggest_verify(&dir(&[("package.json", r#"{"scripts":{"test":"vitest run"}}"#)])).unwrap();
        assert!(s.reason.contains("vitest run"), "{}", s.reason);
    }

    #[test]
    fn fast_is_a_gateless_relay_and_full_is_a_gated_single_planner_workshop() {
        let b = Participant::new("claude");
        let r = Participant::new("codex");
        let fast = spec_for(Preset::Fast, "p1", "修 bug", b.clone(), r.clone(), Some("cargo test".into()), true);
        assert_eq!(fast.mode, Mode::Relay);
        assert_eq!(fast.participants, vec![b.clone(), r.clone()]);
        assert_eq!(fast.access, Access::Write);
        assert_eq!(fast.rounds, Some(1));
        assert_eq!(fast.verify_command.as_deref(), Some("cargo test"));
        assert!(fast.isolate);

        let full = spec_for(Preset::Full, "p1", "加功能", b.clone(), r.clone(), Some("  ".into()), false);
        assert_eq!(full.mode, Mode::Workshop);
        assert_eq!(full.participants, vec![b.clone()], "one planner keeps planning to three calls");
        assert_eq!(full.builder, Some(b.clone()));
        assert_eq!(full.reviewer, Some(r.clone()), "the other family reviews");
        assert!(!full.auto_approve && !full.plan_only && !full.red_team);
        assert_eq!(full.verify_command, None, "blank means no verification");
        assert!(!full.isolate);

        let d = spec_for(Preset::Deliver, "p1", "做匯出", b.clone(), r.clone(), None, true);
        assert_eq!(d.mode, Mode::Workshop);
        assert!(d.deliver && !d.auto_approve, "the document waits for you");
        assert_eq!(d.participants, vec![b, r], "lead analyses, the other family designs");
    }

    #[test]
    fn request_distinguishes_absent_verify_from_blank() {
        let a: QuickRequest = serde_json::from_str(r#"{"prompt":"x","preset":"fast"}"#).unwrap();
        assert_eq!(a.verify_command, None);
        let b: QuickRequest = serde_json::from_str(r#"{"prompt":"x","preset":"full","verify_command":""}"#).unwrap();
        assert_eq!(b.verify_command.as_deref(), Some(""));
        assert_eq!(b.preset, Some(Preset::Full));
    }
}

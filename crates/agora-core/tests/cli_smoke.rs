//! Real-CLI smoke test: one small write turn and one spec review per installed CLI, read by the
//! same parsers Agora uses. Skipped by default (it spends quota and needs a login); run it after
//! a Claude Code or Codex CLI upgrade:
//!
//! ```powershell
//! cargo test -p agora-core --test cli_smoke -- --ignored --nocapture
//! ```
//!
//! The recorded fixtures in `tests/fixtures/cli/` cover the same parsers offline; when this test
//! fails but they pass, the CLI changed what it prints — re-record them (docs/tech/13-testing.md).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use agora_core::model::{Access, Family};
use agora_core::provider::claude::ClaudeCli;
use agora_core::provider::codex::CodexCli;
use agora_core::provider::{Provider, TurnOutput, TurnRequest};
use agora_core::review::{self, AcVerdict, EvidenceContext};
use agora_core::prompts;
use tokio_util::sync::CancellationToken;

async fn turn(p: &Arc<dyn Provider>, prompt: String, dir: &Path, access: Access) -> TurnOutput {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let out = p
        .run(
            TurnRequest {
                prompt,
                model: None,
                cwd: dir.to_path_buf(),
                access,
                timeout: Duration::from_secs(600),
                cancel: CancellationToken::new(),
                effort: None,
                clean_config: true,
                container: None,
            },
            tx,
        )
        .await;
    let _ = drain.await;
    out
}

async fn smoke(p: Arc<dyn Provider>) {
    let dir = std::env::temp_dir().join(format!("agora-cli-smoke-{}-{}", p.id(), std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("calc.py"), "def add(a, b):\n    return a + b\n").unwrap();

    // 1. A write turn: text, tools and usage come through, and the file is really written.
    let out = turn(&p, "讀 calc.py，然後新增 hello.txt，內容只有一行：ok。最後用一句話回報你做了什麼。".into(), &dir, Access::Write).await;
    assert!(out.ok, "{}: {:?}", p.id(), out.error);
    assert!(!out.text.trim().is_empty(), "{}: empty answer", p.id());
    assert!(out.usage.is_some_and(|u| u.output_tokens > 0), "{}: no usage", p.id());
    let hello = std::fs::read_to_string(dir.join("hello.txt")).unwrap_or_default();
    assert_eq!(hello.trim(), "ok", "{}: hello.txt", p.id());

    // 2. A spec review: the real answer must get through the program's review parser.
    let contract = review::parse_contract("# 小任務\n\n## 驗收標準\n1. hello.txt 的內容只有一行 ok（驗證：讀檔確認）\n2. calc.py 的 add(2, 3) 回傳 5（驗證：讀程式確認）\n").unwrap();
    let ask = prompts::ask_spec_review(&contract, 1, None, "hello.txt (+1 −0)");
    let out = turn(&p, ask, &dir, Access::ReadOnly).await;
    assert!(out.ok, "{}: {:?}", p.id(), out.error);
    let exists = |rel: &str| dir.join(rel).exists();
    let parsed = review::parse_spec_review(&out.text, &contract, &EvidenceContext { verify_rounds: &[], path_exists: &exists });
    assert!(parsed.problems.is_empty(), "{}: review answer rejected: {:?}\n---\n{}", p.id(), parsed.problems, out.text);
    assert!(parsed.verdicts.iter().all(|v| v.verdict == AcVerdict::Pass), "{}: {:?}", p.id(), parsed.verdicts.iter().map(|v| (&v.id, v.verdict)).collect::<Vec<_>>());
    eprintln!("{}: ok", p.id());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
#[ignore = "spends quota; run after a CLI upgrade"]
async fn real_claude_cli() {
    let p: Arc<dyn Provider> = Arc::new(ClaudeCli::new(None));
    assert_eq!(p.family(), Family::Claude);
    smoke(p).await;
}

#[tokio::test]
#[ignore = "spends quota; run after a CLI upgrade"]
async fn real_codex_cli() {
    let p: Arc<dyn Provider> = Arc::new(CodexCli::new(None));
    assert_eq!(p.family(), Family::Gpt);
    smoke(p).await;
}

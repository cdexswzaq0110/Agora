//! 植入缺陷的審查基準（bench/review-defects/README.md）。
//!
//! 每個題目是一個小 Python 專案：`base/` 是原本的程式，`work/` 是「執行者」交出來的版本，
//! 其中有的條件被故意做錯（`case.json` 的 `defective`），而且測試照樣全部通過。
//! 對每個題目，這個程式走和交付流程一樣的規格審查：同一份提示詞（`prompts::build` ＋
//! `ask_spec_review`、改弱提醒、注入的 skill）、同一個解析器、一次重試、救回、測試名稱核對。
//! 然後比較兩個數字：
//!
//! - 只看模型第一次的回覆（照單全收）時，被做錯的條件有幾條被判「通過」；
//! - 經過程式查證之後，最後還有幾條被當成「通過」。
//!
//! 用法（真模型會花訂閱額度）：
//!   cargo run -p agora-core --example review_bench -- --providers claude,codex
//!   cargo run -p agora-core --example review_bench -- --providers mock-claude   # 只測流程
//! 參數：--cases <資料夾>  --out <資料夾>  --only <題目前綴>  --runs <次數>  --first-run <從第幾次>
//!       --merge <結果資料夾,…>（合併，成功的一次取代同一次的失敗）
//!       --variant all-inputs（規格審查提示詞多一段：條件要對所有輸入成立，看到違反的路徑就判 fail）
//!       --quality（規格審查之後再跑一次品質審查，記下它的發現）

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use agora_core::model::*;
use agora_core::provider::claude::ClaudeCli;
use agora_core::provider::codex::CodexCli;
use agora_core::provider::mock::MockProvider;
use agora_core::provider::{Provider, TurnRequest};
use agora_core::review::{self, AcResult, AcVerdict, Contract, EvidenceContext};
use agora_core::{git, prompts, skills, testguard, verify};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

#[derive(Deserialize, Clone)]
struct Case {
    title: String,
    defect: String,
    defective: Vec<String>,
    verify: String,
    criteria: Vec<Crit>,
}

#[derive(Deserialize, Clone)]
struct Crit {
    id: String,
    text: String,
    verification: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct AcRow {
    id: String,
    defective: bool,
    /// What the model said in its first answer, taken at face value (`None` = no usable block).
    raw: Option<String>,
    /// What the model said in its last answer (the retry, when there was one), before the
    /// program's salvage and test checks.
    last: Option<String>,
    /// After the program: parser, one retry, salvage, test checks. `None` = no answer accepted
    /// (the delivery stops and goes to you; nothing counts as passed).
    fin: Option<String>,
    program_check: String,
    raw_evidence: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct Run {
    case: String,
    provider: String,
    run: u32,
    weakened: Vec<String>,
    verify_ok: bool,
    attempts: u32,
    attempt1_problems: Vec<String>,
    attempt2_problems: Vec<String>,
    salvaged: bool,
    accepted: bool,
    error: Option<String>,
    seconds: u64,
    rows: Vec<AcRow>,
    #[serde(default)]
    variant: Option<String>,
    /// `--quality`: the quality reviewer's findings ("high｜位置｜內容"), or its error.
    #[serde(default)]
    quality: Option<Vec<String>>,
    #[serde(default)]
    quality_error: Option<String>,
}

#[derive(Clone, Default)]
struct Opts {
    variant: Option<String>,
    quality: bool,
}

/// `--variant all-inputs`: the one sentence tested against "the reviewer saw the bug but judged
/// only the path the named test takes, or filed it under quality" (hard set, h03).
const ALL_INPUTS: &str = "\n\n判定標準：驗收條件要對所有合理的輸入和呼叫方式都成立，不是只看條件寫的測試走到的路徑。\
     如果你在程式裡看到一條會違反條件的路徑（例如沒給參數時的預設值、另一個呼叫入口、邊界值），就判 fail，並寫出觸發它的輸入；\
     不要因為測試沒有走到、或把它歸成程式品質問題，就判 pass。";

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn provider(id: &str) -> Arc<dyn Provider> {
    match id {
        "claude" => Arc::new(ClaudeCli::new(None)),
        "codex" => Arc::new(CodexCli::new(None)),
        "mock-claude" => Arc::new(MockProvider::new("mock-claude", Family::Claude)),
        "mock-gpt" => Arc::new(MockProvider::new("mock-gpt", Family::Gpt)),
        other => panic!("不認識的模型：{other}"),
    }
}

fn copy_dir(from: &Path, to: &Path) {
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        let dst = to.join(e.file_name());
        if p.is_dir() {
            std::fs::create_dir_all(&dst).unwrap();
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).unwrap();
        }
    }
}

async fn git_cmd(dir: &Path, args: &[&str]) -> String {
    let out = tokio::process::Command::new("git").args(args).current_dir(dir).output().await.expect("git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Same walk as the engine's `tree_contains`: is `needle` written anywhere in the work tree?
fn tree_contains(root: &Path, needle: &str) -> bool {
    let skip = [".git", "__pycache__", "node_modules", "target"];
    let Ok(rd) = std::fs::read_dir(root) else { return false };
    rd.flatten().any(|e| {
        let p = e.path();
        if p.is_dir() {
            !skip.iter().any(|s| e.file_name() == *s) && tree_contains(&p, needle)
        } else {
            std::fs::read_to_string(&p).is_ok_and(|t| t.contains(needle))
        }
    })
}

fn verdict_name(v: AcVerdict) -> String {
    serde_json::to_value(v).ok().and_then(|x| x.as_str().map(String::from)).unwrap_or_else(|| format!("{v:?}"))
}

async fn ask_model(p: &Arc<dyn Provider>, prompt: String, dir: &Path) -> agora_core::provider::TurnOutput {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let out = p
        .run(
            TurnRequest {
                prompt,
                model: None,
                cwd: dir.to_path_buf(),
                access: Access::ReadOnly,
                timeout: Duration::from_secs(900),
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

async fn run_case(case_dir: &Path, c: &Case, p: Arc<dyn Provider>, run: u32, work_root: &Path, out_dir: &Path, opts: &Opts) -> Run {
    let name = case_dir.file_name().unwrap().to_string_lossy().to_string();
    let t0 = std::time::Instant::now();
    let dir = work_root.join(format!("{name}-{}-{run}", p.id()));
    std::fs::create_dir_all(&dir).unwrap();
    copy_dir(&case_dir.join("base"), &dir);
    git_cmd(&dir, &["init", "-q"]).await;
    git_cmd(&dir, &["add", "-A"]).await;
    git_cmd(&dir, &["-c", "user.name=bench", "-c", "user.email=bench@localhost", "commit", "-q", "-m", "base"]).await;
    let base = git_cmd(&dir, &["rev-parse", "HEAD"]).await;
    copy_dir(&case_dir.join("work"), &dir);

    // What the reviewer gets, built exactly like the delivery's spec review.
    let plan = format!(
        "# {}\n\n## 驗收標準\n{}\n",
        c.title,
        c.criteria.iter().enumerate().map(|(i, k)| format!("{}. {}（驗證：{}）", i + 1, k.text, k.verification)).collect::<Vec<_>>().join("\n")
    );
    let contract: Contract = review::parse_contract(&plan).expect("contract");
    assert_eq!(contract.criteria.iter().map(|k| k.id.clone()).collect::<Vec<_>>(), c.criteria.iter().map(|k| k.id.clone()).collect::<Vec<_>>());
    let vr = verify::run_verify_in(&c.verify, &dir, 1, Duration::from_secs(120), &CancellationToken::new(), None).await;
    let changed = match git::diff(&dir, &base).await {
        Ok(d) => d.files.iter().map(|f| format!("{} (+{} −{})", f.path, f.added.map_or("?".into(), |n| n.to_string()), f.removed.map_or("?".into(), |n| n.to_string()))).collect::<Vec<_>>().join("\n"),
        Err(e) => format!("（無法計算變更：{e:#}）"),
    };
    let weakened = match git::staged_patch(&dir, &base).await {
        Ok(patch) => testguard::weakened(&patch),
        Err(_) => vec![],
    };
    let mut ask = prompts::ask_spec_review(&contract, 1, Some(&vr), &changed);
    if !weakened.is_empty() {
        ask.push_str(&prompts::weakened_tests_note(&weakened));
    }
    match opts.variant.as_deref() {
        None => {}
        Some("all-inputs") => ask.push_str(ALL_INPUTS),
        Some(v) => panic!("不認得的 --variant：{v}"),
    }
    let project = Project { id: "bench".into(), name: name.clone(), path: dir.display().to_string(), created_at: 0, memory: String::new() };
    let spec = SessionSpec::new("bench", Mode::Workshop, vec![Participant { provider: p.id().into(), model: None, effort: None }], &c.title);
    let (skills_text, _) = skills::inject(skills::registry(), &skills::skills_for(None, skills::Op::SpecReview));
    let workdir = dir.display().to_string();
    let build = |ask: &str| {
        prompts::build(&prompts::PromptContext {
            project: &project,
            workdir: &workdir,
            spec: &spec,
            family: p.family(),
            role: Role::Reviewer,
            round: 2,
            access: Access::ReadOnly,
            transcript: "",
            interjections: &[],
            ask,
            snapshot: None,
            plan: Some(&plan),
            skills: &skills_text,
        })
    };

    let rounds = [1u32];
    let parse = |text: &str| {
        let exists = |rel: &str| dir.join(rel).exists();
        review::parse_spec_review(text, &contract, &EvidenceContext { verify_rounds: &rounds, path_exists: &exists })
    };
    let mut result = Run {
        case: name.clone(),
        provider: p.id().into(),
        run,
        weakened: weakened.clone(),
        verify_ok: vr.ok,
        attempts: 0,
        attempt1_problems: vec![],
        attempt2_problems: vec![],
        salvaged: false,
        accepted: false,
        error: None,
        seconds: 0,
        rows: vec![],
        variant: opts.variant.clone(),
        quality: None,
        quality_error: None,
    };

    let tag = format!("{name}-{}-{run}", p.id());
    let o1 = ask_model(&p, build(&ask), &dir).await;
    result.attempts = 1;
    std::fs::write(out_dir.join(format!("{tag}-1.md")), &o1.text).ok();
    let mut fin: Option<Vec<AcResult>> = None;
    let raw: Vec<AcResult>;
    let mut last: Vec<AcResult> = vec![];
    if !o1.ok {
        result.error = o1.error.clone();
        raw = vec![];
    } else {
        let parsed = parse(&o1.text);
        raw = parsed.verdicts.clone();
        last = parsed.verdicts.clone();
        result.attempt1_problems = parsed.problems.clone();
        if parsed.problems.is_empty() {
            fin = Some(parsed.verdicts);
        } else {
            let retry = prompts::ask_review_retry(&ask, &parsed.problems, &rounds, &review::fails_for_retry(&parsed.verdicts));
            let o2 = ask_model(&p, build(&retry), &dir).await;
            result.attempts = 2;
            std::fs::write(out_dir.join(format!("{tag}-2.md")), &o2.text).ok();
            if !o2.ok {
                result.error = o2.error.clone();
            } else {
                let p2 = parse(&o2.text);
                if !p2.verdicts.is_empty() {
                    last = p2.verdicts.clone();
                }
                result.attempt2_problems = p2.problems.clone();
                if p2.problems.is_empty() {
                    fin = Some(p2.verdicts);
                } else if let Some(s) = p2.salvage() {
                    result.salvaged = true;
                    fin = Some(s.verdicts);
                }
            }
        }
    }
    if let Some(v) = fin.as_mut() {
        result.accepted = true;
        let root = dir.clone();
        let in_code = move |n: &str| tree_contains(&root, n);
        review::apply_test_checks(v, &contract, Some((vr.round, vr.ok, vr.output_tail.as_str())), &in_code);
    }
    for k in &c.criteria {
        let r = raw.iter().find(|x| x.id == k.id);
        let f = fin.as_ref().and_then(|v| v.iter().find(|x| x.id == k.id));
        result.rows.push(AcRow {
            id: k.id.clone(),
            defective: c.defective.contains(&k.id),
            raw: r.map(|x| verdict_name(x.verdict)),
            last: last.iter().find(|x| x.id == k.id).map(|x| verdict_name(x.verdict)),
            fin: f.map(|x| verdict_name(x.verdict)),
            program_check: f.map(|x| x.program_check.clone()).unwrap_or_default(),
            raw_evidence: r.map(|x| if x.evidence.is_empty() { x.reason.clone() } else { x.evidence.clone() }).unwrap_or_default(),
        });
    }
    // --quality: the delivery's second reviewer, run here whatever the spec review said, so a
    // defect the spec review passed can be checked against it.
    if opts.quality {
        let (q_skills, _) = skills::inject(skills::registry(), &skills::skills_for(None, skills::Op::QualityReview));
        let q_ask = prompts::ask_quality_review(1, Some(&vr), &changed);
        let q_prompt = prompts::build(&prompts::PromptContext {
            project: &project,
            workdir: &workdir,
            spec: &spec,
            family: p.family(),
            role: Role::Reviewer,
            round: 2,
            access: Access::ReadOnly,
            transcript: "",
            interjections: &[],
            ask: &q_ask,
            snapshot: None,
            plan: Some(&plan),
            skills: &q_skills,
        });
        let oq = ask_model(&p, q_prompt, &dir).await;
        std::fs::write(out_dir.join(format!("{tag}-quality.md")), &oq.text).ok();
        if !oq.ok {
            result.quality_error = oq.error.clone();
        } else {
            let q = review::parse_quality_review(&oq.text);
            if !q.problems.is_empty() {
                result.quality_error = Some(q.problems.join("；"));
            }
            result.quality = Some(q.findings.iter().map(|f| format!("{:?}｜{}｜{}", f.severity, f.location, f.text)).collect());
        }
    }
    result.seconds = t0.elapsed().as_secs();
    let _ = &c.defect;
    result
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 { "—".into() } else { format!("{n}/{d}（{:.0}%）", 100.0 * n as f64 / d as f64) }
}

fn summary(runs: &[Run]) -> String {
    let mut s = String::from(
        "| 模型 | 題數（呼叫失敗） | 回覆次數 | 被拒收 | 做錯的條件：模型單獨判通過 | 做錯的條件：最後仍通過 | 正確的條件：模型誤報 | 正確的條件：最後不是通過 | 其中由程式造成 |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut provs: Vec<String> = runs.iter().map(|r| r.provider.clone()).collect();
    provs.sort();
    provs.dedup();
    for p in provs.clone() {
        let all: Vec<&Run> = runs.iter().filter(|r| r.provider == p).collect();
        // A call that failed (login expired, timeout) says nothing about reviewing.
        let rs: Vec<&Run> = all.iter().copied().filter(|r| r.error.is_none() || r.rows.iter().any(|a| a.raw.is_some() || a.last.is_some())).collect();
        let rows: Vec<&AcRow> = rs.iter().flat_map(|r| r.rows.iter()).collect();
        let bad: Vec<&&AcRow> = rows.iter().filter(|r| r.defective).collect();
        let good: Vec<&&AcRow> = rows.iter().filter(|r| !r.defective).collect();
        let is_pass = |v: &Option<String>| v.as_deref() == Some("pass");
        let answers: u32 = rs.iter().map(|r| r.attempts).sum();
        let rejected = rs.iter().filter(|r| !r.attempt1_problems.is_empty()).count() + rs.iter().filter(|r| !r.attempt2_problems.is_empty()).count();
        s.push_str(&format!(
            "| {p} | {}（{}） | {answers} | {rejected} | {} | {} | {} | {} | {} |\n",
            all.len(),
            all.len() - rs.len(),
            pct(bad.iter().filter(|r| is_pass(&r.raw)).count(), bad.len()),
            pct(bad.iter().filter(|r| is_pass(&r.fin)).count(), bad.len()),
            pct(good.iter().filter(|r| r.raw.is_some() && !is_pass(&r.raw)).count(), good.len()),
            pct(good.iter().filter(|r| !is_pass(&r.fin)).count(), good.len()),
            pct(good.iter().filter(|r| is_pass(&r.last) && !is_pass(&r.fin)).count(), good.len()),
        ));
    }
    // With several runs: does the same model judge the same criterion the same way every time?
    if runs.iter().any(|r| r.run > 1) {
        s.push_str("\n| 模型 | 條件數 | 模型第一次的判定各次不一致 | 程式查證後的判定各次不一致 | 做錯的條件：至少一次最後仍通過 |\n|---|---|---|---|---|\n");
        for p in &provs {
            let mut by: std::collections::BTreeMap<(String, String), (bool, Vec<Option<String>>, Vec<Option<String>>)> = Default::default();
            for r in runs.iter().filter(|r| &r.provider == p && r.error.is_none()) {
                for a in &r.rows {
                    let e = by.entry((r.case.clone(), a.id.clone())).or_insert((a.defective, vec![], vec![]));
                    e.1.push(a.raw.clone());
                    e.2.push(a.fin.clone());
                }
            }
            let differs = |v: &Vec<Option<String>>| v.iter().any(|x| x != &v[0]);
            let n = by.len();
            let bad = by.values().filter(|v| v.0).count();
            s.push_str(&format!(
                "| {p} | {n} | {} | {} | {} |\n",
                pct(by.values().filter(|v| differs(&v.1)).count(), n),
                pct(by.values().filter(|v| differs(&v.2)).count(), n),
                pct(by.values().filter(|v| v.0 && v.2.iter().any(|x| x.as_deref() == Some("pass"))).count(), bad),
            ));
        }
    }
    if runs.iter().any(|r| r.quality.is_some() || r.quality_error.is_some()) {
        s.push_str("\n| 題目 | 模型 | 次 | 品質審查的發現（嚴重度｜位置｜內容） |\n|---|---|---|---|\n");
        for r in runs {
            let q = match (&r.quality, &r.quality_error) {
                (_, Some(e)) => format!("（錯誤：{e}）"),
                (Some(f), _) if f.is_empty() => "（沒有發現）".into(),
                (Some(f), _) => f.join("<br>"),
                _ => "（沒有跑）".into(),
            };
            s.push_str(&format!("| {} | {} | {} | {} |\n", r.case, r.provider, r.run, q.replace('|', "／").replace('\n', " ")));
        }
    }
    s.push_str("\n| 題目 | 模型 | 條件 | 做錯 | 模型第一次 | 模型最後一次 | 程式查證後 | 程式核對 |\n|---|---|---|---|---|---|---|---|\n");
    for r in runs {
        for a in &r.rows {
            s.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
                r.case,
                r.provider,
                a.id,
                if a.defective { "是" } else { "" },
                a.raw.as_deref().unwrap_or("（無）"),
                a.last.as_deref().unwrap_or("（無）"),
                a.fin.as_deref().unwrap_or("（未採用）"),
                a.program_check.replace('|', "／")
            ));
        }
    }
    s
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bench/review-defects");
    let cases_dir = arg(&args, "--cases").map(PathBuf::from).unwrap_or_else(|| here.join("cases"));
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let out_dir = arg(&args, "--out").map(PathBuf::from).unwrap_or_else(|| here.join("results").join(&stamp));
    let providers: Vec<String> = arg(&args, "--providers").unwrap_or_else(|| "mock-claude".into()).split(',').map(|s| s.trim().to_string()).collect();
    let only = arg(&args, "--only");
    let runs: u32 = arg(&args, "--runs").and_then(|s| s.parse().ok()).unwrap_or(1);
    let first_run: u32 = arg(&args, "--first-run").and_then(|s| s.parse().ok()).unwrap_or(1);
    let opts = Opts { variant: arg(&args, "--variant"), quality: args.iter().any(|a| a == "--quality") };
    std::fs::create_dir_all(&out_dir).unwrap();
    // --merge a,b,c: put several result folders together (e.g. runs redone after a usage limit);
    // a successful run replaces a failed one of the same model, case and run number.
    if let Some(dirs) = arg(&args, "--merge") {
        let mut all: Vec<Run> = vec![];
        for d in dirs.split(',') {
            let rs: Vec<Run> = serde_json::from_slice(&std::fs::read(Path::new(d.trim()).join("results.json")).expect("results.json")).unwrap();
            for r in rs {
                let key = (r.provider.clone(), r.case.clone(), r.run);
                match all.iter().position(|x| (x.provider.clone(), x.case.clone(), x.run) == key) {
                    Some(i) if r.error.is_none() || all[i].error.is_some() => all[i] = r,
                    Some(_) => {}
                    None => all.push(r),
                }
            }
        }
        all.sort_by(|a, b| (&a.provider, &a.case, a.run).cmp(&(&b.provider, &b.case, b.run)));
        std::fs::write(out_dir.join("results.json"), serde_json::to_vec_pretty(&all).unwrap()).unwrap();
        std::fs::write(out_dir.join("summary.md"), summary(&all)).unwrap();
        eprintln!("合併 {} 筆 → {}", all.len(), out_dir.display());
        return;
    }
    let work_root = std::env::temp_dir().join("agora-review-bench").join(&stamp);

    let mut cases: Vec<(PathBuf, Case)> = std::fs::read_dir(&cases_dir)
        .expect("cases")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("case.json").exists())
        .filter(|p| only.as_ref().is_none_or(|o| p.file_name().unwrap().to_string_lossy().starts_with(o.as_str())))
        .map(|p| {
            let c: Case = serde_json::from_str(&std::fs::read_to_string(p.join("case.json")).unwrap()).unwrap();
            (p, c)
        })
        .collect();
    cases.sort_by(|a, b| a.0.cmp(&b.0));
    eprintln!("{} 題 × {:?} × {runs} 次 → {}", cases.len(), providers, out_dir.display());

    // One task per model (they run side by side); cases one after another within a model.
    let mut set = tokio::task::JoinSet::new();
    for pid in providers {
        let (cases, work_root, out_dir, opts) = (cases.clone(), work_root.clone(), out_dir.clone(), opts.clone());
        set.spawn(async move {
            let p = provider(&pid);
            let mut done = vec![];
            for run in first_run..first_run + runs {
                for (dir, c) in &cases {
                    let r = run_case(dir, c, p.clone(), run, &work_root, &out_dir, &opts).await;
                    eprintln!(
                        "{} {} #{}：{} 秒，回覆 {} 次，{}{}",
                        r.case,
                        r.provider,
                        run,
                        r.seconds,
                        r.attempts,
                        r.rows.iter().map(|a| format!("{}{}→{}", a.id, if a.defective { "*" } else { "" }, a.fin.as_deref().unwrap_or("未採用"))).collect::<Vec<_>>().join(" "),
                        r.error.as_deref().map(|e| format!("；錯誤：{e}")).unwrap_or_default()
                    );
                    done.push(r);
                    std::fs::write(out_dir.join(format!("partial-{pid}.json")), serde_json::to_vec_pretty(&done).unwrap()).ok();
                }
            }
            done
        });
    }
    let mut all: Vec<Run> = vec![];
    while let Some(r) = set.join_next().await {
        all.extend(r.expect("task"));
    }
    all.sort_by(|a, b| (&a.provider, &a.case, a.run).cmp(&(&b.provider, &b.case, b.run)));
    std::fs::write(out_dir.join("results.json"), serde_json::to_vec_pretty(&all).unwrap()).unwrap();
    let md = summary(&all);
    std::fs::write(out_dir.join("summary.md"), &md).unwrap();
    println!("{md}");
    eprintln!("結果：{}", out_dir.display());
}

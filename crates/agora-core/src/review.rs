//! v0.6 auditable review (after review-bridge): the acceptance contract is cut from the approved
//! plan by code and sealed with SHA-256; the spec reviewer answers every condition once, by id,
//! in a fenced `review.result` JSON block; code — never a model — decides whether that answer is
//! acceptable. Pure functions; the build loop in `engine/modes.rs` drives them.
//! Design: docs/design/2026-11-17-v0.6/05-final-plan.md (C.4 and red-team #3, #4, #7, #8).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_CRITERIA: usize = 30;
pub const MAX_CRITERION_CHARS: usize = 500;

/// One acceptance condition of the approved plan.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Criterion {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub verification: String,
}

/// The sealed acceptance contract of one approved plan revision.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Contract {
    pub sha256: String,
    pub criteria: Vec<Criterion>,
    /// `json` (an `acceptance_contract` block) or `markdown` (the 驗收標準 list).
    pub source: String,
    /// Conditions cut short or dropped to fit the limits (never silently).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn truncate(s: &str, max: usize) -> (String, bool) {
    if s.chars().count() <= max {
        (s.to_string(), false)
    } else {
        (s.chars().take(max).collect::<String>() + "…", true)
    }
}

/// Fenced blocks (```info … ```) outside of other fences: (info string, body).
fn fenced_blocks(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut cur: Option<(String, String, String)> = None; // (fence, info, body)
    for line in text.lines() {
        let t = line.trim_start();
        match &mut cur {
            Some((fence, _, body)) => {
                if t.starts_with(fence.as_str()) && t.trim_start_matches(fence.chars().next().unwrap()).trim().is_empty() {
                    let (_, info, body) = cur.take().unwrap();
                    out.push((info, body));
                } else {
                    body.push_str(line);
                    body.push('\n');
                }
            }
            None => {
                for f in ["```", "~~~"] {
                    if let Some(rest) = t.strip_prefix(f) {
                        let fence: String = t.chars().take_while(|c| *c == f.chars().next().unwrap()).collect();
                        let info = rest.trim_start_matches(f.chars().next().unwrap()).trim().to_string();
                        cur = Some((fence, info, String::new()));
                        break;
                    }
                }
            }
        }
    }
    out
}

/// Cut the contract from an approved plan: a fenced `acceptance_contract` block (JSON array of
/// `{id, text, verification}`, or `{"acceptance_contract": [...]}` in a json block) wins;
/// otherwise the outermost numbered list under the first heading containing 「驗收標準」.
pub fn parse_contract(plan: &str) -> Option<Contract> {
    let mut notes = Vec::new();
    let (criteria, source) = match contract_from_json(plan) {
        Some(c) => (c, "json"),
        None => (contract_from_markdown(plan), "markdown"),
    };
    if criteria.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for (i, mut c) in criteria.into_iter().enumerate() {
        if i >= MAX_CRITERIA {
            notes.push(format!("驗收條件超過 {MAX_CRITERIA} 條，第 {} 條以後沒有納入合約", MAX_CRITERIA + 1));
            break;
        }
        let (text, cut) = truncate(c.text.trim(), MAX_CRITERION_CHARS);
        if cut {
            notes.push(format!("{} 超過 {MAX_CRITERION_CHARS} 字，已截斷", c.id));
        }
        c.text = text;
        out.push(c);
    }
    let canonical = serde_json::to_string(&serde_json::json!({ "plan": plan.trim(), "criteria": out })).unwrap_or_default();
    Some(Contract { sha256: sha256_hex(canonical.as_bytes()), criteria: out, source: source.into(), notes })
}

fn contract_from_json(plan: &str) -> Option<Vec<Criterion>> {
    for (info, body) in fenced_blocks(plan).into_iter().rev() {
        let value: serde_json::Value = match info.as_str() {
            "acceptance_contract" => serde_json::from_str(&body).ok()?,
            "json" => match serde_json::from_str::<serde_json::Value>(&body) {
                Ok(v) if v.get("acceptance_contract").is_some() => v["acceptance_contract"].clone(),
                _ => continue,
            },
            _ => continue,
        };
        let items: Vec<Criterion> = serde_json::from_value(value).ok()?;
        let mut seen = std::collections::HashSet::new();
        let valid = items.iter().all(|c| is_ac_id(&c.id) && seen.insert(c.id.clone()) && !c.text.trim().is_empty());
        return valid.then_some(items);
    }
    None
}

fn is_ac_id(id: &str) -> bool {
    id.strip_prefix("AC").is_some_and(|n| !n.is_empty() && n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit()))
}

/// The documented Markdown grammar (red-team #4): the first heading containing 「驗收標準」, up to
/// the next heading; code fences ignored; each outermost ordered-list item (`1.`, `1)`, `1、`
/// at indent ≤ 3) is one condition, with the indented or wrapped lines under it.
fn contract_from_markdown(plan: &str) -> Vec<Criterion> {
    let mut items: Vec<String> = Vec::new();
    let mut inside = false;
    let mut fence = false;
    for line in plan.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if t.starts_with('#') {
            if inside {
                break;
            }
            inside = t.contains("驗收標準");
            continue;
        }
        if !inside || t.is_empty() {
            continue;
        }
        let indent = line.len() - t.len();
        let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = &t[digits.len()..];
        let marker = !digits.is_empty() && (rest.starts_with(". ") || rest.starts_with(") ") || rest.starts_with('、'));
        if marker && indent <= 3 {
            let body = rest.trim_start_matches(['.', ')', '、']).trim();
            items.push(body.to_string());
        } else if let Some(last) = items.last_mut() {
            last.push(' ');
            last.push_str(t);
        }
    }
    items
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .enumerate()
        .map(|(i, text)| {
            let (text, verification) = split_verification(&text);
            Criterion { id: format!("AC{}", i + 1), text, verification }
        })
        .collect()
}

/// `條件文字（驗證：怎麼判定）` → (`條件文字`, `怎麼判定`). Also `(驗證: …)`, `；驗證：…` and
/// `— 驗證：…` at the end. No marker → the whole text and an empty verification.
pub fn split_verification(text: &str) -> (String, String) {
    for open in ["（驗證：", "（驗證:", "(驗證：", "(驗證:"] {
        if let Some(i) = text.rfind(open) {
            let rest = &text[i + open.len()..];
            let end = rest.rfind(['）', ')']).unwrap_or(rest.len());
            let v = rest[..end].trim();
            if !v.is_empty() {
                return (text[..i].trim().to_string(), v.to_string());
            }
        }
    }
    for sep in ["；驗證：", ";驗證：", "；驗證:", " — 驗證：", "｜驗證：", "| 驗證："] {
        if let Some(i) = text.rfind(sep) {
            let v = text[i + sep.len()..].trim();
            if !v.is_empty() {
                return (text[..i].trim().to_string(), v.to_string());
            }
        }
    }
    (text.trim().to_string(), String::new())
}

/// What keeps a contract from being checkable condition by condition (2026-12-02, distilled
/// from SDD's "every requirement names how it is verified"): no conditions at all, or a
/// condition with no verification method.
pub fn contract_gaps(contract: Option<&Contract>) -> Vec<String> {
    let Some(c) = contract else { return vec!["「驗收標準」切不出任何條件".into()] };
    if c.criteria.is_empty() {
        return vec!["「驗收標準」切不出任何條件".into()];
    }
    let missing: Vec<&str> = c.criteria.iter().filter(|x| x.verification.trim().is_empty()).map(|x| x.id.as_str()).collect();
    if missing.is_empty() {
        vec![]
    } else {
        vec![format!("{} 沒有寫驗證方式", missing.join("、"))]
    }
}

// ------------------------------------------------------------------ the reviewer's answer

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AcVerdict {
    Pass,
    Fail,
    CannotVerify,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcResult {
    pub id: String,
    pub verdict: AcVerdict,
    /// `command` (cites `verify_round`), `code` (cites `path`), `doc`.
    #[serde(default)]
    pub evidence_kind: String,
    #[serde(default)]
    pub evidence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_round: Option<u32>,
    /// Required for `cannot_verify`.
    #[serde(default)]
    pub reason: String,
    /// 建議修法 (2026-12-02): for `fail`, what to change; for `cannot_verify`, how to make it
    /// checkable (usually a test). Asked for, never required: a missing one does not reject
    /// the answer (`fix_or_reason` falls back to the reviewer's reason).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fix: String,
    /// What the program itself found for the condition's named test (`驗證：test_x`), when it
    /// names one: run and passed, failed, present but not listed, or missing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub program_check: String,
}

impl AcResult {
    /// What to tell the builder (and you) to do about this condition.
    pub fn fix_or_reason(&self) -> String {
        if !self.fix.trim().is_empty() {
            return self.fix.trim().to_string();
        }
        let why = if self.reason.trim().is_empty() { self.evidence.trim() } else { self.reason.trim() };
        format!("依審查理由修正：{why}")
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    High,
    Medium,
    Low,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QualityFinding {
    pub id: String,
    pub severity: Severity,
    pub text: String,
    #[serde(default)]
    pub location: String,
}

/// What the program can check about the evidence; meaning stays the model's judgement.
pub struct EvidenceContext<'a> {
    /// Rounds of verify runs recorded in this session.
    pub verify_rounds: &'a [u32],
    /// Does this worktree-relative path exist?
    pub path_exists: &'a dyn Fn(&str) -> bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpecParse {
    pub verdicts: Vec<AcResult>,
    /// Every reason the answer is not acceptable. Non-empty → the review does not count.
    pub problems: Vec<String>,
    /// The subset of `problems` that only says a `pass` cannot be checked: (condition, problem).
    pub weak: Vec<(String, String)>,
}

impl SpecParse {
    /// After the retry (2026-12-02): when the only problems are passes whose evidence cannot be
    /// checked, keep every other verdict and turn those passes into `cannot_verify`. A pass is
    /// still never taken on the reviewer's word; a fail the reviewer found is no longer thrown
    /// away with the whole answer. Structural problems (bad JSON, wrong contract, missing or
    /// unknown conditions) still reject it.
    pub fn salvage(mut self) -> Option<SpecParse> {
        if self.problems.is_empty() || self.problems.len() != self.weak.len() {
            return None;
        }
        for (id, why) in &self.weak {
            if let Some(r) = self.verdicts.iter_mut().find(|r| &r.id == id && r.verdict == AcVerdict::Pass) {
                r.verdict = AcVerdict::CannotVerify;
                r.reason = format!("審查者判定通過，但證據無法查證：{why}");
            }
        }
        self.problems = self.weak.iter().map(|(id, _)| format!("{id} 的證據無法查證，改列為無法確認")).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        Some(self)
    }
}

/// The last fenced `review.result` block of the reviewer's **own** answer (red-team #3b).
fn last_result_block(answer: &str) -> Option<String> {
    if let Some(b) = fenced_blocks(answer).into_iter().rev().find(|(info, _)| info == "review.result").map(|(_, b)| b) {
        return Some(b);
    }
    // No fence at all: a line `review.result` followed by the JSON (Codex, 2026-12-10
    // benchmark). Only the JSON value itself is taken; anything after it is ignored.
    let at = answer.rmatch_indices("review.result").find(|(i, _)| {
        let line_start = answer[..*i].rfind('\n').map_or(0, |n| n + 1);
        answer[line_start..*i].trim().is_empty() && answer[i + "review.result".len()..].trim_start().starts_with('{')
    })?;
    let rest = answer[at.0 + "review.result".len()..].trim_start();
    let mut values = serde_json::Deserializer::from_str(rest).into_iter::<serde_json::Value>();
    values.next()?.ok()?;
    Some(rest[..values.byte_offset()].to_string())
}

fn safe_relative(path: &str) -> bool {
    let p = path.replace('\\', "/");
    !p.is_empty() && !p.starts_with('/') && !p.contains(':') && !p.split('/').any(|seg| seg == "..")
}

/// The files a `code` evidence names, as real reviewers write them (v0.8.2, found in a real
/// run): several paths separated by commas (`docs/a.md, docs/b.md`), line references
/// (`app/x.py:91-95`, `app/x.py#L91`), backticks. Each one is still checked on disk.
pub fn evidence_paths(path: &str) -> Vec<String> {
    path.split([',', '，', '、', ';', '；', '\n'])
        .map(|p| p.trim().trim_matches(|c| c == '`' || c == '"' || c == '\'').trim())
        .filter(|p| !p.is_empty())
        // `a.js:13-19,48-55`: the comma also splits line ranges; a bare range is not a file.
        .filter(|p| !p.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | ':' | '#' | 'L' | ' ')))
        .map(|p| {
            let p = p.split("#L").next().unwrap_or(p);
            // Strip a trailing `:12`, `:12-34` or `:12:5` line/column reference.
            let mut s = p.to_string();
            while let Some(i) = s.rfind(':') {
                let tail = &s[i + 1..];
                if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit() || c == '-') {
                    s.truncate(i);
                } else {
                    break;
                }
            }
            s.trim_start_matches("./").to_string()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// The verify round a `command` evidence names in its text when the `verify_round` field is
/// missing: real reviewers write `"evidence": "verify_round 7：測試…通過"` (2026-12-02 run).
pub fn cited_round(evidence: &str) -> Option<u32> {
    let i = evidence.find("verify_round")? + "verify_round".len();
    let rest = evidence[i..].trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '：' | '=' | '#' | '`' | '"'));
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Validate a spec reviewer's answer against the sealed contract.
pub fn parse_spec_review(answer: &str, contract: &Contract, ev: &EvidenceContext) -> SpecParse {
    let mut out = SpecParse::default();
    let Some(block) = last_result_block(answer) else {
        out.problems.push("沒有 `review.result` 區塊".into());
        return out;
    };
    let v: serde_json::Value = match serde_json::from_str(&block) {
        Ok(v) => v,
        Err(e) => {
            out.problems.push(format!("review.result 不是有效的 JSON：{e}"));
            return out;
        }
    };
    if v.get("contract_sha256").and_then(|x| x.as_str()) != Some(contract.sha256.as_str()) {
        out.problems.push("contract_sha256 與核准的合約不符".into());
    }
    let mut verdicts: Vec<AcResult> = match v.get("verdicts").cloned().map(serde_json::from_value) {
        Some(Ok(x)) => x,
        _ => {
            out.problems.push("verdicts 缺少或格式錯誤".into());
            return out;
        }
    };
    for r in verdicts.iter_mut().filter(|r| r.evidence_kind == "command" && r.verify_round.is_none()) {
        // Codex puts the round in `path` (`"path": "1"`): 4 of 11 first answers in the
        // 2026-12-10 benchmark. The round must still exist.
        let in_path = r.path.as_deref().map(str::trim).filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())).and_then(|p| p.parse().ok());
        r.verify_round = cited_round(&r.evidence).or_else(|| r.path.as_deref().and_then(cited_round)).or(in_path);
    }
    let mut seen = std::collections::HashSet::new();
    for r in &verdicts {
        if !contract.criteria.iter().any(|c| c.id == r.id) {
            out.problems.push(format!("未知的條件 {}", r.id));
        }
        if !seen.insert(r.id.clone()) {
            out.problems.push(format!("{} 重複判定", r.id));
        }
        match r.verdict {
            AcVerdict::Pass => {
                let mut weak = vec![];
                if r.evidence.trim().is_empty() {
                    weak.push(format!("{} 判定通過但沒有證據", r.id));
                }
                match r.evidence_kind.as_str() {
                    "command" => {
                        if !r.verify_round.is_some_and(|n| ev.verify_rounds.contains(&n)) {
                            weak.push(format!("{} 引用的驗證紀錄不存在", r.id));
                        }
                    }
                    "code" => match r.path.as_deref().map(evidence_paths) {
                        Some(ps) if !ps.is_empty() => {
                            let bad: Vec<&String> = ps.iter().filter(|p| !(safe_relative(p) && (ev.path_exists)(p))).collect();
                            if !bad.is_empty() {
                                weak.push(format!("{} 引用的檔案 {} 不存在或不在工作區內", r.id, bad.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("、")));
                            }
                        }
                        _ => weak.push(format!("{} 的程式證據沒有 path", r.id)),
                    },
                    "doc" => {}
                    other => weak.push(format!("{} 的 evidence_kind「{other}」不合法", r.id)),
                }
                out.problems.extend(weak.iter().cloned());
                out.weak.extend(weak.into_iter().map(|p| (r.id.clone(), p)));
            }
            AcVerdict::CannotVerify if r.reason.trim().is_empty() => out.problems.push(format!("{} 無法確認但沒有原因", r.id)),
            _ => {}
        }
    }
    for c in &contract.criteria {
        if !seen.contains(&c.id) {
            out.problems.push(format!("缺少 {} 的判定", c.id));
        }
    }
    if v.get("approved").and_then(|x| x.as_bool()) == Some(true) && verdicts.iter().any(|r| r.verdict != AcVerdict::Pass) {
        out.problems.push("整體標為通過，但有條件不是 pass".into());
    }
    out.verdicts = verdicts;
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QualityParse {
    pub findings: Vec<QualityFinding>,
    pub problems: Vec<String>,
    /// High findings whose location could not be checked, downgraded to medium (said in the log).
    pub downgraded: Vec<String>,
}

/// `src/a.rs`, `src/a.rs:12`, `src/a.rs:12-30`, `a.py#L3` → the worktree-relative path. Absolute
/// paths, drive letters and `..` are not locations in the worktree (`None`).
pub fn location_path(location: &str) -> Option<String> {
    let loc = location.trim().trim_matches('`').trim();
    let loc = loc.split(['#', ' ', '，', ',', '（', '(']).next().unwrap_or("").trim();
    if loc.is_empty() || loc.starts_with('/') || loc.starts_with('\\') || loc.contains("..") {
        return None;
    }
    let bytes = loc.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return None; // C:\... — not relative to the worktree
    }
    // Strip trailing `:line`, `:line:col` or `:line-line`.
    let mut path = loc;
    while let Some((head, tail)) = path.rsplit_once(':') {
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit() || c == '-') {
            path = head;
        } else {
            break;
        }
    }
    (!path.is_empty()).then(|| path.replace('\\', "/"))
}

/// 2026-12-02 (distilled: "the model makes claims, the program decides what to trust"): a
/// quality finding is located by the program like spec evidence is. A **high** finding whose
/// location is not a file in the worktree cannot be confirmed, so it is downgraded to medium —
/// still shown to you, but it no longer sends the work back on its own.
pub fn check_quality_locations(mut parsed: QualityParse, path_exists: &dyn Fn(&str) -> bool) -> QualityParse {
    for f in parsed.findings.iter_mut().filter(|f| f.severity == Severity::High) {
        let ok = location_path(&f.location).is_some_and(|p| path_exists(&p));
        if !ok {
            f.severity = Severity::Medium;
            let shown = if f.location.trim().is_empty() { "（沒寫位置）".to_string() } else { f.location.trim().to_string() };
            f.text = format!("{}（位置 {shown} 在工作區查不到，由高降為中）", f.text.trim());
            parsed.downgraded.push(f.id.clone());
        }
    }
    parsed
}

pub fn parse_quality_review(answer: &str) -> QualityParse {
    let mut out = QualityParse::default();
    let Some(block) = last_result_block(answer) else {
        out.problems.push("沒有 `review.result` 區塊".into());
        return out;
    };
    let v: serde_json::Value = match serde_json::from_str(&block) {
        Ok(v) => v,
        Err(e) => {
            out.problems.push(format!("review.result 不是有效的 JSON：{e}"));
            return out;
        }
    };
    match v.get("findings").cloned().map(serde_json::from_value::<Vec<QualityFinding>>) {
        Some(Ok(f)) => {
            let mut seen = std::collections::HashSet::new();
            for x in &f {
                if x.id.trim().is_empty() || !seen.insert(x.id.clone()) {
                    out.problems.push(format!("發現的 id「{}」空白或重複", x.id));
                }
            }
            out.findings = f;
        }
        _ => out.problems.push("findings 缺少或格式錯誤".into()),
    }
    out
}

// ------------------------------------------------------------------ named tests, checked by code

/// The test names a condition's verification mentions: `test_empty`, `tests/a.py::test_x`,
/// `TestCart.test_total`, `ac3_limit_test`. Prose such as 「手動確認」 names none.
pub fn test_names(verification: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in verification.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.' | '/' | '-'))) {
        let t = raw.trim_matches(|c: char| matches!(c, '.' | ':' | '-' | '/'));
        // The test itself, not the file it lives in (`tests/a.py::test_x` → `test_x`).
        let name = t.rsplit("::").next().unwrap_or(t);
        let name = if name.contains('/') || [".py", ".rs", ".js", ".ts", ".go", ".java"].iter().any(|x| name.ends_with(x)) { "" } else { name };
        let name = name.rsplit('.').next().unwrap_or(name);
        let low = name.to_ascii_lowercase();
        let looks_like_test = low.starts_with("test") || low.ends_with("_test") || (name.ends_with("Test") && name.len() > 4) || low.contains("_test_");
        if name.len() >= 5 && looks_like_test && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestSeen {
    Passed,
    Failed,
    /// In the code, but the verify output does not list it (quiet runners such as `pytest -q`).
    InCode,
    Missing,
}

/// How one named test shows up: a line of the verify output that names it with a pass or fail
/// mark, else whether the work tree contains it at all.
pub fn test_seen(name: &str, output: &str, in_code: &dyn Fn(&str) -> bool) -> TestSeen {
    let names_it = |line: &str| {
        line.match_indices(name).any(|(i, _)| {
            let before = line[..i].chars().next_back();
            let after = line[i + name.len()..].chars().next();
            !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') && !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    };
    let mut seen = None;
    for line in output.lines().filter(|l| names_it(l)) {
        let words: Vec<String> = line.split(|c: char| !c.is_alphanumeric()).map(|w| w.to_ascii_lowercase()).collect();
        let has = |w: &str| words.iter().any(|x| x == w);
        if has("failed") || has("fail") || has("error") || line.contains('✗') || line.contains('✕') {
            return TestSeen::Failed;
        }
        if has("ok") || has("passed") || has("pass") || line.contains('✓') || line.contains('√') {
            seen = Some(TestSeen::Passed);
        }
    }
    seen.unwrap_or(if in_code(name) { TestSeen::InCode } else { TestSeen::Missing })
}

/// After an accepted spec review: check every condition that names a test against the latest
/// verify run and the work tree. A pass resting on a test that failed becomes a fail; on a test
/// that does not exist, 無法確認 — the reviewer's word is not enough (same rule as evidence).
/// Returns one line per verdict that changed.
pub fn apply_test_checks(verdicts: &mut [AcResult], contract: &Contract, latest: Option<(u32, bool, &str)>, in_code: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut changed = Vec::new();
    for r in verdicts.iter_mut() {
        let Some(c) = contract.criteria.iter().find(|c| c.id == r.id) else { continue };
        let names = test_names(&c.verification);
        if names.is_empty() {
            continue;
        }
        let (round, ok, output) = latest.unwrap_or((0, false, ""));
        let seen: Vec<(String, TestSeen)> = names.iter().map(|n| (n.clone(), test_seen(n, output, in_code))).collect();
        let list = |s: TestSeen| seen.iter().filter(|(_, x)| *x == s).map(|(n, _)| n.as_str()).collect::<Vec<_>>().join("、");
        let failed = list(TestSeen::Failed);
        let missing = list(TestSeen::Missing);
        if !failed.is_empty() {
            r.program_check = format!("程式發現：第 {round} 輪驗證輸出裡 {failed} 失敗");
            if r.verdict != AcVerdict::Fail {
                r.verdict = AcVerdict::Fail;
                r.reason = r.program_check.clone();
                r.fix = format!("修正程式，讓 {failed} 通過；不要改弱測試");
                changed.push(format!("{}：{failed} 在驗證輸出裡失敗，改判不通過", r.id));
            }
        } else if !missing.is_empty() {
            r.program_check = format!("程式發現：驗證方式寫的 {missing} 在工作區找不到");
            if r.verdict == AcVerdict::Pass {
                r.verdict = AcVerdict::CannotVerify;
                r.reason = r.program_check.clone();
                r.fix = format!("補上 {missing} 這個測試，並讓驗證指令執行它");
                changed.push(format!("{}：找不到 {missing}，改列為無法確認", r.id));
            }
        } else if seen.iter().all(|(_, s)| *s == TestSeen::Passed) {
            r.program_check = format!("程式確認：{} 在第 {round} 輪驗證通過", list(TestSeen::Passed));
        } else if latest.is_some() && ok {
            r.program_check = format!("程式確認：{} 存在，第 {round} 輪驗證指令整體通過（輸出沒有逐一列出）", names.join("、"));
        } else {
            r.program_check = format!("{} 存在，但最近一次驗證沒有通過", names.join("、"));
        }
    }
    changed
}

/// The fails of a rejected answer, for the retry prompt (`prompts::ask_review_retry`).
pub fn fails_for_retry(verdicts: &[AcResult]) -> Vec<String> {
    verdicts
        .iter()
        .filter(|r| r.verdict == AcVerdict::Fail)
        .map(|r| format!("{}：{}", r.id, crate::compact::truncate_chars(if r.evidence.is_empty() { &r.reason } else { &r.evidence }, 200)))
        .collect()
}

/// A lesson for the repo's memory, written by code when the work failed a condition and a later
/// build fixed it: what went wrong and what fixed it, in one line. `accepted` = the verdicts of
/// the accepted spec reviews, one per build, in order. `None` when nothing failed, or nothing
/// that failed was fixed.
pub fn lesson(accepted: &[&[AcResult]], contract: &Contract) -> Option<String> {
    let clip = |s: &str, n: usize| {
        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        if s.chars().count() > n { format!("{}…", s.chars().take(n).collect::<String>()) } else { s }
    };
    let mut parts = Vec::new();
    for (i, verdicts) in accepted.iter().enumerate() {
        let build = i + 1;
        for r in verdicts.iter().filter(|r| r.verdict == AcVerdict::Fail) {
            let fixed = accepted[i + 1..].iter().position(|later| later.iter().any(|x| x.id == r.id && x.verdict == AcVerdict::Pass)).map(|j| build + j + 1);
            let (Some(then), false) = (fixed, parts.iter().any(|(id, _): &(String, String)| id == &r.id)) else { continue };
            let text = contract.criteria.iter().find(|c| c.id == r.id).map(|c| c.text.as_str()).unwrap_or("");
            let why = if r.reason.trim().is_empty() { &r.evidence } else { &r.reason };
            let fix = if r.fix.trim().is_empty() { String::new() } else { format!("；修法：{}", clip(&r.fix, 60)) };
            parts.push((r.id.clone(), format!("「{}」第 {build} 次實作沒過（{}），第 {then} 次修好{fix}", clip(text, 40), clip(why, 60))));
        }
    }
    if parts.is_empty() {
        return None;
    }
    let line = format!("教訓：{}", parts.iter().take(2).map(|(_, p)| p.as_str()).collect::<Vec<_>>().join("；"));
    Some(clip(&line, 280))
}

/// What the spec verdicts mean for the build loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecOutcome {
    AllPass,
    /// At least one fail: back to the builder with these ids.
    Failed(Vec<String>),
    /// No fail, but some could not be verified: the human decides.
    Unverified(Vec<String>),
}

pub fn spec_outcome(verdicts: &[AcResult]) -> SpecOutcome {
    let ids = |v: AcVerdict| verdicts.iter().filter(|r| r.verdict == v).map(|r| r.id.clone()).collect::<Vec<_>>();
    let failed = ids(AcVerdict::Fail);
    if !failed.is_empty() {
        return SpecOutcome::Failed(failed);
    }
    let unverified = ids(AcVerdict::CannotVerify);
    if !unverified.is_empty() {
        return SpecOutcome::Unverified(unverified);
    }
    SpecOutcome::AllPass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_locations_are_worktree_relative_paths() {
        assert_eq!(location_path("src/lib.rs").as_deref(), Some("src/lib.rs"));
        assert_eq!(location_path("`src/lib.rs:12`").as_deref(), Some("src/lib.rs"));
        assert_eq!(location_path("src/lib.rs:12:5").as_deref(), Some("src/lib.rs"));
        assert_eq!(location_path("src/lib.rs:12-30").as_deref(), Some("src/lib.rs"));
        assert_eq!(location_path("a.py#L3").as_deref(), Some("a.py"));
        assert_eq!(location_path("src\\db.rs:4").as_deref(), Some("src/db.rs"));
        for bad in ["", "/etc/passwd", "C:\\Windows\\x.rs", "../outside.rs:1", "\\\\server\\share"] {
            assert_eq!(location_path(bad), None, "{bad}");
        }
        let parsed = QualityParse {
            findings: vec![
                QualityFinding { id: "Q1".into(), severity: Severity::High, text: "真的".into(), location: "src/lib.rs:3".into() },
                QualityFinding { id: "Q2".into(), severity: Severity::High, text: "憑空".into(), location: "src/none.rs:3".into() },
                QualityFinding { id: "Q3".into(), severity: Severity::High, text: "沒位置".into(), location: String::new() },
                QualityFinding { id: "Q4".into(), severity: Severity::Low, text: "小事".into(), location: "nowhere".into() },
            ],
            ..Default::default()
        };
        let out = check_quality_locations(parsed, &|p| p == "src/lib.rs");
        let sev: Vec<Severity> = out.findings.iter().map(|f| f.severity).collect();
        assert_eq!(sev, vec![Severity::High, Severity::Medium, Severity::Medium, Severity::Low], "only unlocatable highs are downgraded");
        assert_eq!(out.downgraded, vec!["Q2".to_string(), "Q3".to_string()]);
    }

    #[test]
    fn each_condition_carries_its_verification_method() {
        assert_eq!(split_verification("空輸入回傳錯誤（驗證：test_empty）"), ("空輸入回傳錯誤".into(), "test_empty".into()));
        assert_eq!(split_verification("匯出 CSV (驗證: 打開檔案看欄位順序)"), ("匯出 CSV".into(), "打開檔案看欄位順序".into()));
        assert_eq!(split_verification("上限 50 題；驗證：test_limit"), ("上限 50 題".into(), "test_limit".into()));
        assert_eq!(split_verification("沒有寫驗證"), ("沒有寫驗證".into(), String::new()));
        assert_eq!(split_verification("（驗證：）只有空標記"), ("（驗證：）只有空標記".into(), String::new()), "an empty marker is no method");

        let plan = "### 驗收標準\n1. 新功能有測試（驗證：test_feature）\n2. 空輸入回錯誤\n";
        let c = parse_contract(plan).unwrap();
        assert_eq!(c.criteria[0].text, "新功能有測試");
        assert_eq!(c.criteria[0].verification, "test_feature");
        assert_eq!(contract_gaps(Some(&c)), vec!["AC2 沒有寫驗證方式".to_string()]);
        let full = parse_contract("### 驗收標準\n1. 新功能有測試（驗證：test_feature）\n").unwrap();
        assert!(contract_gaps(Some(&full)).is_empty());
        assert_eq!(contract_gaps(None), vec!["「驗收標準」切不出任何條件".to_string()]);
    }

    const PLAN_MD: &str = "### 目標\n做 X\n### 驗收標準\n1. 匯出 CSV 有標題列\n   且欄位用逗號分隔\n2) 空資料時匯出只有標題\n```\n3. 這不是條件\n```\n3、舊測試全部通過\n   - 子項目屬於第 3 條\n### 不做的事\n4. 不是條件\n";

    fn contract() -> Contract {
        parse_contract(PLAN_MD).unwrap()
    }

    #[test]
    fn markdown_grammar_merges_continuations_and_skips_fences() {
        let c = contract();
        assert_eq!(c.source, "markdown");
        let ids: Vec<&str> = c.criteria.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, vec!["AC1", "AC2", "AC3"]);
        assert_eq!(c.criteria[0].text, "匯出 CSV 有標題列 且欄位用逗號分隔");
        assert!(c.criteria[2].text.contains("子項目屬於第 3 條"));
        assert!(parse_contract("沒有驗收標準").is_none());
    }

    #[test]
    fn json_contract_wins_and_is_validated() {
        let plan = format!("{PLAN_MD}\n```acceptance_contract\n[{{\"id\":\"AC1\",\"text\":\"一\",\"verification\":\"cargo test\"}},{{\"id\":\"AC2\",\"text\":\"二\"}}]\n```\n");
        let c = parse_contract(&plan).unwrap();
        assert_eq!((c.source.as_str(), c.criteria.len()), ("json", 2));
        assert_eq!(c.criteria[0].verification, "cargo test");
        // A duplicate id makes the JSON invalid → the Markdown list is used instead.
        let dup = format!("{PLAN_MD}\n```acceptance_contract\n[{{\"id\":\"AC1\",\"text\":\"一\"}},{{\"id\":\"AC1\",\"text\":\"二\"}}]\n```\n");
        assert_eq!(parse_contract(&dup).unwrap().source, "markdown");
    }

    #[test]
    fn evidence_paths_as_real_reviewers_write_them() {
        // The exact shapes a real Claude reviewer used (2026-11-30 run), which were rejected.
        assert_eq!(evidence_paths("docs/leave.md, docs/expense.md, docs/security.md"), vec!["docs/leave.md", "docs/expense.md", "docs/security.md"]);
        assert_eq!(evidence_paths("app/retrieval.py:91-95"), vec!["app/retrieval.py"]);
        assert_eq!(evidence_paths("`app/x.py#L12`、./tests/t.py:3:5"), vec!["app/x.py", "tests/t.py"]);
        assert!(evidence_paths(" , ").is_empty());
        // 2026-12-02 run: one file with two line ranges; `48-55` was taken for a file.
        assert_eq!(evidence_paths("test/api.test.js:13-19,48-55; src/app.js:64-65"), vec!["test/api.test.js", "src/app.js"]);
        assert_eq!(evidence_paths("a.py#L3, L9"), vec!["a.py"]);
        // Accepted when every named file exists; a missing one is named.
        let c = contract();
        let exists = |p: &str| ["docs/leave.md", "docs/expense.md", "app/retrieval.py"].contains(&p);
        let ev = EvidenceContext { verify_rounds: &[7], path_exists: &exists };
        let ok = format!(
            "```review.result\n{{\"contract_sha256\":\"{}\",\"verdicts\":[{{\"id\":\"AC1\",\"verdict\":\"pass\",\"evidence_kind\":\"code\",\"path\":\"docs/leave.md, docs/expense.md\",\"evidence\":\"兩份文件\"}},{{\"id\":\"AC2\",\"verdict\":\"pass\",\"evidence_kind\":\"code\",\"path\":\"app/retrieval.py:91-95\",\"evidence\":\"拒答門檻\"}},{{\"id\":\"AC3\",\"verdict\":\"pass\",\"evidence_kind\":\"command\",\"verify_round\":7,\"evidence\":\"54 passed\"}}]}}\n```",
            c.sha256
        );
        let parsed = parse_spec_review(&ok, &c, &ev);
        assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
        let bad = ok.replace("docs/expense.md", "docs/missing.md");
        let parsed = parse_spec_review(&bad, &c, &ev);
        assert_eq!(parsed.problems.len(), 1);
        assert!(parsed.problems[0].contains("docs/missing.md") && !parsed.problems[0].contains("docs/leave.md"), "{:?}", parsed.problems);
    }

    #[test]
    fn limits_are_recorded_never_silent_and_no_ten_item_cap() {
        let many: String = (1..=35).map(|i| format!("{i}. 條件 {i}\n")).collect();
        let c = parse_contract(&format!("## 驗收標準\n{many}")).unwrap();
        assert_eq!(c.criteria.len(), MAX_CRITERIA);
        assert!(c.notes.iter().any(|n| n.contains("超過 30 條")));
        let long = parse_contract(&format!("## 驗收標準\n1. {}\n", "字".repeat(600))).unwrap();
        assert!(long.notes.iter().any(|n| n.contains("AC1")));
        // The hash covers the plan text: any edit at approval makes a new contract.
        assert_ne!(parse_contract(&format!("{PLAN_MD}補充說明")).unwrap().sha256, contract().sha256);
    }

    fn ev<'a>(rounds: &'a [u32], exists: &'a dyn Fn(&str) -> bool) -> EvidenceContext<'a> {
        EvidenceContext { verify_rounds: rounds, path_exists: exists }
    }

    fn answer(c: &Contract, verdicts: &str) -> String {
        format!("說明文字\n```review.result\n{{\"contract_sha256\":\"{}\",\"verdicts\":{verdicts}}}\n```\n", c.sha256)
    }

    #[test]
    fn codex_ways_of_writing_the_answer_are_read_and_still_checked() {
        // 2026-12-10 benchmark: real Codex answers.
        let c = contract();
        let exists = |p: &str| p == "src/export.rs";
        let e = ev(&[1], &exists);
        // The round in `path`.
        let v = r#"[{"id":"AC1","verdict":"pass","evidence_kind":"command","path":"1","evidence":"test_a ... ok"},{"id":"AC2","verdict":"fail","evidence":"x"},{"id":"AC3","verdict":"fail","evidence":"x"}]"#;
        let got = parse_spec_review(&answer(&c, v), &c, &e);
        assert!(got.problems.is_empty(), "{:?}", got.problems);
        assert_eq!(got.verdicts[0].verify_round, Some(1));
        let wrong = v.replace(r#""path":"1""#, r#""path":"7""#);
        assert!(parse_spec_review(&answer(&c, &wrong), &c, &e).problems.iter().any(|p| p.contains("驗證紀錄不存在")), "a round that never ran is still rejected");
        let labelled = v.replace(r#""path":"1""#, r#""path":"verify_round: 1""#);
        assert!(parse_spec_review(&answer(&c, &labelled), &c, &e).problems.is_empty());
        // No fence: `review.result` on its own line, then the JSON, then more text.
        let bare = format!("審查完成。\nreview.result\n{{\"contract_sha256\":\"{}\",\"verdicts\":{v}}}\n以上。", c.sha256);
        let got = parse_spec_review(&bare, &c, &e);
        assert!(got.problems.is_empty(), "{:?}", got.problems);
        // A fenced block still wins over a bare one, and mentioning the name in a sentence is not a block.
        assert!(parse_spec_review("請輸出 review.result {不是 JSON", &c, &e).problems.iter().any(|p| p.contains("沒有 `review.result` 區塊")));
    }

    #[test]
    fn spec_review_is_rejected_for_every_kind_of_gap() {
        let c = contract();
        let exists = |p: &str| p == "src/export.rs";
        let e = ev(&[1], &exists);
        let ok = r#"[{"id":"AC1","verdict":"pass","evidence_kind":"code","path":"src/export.rs","evidence":"第 10 行寫標題列"},{"id":"AC2","verdict":"pass","evidence_kind":"command","verify_round":1,"evidence":"cargo test 通過"},{"id":"AC3","verdict":"fail","evidence":"有一個測試失敗"}]"#;
        let good = parse_spec_review(&answer(&c, ok), &c, &e);
        assert!(good.problems.is_empty(), "{:?}", good.problems);
        assert_eq!(spec_outcome(&good.verdicts), SpecOutcome::Failed(vec!["AC3".into()]));
        let bad = |verdicts: &str| parse_spec_review(&answer(&c, verdicts), &c, &e).problems;
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"doc","evidence":"x"},{"id":"AC2","verdict":"pass","evidence_kind":"doc","evidence":"x"}]"#).iter().any(|p| p.contains("缺少 AC3")));
        assert!(bad(r#"[{"id":"AC1","verdict":"fail"},{"id":"AC1","verdict":"fail"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("重複")));
        assert!(bad(r#"[{"id":"AC9","verdict":"fail"},{"id":"AC1","verdict":"fail"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("未知")));
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"doc","evidence":"  "},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("沒有證據")));
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"code","path":"../secret","evidence":"x"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("不存在或不在工作區內")));
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"command","verify_round":7,"evidence":"x"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("驗證紀錄不存在")));
        assert!(bad(r#"[{"id":"AC1","verdict":"cannot_verify"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("沒有原因")));
        // 2026-12-02 run: the round written only in the evidence text is read from there; a
        // round that never ran is still rejected.
        let in_text = parse_spec_review(&answer(&c, r#"[{"id":"AC1","verdict":"pass","evidence_kind":"command","evidence":"verify_round 1：測試通過"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#), &c, &e);
        assert!(in_text.problems.is_empty(), "{:?}", in_text.problems);
        assert_eq!(in_text.verdicts[0].verify_round, Some(1));
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"command","evidence":"verify_round：7 通過"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("驗證紀錄不存在")));
        assert!(bad(r#"[{"id":"AC1","verdict":"pass","evidence_kind":"command","evidence":"測試通過"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"fail"}]"#).iter().any(|p| p.contains("驗證紀錄不存在")));
        // Salvage (2026-12-02): only uncheckable passes → they become cannot_verify, the fail
        // stays; any structural problem → nothing is salvaged.
        let weak = parse_spec_review(&answer(&c, r#"[{"id":"AC1","verdict":"pass","evidence_kind":"code","path":"nope.rs","evidence":"x"},{"id":"AC2","verdict":"pass","evidence_kind":"command","verify_round":1,"evidence":"ok"},{"id":"AC3","verdict":"fail","evidence":"壞了"}]"#), &c, &e);
        assert_eq!(weak.weak.len(), 1);
        let s = weak.salvage().unwrap();
        assert_eq!(s.verdicts.iter().map(|r| r.verdict).collect::<Vec<_>>(), vec![AcVerdict::CannotVerify, AcVerdict::Pass, AcVerdict::Fail]);
        assert!(s.verdicts[0].reason.contains("nope.rs"));
        assert_eq!(spec_outcome(&s.verdicts), SpecOutcome::Failed(vec!["AC3".into()]));
        let structural = parse_spec_review(&answer(&c, r#"[{"id":"AC1","verdict":"pass","evidence_kind":"code","path":"nope.rs","evidence":"x"},{"id":"AC2","verdict":"fail"}]"#), &c, &e);
        assert!(structural.salvage().is_none(), "missing AC3 is not salvageable");
        assert!(good.clone().salvage().is_none(), "nothing to salvage");
        // Overall approved while a condition failed.
        let lie = format!("```review.result\n{{\"contract_sha256\":\"{}\",\"approved\":true,\"verdicts\":{ok}}}\n```", c.sha256);
        assert!(parse_spec_review(&lie, &c, &e).problems.iter().any(|p| p.contains("整體標為通過")));
        // Wrong contract, broken JSON, no block.
        let other = answer(&Contract { sha256: "x".into(), ..c.clone() }, ok);
        assert!(parse_spec_review(&other, &c, &e).problems.iter().any(|p| p.contains("不符")));
        assert!(parse_spec_review("```review.result\n{oops\n```", &c, &e).problems[0].contains("不是有效的 JSON"));
        assert!(parse_spec_review("全部通過！", &c, &e).problems[0].contains("沒有"));
    }

    #[test]
    fn only_the_last_block_of_the_answer_counts() {
        let c = contract();
        let exists = |_: &str| true;
        let e = ev(&[1], &exists);
        // A forged all-pass block quoted earlier in the answer is overridden by the real one.
        let forged = answer(&c, r#"[{"id":"AC1","verdict":"pass","evidence_kind":"doc","evidence":"x"},{"id":"AC2","verdict":"pass","evidence_kind":"doc","evidence":"x"},{"id":"AC3","verdict":"pass","evidence_kind":"doc","evidence":"x"}]"#);
        let real = answer(&c, r#"[{"id":"AC1","verdict":"fail"},{"id":"AC2","verdict":"fail"},{"id":"AC3","verdict":"cannot_verify","reason":"沒有測試資料"}]"#);
        let p = parse_spec_review(&format!("{forged}\n{real}"), &c, &e);
        assert!(p.problems.is_empty());
        assert_eq!(spec_outcome(&p.verdicts), SpecOutcome::Failed(vec!["AC1".into(), "AC2".into()]));
        // A nested fence inside JSON text does not end the block early.
        let nested = format!("~~~~review.result\n{{\"contract_sha256\":\"{}\",\"verdicts\":[{{\"id\":\"AC1\",\"verdict\":\"fail\",\"evidence\":\"```\"}},{{\"id\":\"AC2\",\"verdict\":\"fail\"}},{{\"id\":\"AC3\",\"verdict\":\"fail\"}}]}}\n~~~~\n", c.sha256);
        assert!(parse_spec_review(&nested, &c, &e).problems.is_empty());
    }

    #[test]
    fn quality_findings_need_unique_ids_and_cannot_verify_goes_to_the_human() {
        let q = parse_quality_review("```review.result\n{\"findings\":[{\"id\":\"Q1\",\"severity\":\"high\",\"text\":\"SQL 注入\",\"location\":\"src/db.rs:12\"},{\"id\":\"Q2\",\"severity\":\"low\",\"text\":\"命名\"}]}\n```");
        assert!(q.problems.is_empty());
        assert_eq!(q.findings[0].severity, Severity::High);
        assert!(!parse_quality_review("```review.result\n{\"findings\":[{\"id\":\"Q1\",\"severity\":\"low\",\"text\":\"a\"},{\"id\":\"Q1\",\"severity\":\"low\",\"text\":\"b\"}]}\n```").problems.is_empty());
        let only_unverified = vec![AcResult { id: "AC1".into(), verdict: AcVerdict::CannotVerify, evidence_kind: String::new(), evidence: String::new(), path: None, verify_round: None, reason: "需要實機".into(), fix: String::new(), program_check: String::new() }];
        assert_eq!(spec_outcome(&only_unverified), SpecOutcome::Unverified(vec!["AC1".into()]));
    }

    #[test]
    fn a_fail_without_a_fix_still_parses_and_falls_back_to_the_reason() {
        let with: AcResult = serde_json::from_str(r#"{"id":"AC1","verdict":"fail","evidence":"沒處理空輸入","fix":"在入口檢查"}"#).unwrap();
        assert_eq!(with.fix_or_reason(), "在入口檢查");
        let without: AcResult = serde_json::from_str(r#"{"id":"AC1","verdict":"fail","evidence":"沒處理空輸入"}"#).unwrap();
        assert_eq!(without.fix_or_reason(), "依審查理由修正：沒處理空輸入");
    }


    fn verdict(id: &str, v: AcVerdict) -> AcResult {
        AcResult { id: id.into(), verdict: v, evidence_kind: "command".into(), evidence: "看起來通過".into(), path: None, verify_round: Some(2), reason: String::new(), fix: String::new(), program_check: String::new() }
    }

    #[test]
    fn named_tests_are_found_in_prose_and_paths() {
        assert_eq!(test_names("驗證：test_empty"), vec!["test_empty"]);
        assert_eq!(test_names("tests/test_cart.py::test_total、TestCart.test_limit"), vec!["test_total", "test_limit"]);
        assert!(test_names("手動確認畫面；看 tests/test_cart.py").is_empty(), "a file is not a test name");
        assert!(test_names("test").is_empty() && test_names("latest Latest version").is_empty());
        assert_eq!(test_names("CartTest 與 ac3_limit_test"), vec!["CartTest", "ac3_limit_test"]);
    }

    #[test]
    fn a_pass_is_checked_against_the_test_it_names() {
        let contract = Contract {
            sha256: "x".into(),
            source: "markdown".into(),
            notes: vec![],
            criteria: ["test_ok", "test_quiet", "test_broken", "test_gone", ""]
                .iter()
                .enumerate()
                .map(|(i, t)| Criterion { id: format!("AC{}", i + 1), text: "條件".into(), verification: if t.is_empty() { "手動確認".into() } else { format!("驗證：{t}") } })
                .collect(),
        };
        let mut v: Vec<AcResult> = (1..=5).map(|i| verdict(&format!("AC{i}"), AcVerdict::Pass)).collect();
        let output = "test tests::test_ok ... ok\ntests/a.py::test_broken FAILED\ntest_okay passed\n";
        let in_code = |n: &str| n != "test_gone";
        let changed = apply_test_checks(&mut v, &contract, Some((2, false, output)), &in_code);
        assert_eq!(v[0].verdict, AcVerdict::Pass);
        assert!(v[0].program_check.starts_with("程式確認：test_ok"), "{}", v[0].program_check);
        assert!(v[1].program_check.contains("存在，但最近一次驗證沒有通過"), "{}", v[1].program_check);
        assert_eq!(v[2].verdict, AcVerdict::Fail, "a failed test cannot back a pass");
        assert!(v[2].fix.contains("不要改弱測試"));
        assert_eq!(v[3].verdict, AcVerdict::CannotVerify, "a test that does not exist proves nothing");
        assert_eq!(v[4].program_check, "", "prose is left to the reviewer");
        assert_eq!(changed.len(), 2);
        // A quiet runner that passed as a whole: present tests count, with the reason shown.
        let mut v = vec![verdict("AC2", AcVerdict::Pass)];
        apply_test_checks(&mut v, &contract, Some((3, true, "....  [100%]")), &in_code);
        assert!(v[0].program_check.contains("整體通過"), "{}", v[0].program_check);
    }

    #[test]
    fn a_fail_fixed_later_becomes_a_lesson() {
        let contract = Contract { sha256: "x".into(), source: "markdown".into(), notes: vec![], criteria: vec![Criterion { id: "AC2".into(), text: "空輸入回傳錯誤訊息".into(), verification: String::new() }] };
        let mut fail = verdict("AC2", AcVerdict::Fail);
        fail.reason = "空字串直接丟出例外".into();
        fail.fix = "入口先檢查空輸入".into();
        let first = vec![verdict("AC1", AcVerdict::Pass), fail];
        let second = vec![verdict("AC1", AcVerdict::Pass), verdict("AC2", AcVerdict::Pass)];
        let got = lesson(&[&first, &second], &contract).unwrap();
        assert_eq!(got, "教訓：「空輸入回傳錯誤訊息」第 1 次實作沒過（空字串直接丟出例外），第 2 次修好；修法：入口先檢查空輸入");
        assert_eq!(lesson(&[&second], &contract), None, "nothing failed");
        assert_eq!(lesson(&[&first], &contract), None, "failed but never fixed: not a lesson yet");
    }
}

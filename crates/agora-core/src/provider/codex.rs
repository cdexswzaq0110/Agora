//! Codex CLI provider: `codex exec --json`, plus `codex app-server` (JSON-RPC over stdio)
//! for account type and quota — both free, neither spends quota.
//!
//! Billing guard: before every turn, `account/read` must report `account.type == "chatgpt"`.
//! If the account is `apiKey` (or cannot be confirmed), the turn is refused — fail closed.
//!
//! Gotcha (docs/lessons/0002): the model configured in `~/.codex/config.toml` may not be
//! available on the user's ChatGPT plan (`model_not_found`). Agora passes `-m` explicitly when
//! the user picks a model, and remembers rejected models so the UI can mark them.

use anyhow::{anyhow, bail, Context};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use super::proc;
use super::resolve::{codex_home, resolve_codex};
use super::stream::{run_capture, run_streaming, LineAction, RunResult};
use super::{common_efforts, Health, ModelOption, Provider, ProviderEvent, Sink, TurnOutput, TurnRequest};
use crate::model::{now_ms, Access, Effort, Family, TokenUsage, ToolNote};
use crate::quota::{from_codex_rate_limits, QuotaSnapshot};

pub const UPGRADE_FIX: &str = "升級 Codex CLI：npm install -g @openai/codex@latest";
pub const LOGIN_FIX: &str = "在終端機執行：codex login（選 Sign in with ChatGPT，不要用 API key）";

#[derive(Clone, Debug)]
pub struct AccountInfo {
    /// `chatgpt`, `apiKey`, `amazonBedrock`, … or `none` when logged out.
    pub kind: String,
    pub plan: Option<String>,
}

#[derive(Clone)]
struct Probe {
    at: u64,
    account: Result<AccountInfo, String>,
    quota: Option<QuotaSnapshot>,
}

pub struct CodexCli {
    id: String,
    exe_override: Option<String>,
    probe_cache: Mutex<Option<Probe>>,
}

impl CodexCli {
    pub fn new(exe_override: Option<String>) -> Self {
        CodexCli { id: "codex".into(), exe_override, probe_cache: Mutex::new(None) }
    }

    fn exe(&self) -> Option<PathBuf> {
        resolve_codex(self.exe_override.as_deref())
    }

    /// One `app-server` round trip for account + rate limits, cached for `max_age_ms`.
    async fn probe(&self, max_age_ms: u64) -> Probe {
        if let Some(p) = self.probe_cache.lock().unwrap().clone() {
            if now_ms().saturating_sub(p.at) <= max_age_ms {
                return p;
            }
        }
        let probe = match self.exe() {
            None => Probe { at: now_ms(), account: Err("找不到 codex CLI".into()), quota: None },
            Some(exe) => match app_server_call(
                &exe,
                &[("account/read", json!({})), ("account/rateLimits/read", Value::Null)],
                Duration::from_secs(25),
            )
            .await
            {
                Err(e) => Probe { at: now_ms(), account: Err(format!("{e:#}")), quota: None },
                Ok(results) => {
                    let account = match results.get("account/read") {
                        Some(Ok(v)) => Ok(parse_account(v)),
                        Some(Err(e)) => Err(e.clone()),
                        None => Err("app-server 沒有回應 account/read".into()),
                    };
                    let quota = match results.get("account/rateLimits/read") {
                        Some(Ok(v)) => from_codex_rate_limits(v, &self.id, now_ms()),
                        _ => None,
                    };
                    Probe { at: now_ms(), account, quota }
                }
            },
        };
        *self.probe_cache.lock().unwrap() = Some(probe.clone());
        probe
    }
}

pub fn parse_account(result: &Value) -> AccountInfo {
    match result.get("account").filter(|a| !a.is_null()) {
        None => AccountInfo { kind: "none".into(), plan: None },
        Some(a) => AccountInfo {
            kind: a.get("type").and_then(Value::as_str).unwrap_or("unknown").to_string(),
            plan: a.get("planType").and_then(Value::as_str).map(str::to_string),
        },
    }
}

/// Arguments for the short-lived probe `app-server`.
///
/// `features.plugins=false`: on startup app-server auto-upgrades every configured Git plugin
/// marketplace (`git ls-remote` → `git clone`) in a background thread. The probe needs none of
/// it, and `app_server_call` kills the tree as soon as the answers arrive — mid-`git` startup,
/// which Windows reports as a "git.exe - 0xc0000142" error dialog every refresh (lessons/0017).
/// The override only applies to this process; the user's own Codex keeps its plugins.
pub fn app_server_args() -> Vec<String> {
    ["-c", "features.plugins=false", "app-server"].map(String::from).to_vec()
}

/// The last non-empty stderr lines, at most 300 characters, for an error message.
pub fn stderr_tail(s: &str) -> String {
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let joined = lines[lines.len().saturating_sub(3)..].join(" / ");
    let n = joined.chars().count();
    if n > 300 { joined.chars().skip(n - 300).collect() } else { joined }
}

/// Spawn `codex app-server`, do the `initialize` handshake, send each `(method, params)`, and
/// collect each response by method name.
///
/// `params` is per-method schema, not optional by convention: `account/read` *requires* an
/// object (`{}`), `account/rateLimits/read` takes `null` (docs/lessons/0003). `Value::Null`
/// omits the field.
pub async fn app_server_call(
    exe: &Path,
    methods: &[(&str, Value)],
    timeout: Duration,
) -> anyhow::Result<HashMap<String, Result<Value, String>>> {
    let mut cmd = proc::command(exe);
    cmd.args(app_server_args());
    let mut child = cmd.spawn().context("無法啟動 codex app-server")?;
    let mut stdin = child.stdin.take().ok_or_else(|| anyhow!("no stdin"))?;
    let stdout = child.stdout.take().ok_or_else(|| anyhow!("no stdout"))?;
    let mut lines = BufReader::new(stdout).lines();
    // Drain stderr so the child never blocks on a full pipe, and keep it for the error message:
    // "app-server 提前結束" alone says nothing about why.
    let stderr_task = child.stderr.take().map(|mut e| {
        tokio::spawn(async move {
            let mut buf = Vec::new();
            let _ = tokio::io::AsyncReadExt::read_to_end(&mut e, &mut buf).await;
            buf
        })
    });

    let work = async {
        let send = |v: Value| format!("{v}\n");
        stdin
            .write_all(send(json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "agora", "title": "Agora", "version": crate::VERSION}}})).as_bytes())
            .await?;
        stdin.flush().await?;
        let mut initialized = false;
        let mut results: HashMap<String, Result<Value, String>> = HashMap::new();
        let mut pending: HashMap<u64, String> = HashMap::new();
        while let Some(line) = lines.next_line().await? {
            let Ok(o) = serde_json::from_str::<Value>(&line) else { continue };
            let Some(id) = o.get("id").and_then(Value::as_u64) else { continue };
            if id == 1 && !initialized {
                if let Some(e) = o.get("error") {
                    bail!("app-server initialize 失敗：{e}");
                }
                initialized = true;
                stdin.write_all(send(json!({"method": "initialized"})).as_bytes()).await?;
                for (i, (m, params)) in methods.iter().enumerate() {
                    let rid = 2 + i as u64;
                    pending.insert(rid, m.to_string());
                    let mut req = json!({"id": rid, "method": m});
                    if !params.is_null() {
                        req["params"] = params.clone();
                    }
                    stdin.write_all(send(req).as_bytes()).await?;
                }
                stdin.flush().await?;
                continue;
            }
            if let Some(m) = pending.remove(&id) {
                let r = match (o.get("result"), o.get("error")) {
                    (_, Some(e)) => Err(e.get("message").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| e.to_string())),
                    (Some(r), None) => Ok(r.clone()),
                    _ => Err("空回應".into()),
                };
                results.insert(m, r);
                if pending.is_empty() {
                    return Ok(results);
                }
            }
        }
        bail!("app-server 提前結束")
    };
    let out = tokio::time::timeout(timeout, work).await;
    proc::kill_tree(&mut child).await;
    match out {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(e)) => {
            let status = child.try_wait().ok().flatten().map(|s| format!("（結束碼 {s}）")).unwrap_or_default();
            let tail = match stderr_task {
                Some(t) => tokio::time::timeout(Duration::from_secs(2), t).await.ok().and_then(Result::ok).unwrap_or_default(),
                None => Vec::new(),
            };
            let tail = stderr_tail(&String::from_utf8_lossy(&tail));
            if tail.is_empty() { Err(anyhow!("{e:#}{status}")) } else { Err(anyhow!("{e:#}{status}：{tail}")) }
        }
        Err(_) => bail!("app-server 逾時"),
    }
}

/// `windows_sandbox`: the user's `[windows] sandbox` value, re-applied when `clean_config`
/// skips config.toml. Without it Codex on Windows has no write sandbox and silently treats
/// `workspace-write` as read-only — the builder could not change a single file (lessons/0011).
pub fn build_args(model: Option<&str>, effort: Option<Effort>, access: Access, cwd: &Path, clean_config: bool, windows_sandbox: Option<&str>) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "exec".into(),
        "--json".into(),
        "--skip-git-repo-check".into(),
        "--ephemeral".into(),
        "-C".into(),
        cwd.display().to_string(),
        "-s".into(),
        match access {
            Access::ReadOnly => "read-only".into(),
            Access::Write => "workspace-write".into(),
        },
    ];
    if let Some(m) = model.filter(|m| !m.trim().is_empty()) {
        a.push("-m".into());
        a.push(m.trim().into());
    }
    if let Some(e) = effort {
        // A config override; works with --ignore-user-config (only the file is skipped).
        a.push("-c".into());
        a.push(format!("model_reasoning_effort=\"{}\"", e.as_str()));
    }
    // Read-only turns need it too: without a Windows sandbox Codex blocks every shell command
    // ("blocked by policy", empty output), so a reviewer cannot even run `git status` and
    // reports the work as missing (lessons/0018).
    if let (true, Some(sb)) = (clean_config, windows_sandbox) {
        a.push("-c".into());
        a.push(format!("windows.sandbox=\"{sb}\""));
    }
    if clean_config {
        // No ~/.codex/config.toml: no user MCP servers/plugins, no unsupported default model.
        a.push("--ignore-user-config".into());
    }
    a.push("-".into()); // prompt from stdin
    a
}

/// `[windows] sandbox = "elevated"` from config.toml → `elevated`. Only that one key is read;
/// values outside `[A-Za-z0-9_-]` are ignored so nothing odd is ever passed to `-c`.
pub fn parse_windows_sandbox(raw: &str) -> Option<String> {
    let mut in_windows = false;
    for l in raw.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            in_windows = t == "[windows]";
            continue;
        }
        if !in_windows {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            if k.trim() == "sandbox" {
                let v = v.split('#').next().unwrap_or("").trim().trim_matches('"').trim();
                return (!v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then(|| v.to_string());
            }
        }
    }
    None
}

pub fn configured_windows_sandbox() -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    parse_windows_sandbox(&std::fs::read_to_string(codex_home()?.join("config.toml")).ok()?)
}

/// `The 'gpt-x' model is not supported…` → `gpt-x`.
pub fn rejected_model_name(msg: &str) -> Option<String> {
    let start = msg.find('\'')? + 1;
    let end = start + msg[start..].find('\'')?;
    let name = &msg[start..end];
    (msg[end..].to_ascii_lowercase().starts_with("' model") && !name.is_empty()).then(|| name.to_string())
}

/// `model = "…"` from `~/.codex/config.toml` (top-level key only).
pub fn configured_model() -> Option<String> {
    let raw = std::fs::read_to_string(codex_home()?.join("config.toml")).ok()?;
    raw.lines().take_while(|l| !l.trim_start().starts_with('[')).find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "model").then(|| v.trim().trim_matches('"').to_string()).filter(|m| !m.is_empty())
    })
}

/// Turn a raw Codex error (often JSON-in-a-string) into something actionable.
pub fn friendly_error(raw: &str, model: Option<&str>) -> (String, bool) {
    let inner: Option<Value> = serde_json::from_str(raw).ok();
    let (msg, code) = match &inner {
        Some(v) => (
            v.pointer("/error/message").and_then(Value::as_str).unwrap_or(raw).to_string(),
            v.pointer("/error/code").and_then(Value::as_str).unwrap_or("").to_string(),
        ),
        None => (raw.to_string(), String::new()),
    };
    let lower = msg.to_ascii_lowercase();
    let m = model.unwrap_or("config.toml 預設模型");
    // An old CLI cannot call new models. Upgrading fixes that, so never record the model as unsupported.
    if lower.contains("newer version of codex") {
        return (format!("此模型（{m}）需要較新版的 Codex CLI：{msg}。{UPGRADE_FIX}"), false);
    }
    if ["model_not_found", "model_not_in_accessible_catalog"].contains(&code.as_str())
        || ["model is not supported", "model_not_found", "model_not_in_accessible_catalog"].iter().any(|k| lower.contains(k))
    {
        // On 2026-12-14 CLI 0.147 rejected every 6.x model this way and 0.177 served them all.
        return (format!("此模型（{m}）不支援你目前的 ChatGPT 方案：{msg}。新模型被拒常是 CLI 太舊：請先{UPGRADE_FIX}，再到設定清除不支援紀錄；否則請在模型選單換一個。"), true);
    }
    if lower.contains("usage limit") || lower.contains("rate limit") {
        return (format!("Codex 已達使用上限：{msg}"), false);
    }
    if lower.contains("not logged in") || lower.contains("unauthorized") || lower.contains("401") {
        return (format!("Codex 未登入或登入已過期：{msg}。{LOGIN_FIX}"), false);
    }
    (msg, false)
}

/// Pure JSONL parser for `codex exec --json`.
#[derive(Default)]
pub struct CodexJsonParser {
    model: Option<String>,
    pub messages: Vec<String>,
    pub error: Option<String>,
    pub usage: Option<TokenUsage>,
    pub completed: bool,
    pub unsupported_model: bool,
    pub rejected_model: Option<String>,
    /// Login expired or usage limit (`friendly_error` said so).
    pub unavailable: bool,
}

impl CodexJsonParser {
    pub fn new(model: Option<&str>) -> Self {
        CodexJsonParser { model: model.map(str::to_string), ..Default::default() }
    }

    pub fn feed(&mut self, line: &str) -> Vec<ProviderEvent> {
        let Ok(o) = serde_json::from_str::<Value>(line) else {
            return vec![];
        };
        let mut out = Vec::new();
        let ty = o.get("type").and_then(Value::as_str).unwrap_or("");
        match ty {
            "item.started" | "item.completed" => {
                let item = o.get("item").unwrap_or(&Value::Null);
                let it = item.get("type").and_then(Value::as_str).unwrap_or("");
                match (ty, it) {
                    ("item.completed", "agent_message") => {
                        if let Some(t) = item.get("text").and_then(Value::as_str) {
                            let sep = if self.messages.is_empty() { "" } else { "\n\n" };
                            out.push(ProviderEvent::Delta(format!("{sep}{t}")));
                            self.messages.push(t.to_string());
                        }
                    }
                    ("item.started", "command_execution") => out.push(ProviderEvent::Tool(ToolNote {
                        name: "shell".into(),
                        detail: crate::compact::truncate_chars(item.get("command").and_then(Value::as_str).unwrap_or(""), 120),
                    })),
                    ("item.completed", "file_change") => {
                        let paths: Vec<String> = item
                            .get("changes")
                            .and_then(Value::as_array)
                            .map(|cs| cs.iter().filter_map(|c| c.get("path").and_then(Value::as_str).map(str::to_string)).collect())
                            .unwrap_or_default();
                        out.push(ProviderEvent::Tool(ToolNote { name: "edit".into(), detail: paths.join(", ") }));
                    }
                    ("item.started", "mcp_tool_call") => out.push(ProviderEvent::Tool(ToolNote {
                        name: format!("mcp:{}", item.get("tool").and_then(Value::as_str).unwrap_or("?")),
                        detail: item.get("server").and_then(Value::as_str).unwrap_or("").to_string(),
                    })),
                    ("item.started", "web_search") => out.push(ProviderEvent::Tool(ToolNote {
                        name: "web_search".into(),
                        detail: item.get("query").and_then(Value::as_str).unwrap_or("").to_string(),
                    })),
                    ("item.completed", "error") => {
                        // Non-fatal warnings (e.g. unsupported service tier).
                        if let Some(m) = item.get("message").and_then(Value::as_str) {
                            out.push(ProviderEvent::Warning(m.to_string()));
                        }
                    }
                    _ => {}
                }
            }
            "turn.completed" => {
                self.completed = true;
                self.error = None;
                if let Some(u) = o.get("usage") {
                    let g = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
                    self.usage = Some(TokenUsage {
                        input_tokens: g("input_tokens"),
                        output_tokens: g("output_tokens"),
                        cached_input_tokens: g("cached_input_tokens"),
                    });
                }
            }
            "turn.failed" | "error" => {
                let raw = o
                    .pointer("/error/message")
                    .or_else(|| o.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("Codex 回報錯誤");
                let (msg, unsupported) = friendly_error(raw, self.model.as_deref());
                self.unavailable = msg.starts_with("Codex 未登入") || msg.starts_with("Codex 已達使用上限");
                if unsupported {
                    self.unsupported_model = true;
                    let inner = serde_json::from_str::<Value>(raw)
                        .ok()
                        .and_then(|v| v.pointer("/error/message").and_then(Value::as_str).map(str::to_string))
                        .unwrap_or_else(|| raw.to_string());
                    self.rejected_model = rejected_model_name(&inner).or_else(|| self.model.clone());
                }
                self.error = Some(msg);
            }
            _ => {}
        }
        out
    }

    pub fn finish(self, run: &RunResult) -> TurnOutput {
        let streamed = self.messages.join("\n\n");
        let mut out = TurnOutput {
            usage: self.usage.clone(),
            unsupported_model: self.unsupported_model,
            rejected_model: self.rejected_model.clone(),
            unavailable: self.unavailable,
            ..Default::default()
        };
        if let Some(e) = &run.spawn_error {
            out.error = Some(format!("無法啟動 codex：{e}"));
        } else if run.cancelled {
            out.error = Some("已取消".into());
            out.text = streamed;
        } else if run.timed_out {
            out.error = Some("逾時，已終止 codex 程序".into());
            out.text = streamed;
        } else if let Some(e) = self.error.filter(|_| !self.completed) {
            out.error = Some(e);
            out.text = streamed;
        } else if self.completed {
            out.ok = true;
            out.text = self.messages.last().cloned().unwrap_or_default();
        } else {
            out.error = Some(format!(
                "codex 沒有完成這一輪（exit code {}）{}",
                run.exit_code.map_or("?".into(), |c| c.to_string()),
                if run.stderr_tail.trim().is_empty() { String::new() } else { format!("：{}", run.stderr_tail.trim()) }
            ));
            out.text = streamed;
        }
        out
    }
}

fn read_models_cache() -> Vec<ModelOption> {
    let Some(path) = codex_home().map(|h| h.join("models_cache.json")) else {
        return vec![];
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return vec![];
    };
    parse_models_cache(&raw)
}

/// Models (and their reasoning efforts) from Codex's own `models_cache.json` — the same data
/// `codex app-server` `model/list` returns, without spawning anything. Effort names are read
/// as strings and mapped one by one: a value this build does not know is skipped, never fatal.
pub fn parse_models_cache(raw: &str) -> Vec<ModelOption> {
    let Ok(v) = serde_json::from_str::<Value>(raw) else {
        return vec![];
    };
    v.get("models")
        .and_then(Value::as_array)
        .map(|ms| {
            ms.iter()
                .filter(|m| m.get("visibility").and_then(Value::as_str) == Some("list"))
                .filter_map(|m| {
                    let id = m.get("slug").and_then(Value::as_str)?.to_string();
                    let label = m.get("display_name").and_then(Value::as_str).unwrap_or(&id).to_string();
                    let efforts: Vec<Effort> = m
                        .get("supported_reasoning_levels")
                        .and_then(Value::as_array)
                        .map(|ls| ls.iter().filter_map(|l| l.get("effort").and_then(Value::as_str).and_then(Effort::parse)).collect())
                        .unwrap_or_default();
                    let default_effort = m.get("default_reasoning_level").and_then(Value::as_str).and_then(Effort::parse).filter(|d| efforts.contains(d));
                    Some(ModelOption { id, label, efforts, default_effort })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// "CLI default" entry first. Its efforts are what *every* listed model accepts (the default
/// model is unknown under --ignore-user-config); with no cache, a conservative low/medium/high.
pub fn codex_model_options(default_label: String, listed: Vec<ModelOption>) -> Vec<ModelOption> {
    let efforts = if listed.is_empty() { vec![Effort::Low, Effort::Medium, Effort::High] } else { common_efforts(&listed) };
    let mut v = vec![ModelOption { id: String::new(), label: default_label, efforts, default_effort: None }];
    v.extend(listed);
    v
}

#[async_trait]
impl Provider for CodexCli {
    fn id(&self) -> &str {
        &self.id
    }
    fn family(&self) -> Family {
        Family::Gpt
    }
    fn display_name(&self) -> String {
        "GPT（Codex CLI）".into()
    }
    fn models(&self) -> Vec<ModelOption> {
        let label = match configured_model() {
            Some(m) => format!("CLI 預設（{m}）"),
            None => "CLI 預設（config.toml）".into(),
        };
        codex_model_options(label, read_models_cache())
    }

    async fn health(&self) -> Health {
        let checked_at = now_ms();
        let Some(exe) = self.exe() else {
            return Health {
                ok: false,
                summary: "找不到 Codex CLI".into(),
                fix: Some("安裝：npm install -g @openai/codex，或在設定中指定 codex.exe 路徑".into()),
                version: None,
                account: None,
                executable: None,
                checked_at,
            };
        };
        let mut v = proc::command(&exe);
        v.arg("--version");
        let version = run_capture(v, Duration::from_secs(20)).await.ok();
        let probe = self.probe(0).await;
        let mut h = Health { ok: false, summary: String::new(), fix: None, version, account: None, executable: Some(exe.display().to_string()), checked_at };
        match probe.account {
            Err(e) => {
                h.summary = format!("無法讀取 Codex 帳號狀態：{e}");
                h.fix = Some("確認 codex 可以正常啟動（codex doctor）".into());
            }
            Ok(a) if a.kind == "none" => {
                h.summary = "Codex 尚未登入".into();
                h.fix = Some(LOGIN_FIX.into());
            }
            Ok(a) if a.kind != "chatgpt" => {
                h.summary = format!("Codex 目前以 {} 登入；Agora 只接受 ChatGPT 訂閱登入", a.kind);
                h.fix = Some(format!("codex logout 後重新 {LOGIN_FIX}"));
            }
            Ok(a) => {
                h.ok = true;
                h.summary = "已登入（ChatGPT 訂閱）".into();
                h.account = Some(format!("ChatGPT {}", a.plan.unwrap_or_default()).trim().to_string());
            }
        }
        h
    }

    async fn poll_quota(&self) -> Option<QuotaSnapshot> {
        self.probe(15_000).await.quota
    }

    async fn run(&self, req: TurnRequest, sink: Sink) -> TurnOutput {
        let Some(exe) = self.exe() else {
            return TurnOutput::fail("找不到 Codex CLI（npm install -g @openai/codex）");
        };
        // Billing guard — fail closed. In the runner container the login is the container's own,
        // so that is the one checked (`codex login status` must say ChatGPT).
        if let Some(ct) = &req.container {
            if !crate::container::logins(&ct.image).await.codex {
                let mut o = TurnOutput::fail("計費保護：執行環境裡的 Codex 不是用 ChatGPT 訂閱登入（或還沒登入），本輪不執行。到「設定 → 隔離執行」按「登入 Codex」。");
                o.guard_tripped = true;
                return o;
            }
        }
        // On the host, this machine's login must be ChatGPT (the container's was checked above).
        let account = if req.container.is_some() { Ok(AccountInfo { kind: "chatgpt".into(), plan: None }) } else { self.probe(10 * 60_000).await.account };
        match &account {
            Ok(a) if a.kind == "chatgpt" => {}
            Ok(a) => {
                let mut o = TurnOutput::fail(format!(
                    "計費保護：Codex 目前登入方式為「{}」，不是 ChatGPT 訂閱。Agora 不會用 API key 執行。{LOGIN_FIX}",
                    a.kind
                ));
                o.guard_tripped = true;
                return o;
            }
            Err(e) => {
                let mut o = TurnOutput::fail(format!("計費保護：無法確認 Codex 登入方式（{e}），為避免誤用 API key 計費，本輪不執行。"));
                o.guard_tripped = true;
                return o;
            }
        }
        let _cleanup = req.container.as_ref().map(|c| c.cleanup());
        let cmd = match &req.container {
            None => {
                let mut c = proc::command(&exe);
                let sandbox = configured_windows_sandbox();
                c.args(build_args(req.model.as_deref(), req.effort, req.access, &req.cwd, req.clean_config, sandbox.as_deref())).current_dir(&req.cwd);
                c
            }
            Some(ct) => {
                let Some(docker) = crate::container::docker() else { return TurnOutput::fail("隔離執行：找不到 docker") };
                // Inside the container: its own workdir, no Windows sandbox, and full access to
                // what the container can see (the container is the sandbox).
                let mut args = build_args(req.model.as_deref(), req.effort, req.access, std::path::Path::new(&ct.workdir), req.clean_config, None);
                if let Some(i) = args.iter().position(|a| a == "workspace-write") {
                    args[i] = "danger-full-access".into();
                }
                let mut c = proc::command(&docker);
                c.args(ct.run_args("codex", &args, true));
                c
            }
        };
        let mut parser = CodexJsonParser::new(req.model.as_deref());
        let res = run_streaming(cmd, req.prompt, req.timeout, req.cancel, |line| {
            for e in parser.feed(line) {
                let _ = sink.send(e);
            }
            LineAction::Continue
        })
        .await;
        let out = parser.finish(&res);
        // Quota moved; refresh it (free).
        *self.probe_cache.lock().unwrap() = None;
        if let Some(q) = self.probe(0).await.quota {
            let _ = sink.send(ProviderEvent::Quota(q));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_app_server_skips_plugin_startup_tasks() {
        // The `-c` must come before the subcommand and turn off the feature that gates the
        // marketplace auto-upgrade (codex-rs/core-plugins manager.rs, rust-v0.147.0).
        assert_eq!(app_server_args(), ["-c", "features.plugins=false", "app-server"]);
    }

    #[test]
    fn old_cli_errors_point_to_an_upgrade() {
        // Recorded 2026-12-14 with codex-cli 0.147.0; 0.177.4 served these models.
        let newer = r#"{"type":"error","status":400,"error":{"type":"invalid_request_error","message":"The 'gpt-6-astra' model requires a newer version of Codex. Please upgrade to the latest app or CLI and try again."}}"#;
        let (msg, unsupported) = friendly_error(newer, Some("gpt-6-astra"));
        assert!(!unsupported, "an old CLI must not mark the model unsupported");
        assert!(msg.contains("npm install -g @openai/codex@latest"), "{msg}");
        let catalog = r#"{"error":{"message":"not in catalog","code":"model_not_in_accessible_catalog"}}"#;
        let (msg, unsupported) = friendly_error(catalog, Some("gpt-6.3-astra"));
        assert!(unsupported && msg.contains("CLI 太舊") && msg.contains("清除不支援紀錄"), "{msg}");
    }

    #[test]
    fn model_not_found_is_flagged_and_readable() {
        // Shape recorded from codex-cli 0.147 with an unsupported configured model.
        let lines = [
            r#"{"type":"thread.started","thread_id":"t"}"#,
            r#"{"type":"item.completed","item":{"id":"item_0","type":"error","message":"Configured service tier `priority` is not advertised"}}"#,
            r#"{"type":"turn.started"}"#,
            r#"{"type":"error","message":"{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The 'gpt-x' model is not supported when using Codex with a ChatGPT account.\",\"code\":\"model_not_found\"}}"}"#,
            r#"{"type":"turn.failed","error":{"message":"{\"type\":\"error\",\"status\":400,\"error\":{\"type\":\"invalid_request_error\",\"message\":\"The 'gpt-x' model is not supported when using Codex with a ChatGPT account.\",\"code\":\"model_not_found\"}}"}}"#,
        ];
        let mut p = CodexJsonParser::new(Some("gpt-x"));
        let mut warnings = 0;
        for l in lines {
            warnings += p.feed(l).iter().filter(|e| matches!(e, ProviderEvent::Warning(_))).count();
        }
        assert_eq!(warnings, 1);
        let out = p.finish(&RunResult { exit_code: Some(1), ..Default::default() });
        assert!(!out.ok);
        assert!(out.unsupported_model);
        assert_eq!(out.rejected_model.as_deref(), Some("gpt-x"));
        let err = out.error.unwrap();
        assert!(err.contains("gpt-x") && err.contains("換一個"), "{err}");
    }

    #[test]
    fn rejected_model_is_named_even_when_none_was_requested() {
        let msg = "The 'gpt-6.1-sol' model is not supported when using Codex with a ChatGPT account.";
        assert_eq!(rejected_model_name(msg).as_deref(), Some("gpt-6.1-sol"));
        assert_eq!(rejected_model_name("It's fine"), None);
        let mut p = CodexJsonParser::new(None);
        p.feed(r#"{"type":"turn.failed","error":{"message":"{\"error\":{\"message\":\"The 'gpt-6.1-sol' model is not supported when using Codex with a ChatGPT account.\",\"code\":\"model_not_found\"}}"}}"#);
        assert_eq!(p.rejected_model.as_deref(), Some("gpt-6.1-sol"));
        assert!(!p.unavailable, "a wrong model is not a login problem");
        let mut p = CodexJsonParser::new(None);
        p.feed(r#"{"type":"turn.failed","error":{"message":"401 Unauthorized: not logged in"}}"#);
        assert!(p.finish(&RunResult::default()).unavailable);
    }

    /// A whole real turn, recorded from `codex exec --json` 0.147.0 with Agora's write flags
    /// (2026-12-10; user name removed). Breaks when the CLI changes what it prints.
    #[test]
    fn recorded_real_write_turn_is_read_end_to_end() {
        let mut p = CodexJsonParser::new(None);
        let mut tools = vec![];
        for l in include_str!("../../tests/fixtures/cli/codex-0.147.0-write.jsonl").lines() {
            for e in p.feed(l) {
                if let ProviderEvent::Tool(t) = e {
                    tools.push(t.name);
                }
            }
        }
        assert_eq!(tools.len(), 3, "two commands and one file change: {tools:?}");
        let out = p.finish(&RunResult { exit_code: Some(0), ..Default::default() });
        assert!(out.ok, "{:?}", out.error);
        assert!(out.text.contains("hello.txt"), "{}", out.text);
        assert!(!out.text.contains("我會先讀取"), "the last agent message, not the first");
        let u = out.usage.expect("usage");
        assert_eq!((u.cached_input_tokens, u.output_tokens), (72832, 503));
    }

    #[test]
    fn successful_turn_uses_last_agent_message_and_usage() {
        let lines = [
            r#"{"type":"turn.started"}"#,
            r#"{"type":"item.completed","item":{"type":"agent_message","text":"我先看看檔案"}}"#,
            r#"{"type":"item.started","item":{"type":"command_execution","command":"rg TODO"}}"#,
            r#"{"type":"item.completed","item":{"type":"file_change","changes":[{"path":"a.rs","kind":"update"}]}}"#,
            r#"{"type":"item.completed","item":{"type":"agent_message","text":"完成：已修改 a.rs"}}"#,
            r#"{"type":"turn.completed","usage":{"input_tokens":100,"cached_input_tokens":40,"output_tokens":20}}"#,
        ];
        let mut p = CodexJsonParser::new(None);
        let mut tools = 0;
        for l in lines {
            tools += p.feed(l).iter().filter(|e| matches!(e, ProviderEvent::Tool(_))).count();
        }
        assert_eq!(tools, 2);
        let out = p.finish(&RunResult { exit_code: Some(0), ..Default::default() });
        assert!(out.ok);
        assert_eq!(out.text, "完成：已修改 a.rs");
        assert_eq!(out.usage.unwrap().cached_input_tokens, 40);
    }

    #[test]
    fn account_parsing_distinguishes_api_key_from_chatgpt() {
        assert_eq!(parse_account(&json!({"account": {"type": "apiKey"}})).kind, "apiKey");
        let c = parse_account(&json!({"account": {"type": "chatgpt", "planType": "plus", "email": null}}));
        assert_eq!((c.kind.as_str(), c.plan.as_deref()), ("chatgpt", Some("plus")));
        assert_eq!(parse_account(&json!({"account": null, "requiresOpenaiAuth": true})).kind, "none");
    }

    #[test]
    fn stderr_tail_keeps_the_last_lines() {
        assert_eq!(stderr_tail(""), "");
        assert_eq!(stderr_tail("a\n\n b \nc\nd\n"), "b / c / d");
        assert_eq!(stderr_tail(&"x".repeat(500)).chars().count(), 300);
    }

    #[test]
    fn args_pick_sandbox_from_access_and_read_prompt_from_stdin() {
        let e = build_args(None, Some(Effort::High), Access::ReadOnly, Path::new("C:/p"), true, None);
        let i = e.iter().position(|x| x == "-c").expect("effort override");
        assert_eq!(e[i + 1], "model_reasoning_effort=\"high\"");
        assert_eq!(e.last().map(String::as_str), Some("-"), "prompt still comes from stdin");
        let a = build_args(Some("gpt-6-sol"), None, Access::ReadOnly, Path::new("C:/p"), true, Some("elevated")).join(" ");
        assert!(a.contains("-c windows.sandbox=\"elevated\""), "read-only turns need it to run any command: {a}");
        assert!(!build_args(None, None, Access::ReadOnly, Path::new("C:/p"), true, None).join(" ").contains("windows.sandbox"));
        assert!(!a.contains("model_reasoning_effort"), "no effort → nothing passed");
        assert!(a.contains("-s read-only") && a.contains("-m gpt-6-sol") && a.ends_with(" -"));
        assert!(a.contains("--ignore-user-config"));
        let iso = build_args(None, None, Access::Write, Path::new("C:/p"), true, Some("elevated")).join(" ");
        assert!(iso.contains("-c windows.sandbox=\"elevated\"") && iso.contains("--ignore-user-config"), "{iso}");
        assert!(!build_args(None, None, Access::Write, Path::new("C:/p"), true, None).join(" ").contains("windows.sandbox"));
        let w = build_args(None, None, Access::Write, Path::new("C:/p"), false, Some("elevated")).join(" ");
        assert!(!w.contains("windows.sandbox"), "without isolation the user's own config already applies");
        assert!(w.contains("-s workspace-write") && !w.contains(" -m ") && !w.contains("--ignore-user-config"));
    }

    #[test]
    fn models_cache_efforts_are_mapped_one_by_one() {
        let raw = r#"{"models":[
            {"slug":"gpt-a","display_name":"A","visibility":"list","default_reasoning_level":"low",
             "supported_reasoning_levels":[{"effort":"low"},{"effort":"high"},{"effort":"turbo"}]},
            {"slug":"gpt-b","visibility":"list","supported_reasoning_levels":[{"effort":"high"},{"effort":"max"}],
             "default_reasoning_level":"warp"},
            {"slug":"gpt-c","visibility":"list"},
            {"slug":"hidden","visibility":"hide","supported_reasoning_levels":[{"effort":"low"}]}
        ]}"#;
        let ms = parse_models_cache(raw);
        assert_eq!(ms.len(), 3, "hidden models are not offered");
        assert_eq!(ms[0].efforts, vec![Effort::Low, Effort::High], "unknown 'turbo' skipped, not fatal");
        assert_eq!(ms[0].default_effort, Some(Effort::Low));
        assert_eq!(ms[1].default_effort, None, "unknown default is not guessed");
        assert!(ms[2].efforts.is_empty(), "missing field → effort not offered for that model");
        assert!(parse_models_cache("not json").is_empty());

        // The CLI-default entry is the intersection of listed models (gpt-c has none → empty).
        let opts = codex_model_options("CLI 預設".into(), ms.clone());
        assert!(opts[0].id.is_empty() && opts[0].efforts.is_empty());
        let opts = codex_model_options("CLI 預設".into(), ms[..2].to_vec());
        assert_eq!(opts[0].efforts, vec![Effort::High]);
        // No cache at all → conservative fallback, so effort still works on a fresh install.
        let opts = codex_model_options("CLI 預設".into(), vec![]);
        assert_eq!(opts[0].efforts, vec![Effort::Low, Effort::Medium, Effort::High]);
        assert_eq!(crate::provider::supported_efforts(&opts, Some("unknown-model")), opts[0].efforts, "unknown model → default entry");
    }


    #[test]
    fn windows_sandbox_is_the_only_key_read_from_config() {
        let cfg = "model = \"x\"\nsandbox_mode = \"danger-full-access\"\n[mcp_servers.cua]\nsandbox = \"nope\"\n[windows]\nsandbox = \"elevated\" # set by codex\n[other]\n";
        assert_eq!(parse_windows_sandbox(cfg).as_deref(), Some("elevated"));
        assert_eq!(parse_windows_sandbox("[windows]\n"), None);
        assert_eq!(parse_windows_sandbox("sandbox = \"elevated\"\n"), None, "top-level key is not the windows table");
        assert_eq!(parse_windows_sandbox("[windows]\nsandbox = \"x\\\" --evil\"\n"), None, "odd values are never passed to -c");
    }

}

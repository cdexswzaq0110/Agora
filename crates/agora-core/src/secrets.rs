//! Pre-apply secret scan (2026-12-02, distilled from agent-skills-starter's guard-secrets hook:
//! "a rule a script can check is a gate, not a sentence in a prompt").
//!
//! Only the lines a worktree **adds** are scanned. High-confidence shapes (private-key headers,
//! provider token prefixes with their real length) stop 「套用」 until you confirm; low-confidence
//! shapes (`password = "…"`) are only recorded. Hits never carry the secret: rule, path, line and
//! the first four characters at most.

use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SecretHit {
    pub path: String,
    pub line: u32,
    pub rule: &'static str,
    /// `true` blocks applying until the user confirms.
    pub high: bool,
    /// At most the first four characters, then `…`.
    pub masked: String,
}

impl SecretHit {
    pub fn describe(&self) -> String {
        format!("{}:{} · {}（{}）", self.path, self.line, self.rule, self.masked)
    }
}

/// `(prefix, rule, min body length, allowed body chars)`.
const TOKEN_RULES: &[(&str, &str, usize, fn(char) -> bool)] = &[
    ("sk-ant-", "Anthropic API key", 20, token_char),
    ("sk-proj-", "OpenAI API key", 20, token_char),
    ("ghp_", "GitHub token", 36, alnum),
    ("gho_", "GitHub token", 36, alnum),
    ("github_pat_", "GitHub token", 40, token_char),
    ("xoxb-", "Slack token", 20, token_char),
    ("xoxp-", "Slack token", 20, token_char),
    ("AKIA", "AWS access key", 16, upper_alnum),
    ("AIza", "Google API key", 35, token_char),
];

fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}
fn alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}
fn upper_alnum(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

fn mask(s: &str) -> String {
    let head: String = s.chars().take(4).collect();
    format!("{head}…")
}

/// Words that mark a value as an example, not a secret.
fn placeholder(value: &str) -> bool {
    let v = value.to_ascii_lowercase();
    ["example", "your", "xxx", "changeme", "placeholder", "dummy", "sample", "<", "${", "{{", "***", "redacted", "todo", "fake", "test"].iter().any(|w| v.contains(w))
}

fn scan_line(text: &str) -> Vec<(&'static str, bool, String)> {
    let mut out = Vec::new();
    if text.contains("-----BEGIN") && text.contains("PRIVATE KEY-----") {
        out.push(("私鑰", true, "----…".to_string()));
    }
    for (prefix, rule, min, ok) in TOKEN_RULES {
        let mut from = 0;
        while let Some(i) = text[from..].find(prefix) {
            let start = from + i;
            // A token starts at a word boundary.
            let boundary = text[..start].chars().next_back().is_none_or(|c| !token_char(c));
            let body: String = text[start + prefix.len()..].chars().take_while(|c| ok(*c)).collect();
            let token = &text[start..start + prefix.len() + body.len()];
            if boundary && body.chars().count() >= *min && !placeholder(token) {
                out.push((*rule, true, mask(token)));
            }
            from = start + prefix.len();
        }
    }
    // Low confidence: `password = "…"`, `"api_key": "…"`, `token: '…'` with a literal value.
    let lower = text.to_ascii_lowercase();
    for key in ["password", "passwd", "secret", "api_key", "apikey", "access_token", "auth_token"] {
        let Some(k) = lower.find(key) else { continue };
        let rest = &text[k + key.len()..];
        let rest = rest.trim_start_matches(['"', '\'', ' ']);
        let Some(rest) = rest.strip_prefix(['=', ':']) else { continue };
        let rest = rest.trim_start();
        let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        let value: String = rest[1..].chars().take_while(|c| *c != q).collect();
        if value.chars().count() >= 8 && !placeholder(&value) {
            out.push(("疑似寫死的密碼或金鑰", false, mask(&value)));
        }
        break;
    }
    out
}

/// Scan a unified diff (`git diff`): only `+` lines, with their new-file line numbers.
pub fn scan_patch(patch: &str) -> Vec<SecretHit> {
    let mut hits = Vec::new();
    let mut path = String::new();
    let mut line: u32 = 0;
    for l in patch.lines() {
        if let Some(p) = l.strip_prefix("+++ ") {
            path = p.trim().trim_start_matches("b/").to_string();
            continue;
        }
        if l.starts_with("--- ") || l.starts_with("diff --git") {
            continue;
        }
        if let Some(h) = l.strip_prefix("@@") {
            // `@@ -a,b +c,d @@` → the next added line is number c.
            line = h.split('+').nth(1).and_then(|r| r.split([',', ' ']).next()).and_then(|n| n.parse().ok()).unwrap_or(1);
            continue;
        }
        if let Some(added) = l.strip_prefix('+') {
            for (rule, high, masked) in scan_line(added) {
                hits.push(SecretHit { path: path.clone(), line, rule, high, masked });
            }
            line += 1;
        } else if !l.starts_with('-') && !l.starts_with('\\') {
            line += 1;
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diff(path: &str, added: &[&str]) -> String {
        let mut s = format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -0,0 +1,{} @@\n", added.len());
        for a in added {
            s.push('+');
            s.push_str(a);
            s.push('\n');
        }
        s
    }

    #[test]
    fn real_looking_tokens_and_private_keys_block() {
        let fake_key = format!("{}{}", "sk-ant-api03-", "A".repeat(40));
        let patch = diff("src/config.py", &["import os", &format!("KEY = \"{fake_key}\""), "-----BEGIN OPENSSH PRIVATE KEY-----"]);
        let hits = scan_patch(&patch);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert!(hits.iter().all(|h| h.high && h.path == "src/config.py"));
        assert_eq!(hits[0].line, 2);
        assert_eq!(hits[1].line, 3);
        let shown = format!("{hits:?}");
        assert!(!shown.contains(&fake_key[8..]), "the secret itself is never repeated");
        let aws = format!("{}{}", "AKIA", "ABCDEFGHIJKLMNOP");
        assert!(scan_patch(&diff("a.txt", &[&format!("aws={aws}")])).iter().any(|h| h.rule == "AWS access key"));
    }

    #[test]
    fn placeholders_environment_reads_and_removed_lines_pass() {
        let patch = diff(".env.example", &["OPENAI_API_KEY=your-api-key-here", "ANTHROPIC_API_KEY=sk-ant-xxxxxxxxxxxxxxxxxxxxxxxxxxxx", "password = \"changeme123\""]);
        assert!(scan_patch(&patch).iter().all(|h| !h.high), "placeholders never block: {:?}", scan_patch(&patch));
        assert!(scan_patch(&diff("app.py", &["key = os.environ[\"OPENAI_API_KEY\"]", "token = get_token()"])).is_empty());
        let removed = format!("--- a/x\n+++ b/x\n@@ -1,1 +0,0 @@\n-KEY={}{}\n", "sk-ant-api03-", "A".repeat(30));
        assert!(scan_patch(&removed).is_empty(), "only added lines are scanned");
    }

    #[test]
    fn a_literal_password_is_only_a_warning() {
        let hits = scan_patch(&diff("db.py", &["DB = connect(password=\"Tr0ub4dor&3xyz\")"]));
        assert_eq!(hits.len(), 1);
        assert!(!hits[0].high);
        assert_eq!(hits[0].masked, "Tr0u…");
    }
}

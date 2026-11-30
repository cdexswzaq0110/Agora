//! 議題 (v0.9, docs/design/2026-11-30-simplify): an idea that cannot yet say what "done" looks
//! like. Write it down, let Claude and Codex discuss it, then turn it into a 專案 (完整流程).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    /// Just written down.
    #[default]
    Idea,
    /// Claude and Codex are (or were) discussing it.
    Discussing,
    /// Turned into a 專案.
    Promoted,
    /// Set aside.
    Closed,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Issue {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub text: String,
    pub status: IssueStatus,
    /// Discussion sessions, oldest first.
    #[serde(default)]
    pub discussions: Vec<String>,
    /// The 專案 (完整流程 session) it became.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_session: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
}

pub const MAX_TITLE: usize = 120;
pub const MAX_TEXT: usize = 8000;

pub fn valid_issue_id(id: &str) -> bool {
    id.strip_prefix("i-").is_some_and(|h| !h.is_empty() && h.len() <= 40 && h.chars().all(|c| c.is_ascii_hexdigit()))
}

/// What Claude and Codex are asked in a discussion: get the idea to the point where "done" can
/// be said, or say why not.
pub fn discussion_prompt(issue: &Issue) -> String {
    format!(
        "議題：{}\n\n{}\n\n請一起把這個想法討論到「講得出做完長什麼樣」：\n\
         1. 真正要解決的問題與使用者；\n2. 做完長什麼樣：3–6 條可以被程式或另一個人逐條判定的驗收標準；\n\
         3. 範圍與刻意不做的事；\n4. 最大的風險與要先確認的問題；\n5. 結論：可以直接轉成專案、要先回答哪些問題，或不建議做。",
        issue.title,
        issue.text.trim()
    )
}

/// The 專案 brief: the idea, plus the latest discussion's conclusion when there is one.
pub fn project_prompt(issue: &Issue, conclusion: Option<&str>) -> String {
    let mut s = issue.text.trim().to_string();
    if let Some(c) = conclusion.map(str::trim).filter(|c| !c.is_empty()) {
        let c: String = c.chars().take(6000).collect();
        s.push_str(&format!("\n\n## 討論結論（Claude 與 Codex 對這個議題的討論）\n{c}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_prompts() {
        assert!(valid_issue_id("i-1a2b"));
        assert!(!valid_issue_id("i-../x") && !valid_issue_id("s-1a2b"));
        let i = Issue { id: "i-1".into(), project_id: "p".into(), title: "知識庫問答".into(), text: "員工常找不到規章".into(), status: IssueStatus::Idea, discussions: vec![], project_session: None, created_at: 0, updated_at: 0 };
        assert!(discussion_prompt(&i).contains("做完長什麼樣") && discussion_prompt(&i).contains("員工常找不到規章"));
        assert_eq!(project_prompt(&i, None), "員工常找不到規章");
        assert!(project_prompt(&i, Some("先做抽取式")).contains("## 討論結論") && project_prompt(&i, Some("先做抽取式")).contains("先做抽取式"));
    }
}

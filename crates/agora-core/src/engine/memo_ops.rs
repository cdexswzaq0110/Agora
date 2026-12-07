//! 備忘錄 (v0.10): sticky notes. Each note is a 大類 you name (考試、購物…) with its own items to add,
//! tick off, edit and delete. No model is involved and no quota is spent; everything is one file
//! (`memos.json`) shared by the desktop and paired phones.

use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};

use super::Engine;
use crate::model::{new_id, now_ms};

const MAX_TITLE_CHARS: usize = 60;
const MAX_ITEM_CHARS: usize = 2_000;
const MAX_GROUPS: usize = 100;
const MAX_ITEMS: usize = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoColor {
    #[default]
    Yellow,
    Orange,
    Pink,
    Purple,
    Blue,
    Green,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoItem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
    pub created_at: u64,
}

/// One sticky note: a 大類 and its items, oldest item first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoGroup {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub color: MemoColor,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub items: Vec<MemoItem>,
    pub created_at: u64,
}

/// What to change on a 大類; `None` stays as it is.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct MemoGroupPatch {
    pub title: Option<String>,
    pub color: Option<MemoColor>,
    pub pinned: Option<bool>,
}

fn checked(text: &str, max: usize, what: &str) -> Result<String> {
    let t = text.trim();
    if t.is_empty() {
        bail!("{what}不能是空的");
    }
    if t.chars().count() > max {
        bail!("{what}最多 {max} 字");
    }
    Ok(t.to_string())
}

fn group_gone() -> anyhow::Error {
    anyhow!("找不到這個大類，可能已在其他裝置刪除")
}

fn item_gone() -> anyhow::Error {
    anyhow!("找不到這個項目，可能已在其他裝置刪除")
}

impl Engine {
    /// Newest 大類 first (the page shows pinned ones before the rest).
    pub fn memos(&self) -> Result<Vec<MemoGroup>> {
        self.store.memos()
    }

    /// Read, change, save as one step. Nothing is written when `f` fails.
    fn memo_write<T>(&self, f: impl FnOnce(&mut Vec<MemoGroup>) -> Result<T>) -> Result<T> {
        let _g = self.memo_lock.lock().unwrap();
        let mut groups = self.store.memos()?;
        let out = f(&mut groups)?;
        self.store.save_memos(&groups)?;
        Ok(out)
    }

    fn memo_in_group<T>(&self, id: &str, f: impl FnOnce(&mut MemoGroup) -> Result<T>) -> Result<T> {
        self.memo_write(|groups| f(groups.iter_mut().find(|g| g.id == id).ok_or_else(group_gone)?))
    }

    pub fn memo_add_group(&self, title: &str, color: MemoColor) -> Result<MemoGroup> {
        let title = checked(title, MAX_TITLE_CHARS, "大類名稱")?;
        self.memo_write(|groups| {
            if groups.len() >= MAX_GROUPS {
                bail!("已有 {MAX_GROUPS} 個大類，請先刪除一些");
            }
            let g = MemoGroup { id: new_id("memo"), title, color, pinned: false, items: vec![], created_at: now_ms() };
            groups.insert(0, g.clone());
            Ok(g)
        })
    }

    pub fn memo_update_group(&self, id: &str, p: MemoGroupPatch) -> Result<MemoGroup> {
        let title = p.title.as_deref().map(|t| checked(t, MAX_TITLE_CHARS, "大類名稱")).transpose()?;
        self.memo_in_group(id, |g| {
            if let Some(t) = title {
                g.title = t;
            }
            g.color = p.color.unwrap_or(g.color);
            g.pinned = p.pinned.unwrap_or(g.pinned);
            Ok(g.clone())
        })
    }

    /// Deletes the 大類 and every item in it.
    pub fn memo_remove_group(&self, id: &str) -> Result<()> {
        self.memo_write(|groups| {
            let i = groups.iter().position(|g| g.id == id).ok_or_else(group_gone)?;
            groups.remove(i);
            Ok(())
        })
    }

    pub fn memo_add_item(&self, group: &str, text: &str) -> Result<MemoItem> {
        let text = checked(text, MAX_ITEM_CHARS, "項目")?;
        self.memo_in_group(group, |g| {
            if g.items.len() >= MAX_ITEMS {
                bail!("「{}」已有 {MAX_ITEMS} 個項目，請先刪除一些", g.title);
            }
            let item = MemoItem { id: new_id("mi"), text, done: false, created_at: now_ms() };
            g.items.push(item.clone());
            Ok(item)
        })
    }

    pub fn memo_update_item(&self, group: &str, item: &str, text: Option<&str>, done: Option<bool>) -> Result<MemoItem> {
        let text = text.map(|t| checked(t, MAX_ITEM_CHARS, "項目")).transpose()?;
        self.memo_in_group(group, |g| {
            let m = g.items.iter_mut().find(|m| m.id == item).ok_or_else(item_gone)?;
            if let Some(t) = text {
                m.text = t;
            }
            m.done = done.unwrap_or(m.done);
            Ok(m.clone())
        })
    }

    pub fn memo_remove_item(&self, group: &str, item: &str) -> Result<()> {
        self.memo_in_group(group, |g| {
            let i = g.items.iter().position(|m| m.id == item).ok_or_else(item_gone)?;
            g.items.remove(i);
            Ok(())
        })
    }

    /// Delete the ticked items of one 大類; returns how many went.
    pub fn memo_clear_done(&self, group: &str) -> Result<usize> {
        self.memo_in_group(group, |g| {
            let before = g.items.len();
            g.items.retain(|m| !m.done);
            Ok(before - g.items.len())
        })
    }
}

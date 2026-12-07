//! 備忘錄: 大類 with items — add, edit, tick, delete, survive a restart, and never overwrite a file
//! it cannot read.

use agora_core::engine::{MemoColor, MemoGroupPatch};
use agora_core::{random_hex, Engine, Store};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn dir() -> PathBuf {
    std::env::temp_dir().join(format!("agora-memos-{}", random_hex(4)))
}

fn open(d: &Path) -> Arc<Engine> {
    Engine::with_providers(Store::open(d).unwrap(), vec![]).unwrap()
}

#[test]
fn groups_hold_their_own_items_and_survive_a_restart() {
    let d = dir();
    let e = open(&d);
    assert!(e.memos().unwrap().is_empty());
    let exam = e.memo_add_group("  考試 ", MemoColor::Pink).unwrap();
    let shop = e.memo_add_group("購物", MemoColor::default()).unwrap();
    assert_eq!(exam.title, "考試");
    let math = e.memo_add_item(&exam.id, "數學：\n第三章").unwrap();
    let eng = e.memo_add_item(&exam.id, "英文單字").unwrap();
    e.memo_add_item(&shop.id, "牛奶").unwrap();

    assert!(e.memo_update_item(&exam.id, &math.id, None, Some(true)).unwrap().done);
    let m = e.memo_update_item(&exam.id, &math.id, Some("數學第四章"), None).unwrap();
    assert_eq!((m.text.as_str(), m.done), ("數學第四章", true), "editing the text keeps the tick");
    let g = e.memo_update_group(&exam.id, MemoGroupPatch { pinned: Some(true), ..Default::default() }).unwrap();
    assert_eq!((g.title.as_str(), g.color, g.pinned, g.items.len()), ("考試", MemoColor::Pink, true, 2), "pinning changes nothing else");

    let e = open(&d);
    let all = e.memos().unwrap();
    assert_eq!(all.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), ["購物", "考試"], "newest 大類 first");
    assert_eq!(all[1].items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["數學第四章", "英文單字"], "items in the order written");

    assert_eq!(e.memo_clear_done(&exam.id).unwrap(), 1);
    assert!(e.memo_remove_item(&shop.id, &eng.id).is_err(), "an item is only found in its own 大類");
    e.memo_remove_item(&exam.id, &eng.id).unwrap();
    e.memo_remove_group(&exam.id).unwrap();
    assert!(e.memo_add_item(&exam.id, "太晚了").is_err());
    let left = e.memos().unwrap();
    assert_eq!((left.len(), left[0].items.len()), (1, 1), "the other 大類 is untouched");
}

#[test]
fn blank_and_oversized_text_is_refused_and_changes_nothing() {
    let e = open(&dir());
    assert!(e.memo_add_group(" \n ", MemoColor::Blue).is_err());
    assert!(e.memo_add_group(&"字".repeat(61), MemoColor::Blue).is_err());
    let g = e.memo_add_group(&"字".repeat(60), MemoColor::Blue).unwrap();
    assert!(e.memo_add_item(&g.id, "  ").is_err());
    assert!(e.memo_add_item(&g.id, &"字".repeat(2_001)).is_err());
    let i = e.memo_add_item(&g.id, "留著").unwrap();
    assert!(e.memo_update_item(&g.id, &i.id, Some(" "), Some(true)).is_err());
    assert!(e.memo_update_group(&g.id, MemoGroupPatch { title: Some(" ".into()), pinned: Some(true), ..Default::default() }).is_err());
    let now = e.memos().unwrap();
    assert!(!now[0].pinned && now[0].items == vec![i]);
}

#[test]
fn an_unreadable_file_is_reported_not_overwritten() {
    let d = dir();
    let e = open(&d);
    std::fs::write(d.join("memos.json"), "[{ broken").unwrap();
    assert!(e.memos().is_err());
    assert!(e.memo_add_group("新的", MemoColor::Green).is_err());
    assert_eq!(std::fs::read_to_string(d.join("memos.json")).unwrap(), "[{ broken");
}

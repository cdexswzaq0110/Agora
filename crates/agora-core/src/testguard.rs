//! Tests made weaker to get a pass: assertions or test functions removed, tests skipped or
//! marked as expected failures, test files deleted. Read from the diff by code, so a builder
//! cannot talk its way past it; the reviewer then judges whether each change is justified
//! (a test for removed behaviour may rightly go). Pure functions over `git diff -U0`.

/// Is this a test file? `tests/…`, `test_x.py`, `x_test.go`, `x.test.ts`, `x.spec.js`, `XTest.java`.
pub fn is_test_path(path: &str) -> bool {
    let p = path.replace('\\', "/").to_ascii_lowercase();
    let file = p.rsplit('/').next().unwrap_or(&p);
    let stem = file.split('.').next().unwrap_or(file);
    p.split('/').any(|seg| seg == "tests" || seg == "test" || seg == "__tests__" || seg == "spec")
        || stem.starts_with("test_")
        || stem.ends_with("_test")
        || stem.ends_with("test") && path.rsplit('/').next().is_some_and(|f| f.split('.').next().is_some_and(|s| s.ends_with("Test")))
        || file.contains(".test.")
        || file.contains(".spec.")
}

/// A line that checks something or declares a test.
fn is_check(line: &str) -> bool {
    let l = line.trim();
    ["assert", "expect(", "should", "#[test]", "#[tokio::test]", "def test", "it(", "test(", "@test", "self.assert", "t.error", "t.fatal", "require."]
        .iter()
        .any(|k| l.to_ascii_lowercase().starts_with(k) || l.contains(&format!(" {k}")) || l.contains(&format!("\t{k}")))
}

/// A line that turns a test off.
fn is_skip(line: &str) -> bool {
    let l = line.trim();
    [
        "@pytest.mark.skip", "pytest.skip(", "@unittest.skip", "@pytest.mark.xfail", "#[ignore", "it.skip(", "test.skip(", "describe.skip(", "xit(", "xdescribe(",
        "xtest(", "t.skip(", "@disabled", "@ignore",
    ]
    .iter()
    .any(|k| l.to_ascii_lowercase().contains(&k.to_ascii_lowercase()))
}

/// What in this diff makes tests weaker, one line per file.
pub fn weakened(patch: &str) -> Vec<String> {
    #[derive(Default)]
    struct File {
        path: String,
        deleted: bool,
        removed_checks: u32,
        added_checks: u32,
        skips: u32,
    }
    let mut files: Vec<File> = Vec::new();
    for l in patch.lines() {
        if l.starts_with("diff --git ") {
            let path = l.rsplit(" b/").next().unwrap_or("").to_string();
            files.push(File { path, ..Default::default() });
            continue;
        }
        let Some(f) = files.last_mut() else { continue };
        if l.starts_with("deleted file mode") {
            f.deleted = true;
        } else if l.starts_with("--- ") || l.starts_with("+++ ") {
        } else if let Some(added) = l.strip_prefix('+') {
            if is_skip(added) {
                f.skips += 1;
            }
            if is_check(added) {
                f.added_checks += 1;
            }
        } else if let Some(removed) = l.strip_prefix('-') {
            if is_check(removed) {
                f.removed_checks += 1;
            }
        }
    }
    let mut out = Vec::new();
    for f in files.iter().filter(|f| is_test_path(&f.path)) {
        if f.deleted {
            out.push(format!("{}：整個測試檔被刪除", f.path));
            continue;
        }
        let mut what = Vec::new();
        if f.removed_checks > f.added_checks {
            what.push(format!("少了 {} 個斷言或測試", f.removed_checks - f.added_checks));
        }
        if f.skips > 0 {
            what.push(format!("新增 {} 處跳過或預期失敗", f.skips));
        }
        if !what.is_empty() {
            out.push(format!("{}：{}", f.path, what.join("、")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diff(path: &str, removed: &[&str], added: &[&str]) -> String {
        let mut s = format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1 +1 @@\n");
        for r in removed {
            s.push_str(&format!("-{r}\n"));
        }
        for a in added {
            s.push_str(&format!("+{a}\n"));
        }
        s
    }

    #[test]
    fn test_files_are_recognised() {
        for p in ["tests/test_shop.py", "src/cart_test.go", "web/cart.test.ts", "app/x.spec.js", "src/test/java/CartTest.java", "crates/a/tests/api.rs"] {
            assert!(is_test_path(p), "{p}");
        }
        for p in ["src/shop.py", "src/latest.rs", "contest/main.py", "README.md"] {
            assert!(!is_test_path(p), "{p}");
        }
    }

    #[test]
    fn removed_assertions_skips_and_deleted_files_are_reported() {
        let mut patch = diff("tests/test_shop.py", &["    assert total == 100", "    assert stock >= 0"], &["    assert total"]);
        patch.push_str(&diff("tests/test_api.py", &[], &["@pytest.mark.skip(reason=\"flaky\")"]));
        patch.push_str("diff --git a/tests/test_old.py b/tests/test_old.py\ndeleted file mode 100644\n--- a/tests/test_old.py\n+++ /dev/null\n-def test_x():\n");
        patch.push_str(&diff("src/shop.py", &["    assert price > 0"], &[]));
        let got = weakened(&patch);
        assert_eq!(
            got,
            vec!["tests/test_shop.py：少了 1 個斷言或測試", "tests/test_api.py：新增 1 處跳過或預期失敗", "tests/test_old.py：整個測試檔被刪除"],
            "a check removed from product code is not a test change"
        );
    }

    #[test]
    fn rewritten_or_added_tests_are_not_flagged() {
        let patch = diff("tests/cart.rs", &["    assert_eq!(total(), 3);"], &["    assert_eq!(total(), 4);", "#[test]", "fn empty() { assert!(cart().is_empty()); }"]);
        assert!(weakened(&patch).is_empty());
        let rust = diff("src/lib.rs", &[], &["#[ignore]"]);
        assert!(weakened(&rust).is_empty(), "only test files count");
    }
}

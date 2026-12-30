//! Rows: a head that removes or loosens a test is read from the diff, never from the lander.

use fs_module_decision_review::loosens_test;

#[test]
fn any_removed_test_loosens_even_when_a_trivial_one_is_added() {
    assert!(loosens_test(
        "--- a/t.rs\n+++ b/t.rs\n-#[test]\n-fn a() {}\n"
    ));
    assert!(loosens_test(
        "--- a/t.rs\n+++ b/t.rs\n-#[test]\n-fn a() {}\n+#[test]\n+fn trivial() {}\n"
    ));
    assert!(!loosens_test("+#[test]\n+fn new() {}\n"));
}

#[test]
fn a_removed_assert_or_ensure_line_loosens() {
    assert!(loosens_test("-    assert_eq!(a, b);\n"));
    assert!(loosens_test("-    ensure(a == b)?;\n"));
    assert!(!loosens_test("-    let a = 1;\n"));
}

#[test]
fn an_added_ignore_cfg_gate_or_always_true_loosens() {
    assert!(loosens_test("+#[ignore]\n"));
    assert!(loosens_test("+#[ignore = \"slow\"]\n"));
    assert!(loosens_test("+#[cfg_attr(windows, ignore)]\n"));
    assert!(loosens_test("+    continue-on-error: true\n"));
    assert!(loosens_test("+#[cfg(feature = \"never\")]\n #[test]\n"));
    assert!(loosens_test("+#[cfg(feature = \"never\")]\n+#[test]\n"));
    assert!(loosens_test("+    run: cargo test || true\n"));
    assert!(loosens_test("+    if: false\n"));
    assert!(!loosens_test("+#[cfg(test)]\n+mod tests {}\n"));
}

#[test]
fn file_headers_are_no_lines_but_a_removed_dash_line_is_a_content_line() {
    assert!(!loosens_test("--- a/t.rs\n+++ b/t.rs\n+let x = 1;\n"));
    assert!(loosens_test("--- a/t.rs\n+++ b/t.rs\n--- #[test]\n"));
    assert!(!loosens_test(
        "a plain line with #[ignore] in a context line\n"
    ));
}

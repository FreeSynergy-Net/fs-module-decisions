//! Rows: a head that removes or loosens a test is read from the diff, never from the lander.

use fs_module_decision_review::loosens_test;

#[test]
fn a_removed_test_loosens_and_a_moved_test_does_not() {
    assert!(loosens_test(
        "--- a/t.rs\n+++ b/t.rs\n-#[test]\n-fn a() {}\n"
    ));
    assert!(!loosens_test(
        "--- a/t.rs\n+++ b/t.rs\n-#[test]\n-fn a() {}\n+#[test]\n+fn a() {}\n"
    ));
    assert!(!loosens_test("+#[test]\n+fn new() {}\n"));
}

#[test]
fn an_added_ignore_or_a_continue_on_error_loosens() {
    assert!(loosens_test("+#[ignore]\n"));
    assert!(loosens_test("+#[ignore = \"slow\"]\n"));
    assert!(loosens_test("+    continue-on-error: true\n"));
}

#[test]
fn the_file_headers_are_no_lines_of_the_diff() {
    assert!(!loosens_test("--- #[test]\n+++ #[test]\n"));
    assert!(!loosens_test(
        "a plain line with #[ignore] in a context line\n"
    ));
}

//! Rows: the shadow import reads a verdict table like the land gate does and rejects what does not fit, never guessing.

use fs_module_decision_review::{Imported, Reject, RowScope, Verdict, read_line, read_table};

const H: &str = "0123456789abcdef0123456789abcdef01234567";
const P: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn line(repo: &str, head: &str, verdict: &str, note: &str) -> String {
    format!("| {repo} | {head} | {verdict} | {note} |")
}

#[test]
fn a_landable_yes_row_is_a_yes_with_its_head_and_advisor() {
    let got = read_line(&line(
        "fs-x",
        &format!("{H} (b, 1 commit on main)"),
        "YES to land ff at exactly this head",
        "[by Advisor3] read",
    ))
    .expect("row");
    assert_eq!(
        got,
        Imported {
            repositories: vec!["fs-x".into()],
            heads: vec![H.into()],
            advisor: "Advisor3".into(),
            verdict: Verdict::Yes,
            scopes: vec![RowScope::Land]
        }
    );
}

#[test]
fn a_sha_inside_parentheses_or_after_twin_is_no_head_and_several_heads_all_count() {
    let got = read_line(&line(
        "fs-x",
        &format!("{H} (merge, parents {P} and {H}) and its CI twin {P} (c)"),
        "YES to land ff",
        "[by Advisor1] a",
    ))
    .expect("row");
    assert_eq!(got.heads, vec![H.to_owned()]);
    let got = read_line(&line(
        "fs-x",
        &format!("{H} (a), {P} (b)"),
        "YES to land ff",
        "[by Advisor1] a",
    ))
    .expect("row");
    assert_eq!(got.heads, vec![H.to_owned(), P.to_owned()]);
}

#[test]
fn nothing_is_guessed_as_a_yes() {
    for verdict in [
        "NO to land",
        "YES for branch CI only, NO to land",
        "CONTENT YES",
        "WITHDRAWN",
        "YES to land ff, not yet",
        "NOT YET",
    ] {
        let got = read_line(&line("fs-x", H, verdict, "[by Advisor1] a")).expect("row");
        assert_eq!(got.verdict, Verdict::No, "{verdict}");
    }
}

#[test]
fn the_scope_follows_the_row_wherever_the_file_writes_it() {
    let scopes = |head: &str, verdict: &str| {
        read_line(&line("fs-x", head, verdict, "[by Advisor1] a"))
            .expect("row")
            .scopes
    };
    assert_eq!(scopes(H, "YES to land ff"), [RowScope::Land]);
    assert_eq!(scopes(H, "CONTENT YES"), [RowScope::Content]);
    assert_eq!(scopes(H, "YES for branch CI only"), [RowScope::PushCi]);
    assert_eq!(
        scopes(&format!("TAG v0.1.0 at {H}"), "YES to TAG v0.1.0"),
        [RowScope::Tag]
    );
    // the file writes the tag in the VERDICT cell too: a tag row is never a land row
    assert_eq!(
        scopes(H, "YES to TAG v0.1.0 at exactly this sha"),
        [RowScope::Tag]
    );
    assert_eq!(scopes(H, "NO to tag v0.1.0"), [RowScope::Tag]);
    assert_eq!(
        scopes(H, "YES to land ff at exactly this head and TAG v0.0.4"),
        [RowScope::Tag, RowScope::Land]
    );
}

#[test]
fn every_sha_after_the_word_twin_is_no_head() {
    let got = read_line(&line(
        "fs-x",
        &format!("{H} (b) and its CI twin unreviewed/x-ci {P} (c)"),
        "YES to land ff",
        "[by Advisor1] a",
    ))
    .expect("row");
    assert_eq!(got.heads, vec![H.to_owned()]);
}

#[test]
fn a_comma_cell_names_every_repository() {
    let got = read_line(&line("fs-a, fs-b", H, "YES to land ff", "[by Advisor1] a")).expect("row");
    assert_eq!(got.repositories, ["fs-a", "fs-b"]);
}

#[test]
fn what_does_not_fit_is_a_named_reject() {
    assert_eq!(
        read_line(&line("fs-x", H, "YES to land ff", "no marker")),
        Err(Reject::NoAdvisor)
    );
    assert_eq!(
        read_line(&line(
            "fs-x",
            &format!("{H} (open"),
            "YES",
            "[by Advisor1] a"
        )),
        Err(Reject::Unclosed)
    );
    assert_eq!(
        read_line(&line(
            "fs-x",
            "abc1234 (short)",
            "YES to land",
            "[by Advisor1] a"
        )),
        Err(Reject::NoHead)
    );
    assert_eq!(
        read_line(&line("fs-x", H, "", "[by Advisor1] a")),
        Err(Reject::NoVerdict)
    );
    assert_eq!(read_line("not a table row"), Err(Reject::NotARow));
}

#[test]
fn a_table_reports_rows_and_a_count_per_reject() {
    let text = format!(
        "| repo | head | verdict | read |\n|---|---|---|---|\n{}\n{}\n{}\n",
        line("fs-x", H, "YES to land ff", "[by Advisor1] a"),
        line("fs-x", H, "YES to land ff", "no marker"),
        line("fs-y", H, "YES to land ff", "also none"),
    );
    let report = read_table(&text);
    assert_eq!(report.rows.len(), 1);
    assert_eq!(report.rejects, vec![(Reject::NoAdvisor, 2, 4)]);
}

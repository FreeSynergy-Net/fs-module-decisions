//! Rows: the seed rules answer "may land" and "may tag" through `decide` alone, a head that is not 40 lower-case hex is refused.

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Ask, Classifier, Order, Outcome, Row, RowScope, Scope, Verdict, decide, is_head, seed_rules,
    seeds,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn facts(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn yes(advisor: &str, scope: RowScope) -> Row {
    Row {
        head: HEAD.into(),
        scope,
        advisor: advisor.into(),
        verdict: Verdict::Yes,
        order: Order::Single,
    }
}

fn run(scope: Scope, names: &[&str], rows: &[Row], head: &str) -> (String, Outcome) {
    let facts = facts(names);
    let ask = Ask {
        head,
        scope,
        facts: &facts,
        classifier: Classifier::InForce,
        open_musts: 0,
    };
    let got = decide(&seeds(), &seed_rules(), &ask, rows);
    (got.class, got.outcome)
}

#[test]
fn a_head_is_forty_lower_case_hex_digits() {
    assert!(is_head(HEAD));
    for bad in [
        "",
        "0123456",
        &HEAD.to_uppercase(),
        &HEAD[..39],
        &format!("{HEAD}0"),
        "g123456789abcdef0123456789abcdef01234567",
    ] {
        assert!(!is_head(bad), "{bad}");
    }
}

#[test]
fn a_short_or_upper_case_head_is_refused_not_skipped() {
    let rows = [yes("a1", RowScope::Land)];
    assert_eq!(
        run(Scope::Land, &["code"], &rows, "0123456").1,
        Outcome::BadHead
    );
    assert_eq!(
        run(Scope::Land, &["code"], &rows, &HEAD.to_uppercase()).1,
        Outcome::BadHead
    );
    let mut bad_row = yes("a3", RowScope::Land);
    bad_row.head = HEAD.to_uppercase();
    bad_row.verdict = Verdict::No;
    let rows = [yes("a1", RowScope::Land), bad_row];
    assert_eq!(run(Scope::Land, &["code"], &rows, HEAD).1, Outcome::BadHead);
}

#[test]
fn a_docs_only_head_is_machine_and_needs_no_row_once_the_classifier_is_in_force() {
    assert_eq!(
        run(Scope::Land, &["only-docs"], &[], HEAD),
        ("machine".into(), Outcome::Landable)
    );
}

#[test]
fn a_code_head_needs_one_row_and_a_listed_one_two() {
    let one = [yes("a1", RowScope::Land)];
    assert_eq!(
        run(Scope::Land, &["code"], &one, HEAD),
        ("normal".into(), Outcome::Landable)
    );
    assert_eq!(
        run(Scope::Land, &["code", "security-list"], &one, HEAD),
        (
            "security".into(),
            Outcome::Missing {
                rows: 1,
                advisors: 1
            }
        )
    );
    let two = [yes("a1", RowScope::Land), yes("a3", RowScope::Land)];
    assert_eq!(
        run(Scope::Land, &["code", "security-list"], &two, HEAD).1,
        Outcome::Landable
    );
}

#[test]
fn a_tag_needs_tag_rows_and_a_machine_head_is_never_tagged_on_its_own() {
    let land = [yes("a1", RowScope::Land)];
    assert_eq!(
        run(Scope::Tag, &["tag-asked"], &land, HEAD),
        (
            "normal".into(),
            Outcome::Missing {
                rows: 1,
                advisors: 1
            }
        )
    );
    let tag = [yes("a1", RowScope::Tag)];
    assert_eq!(
        run(Scope::Tag, &["tag-asked"], &tag, HEAD).1,
        Outcome::Landable
    );
    // a docs-only head with no tag fact gets the deepest class for a tag: fail closed, two rows
    assert_eq!(run(Scope::Tag, &["only-docs"], &tag, HEAD).0, "security");
}

#[test]
fn a_listed_repository_needs_two_tag_rows() {
    let tag = [yes("a1", RowScope::Tag)];
    assert_eq!(
        run(Scope::Tag, &["tag-asked", "security-list"], &tag, HEAD),
        (
            "security".into(),
            Outcome::Missing {
                rows: 1,
                advisors: 1
            }
        )
    );
}

//! Rows: the release decision over verdict rows in the shape of today's verdict file (a table row with the repository, the head, the verdict and
//! the reading note that carries the advisor marker). The reader here is the shadow import in miniature: a row is a yes only when its verdict
//! starts with a landable YES, any other verdict cell is a no.

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Classifier, Decision, Order, Outcome, Row, RowScope, Rule, Scope, Verdict, decide, seeds,
};

const ROWS: &str = "\
| fs-module-x | 0123456789abcdef0123456789abcdef01234567 (b) | YES to land ff at exactly this head on green CI | [by Advisor1] read |
| fs-module-x | 0123456789abcdef0123456789abcdef01234567 (b) | YES to land ff at exactly this head on green CI | [by Advisor3] read |
| fs-module-y | 0123456789abcdef0123456789abcdef01234567 (b) | YES to land ff at exactly this head on green CI | [by Advisor1] read |
| fs-module-z | 0123456789abcdef0123456789abcdef01234567 (b) | YES for branch CI only, NO to land | [by Advisor1] read |
| fs-module-z | 0123456789abcdef0123456789abcdef01234567 (b) | YES to land ff at exactly this head on green CI | [by Advisor3] read |
";

fn rows_of(repo: &str) -> Vec<Row> {
    ROWS.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells.get(1) == Some(&repo)).then(|| {
                let verdict = cells[3];
                let landable = verdict.starts_with("YES")
                    && verdict.contains("to land")
                    && !verdict.contains("NO to land");
                let advisor = cells[4]
                    .split("[by ")
                    .nth(1)
                    .and_then(|r| r.split(']').next())
                    .unwrap_or("")
                    .to_owned();
                Row {
                    head: cells[2].split(' ').next().unwrap_or("").to_owned(),
                    scope: if verdict.contains("TAG") {
                        RowScope::Tag
                    } else {
                        RowScope::Land
                    },
                    advisor,
                    verdict: if landable { Verdict::Yes } else { Verdict::No },
                    order: Order::Single,
                }
            })
        })
        .collect()
}

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn facts(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            name: "listed".into(),
            scope: Scope::Land,
            when: "security-list".into(),
            gives: "security".into(),
        },
        Rule {
            name: "plain".into(),
            scope: Scope::Land,
            when: "code".into(),
            gives: "normal".into(),
        },
        Rule {
            name: "tag".into(),
            scope: Scope::Tag,
            when: "security-list".into(),
            gives: "security".into(),
        },
    ]
}

#[test]
fn a_security_head_with_two_different_advisors_may_land() {
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&["security-list", "code"]),
        &rows_of("fs-module-x"),
        Classifier::InForce,
        0,
    );
    assert_eq!(
        got,
        Decision {
            class: "security".into(),
            outcome: Outcome::Landable
        }
    );
}

#[test]
fn a_security_head_with_one_advisor_is_missing_one_row() {
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&["security-list"]),
        &rows_of("fs-module-y"),
        Classifier::InForce,
        0,
    );
    assert_eq!(
        got.outcome,
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
}

#[test]
fn the_same_head_is_normal_when_it_is_no_security_repository() {
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&["code"]),
        &rows_of("fs-module-y"),
        Classifier::InForce,
        0,
    );
    assert_eq!(
        got,
        Decision {
            class: "normal".into(),
            outcome: Outcome::Landable
        }
    );
}

#[test]
fn a_row_that_says_no_to_land_refuses_even_when_another_advisor_said_yes() {
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&["code"]),
        &rows_of("fs-module-z"),
        Classifier::InForce,
        0,
    );
    assert_eq!(got.outcome, Outcome::Refused);
}

#[test]
fn a_head_no_rule_names_gets_the_deepest_class() {
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&[]),
        &rows_of("fs-module-y"),
        Classifier::InForce,
        0,
    );
    assert_eq!(got.class, "security");
}

#[test]
fn rows_of_another_head_are_ignored_by_the_decision_itself() {
    let mut rows = rows_of("fs-module-x");
    for r in &mut rows {
        r.head = "ffffffffffffffffffffffffffffffffffffffff".into();
    }
    let got = decide(
        &seeds(),
        &rules(),
        HEAD,
        Scope::Land,
        &facts(&["security-list"]),
        &rows,
        Classifier::InForce,
        0,
    );
    assert_eq!(
        got.outcome,
        Outcome::Missing {
            rows: 2,
            advisors: 2
        }
    );
}

#[test]
fn a_land_row_does_not_count_for_a_tag_but_a_no_of_any_scope_blocks() {
    let rows = rows_of("fs-module-x");
    let tag_rules = rules();
    let got = decide(
        &seeds(),
        &tag_rules,
        HEAD,
        Scope::Tag,
        &facts(&["security-list"]),
        &rows,
        Classifier::InForce,
        0,
    );
    assert_eq!(
        got.outcome,
        Outcome::Missing {
            rows: 2,
            advisors: 2
        }
    );
    let mut with_no = rows_of("fs-module-x");
    with_no.push(Row {
        head: HEAD.into(),
        scope: RowScope::Content,
        advisor: "Advisor9".into(),
        verdict: Verdict::No,
        order: Order::Single,
    });
    let got = decide(
        &seeds(),
        &tag_rules,
        HEAD,
        Scope::Land,
        &facts(&["security-list"]),
        &with_no,
        Classifier::InForce,
        0,
    );
    assert_eq!(got.outcome, Outcome::Refused);
}

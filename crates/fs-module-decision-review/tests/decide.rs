//! Rows: the release decision over verdict rows in the shape of today's verdict file (a table row with the repository, the head, the verdict and
//! the reading note that carries the advisor marker). The reader here is the shadow import in miniature: a row is a yes only when its verdict
//! starts with a landable YES, any other verdict cell is a no.

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Classifier, Decision, Order, Outcome, Row, Rule, Scope, Verdict, decide, seeds,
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
                    advisor,
                    verdict: if landable { Verdict::Yes } else { Verdict::No },
                    order: Order::Single,
                }
            })
        })
        .collect()
}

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
        Scope::Land,
        &facts(&[]),
        &rows_of("fs-module-y"),
        Classifier::InForce,
        0,
    );
    assert_eq!(got.class, "security");
}

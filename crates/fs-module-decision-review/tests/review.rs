//! Rows: the operator fails closed, the table refuses what it must, the gate reads the newest row per advisor.

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Class, ClassTable, Classifier, Order, Outcome, Reading, Refusal, Row, RowScope, Rule, Scope,
    Verdict, classify, judge, seeds,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn facts(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn rule(name: &str, scope: Scope, when: &str, gives: &str) -> Rule {
    Rule {
        name: name.into(),
        scope,
        when: when.into(),
        gives: gives.into(),
    }
}

fn row(advisor: &str, verdict: Verdict, order: Order) -> Row {
    Row {
        head: HEAD.into(),
        scope: RowScope::Land,
        advisor: advisor.into(),
        verdict,
        order,
    }
}

fn class(name: &str, depth: u32, rows: u32, advisors: u32) -> Class {
    Class {
        name: name.into(),
        depth,
        landable_rows: rows,
        different_advisors: advisors,
        reading: Reading::OneReader,
    }
}

#[test]
fn the_deepest_class_of_the_holding_rules_wins() {
    let table = seeds();
    let rules = [
        rule("docs", Scope::Land, "only-checklist", "machine"),
        rule("listed", Scope::Land, "security-list", "security"),
    ];
    let got = classify(&table, &rules, Scope::Land, &facts(&["only-checklist"]));
    assert_eq!(got.name, "machine");
    let got = classify(
        &table,
        &rules,
        Scope::Land,
        &facts(&["only-checklist", "security-list"]),
    );
    assert_eq!(got.name, "security");
}

#[test]
fn a_head_no_rule_names_gets_the_deepest_class() {
    let table = seeds();
    let rules = [rule("docs", Scope::Land, "only-checklist", "machine")];
    assert_eq!(
        classify(&table, &rules, Scope::Land, &facts(&[])).name,
        "security"
    );
    assert_eq!(
        classify(&table, &rules, Scope::Land, &facts(&["unknown"])).name,
        "security"
    );
}

#[test]
fn a_rule_of_another_scope_does_not_count_and_a_rule_naming_no_class_fails_closed() {
    let table = seeds();
    let rules = [rule("docs", Scope::Tag, "only-checklist", "machine")];
    assert_eq!(
        classify(&table, &rules, Scope::Land, &facts(&["only-checklist"])).name,
        "security"
    );
    let rules = [
        rule("docs", Scope::Land, "only-checklist", "machine"),
        rule("typo", Scope::Land, "only-checklist", "nomal"),
    ];
    assert_eq!(
        classify(&table, &rules, Scope::Land, &facts(&["only-checklist"])).name,
        "security"
    );
}

#[test]
fn a_tag_reads_the_same_table_with_its_own_scope() {
    let table = seeds();
    let rules = [rule("tag", Scope::Tag, "tag-asked", "normal")];
    assert_eq!(
        classify(&table, &rules, Scope::Tag, &facts(&["tag-asked"])).name,
        "normal"
    );
}

#[test]
fn the_table_refuses_what_it_must() {
    assert_eq!(ClassTable::new(vec![]).unwrap_err(), Refusal::NoClass);
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 1, 1), class("b", 1, 1, 1)]).unwrap_err(),
        Refusal::DepthNotUnique
    );
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 1, 1), class("a", 2, 1, 1)]).unwrap_err(),
        Refusal::NameNotUnique
    );
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 0, 1)]).unwrap_err(),
        Refusal::NoLandableRow
    );
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 1, 0)]).unwrap_err(),
        Refusal::NoAdvisor
    );
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 1, 2)]).unwrap_err(),
        Refusal::TooManyAdvisors
    );
    assert_eq!(
        ClassTable::new(vec![class("a", 1, 2, 1)]).unwrap_err(),
        Refusal::MoreRowsThanAdvisors
    );
    let mut full = class("f", 1, 1, 1);
    full.reading = Reading::FullRead;
    assert_eq!(
        ClassTable::new(vec![full]).unwrap_err(),
        Refusal::FullReadNeedsTwo
    );
}

#[test]
fn only_a_checks_only_class_may_need_no_row() {
    let mut machine = class("m", 1, 0, 0);
    machine.reading = Reading::ChecksOnly;
    assert!(ClassTable::new(vec![machine]).is_ok());
}

#[test]
fn the_seeds_are_three_classes_in_order() {
    let table = seeds();
    let depths: Vec<u32> = ["machine", "normal", "security"]
        .iter()
        .map(|n| table.get(n).expect("class").depth)
        .collect();
    assert_eq!(depths, [1, 2, 3]);
    assert_eq!(table.get("machine").expect("class").landable_rows, 0);
    assert_eq!(table.get("security").expect("class").landable_rows, 2);
}

#[test]
fn a_normal_head_needs_one_yes_and_a_no_refuses() {
    let table = seeds();
    let normal = table.get("normal").expect("class");
    let n = Classifier::InForce;
    assert_eq!(
        judge(normal, &[], n, 0),
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
    assert_eq!(
        judge(normal, &[row("a1", Verdict::Yes, Order::Single)], n, 0),
        Outcome::Landable
    );
    assert_eq!(
        judge(
            normal,
            &[
                row("a1", Verdict::Yes, Order::Single),
                row("a3", Verdict::No, Order::Single)
            ],
            n,
            0
        ),
        Outcome::Refused
    );
}

#[test]
fn a_newer_row_of_an_advisor_replaces_his_older_one() {
    let table = seeds();
    let normal = table.get("normal").expect("class");
    let n = Classifier::InForce;
    let rows = [
        row("a1", Verdict::No, Order::Single),
        row("a1", Verdict::Yes, Order::Single),
    ];
    assert_eq!(judge(normal, &rows, n, 0), Outcome::Landable);
    let rows = [
        row("a1", Verdict::Yes, Order::Single),
        row("a1", Verdict::No, Order::Single),
    ];
    assert_eq!(judge(normal, &rows, n, 0), Outcome::Refused);
}

#[test]
fn a_security_head_needs_two_different_advisors_and_the_first_row_counts() {
    let table = seeds();
    let security = table.get("security").expect("class");
    let n = Classifier::InForce;
    let first = row("a1", Verdict::Yes, Order::First);
    assert_eq!(
        judge(security, std::slice::from_ref(&first), n, 0),
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
    let second = row("a3", Verdict::Yes, Order::Second);
    assert_eq!(judge(security, &[first, second], n, 0), Outcome::Landable);
    let same = [
        row("a3", Verdict::Yes, Order::First),
        row("a3", Verdict::Yes, Order::Second),
    ];
    assert_eq!(
        judge(security, &same, n, 0),
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
}

#[test]
fn an_open_must_blocks_a_head_that_has_all_its_rows() {
    let table = seeds();
    let normal = table.get("normal").expect("class");
    let rows = [row("a1", Verdict::Yes, Order::Single)];
    assert_eq!(
        judge(normal, &rows, Classifier::InForce, 2),
        Outcome::MustsOpen(2)
    );
}

#[test]
fn a_machine_head_needs_no_row_unless_the_classifier_is_not_yet_in_force() {
    let table = seeds();
    let machine = table.get("machine").expect("class");
    assert_eq!(
        judge(machine, &[], Classifier::InForce, 0),
        Outcome::Landable
    );
    assert_eq!(
        judge(machine, &[], Classifier::NotYet, 0),
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
    let rows = [row("a1", Verdict::Yes, Order::Single)];
    assert_eq!(
        judge(machine, &rows, Classifier::NotYet, 0),
        Outcome::Landable
    );
}

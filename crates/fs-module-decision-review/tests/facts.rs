//! Rows: the facts come from the diff and the lists, a code change never reads as docs, an unknown file is never machine.

use std::collections::BTreeSet;

use fs_module_decision_review::{
    Ask, Classifier, Diff, Outcome, Scope, decide, facts_of, seed_rules, seeds,
};

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|p| (*p).to_owned()).collect()
}

fn listed(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn facts(repo: &str, changed: &[&str], list: &[&str], format: bool, pins: bool) -> Vec<String> {
    let changed = paths(changed);
    let list = listed(list);
    let diff = Diff {
        repository: repo,
        paths: &changed,
        security_list: &list,
        format_proven: format,
        pins_proven: pins,
        loosens_test: false,
    };
    facts_of(&diff).into_iter().collect()
}

#[test]
fn a_checklist_only_head_is_checklist_and_docs_and_not_code() {
    assert_eq!(
        facts(
            "fs-x",
            &["CHECKLIST.md", "crates/a/CHECKLIST.md"],
            &[],
            false,
            false
        ),
        ["only-checklist", "only-docs"]
    );
}

#[test]
fn markdown_and_docs_are_docs_but_the_release_text_is_not() {
    assert_eq!(
        facts(
            "fs-x",
            &["docs/a.txt", "knowledge/b.md", "notes.md"],
            &[],
            false,
            false
        ),
        ["only-docs"]
    );
    assert_eq!(
        facts("fs-x", &["CHANGELOG.md"], &[], false, false),
        ["code"]
    );
    assert_eq!(
        facts("fs-x", &["crates/a/README.md"], &[], false, false),
        ["code"]
    );
}

#[test]
fn a_code_change_among_docs_is_code_never_only_docs() {
    assert_eq!(
        facts("fs-x", &["README.md", "src/lib.rs"], &[], false, false),
        ["code"]
    );
    assert_eq!(
        facts("fs-x", &["docs/a.md", "data/x.toml"], &[], false, false),
        ["code"]
    );
}

#[test]
fn an_unknown_file_is_never_machine_and_no_path_gives_no_fact() {
    assert_eq!(facts("fs-x", &["weird.bin"], &[], false, false), ["code"]);
    assert_eq!(facts("fs-x", &[], &[], false, false).len(), 0);
}

#[test]
fn the_proofs_make_format_and_pins_machine() {
    assert_eq!(
        facts("fs-x", &["src/lib.rs"], &[], true, false),
        ["only-format"]
    );
    assert_eq!(
        facts("fs-x", &["Cargo.lock"], &[], false, true),
        ["only-pins"]
    );
}

#[test]
fn the_security_list_and_the_gate_paths_come_from_the_lists_and_the_paths() {
    assert_eq!(
        facts("fs-sec", &["src/lib.rs"], &["fs-sec"], false, false),
        ["code", "security-list"]
    );
    assert_eq!(
        facts("fs-x", &["data/security-list.toml"], &[], false, false),
        ["code", "touches-gate"]
    );
    assert_eq!(
        facts("fs-x", &[".github/workflows/check.yml"], &[], false, false),
        ["code", "touches-gate"]
    );
}

#[test]
fn a_code_change_named_only_docs_by_the_lander_still_gets_normal() {
    let changed = paths(&["src/lib.rs"]);
    let list = listed(&[]);
    let diff = Diff {
        repository: "fs-x",
        paths: &changed,
        security_list: &list,
        format_proven: false,
        pins_proven: false,
        loosens_test: false,
    };
    let computed = facts_of(&diff);
    let ask = Ask {
        head: "0123456789abcdef0123456789abcdef01234567",
        scope: Scope::Land,
        facts: &computed,
        classifier: Classifier::InForce,
        open_musts: 0,
    };
    let got = decide(&seeds(), &seed_rules(), &ask, &[]);
    assert_eq!(got.class, "normal");
    assert_eq!(
        got.outcome,
        Outcome::Missing {
            rows: 1,
            advisors: 1
        }
    );
}

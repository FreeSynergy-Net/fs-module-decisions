//! Rows: the facts come from the diff and the lists, a code change never reads as docs, an unknown file is never machine, the security list is read
//! as the tool reads it (repository, prefix, crate).

use fs_module_decision_review::{
    Ask, Classifier, Diff, Outcome, Scope, SecurityList, decide, facts_of, seed_rules, seeds,
};

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|p| (*p).to_owned()).collect()
}

fn list(repos: &[&str], crates: &[&str], prefixes: &[&str]) -> SecurityList {
    SecurityList {
        repositories: repos.iter().map(|n| (*n).to_owned()).collect(),
        crates: crates.iter().map(|n| (*n).to_owned()).collect(),
        prefixes: paths(prefixes),
    }
}

struct Case<'a> {
    repo: &'a str,
    changed: &'a [&'a str],
    crates: &'a [&'a str],
    read: &'a [&'a str],
    list: SecurityList,
    format: bool,
    pins: bool,
}

fn case<'a>(repo: &'a str, changed: &'a [&'a str]) -> Case<'a> {
    Case {
        repo,
        changed,
        crates: &[],
        read: &[],
        list: SecurityList::default(),
        format: false,
        pins: false,
    }
}

fn facts_of_case(c: &Case<'_>) -> Vec<String> {
    let changed = paths(c.changed);
    let crates = paths(c.crates);
    let read = paths(c.read);
    let diff = Diff {
        repository: c.repo,
        paths: &changed,
        crates: &crates,
        read_by_code: &read,
        security_list: &c.list,
        format_proven: c.format,
        pins_proven: c.pins,
        loosens_test: false,
    };
    facts_of(&diff).into_iter().collect()
}

fn facts(repo: &str, changed: &[&str]) -> Vec<String> {
    facts_of_case(&case(repo, changed))
}

#[test]
fn a_checklist_only_head_is_checklist_and_docs_and_not_code() {
    assert_eq!(
        facts("fs-x", &["CHECKLIST.md", "crates/a/CHECKLIST.md"]),
        ["only-checklist", "only-docs"]
    );
}

#[test]
fn markdown_and_docs_are_docs_but_release_text_and_instructions_are_not() {
    assert_eq!(
        facts("fs-x", &["docs/a.txt", "knowledge/b.md", "notes.md"]),
        ["only-docs"]
    );
    for code in [
        "CHANGELOG.md",
        "crates/a/README.md",
        "CLAUDE.md",
        "CLAUDE-2-design.md",
        "SKILL.md",
        "AGENTS.md",
        ".claude/rules.md",
    ] {
        assert_eq!(facts("fs-x", &[code]), ["code"], "{code}");
    }
}

#[test]
fn a_markdown_file_that_code_reads_is_code() {
    let mut c = case("fs-x", &["notes.md"]);
    c.read = &["notes.md"];
    assert_eq!(facts_of_case(&c), ["code"]);
}

#[test]
fn a_code_change_among_docs_is_code_never_only_docs() {
    assert_eq!(facts("fs-x", &["README.md", "src/lib.rs"]), ["code"]);
    assert_eq!(facts("fs-x", &["docs/a.md", "data/x.toml"]), ["code"]);
}

#[test]
fn an_unknown_file_is_never_machine_and_no_path_gives_no_fact() {
    assert_eq!(facts("fs-x", &["weird.bin"]), ["code"]);
    assert_eq!(facts("fs-x", &[]).len(), 0);
}

#[test]
fn the_proofs_make_format_and_pins_machine() {
    let mut c = case("fs-x", &["src/lib.rs"]);
    c.format = true;
    assert_eq!(facts_of_case(&c), ["only-format"]);
    let mut c = case("fs-x", &["Cargo.lock"]);
    c.pins = true;
    assert_eq!(facts_of_case(&c), ["only-pins"]);
}

#[test]
fn the_security_list_is_read_as_the_tool_reads_it() {
    let mut c = case("fs-sec", &["src/lib.rs"]);
    c.list = list(&["fs-sec"], &[], &[]);
    assert_eq!(facts_of_case(&c), ["code", "security-list"]);
    // a repository that is only named by a prefix
    let mut c = case("fs-git-host-local", &["src/lib.rs"]);
    c.list = list(&[], &[], &["fs-git-host-"]);
    assert_eq!(facts_of_case(&c), ["code", "security-list"]);
    // a repository that is not listed but whose head changes a listed crate
    let mut c = case("fs-other", &["crates/fs-signed/src/lib.rs"]);
    c.crates = &["fs-signed"];
    c.list = list(&[], &["fs-signed"], &[]);
    assert_eq!(facts_of_case(&c), ["code", "security-list"]);
    // not listed at all
    let mut c = case("fs-plain", &["src/lib.rs"]);
    c.list = list(&["fs-sec"], &["fs-signed"], &["fs-git-host-"]);
    assert_eq!(facts_of_case(&c), ["code"]);
}

#[test]
fn the_gate_data_of_the_tool_is_every_data_and_fs_path_there() {
    for gate in [
        "data/security-list.toml",
        "data/accepted-release-workflows.toml",
        ".fs/preapproved.toml",
        "data/crate-skip.toml",
    ] {
        assert_eq!(
            facts("fs-tool-release", &[gate]),
            ["code", "touches-gate"],
            "{gate}"
        );
    }
    assert_eq!(facts("fs-x", &["data/x.toml"]), ["code"]);
    assert_eq!(
        facts("fs-x", &[".github/workflows/check.yml"]),
        ["code", "touches-gate"]
    );
}

#[test]
fn a_code_change_named_only_docs_by_the_lander_still_gets_normal() {
    let c = case("fs-x", &["src/lib.rs"]);
    let computed = facts_of(&Diff {
        repository: c.repo,
        paths: &paths(c.changed),
        crates: &[],
        read_by_code: &[],
        security_list: &c.list,
        format_proven: false,
        pins_proven: false,
        loosens_test: false,
    });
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

#[test]
fn a_path_that_climbs_or_is_absolute_is_code_never_docs() {
    for odd in [
        "docs/../data/security-list.toml",
        "./docs/a.md",
        "/etc/x.md",
        "docs\\..\\x.md",
        "docs/./a.md",
        "CHECKLIST.md/../src/lib.rs",
    ] {
        assert_eq!(facts("fs-x", &[odd]), ["code"], "{odd}");
    }
}

#[test]
fn the_cargo_config_and_every_fs_path_of_any_repository_are_gate_data() {
    assert_eq!(
        facts("fs-x", &[".cargo/config.toml"]),
        ["code", "touches-gate"]
    );
    assert_eq!(
        facts("fs-x", &[".fs/ci-patch.toml"]),
        ["code", "touches-gate"]
    );
}

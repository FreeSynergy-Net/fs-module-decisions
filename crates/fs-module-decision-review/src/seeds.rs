//! The three classes of the process as seeds (data the module writes by its own word; here as values so the operator and the rows can use them).
//!
//! Pattern: Seed data (a valid class table built once, checked by its own rows).

use crate::{Class, ClassTable, Reading, Rule, Scope};

/// The seeds: machine (the checks only, 0 advisor rows, the machine gate decides), normal (one reader, one row), security (a full read, two rows from two
/// different advisors, the first one counts too).
///
/// # Panics
/// Never: the seeds are a valid table (a row proves it).
#[must_use]
pub fn seeds() -> ClassTable {
    let class = |name: &str, depth, rows, advisors, reading| Class {
        name: name.to_owned(),
        depth,
        landable_rows: rows,
        different_advisors: advisors,
        reading,
    };
    ClassTable::new(vec![
        class("machine", 1, 0, 0, Reading::ChecksOnly),
        class("normal", 2, 1, 1, Reading::OneReader),
        class("security", 3, 2, 2, Reading::FullRead),
    ])
    .expect("the seeds are a valid table")
}

/// The fact names the seed rules read. The caller (the repositories module) builds them from its records and the changed files of the head; each has ONE source.
pub mod fact {
    /// Every changed file is a text a person reads (docs, not CHANGELOG or README).
    pub const ONLY_DOCS: &str = "only-docs";
    /// Only CHECKLIST.md files changed.
    pub const ONLY_CHECKLIST: &str = "only-checklist";
    /// The diff equals the formatter applied to the base (proven by recomputation).
    pub const ONLY_FORMAT: &str = "only-format";
    /// Every changed line is a reviewed pin (proven by recomputation).
    pub const ONLY_PINS: &str = "only-pins";
    /// The head changes code or data that is not a machine kind.
    pub const CODE: &str = "code";
    /// The repository is on the security list.
    pub const SECURITY_LIST: &str = "security-list";
    /// The repository is frozen (only fixes, kit rows and docs land): no depth rule; the repositories words refuse a pin or a rename there.
    pub const FROZEN: &str = "frozen";
    /// The head loosens or removes a test or a kit row.
    pub const LOOSENS_TEST: &str = "loosens-test";
    /// The head changes the review-depth data, the security list, a gate or the classifier itself.
    pub const TOUCHES_GATE: &str = "touches-gate";
    /// A tag is asked for this head.
    pub const TAG_ASKED: &str = "tag-asked";
}

/// The seed rules (the classification of the review-depth data): a machine kind of change is machine (never tagged on its own: no tag rule gives
/// machine), code and data are normal, the security list, a loosened test and a touched gate are security; a tag is normal, on the
/// security list security. A head no rule names gets the deepest class (fail closed).
#[must_use]
pub fn seed_rules() -> Vec<Rule> {
    let rule = |name: &str, scope, when: &str, gives: &str| Rule {
        name: name.to_owned(),
        scope,
        when: when.to_owned(),
        gives: gives.to_owned(),
    };
    vec![
        rule("docs-are-machine", Scope::Land, fact::ONLY_DOCS, "machine"),
        rule(
            "checklist-is-machine",
            Scope::Land,
            fact::ONLY_CHECKLIST,
            "machine",
        ),
        rule(
            "format-is-machine",
            Scope::Land,
            fact::ONLY_FORMAT,
            "machine",
        ),
        rule("pins-are-machine", Scope::Land, fact::ONLY_PINS, "machine"),
        rule("code-is-normal", Scope::Land, fact::CODE, "normal"),
        rule(
            "listed-is-security",
            Scope::Land,
            fact::SECURITY_LIST,
            "security",
        ),
        rule(
            "loosened-test-is-security",
            Scope::Land,
            fact::LOOSENS_TEST,
            "security",
        ),
        rule(
            "gate-is-security",
            Scope::Land,
            fact::TOUCHES_GATE,
            "security",
        ),
        rule("tag-is-normal", Scope::Tag, fact::TAG_ASKED, "normal"),
        rule(
            "listed-tag-is-security",
            Scope::Tag,
            fact::SECURITY_LIST,
            "security",
        ),
        rule(
            "gate-tag-is-security",
            Scope::Tag,
            fact::TOUCHES_GATE,
            "security",
        ),
    ]
}

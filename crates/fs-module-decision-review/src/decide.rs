//! The release decision for one exact head: may it land, may it be tagged.
//!
//! Pattern: Facade – composes the operator (the class of the head from its facts) and the gate (the rows of the head against that class); it stores
//! nothing and reads no file. The caller hands in the class table and the rules (objects of the module), the facts of the head, the rows of the
//! ONE exact head and the open musts; the release and pin records of the repositories module are asked by their fields only.

use std::collections::BTreeSet;

use crate::{
    ClassTable, Classifier, Outcome, Row, RowScope, Rule, Scope, Verdict, classify, judge,
};

/// The answer: the class the head got and what the rows say about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// The name of the class of the head.
    pub class: String,
    /// What the rows say.
    pub outcome: Outcome,
}

/// A head is a full commit id: 40 lower-case hex digits (a short or upper-case id would let a row on the same head be ignored).
#[must_use]
pub fn is_head(head: &str) -> bool {
    head.len() == 40
        && head
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What is asked about a head: the exact head, the scope, the facts of the head as names, the switch and the open musts.
#[derive(Clone, Debug)]
pub struct Ask<'a> {
    /// The exact head (40 lower-case hex).
    pub head: &'a str,
    /// Land or tag.
    pub scope: Scope,
    /// The facts of the head, as names.
    pub facts: &'a BTreeSet<String>,
    /// The switch record `classifier-in-force`.
    pub classifier: Classifier,
    /// How many conditions of kind `must` are still open on the head.
    pub open_musts: u32,
}

/// Decides one exact head for one scope. A tag reads the same table as a land (the rules say which scope they are for). The rows are filtered here, not
/// trusted from the caller: a row of another head is ignored; a `yes` counts only when its scope is the one asked (land for a land, tag for a tag); a `no`
/// of any scope on this head blocks.
#[must_use]
pub fn decide(table: &ClassTable, rules: &[Rule], ask: &Ask<'_>, rows: &[Row]) -> Decision {
    let class = classify(table, rules, ask.scope, ask.facts);
    if !is_head(ask.head) || rows.iter().any(|r| !is_head(&r.head)) {
        return Decision {
            class: class.name.clone(),
            outcome: Outcome::BadHead,
        };
    }
    let asked = match ask.scope {
        Scope::Land => RowScope::Land,
        Scope::Tag => RowScope::Tag,
    };
    let relevant: Vec<Row> = rows
        .iter()
        .filter(|r| r.head == ask.head && (r.verdict == Verdict::No || r.scope == asked))
        .cloned()
        .collect();
    Decision {
        class: class.name.clone(),
        outcome: judge(class, &relevant, ask.classifier, ask.open_musts),
    }
}

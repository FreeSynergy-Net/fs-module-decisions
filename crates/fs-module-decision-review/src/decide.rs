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

/// Decides one exact `head` for one scope. A tag reads the same table as a land (the rules say which scope they are for). The rows are filtered here, not
/// trusted from the caller: a row of another head is ignored; a `yes` counts only when its scope is the one asked (land for a land, tag for a tag); a `no`
/// of any scope on this head blocks.
#[must_use]
pub fn decide(
    table: &ClassTable,
    rules: &[Rule],
    head: &str,
    scope: Scope,
    facts: &BTreeSet<String>,
    rows: &[Row],
    classifier: Classifier,
    open_musts: u32,
) -> Decision {
    let asked = match scope {
        Scope::Land => RowScope::Land,
        Scope::Tag => RowScope::Tag,
    };
    let relevant: Vec<Row> = rows
        .iter()
        .filter(|r| r.head == head && (r.verdict == Verdict::No || r.scope == asked))
        .cloned()
        .collect();
    let class = classify(table, rules, scope, facts);
    Decision {
        class: class.name.clone(),
        outcome: judge(class, &relevant, classifier, open_musts),
    }
}

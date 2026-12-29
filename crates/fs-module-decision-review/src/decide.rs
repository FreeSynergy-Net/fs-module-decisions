//! The release decision for one exact head: may it land, may it be tagged.
//!
//! Pattern: Facade – composes the operator (the class of the head from its facts) and the gate (the rows of the head against that class); it stores
//! nothing and reads no file. The caller hands in the class table and the rules (objects of the module), the facts of the head, the rows of the
//! ONE exact head and the open musts; the release and pin records of the repositories module are asked by their fields only.

use std::collections::BTreeSet;

use crate::{ClassTable, Classifier, Outcome, Row, Rule, Scope, classify, judge};

/// The answer: the class the head got and what the rows say about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// The name of the class of the head.
    pub class: String,
    /// What the rows say.
    pub outcome: Outcome,
}

/// Decides one head for one scope. A tag reads the same table as a land (the rules say which scope they are for).
#[must_use]
pub fn decide(
    table: &ClassTable,
    rules: &[Rule],
    scope: Scope,
    facts: &BTreeSet<String>,
    rows: &[Row],
    classifier: Classifier,
    open_musts: u32,
) -> Decision {
    let class = classify(table, rules, scope, facts);
    Decision {
        class: class.name.clone(),
        outcome: judge(class, rows, classifier, open_musts),
    }
}

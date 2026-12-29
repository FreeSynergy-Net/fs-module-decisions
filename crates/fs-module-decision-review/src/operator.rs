//! The review-depth operator: the facts of a head in, ONE class out.
//!
//! Pattern: Decision operator (facts in, ONE class out, fail closed).

use std::collections::BTreeSet;

use crate::{Class, ClassTable};

/// Which action a rule is for (a tag reads the same table as a land).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Landing a head.
    Land,
    /// Tagging a release.
    Tag,
}

/// A rule: when the fact holds, for this scope, the head is of this class (the fields of the kind `review-depth-rule`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The name of the rule.
    pub name: String,
    /// The action it is for.
    pub scope: Scope,
    /// The name of the fact that must hold.
    pub when: String,
    /// The name of the class it gives.
    pub gives: String,
}

/// The class of a head: the deepest class that a rule of this scope gives while its fact holds. No rule holds, or a rule names a class the table does
/// not have: the deepest class of the table (fail closed, an unknown name is never lighter than the rest).
#[must_use]
pub fn classify<'a>(
    table: &'a ClassTable,
    rules: &[Rule],
    scope: Scope,
    facts: &BTreeSet<String>,
) -> &'a Class {
    let mut best: Option<&Class> = None;
    for rule in rules
        .iter()
        .filter(|r| r.scope == scope && facts.contains(&r.when))
    {
        let Some(class) = table.get(&rule.gives) else {
            return table.deepest();
        };
        if best.is_none_or(|b| class.depth > b.depth) {
            best = Some(class);
        }
    }
    best.unwrap_or_else(|| table.deepest())
}

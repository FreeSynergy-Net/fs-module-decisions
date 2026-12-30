//! The land gate over verdict rows (the fields of the kind `review-row`).
//!
//! Pattern: Specification (the gate reads the rows as values and answers one outcome).

use crate::{Class, Reading};

/// A verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The head may go.
    Yes,
    /// The head may not go (a `no` with the scope content is a withdrawal of the content).
    No,
}

/// What a row is about: only a row of the scope asked can count as a yes (a `no` of any scope on the head blocks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowScope {
    /// Landing the head.
    Land,
    /// Tagging a release at the head.
    Tag,
    /// The content is accepted (not a landing).
    Content,
    /// A push for CI only.
    PushCi,
}

/// The place of a row among the rows of its class: a LABEL only, never a weight (the first row of a deep class counts like any other).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// The only row.
    Single,
    /// The first of two.
    First,
    /// The second of two.
    Second,
}

/// One row on one head. The rows are handed in oldest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The exact head (40 hex) the row is about.
    pub head: String,
    /// What the row is about.
    pub scope: RowScope,
    /// Who wrote it (computed from the stamp, never given).
    pub advisor: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The place among the rows.
    pub order: Order,
}

/// The switch record `classifier-in-force`: until the diff classifier computes the class of every head, a head of the class read by the checks only
/// still asks one advisor row (CLAUDE-3 line 22). When it flips the seeds are already right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classifier {
    /// The classifier computes the class of every head: the class decides alone.
    InForce,
    /// Not yet: a head of a checks-only class keeps one advisor row.
    NotYet,
}

/// What the gate says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Enough rows from enough different advisors, no `no` and no open must.
    Landable,
    /// An advisor's newest row is a `no`.
    Refused,
    /// A condition of kind `must` on this head is still open.
    MustsOpen(u32),
    /// The asked head or the head of a row is not a full lower-case 40-hex id: nothing is decided (fail closed).
    BadHead,
    /// Not enough yet: how many rows and how many different advisors are still missing.
    Missing {
        /// Rows still missing.
        rows: u32,
        /// Different advisors still missing.
        advisors: u32,
    },
}

/// Judges the rows of one head against its class. NOT A GATE ENTRY: it does not look at the head or the scope of a row (the rows are taken as belonging
/// to the one head asked); the gate is [`crate::decide`], which refuses a head that is not 40 lower-case hex and filters the rows itself.
/// The newest row of an advisor replaces his older ones; a `no` refuses; an open `must` blocks; every
/// `yes` of a different advisor on the exact head counts, whatever its order label; a checks-only class asks 0 rows, or 1 while the classifier is not
/// yet in force.
#[must_use]
pub fn judge(class: &Class, rows: &[Row], classifier: Classifier, open_musts: u32) -> Outcome {
    let mut newest: Vec<&Row> = Vec::new();
    for row in rows {
        newest.retain(|r| r.advisor != row.advisor);
        newest.push(row);
    }
    if newest.iter().any(|r| r.verdict == Verdict::No) {
        return Outcome::Refused;
    }
    if open_musts > 0 {
        return Outcome::MustsOpen(open_musts);
    }
    let advisors_have = u32::try_from(newest.len()).unwrap_or(u32::MAX);
    let held_back = class.reading == Reading::ChecksOnly && classifier == Classifier::NotYet;
    let rows_needed = class.landable_rows.max(u32::from(held_back));
    let advisors_needed = class.different_advisors.max(u32::from(held_back));
    let rows_missing = rows_needed.saturating_sub(advisors_have);
    let advisors_missing = advisors_needed.saturating_sub(advisors_have);
    if rows_missing == 0 && advisors_missing == 0 {
        Outcome::Landable
    } else {
        Outcome::Missing {
            rows: rows_missing,
            advisors: advisors_missing,
        }
    }
}

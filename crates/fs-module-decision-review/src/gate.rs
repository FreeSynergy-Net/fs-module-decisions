//! The land gate over verdict rows (the fields of the kind `review-row`).
//!
//! Pattern: Specification (the gate reads the rows as values and answers one outcome).

use crate::Class;

/// A verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The head may go.
    Yes,
    /// The head may not go (a `no` with the scope content is a withdrawal of the content).
    No,
}

/// The place of a row among the rows of its class.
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
    /// Who wrote it (computed from the stamp, never given).
    pub advisor: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The place among the rows.
    pub order: Order,
}

/// What the gate says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Enough landable rows from enough different advisors, and no `no`.
    Landable,
    /// An advisor's newest row is a `no`.
    Refused,
    /// Not enough yet: how many landable rows and how many different advisors are still missing.
    Missing {
        /// Landable rows still missing.
        rows: u32,
        /// Different advisors still missing.
        advisors: u32,
    },
}

/// Judges the rows of one head against its class. The newest row of an advisor replaces his older ones; a `no` refuses; a `first` row counts for
/// nothing when the class says its first row is never landable.
#[must_use]
pub fn judge(class: &Class, rows: &[Row]) -> Outcome {
    let mut newest: Vec<&Row> = Vec::new();
    for row in rows {
        newest.retain(|r| r.advisor != row.advisor);
        newest.push(row);
    }
    if newest.iter().any(|r| r.verdict == Verdict::No) {
        return Outcome::Refused;
    }
    let landable: Vec<&&Row> = newest
        .iter()
        .filter(|r| !(class.first_row_never_landable && r.order == Order::First))
        .collect();
    let rows_have = u32::try_from(landable.len()).unwrap_or(u32::MAX);
    let advisors_have = u32::try_from(
        landable
            .iter()
            .map(|r| r.advisor.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
    )
    .unwrap_or(u32::MAX);
    let rows_missing = class.landable_rows.saturating_sub(rows_have);
    let advisors_missing = class.different_advisors.saturating_sub(advisors_have);
    if rows_missing == 0 && advisors_missing == 0 {
        Outcome::Landable
    } else {
        Outcome::Missing {
            rows: rows_missing,
            advisors: advisors_missing,
        }
    }
}

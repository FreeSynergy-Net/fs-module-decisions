//! The three classes of the process as seeds (data the module writes by its own word; here as values so the operator and the rows can use them).
//!
//! Pattern: Seed data (a valid class table built once, checked by its own rows).

use crate::{Class, ClassTable, Reading};

/// The seeds: machine (the checks only, one landable row), normal (one reader, one row), security (a full read, two landable rows from two different
/// advisors, the first row never landable).
///
/// # Panics
/// Never: the seeds are a valid table (a row proves it).
#[must_use]
pub fn seeds() -> ClassTable {
    let class = |name: &str, depth, rows, advisors, reading, first| Class {
        name: name.to_owned(),
        depth,
        landable_rows: rows,
        different_advisors: advisors,
        reading,
        first_row_never_landable: first,
    };
    ClassTable::new(vec![
        class("machine", 1, 1, 1, Reading::ChecksOnly, false),
        class("normal", 2, 1, 1, Reading::OneReader, false),
        class("security", 3, 2, 2, Reading::FullRead, true),
    ])
    .expect("the seeds are a valid table")
}

//! The three classes of the process as seeds (data the module writes by its own word; here as values so the operator and the rows can use them).
//!
//! Pattern: Seed data (a valid class table built once, checked by its own rows).

use crate::{Class, ClassTable, Reading};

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

//! `fs-module-decision-review`: the review rules of the decision module that are not data.
//!
//! Pattern: Decision operator (objects in, ONE class out) + Specification (a class table is built only through its check).
//! The classes, facts and rules are objects of the module; this crate only reads them as values.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod class;
mod decide;
mod facts;
mod gate;
mod import;
mod operator;
mod refusal;
mod seeds;

pub use class::{Class, ClassTable, Reading};
pub use decide::{Ask, Decision, decide, is_head};
pub use facts::{Diff, SecurityList, facts_of, loosens_test};
pub use gate::{Classifier, Order, Outcome, Row, RowScope, Verdict, judge};
pub use import::{Imported, Reject, Report, read_line, read_table};
pub use operator::{Rule, Scope, classify};
pub use refusal::Refusal;
pub use seeds::{fact, seed_rules, seeds};

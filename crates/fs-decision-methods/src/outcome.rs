//! What a count answers.
//!
//! Pattern: Outcome of an operator – a result, a refusal with its reason, or "not yet" naming what is missing.
//!
//! This enum is local: `fs-operator` becomes the home of the operator trait and of the shared outcome, and this one
//! moves there (card in CHECKLIST.md).

use crate::{Error, Record};

/// The answer of a count.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Outcome {
    /// The count was made; the record holds every value it read.
    Yes(Record),
    /// The count is refused, with the reason.
    No(Reason),
    /// The count cannot be made yet; what is missing.
    NotYet(Missing),
}

/// Why a count is refused.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Reason {
    /// Fewer ballots with content than the quorum asks for.
    QuorumNotMet {
        /// Ballots with content.
        counted: u64,
        /// Ballots the quorum asks for.
        needed: u64,
    },
    /// The input or the settings are refused.
    Refused(Error),
}

/// What a count waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Missing {
    /// The vote is still open.
    VoteOpen,
    /// The result is a tie at the cut line and no draw was brought.
    Draw,
}

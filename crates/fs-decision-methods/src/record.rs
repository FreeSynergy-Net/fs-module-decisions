//! The record of a count: every value it read.
//!
//! Pattern: Value object – a replay reads the recorded values, never today's settings.

use crate::{Arguments, Settings, Tally};

/// The record of one count.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Record {
    /// The word of the method.
    pub method: String,
    /// The arguments the method was given.
    pub arguments: Arguments,
    /// The settings that were read (copied).
    pub settings: Settings,
    /// The size of the electorate.
    pub electorate: u64,
    /// Ballots with content.
    pub counted: u64,
    /// Ballots the quorum asked for.
    pub needed: u64,
    /// The result of the method.
    pub tally: Tally,
    /// The lot drawn for a tie: the source name and the ids drawn, in the order drawn.
    pub drawn: Option<(String, Vec<String>)>,
}

//! `fs-decision-methods`: counting methods of FreeSynergy. Pure code, no storage.
//!
//! Ballots go in, a [`Tally`] comes out. Each method is one strategy behind [`DecisionMethod`],
//! found by its word in the registry of [`methods`]. A ballot form that does not fit a method is
//! an error, never a guess.

#![deny(missing_docs)]
#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]

mod arguments;
mod availability;
mod ballot;
mod count;
mod draw;
mod error;
#[cfg(feature = "lots")]
pub mod lots;
mod method;
mod outcome;
mod rank;
mod record;
mod registry;
mod settings;
mod tally;

pub use arguments::Arguments;
pub use availability::{AnswerCount, best_window, count_answers};
pub use ballot::Ballot;
pub use count::{Input, count};
pub use draw::Draw;
pub use error::{Error, Result};
pub use fs_core_registry::{Keyed, Refused, Registry};
pub use method::DecisionMethod;
pub use outcome::{Missing, Outcome, Reason};
pub use record::Record;
pub use registry::{evaluate, evaluate_with_held_back, methods};
pub use settings::{QUORUM_FLOOR_PERCENT, Settings};
pub use tally::{OptionResult, Tally, Tie};

//! The count: settings, floors, quorum, the method, and the lot for a tie.
//!
//! Pattern: Operator – objects in, an [`Outcome`] out; no store, no own random, no config of its own.

use crate::lots::{RULE, lot_orders};
use crate::{
    Arguments, Ballot, Draw, Error, Missing, Outcome, Reason, Record, Settings, evaluate, methods,
};

/// What one count reads.
#[derive(Debug, Clone, Copy)]
pub struct Input<'a> {
    /// The word of the method.
    pub method: &'a str,
    /// The arguments of the method.
    pub arguments: &'a Arguments,
    /// The settings; judged against the floor.
    pub settings: Settings,
    /// The choices.
    pub choices: &'a [String],
    /// The ballots.
    pub ballots: &'a [Ballot],
    /// The size of the electorate.
    pub electorate: u64,
    /// Whether the vote is closed.
    pub closed: bool,
    /// The draw for a tie, when one was brought.
    pub draw: Option<&'a Draw>,
}

/// Counts. The vote must be closed, the settings at or above the floor and the quorum met; a tie at the cut line is
/// drawn with the brought draw (`lot.sha256.v1`), or the count is not yet.
#[must_use]
pub fn count(input: &Input<'_>) -> Outcome {
    if !input.closed {
        return Outcome::NotYet(Missing::VoteOpen);
    }
    if let Err(error) = input.settings.check() {
        return Outcome::No(Reason::Refused(error));
    }
    let registry = methods();
    let Some(method) = registry.get(input.method) else {
        return Outcome::No(Reason::Refused(Error::UnknownArgument(
            input.method.to_owned(),
        )));
    };
    let counted = input.ballots.iter().filter(|b| !b.is_empty()).count() as u64;
    let needed = input.settings.needed(input.electorate);
    if counted < needed {
        return Outcome::No(Reason::QuorumNotMet { counted, needed });
    }
    let tally = match evaluate(method, input.arguments, input.choices, input.ballots) {
        Ok(tally) => tally,
        Err(error) => return Outcome::No(Reason::Refused(error)),
    };
    let mut drawn = None;
    if let Some(tie) = &tally.tie {
        let Some(draw) = input.draw else {
            return Outcome::NotYet(Missing::Draw);
        };
        let orders = lot_orders();
        let order = orders.get("lot").expect("the word lot is registered");
        match order.order(draw.bytes(), &tie.choices, tie.places) {
            Ok(ids) => drawn = Some((format!("{} ({RULE})", draw.source()), ids)),
            Err(error) => return Outcome::No(Reason::Refused(error)),
        }
    }
    Outcome::Yes(Record {
        method: input.method.to_owned(),
        arguments: input.arguments.clone(),
        settings: input.settings,
        electorate: input.electorate,
        counted,
        needed,
        tally,
        drawn,
    })
}

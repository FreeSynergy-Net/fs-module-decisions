//! The count: floors, quorum, the closed vote, the draw for a tie, the record.
//!
//! Pattern: Table of rows.

mod common;

use common::{ids, singles};
use fs_decision_methods::{
    Arguments, Draw, Error, Input, Missing, Outcome, QUORUM_FLOOR_PERCENT, Reason, Settings, count,
};

fn input<'a>(
    choices: &'a [String],
    ballots: &'a [fs_decision_methods::Ballot],
    arguments: &'a Arguments,
) -> Input<'a> {
    Input {
        method: "plurality",
        arguments,
        settings: Settings::floor(),
        choices,
        ballots,
        electorate: 10,
        closed: true,
        draw: None,
    }
}

#[test]
fn the_floor_is_the_loosest_setting_and_a_looser_one_is_refused() {
    assert_eq!(Settings::floor().check(), Ok(()));
    assert_eq!(
        Settings::new(0, true),
        Err(Error::FloorBroken("quorum_percent".into()))
    );
    assert_eq!(
        Settings::new(101, true),
        Err(Error::FloorBroken("quorum_percent".into()))
    );
    assert_eq!(
        Settings::new(QUORUM_FLOOR_PERCENT, false),
        Err(Error::FloorBroken("verify_draw".into()))
    );
    assert!(Settings::new(60, true).is_ok(), "a stricter quorum passes");
}

#[test]
fn the_quorum_is_a_share_of_the_electorate_rounded_up_and_at_least_one() {
    assert_eq!(Settings::new(50, true).unwrap().needed(10), 5);
    assert_eq!(Settings::new(50, true).unwrap().needed(11), 6);
    assert_eq!(Settings::floor().needed(0), 1);
}

#[test]
fn a_vote_that_is_still_open_is_not_yet_counted() {
    let choices = ids(&["a", "b"]);
    let ballots = singles(&[("a", 3)]);
    let arguments = Arguments::new();
    let mut open = input(&choices, &ballots, &arguments);
    open.closed = false;
    assert_eq!(count(&open), Outcome::NotYet(Missing::VoteOpen));
}

#[test]
fn too_few_ballots_for_the_quorum_are_refused_with_the_numbers() {
    let choices = ids(&["a", "b"]);
    let ballots = singles(&[("a", 2)]);
    let arguments = Arguments::new();
    let mut strict = input(&choices, &ballots, &arguments);
    strict.settings = Settings::new(50, true).unwrap();
    assert_eq!(
        count(&strict),
        Outcome::No(Reason::QuorumNotMet {
            counted: 2,
            needed: 5
        })
    );
}

#[test]
fn a_setting_below_the_floor_is_refused_even_when_built_by_hand_in_the_crate() {
    let choices = ids(&["a", "b"]);
    let ballots = singles(&[("a", 2)]);
    let arguments = Arguments::new();
    let mut count_input = input(&choices, &ballots, &arguments);
    let mut loose = Settings::floor();
    loose.quorum_percent = 0;
    count_input.settings = loose;
    assert_eq!(
        count(&count_input),
        Outcome::No(Reason::Refused(Error::FloorBroken("quorum_percent".into())))
    );
}

#[test]
fn a_decided_count_copies_every_value_it_read_into_the_record() {
    let choices = ids(&["a", "b"]);
    let ballots = singles(&[("a", 3), ("b", 1)]);
    let arguments = Arguments::new();
    let Outcome::Yes(record) = count(&input(&choices, &ballots, &arguments)) else {
        panic!("a decided count");
    };
    assert_eq!(record.method, "plurality");
    assert_eq!(record.settings, Settings::floor());
    assert_eq!(
        (record.electorate, record.counted, record.needed),
        (10, 4, 1)
    );
    assert_eq!(record.tally.winners, ids(&["a"]));
    assert_eq!(record.drawn, None);
}

#[test]
fn a_tie_waits_for_a_draw_and_then_records_the_source_and_the_lots() {
    let choices = ids(&["a", "b"]);
    let ballots = singles(&[("a", 2), ("b", 2)]);
    let arguments = Arguments::new();
    let mut tied = input(&choices, &ballots, &arguments);
    assert_eq!(count(&tied), Outcome::NotYet(Missing::Draw));
    let draw = Draw::new("beacon-one", vec![1, 2, 3, 4]).unwrap();
    tied.draw = Some(&draw);
    let Outcome::Yes(record) = count(&tied) else {
        panic!("a drawn count");
    };
    let (source, drawn) = record.drawn.expect("the lot is recorded");
    assert!(source.starts_with("beacon-one"));
    assert_eq!(drawn.len(), 1);
    assert!(drawn[0] == "a" || drawn[0] == "b");
    assert_eq!(
        count(&tied),
        Outcome::Yes(record_again(&tied)),
        "the same draw gives the same lots"
    );
}

fn record_again(input: &Input<'_>) -> fs_decision_methods::Record {
    let Outcome::Yes(record) = count(input) else {
        panic!("a drawn count");
    };
    record
}

#[test]
fn a_draw_needs_a_source_and_bytes() {
    assert!(Draw::new("", vec![1]).is_err());
    assert!(Draw::new("beacon", Vec::new()).is_err());
}

#[test]
fn an_unknown_method_word_is_refused() {
    let choices = ids(&["a"]);
    let ballots = singles(&[("a", 1)]);
    let arguments = Arguments::new();
    let mut unknown = input(&choices, &ballots, &arguments);
    unknown.method = "no-such-method";
    assert!(matches!(count(&unknown), Outcome::No(Reason::Refused(_))));
}

# fs-decision-methods

The counting methods of the decisions module: eleven pure methods (plurality, majority, supermajority, approval, score, Schulze, instant runoff, Borda, consent, systemic consensing, date poll availability), one file each behind one strategy trait, the lot orders for a tie, and the operator `count`: settings, floors, quorum and the record of what was read. No storage, no own random number, no config of its own.

**Status: first version, not for end users.** Carried from `fs-tally` 0.5.0 (the old library `fs-lib-tally`, which retires at count 0); written with AI help (Claude Sonnet 5.5).

- `count(&Input)` answers `Outcome::Yes(Record)`, `No(Reason)` or `NotYet(Missing)`.
- The settings arrive as an input (`Settings`, the stand-in of `OperatorSettings`): a quorum in percent of the electorate and the check of the draw. Their floors are in code: a looser value is refused.
- A lot takes its random value as an input (`Draw`: the bytes and the name of the source), so anyone can check it again.
- Every value the count read is copied into the `Record`.

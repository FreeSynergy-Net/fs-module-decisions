# Changelog

## 0.1.0

- New crate `fs-decision-methods` (AI-written, Claude Sonnet 5.5): the eleven counting methods and the lot orders carried from `fs-tally` 0.5.0 with their rows, and the operator `count` over them: `Settings` with the code floors (quorum percent at least 1, draw check on), `Draw` (a verifiable random value with the name of its source), `Outcome` (`Yes(Record)`, `No(Reason)`, `NotYet(Missing)`) and `Record` (every value read, copied). The feature `lots` is on by default.

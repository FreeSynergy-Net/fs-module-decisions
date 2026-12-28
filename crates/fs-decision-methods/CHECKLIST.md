# Checklist: fs-decision-methods

- [ ] Card (28.12.2026): `Outcome`, `Reason` and `Missing` are local; the operator trait and the shared outcome move to `fs-operator` when it exists (the decision-operator standard: objects in, an object, Null, No with a reason object, or not yet), and `count` becomes the operator `decisions.count`.
- [ ] Card (28.12.2026): `Settings` stands in for the object that extends `Settings` and `OperatorSettings`; the field names are the schema (`quorum_percent`, `verify_draw`). A floor is a code floor that a setting may only tighten, and the host refuses a looser value; the schema of the operator names the floor fields.
- [ ] Card (28.12.2026): the draw is checked only by the rule `lot.sha256.v1` over the bytes; a check of the bytes against the published source (a beacon round) is the host's step and needs a source name registry.
- [ ] Card (28.12.2026): the electorate size and the closed state come in as input values; the module reads them from its own objects.
- [ ] Card (28.12.2026): the old library `fs-lib-tally` (crate `fs-tally`) retires at count 0; its consumers (the surveys module and the decisions module) switch to this crate in the same wave, pins last.

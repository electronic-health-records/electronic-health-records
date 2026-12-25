# haematology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| HAE-1 | A group is confirmed only when two samples of the patient, taken apart as the caller asks, give the same group and none gives another. Any difference is a conflict, however many agree. |
| HAE-2 | A sample that names another patient, or has no group, confirms nothing and is told. A word for nothing, such as "unknown", names no patient, sample, group or person who took it. |
| HAE-3 | A unit has nothing against it only when the wristband was read and is the patient's, the group is confirmed and allowed by the caller's table, the unit is reserved for the patient, in date, and has each property the patient needs. The same word for nobody on both, such as "unknown", is not a match. |
| HAE-4 | What the patient needs must have been established. "Nobody asked" is against giving it, and is not "nothing special". |
| HAE-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

# chemotherapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| CHM-1 | An order is compared with the dose for one unit times the measure, lowered by what somebody lowered it for a reason, and never more than the protocol's most. TooHigh and TooLow are told with the dose worked out. |
| CHM-2 | A weight or body surface older than the caller's time, or none, is Unknown. |
| CHM-3 | A dose that was lowered with no reason is Unknown. |
| CHM-4 | A way of giving that the caller's table does not list for a medicine is Never. When the table holds a medicine twice, both rows have to list it. A medicine that the table does not hold is Unknown, and never Listed. |
| CHM-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

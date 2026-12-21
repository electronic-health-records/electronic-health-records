# theatre-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OT-1 | An item nobody answered, or answered "not applicable" or "not done" with a blank reason, is unrecorded, never done; this holds for input that arrives through serde. |
| OT-2 | A phase may proceed only when it has items and every one is done or not applicable with a reason; one item not done stops it. |
| OT-3 | A count not made at the close is NotCounted, never Correct; a count that overflows is Invalid. |
| OT-4 | A set of counts is all correct only when it is not empty and every count is correct. |
| OT-5 | No checklist content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

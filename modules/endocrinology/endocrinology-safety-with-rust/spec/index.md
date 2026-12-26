# endocrinology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| END-1 | A reading is compared with limits in its own unit only. No unit is converted. |
| END-2 | A meter that shows its word for too high or too low to measure gave a reading: high or low. |
| END-3 | A low reading stays open until a later usable reading through now is not low, and becomes overdue after the caller’s deadline. A reading after now cannot close an open low or support No. Return Unknown if one exists and no known low remains open. |
| END-4 | Time on steroid medicine is added up over the caller's look-back, courses that ended and overlapping ones too. More than the caller's time may depend. |
| END-5 | Courses that nobody asked about, or with no known start or end, are Unknown, unless the others are enough by themselves. |
| END-6 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

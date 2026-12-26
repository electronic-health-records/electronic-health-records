# respiratory-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| RSP-1 | A saturation is compared only with a range that a named person prescribed for this person. Without one it is Unknown, and never Within. |
| RSP-2 | Below the range is told whatever they were breathing. Above it is told apart: on added oxygen, on air, and Unknown when nobody wrote which. |
| RSP-3 | A reading counts for the caller's time and no longer. |
| RSP-4 | How long a cylinder lasts is what is in it divided by the flow. It is LongEnough only for the journey and the time to spare together, and Unknown when nobody read the gauge or the flow. |
| RSP-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

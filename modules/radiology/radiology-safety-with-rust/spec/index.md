# radiology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| RAD-1 | A scan has nothing against it only when each question was answered "no", by a named person, within the time the caller allows, and somebody asked about implants. Yes, not known and not asked each need a person to decide. |
| RAD-2 | An implant that is unsafe stops the scan. One that is safe under conditions, or whose safety is not known, needs a person to decide. |
| RAD-3 | The side asked for, examined and reported agree only when all three are recorded and the same. |
| RAD-4 | An urgent finding is told only when the person responsible for it repeated it back, not before it was found. Telling anybody else leaves it open, and past its time it is overdue. |
| RAD-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

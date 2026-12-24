# urology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| URO-1 | A device is out only when somebody recorded that it came out, not before it was put in. Otherwise it stays on the list. |
| URO-2 | A device with no time to come out, or that was put in at a time nobody knows, is on the list as not planned. It is never "in time". |
| URO-3 | The list puts what is overdue first, then what is not planned, then what is in time, by its date. |
| URO-4 | Before an operation on one kidney the other is said to work only when that is recorded. Absent, not working and not known are told apart, and a side nobody named is told. |
| URO-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

# pathology-reports — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PTH-1 | An item is answered when a value is recorded, or when it cannot be assessed and the reason is given. A blank is not an answer. |
| PTH-2 | An item that applies only if another item has a certain value is undecided while that other item is not recorded, and the report is not complete. |
| PTH-3 | One version counts: the one that nothing replaces, when each version replaces the one before in a single line. Otherwise it is Unknown. |
| PTH-4 | Whoever read an older version and not the one that counts is named, also when the one that counts withdraws the report. |
| PTH-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

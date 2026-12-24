# neurology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| NEU-1 | A window runs from the time it was seen to begin or, if nobody saw it, from the time the person was last known well. The time they were found is never used. |
| NEU-2 | At the end of the window it is closed. With no usable time, or one after now, it is Unknown. |
| NEU-3 | A scale has a total only when each part was scored within its range. A part that could not be tested needs a reason and is never a number. |
| NEU-4 | Two examinations are compared part by part, only where both were scored. A part that got worse is named also when the total did not change. |
| NEU-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

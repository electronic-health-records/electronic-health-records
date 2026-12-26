# hormone-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| HMT-1 | A hormone with none of its companions is told as Missing, when somebody found that the person needs one and every medicine on the list has a name. |
| HMT-2 | No companion is needed only when a named person found that. Nobody having asked is Unknown. |
| HMT-3 | A list that nobody took is Unknown, and is never an empty list. |
| HMT-4 | A blood sample is Usable only when the last dose and the last change of dose are known, and both were at the times that the caller's rule asks for. One that is known to be at the wrong time is told so, whatever else is not known. |
| HMT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

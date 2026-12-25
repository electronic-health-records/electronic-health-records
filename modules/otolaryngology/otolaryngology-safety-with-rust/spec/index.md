# otolaryngology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OTO-1 | An opening that is the only way to breathe is told whenever a named person recorded it, whatever is recorded later. A later entry that says otherwise is told as a conflict beside it. |
| OTO-2 | Otherwise the latest entry by a named person counts; two of one moment that differ, and none, are Unknown. |
| OTO-3 | Hearing is compared at the pitches that the caller names, between two tests of one ear made in the same way. No answer to the loudest sound tried is worse than that sound. |
| OTO-4 | A pitch that was not tested, or tested twice, never counts as no loss. |
| OTO-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

# immunotherapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| IMT-1 | A symptom that began between the first dose and the end of the caller's time after the last one MayBeDue. |
| IMT-2 | Nobody having asked whether they had immunotherapy, or a time that nobody knows, is Unknown, unless what is known settles it. Never having had any has to be said by a named person. |
| IMT-3 | Somebody may leave only after the caller's whole time since the last injection, and when a named person looked after it and saw no reaction. |
| IMT-4 | A reaction keeps them, whatever a later look or the rule says: somebody has to decide. |
| IMT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

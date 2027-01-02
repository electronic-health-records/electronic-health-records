# oncology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| ONC-1 | A cycle is clear only when the protocol can be used, the time since the last cycle is known and long enough, and every check the protocol asks for is present, recent and inside its limit. It is then "nothing known against it", not advice to treat. |
| ONC-2 | A check that is missing, too old, dated in the future, in another unit, or recorded twice for one time with two values is unknown, never a pass. A value equal to a limit is inside it. |
| ONC-3 | A lifetime dose is Within only when somebody has established that the history is whole. What is known to be over the limit is Over, whole history or not. |
| ONC-4 | A course of another agent, in another unit or with no dose makes the answer Unknown; nothing is converted. |
| ONC-5 | No clinical content is built in. |

## Design

- A total of doses and its limit are added and compared as the decimals are written (H-004).
- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

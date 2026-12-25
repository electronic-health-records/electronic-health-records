# paediatrics-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PED-1 | A weight that is missing, not a usable number, in the future or older than the limit gives Unknown, never a dose. |
| PED-2 | A dose over the ceiling is cut to it and says so; a dose exactly at the ceiling is not capped. |
| PED-3 | A rule with no source or a number that is not usable is refused. |
| PED-4 | An age with no chart, or with two charts, gives no choice; the upper limit of an age range is exclusive. |
| PED-5 | No clinical number is built in. |
| PED-6 | A new weight that is more than the caller's number of times the last one, or the other way round, is out of line. With no last weight, or one that is too old, it is Unknown, never in line. |
| PED-7 | A weight that is out of line with the last one gives no dose until somebody weighs again. With nothing to compare it with there is a dose, and it says that the weight was not compared. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

# maternity-observations — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| MAT-1 | A chart whose bands have a gap, overlap, run backwards or leave an end open is unusable and scores nothing. |
| MAT-2 | A missing observation, a value that is not a number one in another unit or one of two with the same name scores nothing; the total is then absent and only a floor is given. |
| MAT-3 | A missing observation never makes a chart quiet: the trigger is Yes if the floor already triggers, No only when the total is known and below, and Unknown otherwise. |
| MAT-4 | A band includes its lower limit and excludes its upper limit. |
| MAT-5 | No chart is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

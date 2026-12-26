# maternity-observations — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| MAT-1 | A chart with blank or repeated parameter names, missing bands, gaps, overlaps, backwards bands or uncovered ends is unusable and scores nothing. |
| MAT-2 | Missing, non-finite, wrong-unit and duplicate observations score nothing. Names match exactly. List each unmatched name once, unscored with a reason, in name order after the chart parameters. Any unscored entry withholds the total. The floor and any trigger it establishes still stand. |
| MAT-3 | A missing observation never makes a chart quiet: the trigger is Yes if the floor already triggers, No only when the total is known and below, and Unknown otherwise. |
| MAT-4 | A band includes its lower limit and excludes its upper limit. |
| MAT-5 | No chart is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

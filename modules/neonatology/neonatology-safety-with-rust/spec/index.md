# neonatology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| NEO-1 | An age is corrected by the days that the pregnancy fell short of the caller's full term, and only until the age that the caller says. It may be less than nothing. |
| NEO-2 | A length of pregnancy that nobody knows, or outside what the caller says can be, is Unknown, never full term. |
| NEO-3 | A result is compared with the limit for the age in hours at which the sample was taken, not at which somebody looks. |
| NEO-4 | When only a range is known for the birth, the result is above only if it is at every limit that may hold, and below only if it is below them all. |
| NEO-5 | A table with no source, a gap, an overlap or a limit that cannot be is not used, and an age outside it is Unknown. |
| NEO-6 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

# acupuncture-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| ACU-1 | Every place is counted by itself. Fewer out than in is StillIn: one too many at another place does not make up for it. |
| ACU-2 | A place that nobody counted, or where more came out than went in, is not known, and the answer is never AllOut. |
| ACU-3 | A planned point is to be left alone when the person has the condition of a row in the caller's table. Of two answers about one condition, yes counts. |
| ACU-4 | Nothing against the plan is said only when every condition of the table was asked about. A table with a row about a condition that nobody is asked about is not used. |
| ACU-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

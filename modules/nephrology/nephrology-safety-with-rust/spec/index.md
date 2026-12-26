# nephrology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| NEP-1 | A rise is told only against the patient's own earlier result, in the same unit and within the time the caller allows. With none it is Unknown, never "no rise". |
| NEP-2 | The usual value is the lowest of those earlier results. The highest stage that is reached is told. A latest result that is too old, and any result that cannot be used, is Unknown. Compare the latest value with the decimal product of the usual value and each multiplier. Equality reaches the stage. |
| NEP-3 | Only a whole session that somebody recorded counts as dialysis. One cut short or missed does not, and is counted beside the answer. |
| NEP-4 | With no whole session or no plan the answer is Unknown, never "in time". |
| NEP-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite `f64` input (AD-69). An earlier rounding by the caller cannot be undone. Multiply the decimal coefficients exactly and compare at the same power of ten.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

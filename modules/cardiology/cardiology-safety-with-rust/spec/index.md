# cardiology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| CAR-1 | Two samples are compared only when they are of one test, in one unit, by one method, and far enough apart. A result below what the method can measure is a range, not zero. |
| CAR-2 | A change is told only when it reaches the least change for every value a sample may have. Steady is told only when no value could reach it, and when the later sample was taken long enough after the pain began. Compare both ends of the ranges in decimal units. Equality with the least change counts in either direction. |
| CAR-3 | A start of the pain that nobody knows never hides a change, and never allows steady. |
| CAR-4 | A medicine is past its time only when it is for every stent. Stents that nobody asked about, with no date, or of a kind the caller's table does not hold once are Unknown, unless another is known to be too new. |
| CAR-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite `f64` input (AD-69). An earlier rounding by the caller cannot be undone. Use checked integers at a common power of ten. If the values cannot be aligned or the result cannot be represented, return Unknown.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

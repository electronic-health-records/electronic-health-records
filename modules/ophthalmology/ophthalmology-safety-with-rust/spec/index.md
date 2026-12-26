# ophthalmology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OPH-1 | Sight is compared only between two tests of the same eye made with the same help (none, own glasses, a pinhole), the second later. On the scale used (logMAR), a higher number is worse. A decimal loss equal to the least loss counts. Report the decimal difference rounded once to the output type. |
| OPH-2 | An eye that read letters and now reads none is worse, with no amount. Two tests that both read no letters, and a test that could not be done, are Unknown. |
| OPH-3 | A lens matches only when the patient, the eye, the model and the power are those of a plan that a named person checked, and it has not expired. Power is a whole number of hundredths, so that no rounding hides a difference. |
| OPH-4 | Every difference is told, not only the first. |
| OPH-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite `f64` input (AD-69). An earlier rounding by the caller cannot be undone. Use checked integers at a common power of ten. If the values cannot be aligned or the result cannot be represented, return Unknown.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

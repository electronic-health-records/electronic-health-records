# laboratory-results — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| LAB-1 | A missing or non-finite value, different unit, absent range or invalid limits give Unknown. Normal requires both ordinary limits. |
| LAB-2 | Critical limits include equality and take priority. Crossing a supplied ordinary limit gives Low or High. Otherwise a value within both ordinary limits, including equality, is Normal. With either limit missing it is Unknown. |
| LAB-3 | Nothing is converted between units. |
| LAB-4 | A delta check with a different unit, a prior not before the current, a prior outside the window or a number that is not a number is NotComparable, never Within. |
| LAB-5 | No clinical range or rule is built in. |

## Design

- The change is compared with the most as the decimals are written (H-005).
- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

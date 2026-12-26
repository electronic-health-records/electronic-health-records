# geriatrics-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| GRT-1 | A fall in pressure is told when any reading after standing up is lower than the one lying down by the caller's amount, the upper or the lower figure. Compare each decimal fall before rounding. Equality counts for either figure. An unusable comparison prevents NoFallSeen and cannot hide a known fall. |
| GRT-2 | No fall is said only when every reading can be right and one was taken after the caller's least time of standing. Somebody who could not stand, or whom nobody asked to, is Unknown. |
| GRT-3 | The reading lying down comes before standing up, within the caller's time. |
| GRT-4 | The points of each medicine are added up from the caller's table. One that the table does not hold is listed, and is never nought; the table says nought for those that have none. A medicine that is listed twice counts once, and one that the table holds twice has the higher points. |
| GRT-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite input (AD-71). Compare the signed difference with
the caller's limit before rounding the reported amount to `f64`. Earlier rounding by the caller cannot be undone. The crate compiles the shared source
[`modules/decimal_difference.rs`](../../../decimal_difference.rs) directly, without another package.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

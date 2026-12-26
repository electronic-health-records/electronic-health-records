# kinesiology-measures — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| KIN-1 | Two sides are compared only when the joint, the movement and the way of moving it are the same, the sides are named and differ, and both were measured within the time the caller allows. Compare the absolute decimal difference before rounding. Equality with the limit counts in either order. An unusable difference is Unknown. |
| KIN-2 | A joint that could not be tested, or an angle that cannot be, is Unknown, never "alike". |
| KIN-3 | A restriction holds until a named person lifts it, not before it began. A review date that has passed does not lift it, and is on a list of its own. |
| KIN-4 | Restrictions that nobody recorded, an exercise that does not say how it moves, and a restriction that names no movement are Unknown, unless one that is known is against the exercise. |
| KIN-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite input (AD-71). Compare the signed difference with
the caller's limit before rounding the reported amount to `f64`. Earlier rounding by the caller cannot be undone. The crate compiles the shared source
[`modules/decimal_difference.rs`](../../../decimal_difference.rs) directly, without another package.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

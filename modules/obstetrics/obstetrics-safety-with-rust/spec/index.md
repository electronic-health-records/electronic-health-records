# obstetrics-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OBS-1 | Add every usable amount in decimal millilitres, independent of the order of entry. List each unusable loss. With no usable amount the totals are absent with a reason. A recorded zero is a usable amount. |
| OBS-2 | Report the highest level reached by the decimal sum before rounding. Equality counts. With an unmeasured loss the true level may be higher, and below every level the answer is then Unknown. |
| OBS-3 | Report the estimated subtotal separately. Round each output once. If an amount cannot be represented, return it absent with a reason and retain any known level. |
| OBS-4 | A length of pregnancy is counted only from a due date that a named person agreed. None, or two that differ, is Unknown, and so is a length that cannot be. |
| OBS-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite input and each level (AD-70). Add the non-negative amounts
in decimal columns. Compare before converting the outputs to `f64`. Use `reached` for the decision because rounding a display amount can make it look equal to a level. This cannot undo rounding by the caller.

`Lost.at_least_ml` and `Lost.estimated_ml` are `Option<f64>`. A known total with no estimates has a zero estimated subtotal.
With no usable amount both fields are null and `amount_error` is `NoUsableAmount`. If a total is out of range, that field
is null and `amount_error` is `OutOfRange`. Omit the error when both numbers are available. A missing measurement still
appears by name in `not_measured`. An invalid rule affects only the level.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

# physiology-measures — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PHY-1 | A measurement with no value is missing, never zero. |
| PHY-2 | A value outside what the caller says a living body can have, in another unit, of a time after now or taken by nobody is to be checked, and is never usable. One that is too old is told as old. |
| PHY-3 | A fall on standing is told as soon as one reading taken standing shows it, with the greatest fall. Compare decimal values before rounding. Equality counts. An unusable difference prevents DidNot and cannot hide a fall on another reading. |
| PHY-4 | DidNot requires a reading taken standing for as long as the rule asks and every standing reading usable. A non-finite value or difference, a time before standing or an unrepresentable interval gives Unknown unless a usable reading establishes a fall. Report inability to stand separately. No readings give Unknown. |
| PHY-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite input (AD-71). Compare the signed difference with
the caller's limit before rounding the reported amount to `f64`. Earlier rounding by the caller cannot be undone. The crate compiles the shared source
[`modules/decimal_difference.rs`](../../../decimal_difference.rs) directly, without another package.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

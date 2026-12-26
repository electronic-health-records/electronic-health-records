# dermatology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| DER-1 | Two looks are compared only when both name the same mark and the second came later. Growth that reaches the caller's least growth is told, and so is a mark that looks different at any size. Compare decimal sizes before rounding. Equality counts. An unusable difference cannot rule out growth or hide a known change in appearance. |
| DER-2 | A mark that was looked for and not found is told as not found, never as gone or unchanged. A mark that nobody looked at, or whose look nobody described, is Unknown. |
| DER-3 | A place is confirmed only when the body site and side agree, a photograph from the biopsy was compared by a named person, and the patient does not disagree. |
| DER-4 | Every reason against a place is told, not only the first. A patient whom nobody asked is a reason; one who cannot say is not. |
| DER-5 | No clinical content is built in. |

## Design

Use the shortest round-trip decimal spelling of each finite input (AD-71). Compare the signed difference with
the caller's limit before rounding the reported amount to `f64`. Earlier rounding by the caller cannot be undone. The crate compiles the shared source
[`modules/decimal_difference.rs`](../../../decimal_difference.rs) directly, without another package.

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

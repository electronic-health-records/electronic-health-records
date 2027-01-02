# anaesthetics-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| ANA-1 | Each kind of food and drink in the caller's rule needs an answer. One that nobody asked about, one with no time, one with a time after now and one that the rule does not name are Unknown, and are listed. |
| ANA-2 | A kind that is known to be too recent is told whatever else is unknown. The end of the wait is given only when every kind is known. |
| ANA-3 | What everyone gave within the caller's time counts in one total, together with the next dose. A dose with no time, or with one after now, counts. |
| ANA-4 | A dose with no usable amount, a medicine other than the one in the rule, a weight that nobody knows and a list that nobody made are Unknown, unless what is known is already over the most. |
| ANA-5 | No clinical content is built in. |

## Design

- The doses and the most are worked out and compared as the decimals are written (H-004).
- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

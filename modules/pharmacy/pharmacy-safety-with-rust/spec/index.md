# pharmacy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| RX-1 | Allergies not asked about, or listed as present but not named, are Unknown, never Clear. So is a list with a blank beside the names, unless a name matches, and a medicine with no name. A word for nothing, such as "unknown" or "N/A", is a blank. |
| RX-2 | A medicine the knowledge base does not mention is unchecked, never clear of interactions. |
| RX-3 | A renal limit with no eGFR, an unusable eGFR or no rule is Unknown, never "no adjustment"; the most restrictive rule wins. |
| RX-4 | A medicine nobody decided about, changed or stopped with a blank reason, decided twice in different ways (names are compared ignoring case and spaces) or listed with no name, is undecided, never continued; a list from before that is empty is never complete. |
| RX-5 | No clinical knowledge is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

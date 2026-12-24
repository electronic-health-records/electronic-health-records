# vaccination-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| VX-1 | A history nobody looked at, a dose with no date, a given dose that does not say what it was, a dose before birth or after today, or an unknown date of birth is Unknown: never due, and never complete. |
| VX-2 | A dose too early, too late, too soon after the one before, on the same day as another, beyond the last, or only reported (unless the schedule counts those) is listed with its reason and does not count. An entry that says a dose was not given never counts, and is told. |
| VX-3 | A missing dose past the latest age is never offered. The interval runs from the last dose given, whether or not it counted. A schedule that names no source, or whose days make no sense, is Unknown. |
| VX-4 | A question with no answer, or "not sure", is unanswered, never "no"; so is a list with no questions; an answer to a question not on the list is not ignored. A reason to stop shows whatever is missing. |
| VX-5 | A vial that has expired, was open too long, lost its cold chain or is of a withdrawn batch is not to be used. Anything not recorded, or a withdrawn list nobody checked, is Unknown, never usable. |
| VX-6 | In a recall, a dose with no batch or no product recorded, or with the batch and another product, cannot be ruled out, and is listed. A matching dose with no person is counted. |
| VX-7 | No clinical knowledge is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time or the day takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

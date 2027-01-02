# virology-results — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| VIR-1 | A negative says "not found" only when its control passed and it was taken at least the window after the last contact, or somebody established that there was no contact. |
| VIR-2 | A negative taken sooner is "too soon", with the first time at which another would count. An invalid, unclear or missing result, or one whose control did not pass, is Unknown. |
| VIR-3 | A load under or over what a test can measure is not a number. It is compared only when the answer holds for every value it may have. |
| VIR-4 | Loads by two tests or in two units are not compared. |
| VIR-5 | No clinical content is built in. |

## Design

- A change within a billionth of a power of ten of the least counts as the least (H-004).
- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

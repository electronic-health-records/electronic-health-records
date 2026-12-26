# rheumatology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| RHE-1 | An order whose doses are closer together than the caller's least gap is too often. One that does not say is Unknown. |
| RHE-2 | A dose is too soon until the least gap has passed since the latest one. Doses that nobody asked about, one with no time and one after now are Unknown, unless a known one is too recent. |
| RHE-3 | For each required test, use the latest result through now. A matching test dated after now gives Future unless the latest result through now already has a problem, which takes priority. No older good result can stand in for a missing, unreviewed, unacceptable or future result. |
| RHE-4 | Every problem with the tests is told. What is acceptable is said by a named person, never worked out here. |
| RHE-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

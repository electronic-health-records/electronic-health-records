# radiotherapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| RDT-1 | The next treatment has a number only when every one so far is known, was whole, and was long enough ago. When as many were given as were prescribed, the course is Complete, whatever else is not known. |
| RDT-2 | A plan that is not the version in force is told. One treatment that was broken off is told, and somebody has to say what is to be made up. |
| RDT-3 | Earlier doses to the same part of the body are added to the new one. Over is told as soon as the known doses are over, whatever else is not known. |
| RDT-4 | Nobody having asked about earlier radiotherapy is Unknown. Other parts that were treated are named: one may overlap this one. |
| RDT-5 | No clinical content is built in. |

## Design

- A total of doses and its limit are added and compared as the decimals are written (H-004).
- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

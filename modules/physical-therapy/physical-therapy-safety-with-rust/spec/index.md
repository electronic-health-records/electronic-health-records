# physical-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PHT-1 | Every sign that the caller's rule names has to have been answered "no" within the rule's time. One that nobody asked about, or that the person could not answer, is listed and the answer is Unknown. |
| PHT-2 | A "yes" stops treatment until a later "no", however old it is and whatever else is not known. |
| PHT-3 | The help that somebody needs is known only from an assessment that a named person made within the caller's time, with nothing having happened since. Otherwise it is Unknown. |
| PHT-4 | People and equipment that are short are told by number and by name. |
| PHT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

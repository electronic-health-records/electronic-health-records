# psychology-measures — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PSY-1 | A total is given only when each question has an answer on its scale. Otherwise the answer is the lowest and the highest it can be. |
| PSY-2 | A question may be marked as needing somebody from a certain answer. Such an answer is raised by itself, whatever the total is and also when there is no total. |
| PSY-3 | A marked question with no usable answer is not known. Nothing to raise is said only when each marked question was answered below its mark. |
| PSY-4 | Two scores are compared only when both are of the same questionnaire and version and the first is earlier. A change smaller than the caller's least change is "too small to tell", not "the same". |
| PSY-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

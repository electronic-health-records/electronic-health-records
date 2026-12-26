# gastroenterology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| GAS-1 | Nothing found is told as such only when the whole was reached and the view was clear. Otherwise what was missing is told with it. |
| GAS-2 | What was found is told, and whether the examination was whole. Findings that nobody recorded are Unknown. |
| GAS-3 | A tube may be used only when its latest check, by a named person and by a way that the caller accepts, found it in place, after it was put in and after it last moved, and not too long ago. |
| GAS-4 | A latest check through now that found the tube elsewhere stops use, whoever made it and however. A move at an unknown time or any check after now requires a new check and cannot clear that refusal. |
| GAS-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

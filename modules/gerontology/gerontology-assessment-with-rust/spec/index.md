# gerontology-assessment — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| GER-1 | A deficit is a number from 0 to 1. The share is over the items that were answered, and always comes with the lowest and the highest it can be if the rest were known. |
| GER-2 | With fewer answers than the caller asks for, or an answer out of range, there is no share. |
| GER-3 | A change in an activity needs a level then and a level now, both on the caller's scale. Otherwise it is Unknown, never "the same". |
| GER-4 | Nothing is known to have declined, and nothing known not to have, unless each activity is known both times. |
| GER-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

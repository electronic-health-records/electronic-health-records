# occupational-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OCT-1 | A home is Ready only when a named person saw each thing there and whoever will use it was shown how. Ordered is not there. |
| OCT-2 | What nobody looked at is listed. Nothing being needed has to be said by a named person. |
| OCT-3 | A splint may stay on until its longest time or the next look at the skin, whichever comes first. |
| OCT-4 | A mark that was seen since it was put on takes it off, whatever a later look or the rule says. A look that nobody wrote anything about is no look. |
| OCT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

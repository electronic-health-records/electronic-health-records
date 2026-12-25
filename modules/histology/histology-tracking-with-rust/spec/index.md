# histology-tracking — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| HIS-1 | A block comes from a specimen; a slide comes from a block or a specimen; a specimen comes from nothing. Each names a part that is there, of the same case. A word for nothing, such as "unknown", is no identifier and no case. |
| HIS-2 | The specimen of a part is given only when each step to it can be followed and no identifier on the way is used twice. Otherwise it is Unknown, with the reason. |
| HIS-3 | A container is accepted only when the laboratory compares at least one thing and each is present on both and the same. A blank is not a match, and neither is the same word for nothing on both, such as "unknown" or "N/A". |
| HIS-4 | The number of containers received is compared with the number sent; a number nobody wrote is not a match. |
| HIS-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

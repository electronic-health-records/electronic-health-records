# obstetrics-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| OBS-1 | Every loss that has a usable amount is added up. One that has none is listed, and is never counted as nothing. |
| OBS-2 | The level is the highest one that the total has reached. With a loss that was not measured, the true level may be higher; below every level it is then Unknown. |
| OBS-3 | What was only estimated is told apart from what was measured. No loss on record is Unknown, never no loss. |
| OBS-4 | A length of pregnancy is counted only from a due date that a named person agreed. None, or two that differ, is Unknown, and so is a length that cannot be. |
| OBS-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

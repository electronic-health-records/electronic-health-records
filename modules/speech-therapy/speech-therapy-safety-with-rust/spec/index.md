# speech-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| SPT-1 | Any sign of trouble that somebody saw is told, whatever is wrong with the trial. |
| SPT-2 | No sign is said only when a named person watched at least the caller's number of tries by somebody who was awake and sitting up. The answer says no sign was *seen*, and never that it is safe. |
| SPT-3 | A yes and a no are relied on only when every question was answered rightly, with enough of both kinds: somebody who says yes to everything is not relied on. One wrong answer is No, and one with no answer is Unknown. |
| SPT-4 | The check of yes and no lasts for the caller's time and no longer. |
| SPT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

# gynaecology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| GYN-1 | Somebody is "not pregnant" only by evidence that still holds: a negative test within the caller's time, what the person said if the caller accepts that, or a recorded reason why it cannot be, with who recorded it. Otherwise they "may be". |
| GYN-2 | A pregnancy on record stands until its end is recorded. Later evidence against it, with no end recorded, does not remove it: they may be. |
| GYN-3 | Nothing is worked out from age or from recorded sex. Neither is an input. |
| GYN-4 | A next test is counted from the newest one that could be read. One that could not be read needs a repeat, one with no result is waited for, and a result the caller gives no interval for needs a person. |
| GYN-5 | Recall stops only for a reason, given by a named person. |
| GYN-6 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

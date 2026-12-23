# emergency-flow — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| ED-1 | A clock with no arrival time, a target of zero, times out of order, a treatment after now or times that overflow is Unknown, never Met. |
| ED-2 | Treatment at the target second is Met; one second later is MetLate; a running clock is Breached only after the target second. |
| ED-3 | An untriaged patient is shown first, longest waiting first, never last. |
| ED-4 | The board order does not depend on the order of the input. |
| ED-5 | No triage table or target is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

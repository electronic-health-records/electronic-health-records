# ward-tasks — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| TM-1 | A workflow with no states, a repeated key, other than one initial state, no done state, a limit of zero, a terminal state that is not done, a move to a missing state, out of a terminal state or back into the initial state, or a state nobody can reach, is refused, and every move in it is refused. |
| TM-2 | A move the workflow does not list, to an unknown state, or into a state at its limit is refused and changes nothing; a move into a waiting state needs a non-blank reason. |
| TM-3 | A task with no due time is NoDueTime, never on time; the overdue count says how many more could be overdue. |
| TM-4 | A task due exactly now is not overdue; one second later it is. |
| TM-5 | A handover requires distinct named people and a handover time no later than now. Only acknowledgements by the incoming person from handover through now, including both endpoints, count. Completion requires every item acknowledged or a declared empty list. |
| TM-6 | An urgent item not acknowledged after the deadline is counted on its own. |
| TM-7 | No workflow or handover content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked, and never saturating: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

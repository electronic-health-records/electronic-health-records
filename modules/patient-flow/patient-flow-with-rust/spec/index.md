# patient-flow — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| PF-1 | A bed is available only when its status is Free and was confirmed within the age limit; an unknown status, no time, a time in the future, a stale time or a negative limit is Unknown, never available. A negative limit is an invalid setting and must have a reason distinct from an old observation. |
| PF-2 | Occupied, cleaning and blocked beds are not available, whatever a blocked reason says. |
| PF-3 | Occupancy is a range in basis points (low counts unknown beds as free, high as occupied); there is none for no beds. |
| PF-4 | The shortfall of beds is a range; an unknown bed is not counted as free in the worst case. |
| PF-5 | A patient is ready only when there is at least one criterion and each is met or not applicable with a non-blank reason; a blank reason is unrecorded, even through serde. |
| PF-6 | The wait for discharge is unknown, never zero, when the ready time was not recorded; a ready time in the future is Unknown, and so is a leaving time in the future, never Left. |
| PF-7 | No criterion or limit is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- Arithmetic is checked, and never saturating: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests use invented numbers, never a clinical value.

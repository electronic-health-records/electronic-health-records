# immunology-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| IMM-1 | An allergy label stands until a named person removes it with grounds. A removal dated after now does not count. |
| IMM-2 | A removed label stands again when a reaction is recorded at that time or later, or at a time nobody knows. |
| IMM-3 | A treatment weakens the defences while it is taken, and after it for as long as the caller's table says. An end that is after now is not an end. |
| IMM-4 | Treatments nobody asked about, one that is not in the table and an end that nobody knows are Unknown, unless another treatment is known to weaken. The answer names only treatment, never illness. |
| IMM-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

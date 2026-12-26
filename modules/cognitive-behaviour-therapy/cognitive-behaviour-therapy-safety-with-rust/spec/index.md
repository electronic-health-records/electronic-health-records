# cognitive-behaviour-therapy-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| CBT-1 | A yes that nobody took on is ActNow. A yes stands, whoever took it on, until the person is asked again and says no. |
| CBT-2 | They said no only when they said so in the last session. A later session where nobody asked, or where they gave no answer, makes it Unknown. |
| CBT-3 | Contact is told when the sessions that are known to be missed, in a row up to now, reach the caller's number. One whose outcome nobody wrote may be missed, so it can make the answer Unknown. |
| CBT-4 | A session that the service cancelled counts neither way. Speaking to the person starts the count again; leaving a message does not. |
| CBT-5 | No clinical content is built in. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time takes it as an argument.
- Every answer that can be "I do not know" has a variant for it. It is never mapped to a normal, clear or done value.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- A word for nothing, such as "unknown" or "N/A", is a blank. The list is English only.
- Tests use invented numbers, never a clinical value.

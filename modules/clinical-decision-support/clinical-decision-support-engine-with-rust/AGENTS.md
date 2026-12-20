# AGENTS.md — Engine

Read [`spec/index.md`](spec/index.md) first.

- **Pure**: no IO, clock, randomness or panic, on any input. Dependencies are the NEWS2 crate, serde, serde_json and thiserror; keep it so.
- **Three-valued**: evidence that cannot be used is unknown, with a reason in the result. Never a default.
- **Every band edge is tested from both sides.** A new score needs the same, from a source you have read.
- The allergy check has no "safe" outcome, on purpose. Do not add one.
- NEWS2 lives in [its own crate](../clinical-decision-support-news2-with-rust/AGENTS.md); `news2` here only re-exports it with its `Source`.
- `Observations` and `Facts` are also the service's API types.
- Not built: CQL, a second score, property tests, benchmarks, mutation testing.

# AGENTS.md — patient-flow

Pure Rust library. Read [`spec/index.md`](spec/index.md) first, then the module's [`AGENTS.md`](../AGENTS.md).

- **No IO, no clock, no randomness, no dependency but `serde`.**
- **Unknown is not normal.** Do not add a default that turns a missing value into a number, a flag or a pass.
- **No clinical number or rule in the crate.** A caller supplies it with its source. If you add one, cite the document you read and test both edges.
- **No `saturating_*`.** Use checked operations, or counts that cannot overflow.
- Gates: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`, and rustdoc with `-D warnings`. Do not weaken the lints in `src/lib.rs`.
- Every behaviour change updates [`../governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv) in the same commit. Never set a hazard to `accepted` or `closed`.

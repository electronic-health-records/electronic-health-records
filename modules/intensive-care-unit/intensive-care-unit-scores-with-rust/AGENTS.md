# AGENTS.md — intensive-care-unit-scores

Pure Rust library. Read [`spec/index.md`](spec/index.md) first, then the module's [`AGENTS.md`](../AGENTS.md).

- **No IO, no clock, no randomness, no dependency but `serde`.** A rule that needs the time takes it as an argument.
- **Absent is `None`, never zero.** A missing or impossible input gives no score and no total, only a floor. Do not add a default that turns a missing value into a number.
- **A threshold needs a source you read.** Cite the document, test both edges of every band, and say what you did not read. The sources so far are summaries, not the papers (H-007).
- **SI units, named in the field.** Do not guess a unit from a value.
- **The original SOFA is not SOFA-2.** Never mix them in one answer.
- Gates: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`, and rustdoc with `-D warnings`. The lints in `src/lib.rs` deny unchecked arithmetic, `unwrap` and indexing outside tests; do not weaken them.
- Every behaviour change updates [`../governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv) in the same commit. Never set a hazard to `accepted` or `closed`.

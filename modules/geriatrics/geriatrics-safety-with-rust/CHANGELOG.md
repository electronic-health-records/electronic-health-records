# Changelog — geriatrics-safety

## Unreleased — 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-001)** A fall in either figure at its decimal limit counts and both changes are reported. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 0.1.0 — 2026-12-25

- **Added:** `postural`: whether blood pressure falls when somebody stands up; `burden`: the points of the medicines somebody takes, added up from the caller's table.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

# Changelog — kinesiology-measures

## Unreleased — 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-002)** A difference equal to the decimal limit identifies the same side in both orders. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 0.1.0 — 2026-12-25

- **Added:** `joint`: the movement of a joint compared with the other side; `restriction`: whether an exercise goes against a restriction that is still in force.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

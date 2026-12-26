# Changelog — Kinesiology

## 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-002)** A difference equal to the decimal limit identifies the same side in both orders. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 2026-12-25 — The module starts

- **Added:** `kinesiology-measures` (`joint`: the movement of a joint compared with the other side; `restriction`: whether an exercise goes against a restriction that is still in force). Three hazards, none accepted or closed.
- **Not done or not verified:** any normal range or difference that matters, walking and balance, strength, posture, falls risk, exercise programmes, load and dose of exercise, motion capture; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

# Changelog — dermatology-safety

## Unreleased — 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-001)** Growth at the decimal limit is reported and an independent change in appearance still counts. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 0.1.0 — 2026-12-25

- **Added:** `change`: a mark on the skin compared with last time; `site`: whether this is the place that was biopsied.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

# Changelog — Dermatology

## 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-001)** Growth at the decimal limit is reported and an independent change in appearance still counts. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 2026-12-25 — The module starts

- **Added:** `dermatology-safety` (`change`: a mark on the skin compared with last time; `site`: whether this is the place that was biopsied). Three hazards, none accepted or closed.
- **Not done or not verified:** any size or growth that matters, any list of worrying features, reading of photographs, a diagnosis, whole-body maps, wounds, burns, light treatment and its doses; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

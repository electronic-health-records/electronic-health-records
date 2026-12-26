# Changelog — Physiology

## 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-002)** A fall at the decimal limit counts and a second unusable reading cannot erase it. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 2026-12-26 — Report unusable standing readings (AD-64)

- **Fixed (clinical, H-002)** An invalid interval or non-finite change prevents DidNot. The greatest fall established by usable readings is still reported.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 2026-12-25 — The module starts

- **Added:** `physiology-measures` (`reading`: whether one measurement can be used, has to be checked or is missing; `posture`: whether a value fell when somebody stood up). Three hazards, none accepted or closed.
- **Not done or not verified:** any limit, range or fall that matters, formulas that work out one value from others, waveforms, exercise tests, lung function, devices and their faults, early warning scores (the clinical decision support module has one); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

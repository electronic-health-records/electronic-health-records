# Changelog — physiology-measures

## Unreleased — 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-002)** A fall at the decimal limit counts and a second unusable reading cannot erase it. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## Unreleased — 2026-12-26 — Report unusable standing readings (AD-64)

- **Fixed (clinical, H-002)** An invalid interval or non-finite change prevents DidNot. The greatest fall established by usable readings is still reported.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 0.1.0 — 2026-12-25

- **Added:** `reading`: whether one measurement can be used, has to be checked or is missing; `posture`: whether a value fell when somebody stood up.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

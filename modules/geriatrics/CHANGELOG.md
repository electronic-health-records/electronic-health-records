# Changelog — Geriatrics

## 2027-01-02 — The fall reported is the first in time

- **Fixed (clinical, H-001):** It was the first in the list.
- **Not done or not verified:** Whether a fall is reported at all is unchanged. No clinician has reviewed the change.

## 2026-12-26 — Compare the change before rounding (AD-71)

- **Fixed (H-001)** A fall in either figure at its decimal limit counts and both changes are reported. The crate compiles the repository's `modules/decimal_difference.rs` directly. Include it when copying the crate.
- **Not verified** Only invented values were tested. No clinical review or integration with the record. Earlier rounding by the caller cannot be undone.

## 2026-12-25 — The module starts

- **Added:** `geriatrics-safety` (`postural`: whether blood pressure falls when somebody stands up; `burden`: the points of the medicines somebody takes, added up from the caller's table). Three hazards, none accepted or closed.
- **Not done or not verified:** any fall in pressure that matters or time to stand, any table of medicines and points, which medicine to stop, falls risk scores, delirium, memory, pressure sores, care plans, how much somebody can do and shares of deficits (the gerontology module holds them); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

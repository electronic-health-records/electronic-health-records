# Changelog — Ophthalmology

## 2026-12-26 — Count a decimal loss equal to the limit (AD-69)

- **Fixed (H-002)** A loss equal to the decimal limit now counts. The amount comes from the same subtraction. An unrepresentable loss gives Unknown.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 2026-12-25 — The module starts

- **Added:** `ophthalmology-safety` (`acuity`: sight compared with last time; `lens`: the last check of a lens before it goes into an eye). Three hazards, none accepted or closed.
- **Not done or not verified:** any loss that matters, the choice of a lens and its formulas, conversion between charts, pressure in the eye, fields, pictures of the back of the eye, screening in diabetes; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

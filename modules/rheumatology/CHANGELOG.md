# Changelog — Rheumatology

## 2026-12-26 — Report future tests (AD-64)

- **Fixed (clinical, H-002)** A required test dated after now prevents InOrder. A current problem takes priority. Otherwise the new Problem::Future variant identifies the affected test. Exhaustive matches need a new arm.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 2026-12-25 — The module starts

- **Added:** `rheumatology-safety` (`spacing`: whether a dose or an order comes too soon; `monitor`: whether the blood tests before the next supply are in order). Three hazards, none accepted or closed.
- **Not done or not verified:** any medicine, dose, gap or test, which results are acceptable, scores of how active a disease is, counts of swollen joints, infusions, vaccination before treatment (the immunology module says who is weakened); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

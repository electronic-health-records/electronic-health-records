# Changelog — rheumatology-safety

## Unreleased — 2026-12-26 — Report future tests (AD-64)

- **Fixed (clinical, H-002)** A required test dated after now prevents InOrder. A current problem takes priority. Otherwise the new Problem::Future variant identifies the affected test. Exhaustive matches need a new arm.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 0.1.0 — 2026-12-25

- **Added:** `spacing`: whether a dose or an order comes too soon; `monitor`: whether the blood tests before the next supply are in order.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

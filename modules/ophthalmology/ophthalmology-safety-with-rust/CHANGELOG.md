# Changelog — ophthalmology-safety

## Unreleased — 2026-12-26 — Count a decimal loss equal to the limit (AD-69)

- **Fixed (H-002)** A loss equal to the decimal limit now counts. The amount comes from the same subtraction. An unrepresentable loss gives Unknown.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 0.1.0 — 2026-12-25

- **Added:** `acuity`: sight compared with last time; `lens`: the last check of a lens before it goes into an eye.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

# Changelog — nephrology-safety

## Unreleased — 2026-12-26 — Count an exact decimal multiple at the right stage (AD-69)

- **Fixed (H-001)** A result exactly at a stage boundary now reaches that stage, including when a lower stage also applies.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 0.1.0 — 2026-12-25

- **Added:** `rise`: whether a kidney marker has risen from the patient's own usual value, by the caller's stages; `dialysis`: when the last whole session was, and whether the next is overdue.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

# Changelog — Nephrology

## 2026-12-26 — Count an exact decimal multiple at the right stage (AD-69)

- **Fixed (H-001)** A result exactly at a stage boundary now reaches that stage, including when a lower stage also applies.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 2026-12-25 — The module starts

- **Added:** `nephrology-safety` (`rise`: whether a kidney marker has risen from the patient's own usual value, by the caller's stages; `dialysis`: when the last whole session was, and whether the next is overdue). Three hazards, none accepted or closed.
- **Not done or not verified:** any stage, limit or gap, estimated filtration, urine output, potassium and other salts, fluid to take off, access for dialysis, transplants, doses in kidney disease (the pharmacy module takes a limit); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.

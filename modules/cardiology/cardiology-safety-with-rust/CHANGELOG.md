# Changelog — cardiology-safety

## Unreleased — 2026-12-26 — Count exact decimal changes in both directions (AD-69)

- **Fixed (H-001)** An exact decimal change now counts up or down. The same comparison covers both ends of a result below the measuring limit. A scale too wide for checked subtraction gives Unknown.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 0.1.0 — 2026-12-25

- **Added:** `serial`: two blood samples compared for a change; `stent`: whether the time that a medicine must go on for a stent has passed.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.

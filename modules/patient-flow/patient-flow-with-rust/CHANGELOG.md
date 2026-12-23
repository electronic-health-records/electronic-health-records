# Changelog — patient-flow

## Unreleased — 2026-12-23: A leaving time in the future is not "left" (AD-27)

- **Fixed (clinical, H-006, new):** a patient with a leaving time after now was shown as gone. The answer is Unknown.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 0.1.0 — 2026-12-21

- **Added:** the flow crate (`bed`: availability; `census`: counts, occupancy range and shortfall; `discharge`: readiness and wait).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.

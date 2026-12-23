# Changelog — laboratory-results

## Unreleased — 2026-12-23: Critical limits alone are no reference range (AD-26)

- **Fixed (clinical, H-001):** with critical limits and no low or high limit, any value between them was flagged Normal. It is now Unknown, with the reason. A value that reaches a critical limit is still Critical.
- **Not done or not verified:** a range with only a low or only a high limit still calls everything on its other side Normal. No clinician has reviewed this, and nothing calls the crate yet. H-001's status is unchanged.

## 0.1.0 — 2026-12-21

- **Added:** the results crate (`interpret`: Normal, Low, High, CriticalLow, CriticalHigh or Unknown; `delta`: Within, Exceeded or NotComparable).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.

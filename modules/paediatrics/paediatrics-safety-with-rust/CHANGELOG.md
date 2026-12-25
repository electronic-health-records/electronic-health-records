# Changelog — paediatrics-safety

## Unreleased

- **Added:** `weight`: whether a new weight is in line with the last one (PED-6).
- **Changed:** `dose` takes the last weight and the rule for comparing, gives no dose from a weight that is out of line, and says whether the weight was compared (PED-7).
- **Not done or not verified:** no clinician has reviewed either.

## 0.1.0 — 2026-12-21

- **Added:** the safety crate (`dose`, `select`).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.

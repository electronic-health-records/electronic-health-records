# Changelog — Chemotherapy

## 2027-01-02 — An order on the tolerance agrees

- **Fixed:** binary rounding put an order exactly on the tolerance outside it.\n- **Not done or not verified:** whether a ceiling should be applied before or after a lowering is a clinical question, unchanged.

## 2026-12-26 — The module starts

- **Added:** `chemotherapy-safety` (`dose`: an ordered dose compared with the one worked out from the person's weight or body surface; `route`: whether a medicine may be given this way, by the caller's table). Three hazards, none accepted or closed.
- **Not done or not verified:** any medicine, dose, ceiling, tolerance or way of giving, the body surface itself (there are several formulas, and the caller gives the result), whether a cycle may start and what somebody has had in a lifetime (the oncology module holds them), blood counts, medicines against sickness, leaks from a vein, waste and spills; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
